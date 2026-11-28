# Disagreement register (Q-001), written before the meta-synthesis

Session `RS-20261127-how-should-frankenchemistry-be` · Phase 6 · pane cc_3 · marching order `intake/MO-06-distill-reconcile.md`.

**Sources.**

- The three family distillations:
  - `by_agy.md` (Gemini; §0–§5);
  - `by_cc.md` (Claude; §0–§5);
  - `by_cod.md` (Codex; §1–§5).
- Each family's §4, "Where I expect the other families to disagree", was the starting list. Every expected disagreement was checked against the other two files' actual text.
  - Where the predicted opposing position does not appear in the other file, the item moved to "Settled or dissolved before Phase 6" below.
  - Where two files disagree without either §4 predicting it, the item was added.
- Adjudications ADJ_cc2_X1_X4_X5, ADJ_cc3_X2 and ADJ_cod1_X3 are cited by their DR-X ids.
- R1 is `analyses/R1_unified_crate_map_and_schema.md`, as revised at 17:12; it is cited by ADR or X-R1 id.
- MOR claims are cited as C###, case-file rows as E###, and idea-wizard items as IW-##.

**Status rule.** A row is RESOLVED only when one of two things decides it:

- a check that cc_3 ran in this pass (each is marked "Check (cc_3)", with its path and lines, or its command and output);
- a cited adjudication.

Otherwise the row is OPEN, and gives the cheapest decisive test and a fail-closed default. BOTH-NARROWED means the check or adjudication removed part of each position, and the remainder is stated.

**Notation.**

- DR ids here are `D-NNN`. They are distinct from the adjudications' `DR-X*` ids.
- Months are written "month n".
- The families write `Mn` for month n.
- R1's `M0`–`M6` are phases (ADR-014): M0 is months 0–2, M1 is 2–6, M2 is 6–12, M3 is 12–18, M4 is 18–24, M5 is 24–30 and M6 is 30–36. So the families' "M3 data gate" means month 3, which falls inside R1's phase M1.

## Index

| DR | Topic | Pairs | Status | Plan effect (short) |
|---|---|---|---|---|
| D-001 | RULE 1.1 as the run envelope for MD and the gym | agy–cc, agy–cod | RESOLVED on the arithmetic; scope OPEN (owner) | Treat as binding; only a W7 density/timing pilot fits one run |
| D-002 | What the first journeys are and when they run | all three | BOTH-NARROWED (check); order OPEN | The worker-free journey goes first; J0-touch follows when R002 passes; the coating refusal rides the same contract |
| D-003 | Whether missing flagship data stops rung construction | all three | OPEN | Branch at month 3 on the two data searches |
| D-004 | K1, sample-size rules, and what missing data means | all three | RESOLVED (DR-X3-11, DR-X2-04, E036) | Frozen paired test; UNMEASURED-KILLED is recorded separately from MEASURED-MISS |
| D-005 | When the admission verifier may admit anything | all three | BOTH-NARROWED (check) | Verified only from model-free enclosures from the start; Validated stays deny-all |
| D-006 | The modulus screen's role in tack logic | cc–cod, agy–cc | OPEN | Covariate always; a labelled Rank view only; never discards, never accepts |
| D-007 | Interim owner of condensed-phase kinetics | cod–agy, cod–cc | BOTH-NARROWED (check); interim OPEN | No local rate-law algebra; UA-07/UA-08 filed in week 1 |
| D-008 | Order of the coating mechanism models | cc–cod, agy–cc | OPEN | Three state variables from day one; build order is engineering only |
| D-009 | Breadth and timing of the interop formats | agy–cod, agy–cc | BOTH-NARROWED (check) | SMILES/BigSMILES on the path; other formats arrive with a consumer |
| D-010 | Fallback when a git-rev pin is unavailable | cc–agy, cc–cod | RESOLVED against the shared-tree path (check); git-rev under rch OPEN | Fallback is a FrankenChemistry-owned pinned clone |
| D-011 | The definition of RECONV (worker to in-process) | all three | OPEN | One gate, the union of all three families' conditions |
| D-012 | TraPPE parameters: transcribe or hold out | cc–cod, cc–agy | OPEN (counsel) | Dev-only fixtures; nothing shipped |
| D-013 | Which B6 gates are live at month 2 | all three | RESOLVED as derived (check) | Follows the crate list; inherits D-002 and X-R1-6 |
| D-014 | Tight-binding in months 0–12 | agy–cc, agy–cod | RESOLVED on the argument (DR-X3-12) | No QM crate; one offline within-family test allowed for a blocked decision |
| D-015 | The durability calendar floor: 36 months or the claim's horizon | cc–cod, agy–cod | RESOLVED (DR-X1-8 text) | The floor is the stated horizon; 36 months is one instance |

---

## D-001 · RULE 1.1 as the run envelope for MD and the gym

**Positions.**

- **Gemini.** `by_agy.md` §1.2 holds that under RULE 1.1 (16 GiB, 8 cores, 1 h; C096) single-run MD "delivers zero flagship QoIs (C114/C115)". It gates W3 on C113/C116.
  - §2.1 and §5 item 8 ask for hard RULE 1.1 envelopes in `fchem-runtime`, "cumulative across retries/resumes" (IW-15), and "never p90 estimates".
- **Claude.** `by_cc.md` §1.2 schedules a W7 small-liquid pilot in months 0–6 and puts W3/W1 "only when matched".
  - Its OPEN default for C113/C116 is "a research lane under the program cap".
  - §1.3 says only that "resource envelopes are hard and enforced by `fchem-runtime`. Retries are charged". No envelope numbers appear anywhere in the file.
- **Codex.** `by_cod.md` §2.2 allows "one early W7 small-liquid MD pilot". It cites 4.4/20/44 ns/day planning figures and says "a pilot exceeding its declared workload budget fails".
  - §2.3 says "enforce hard caps over children, retries and cancellations". No envelope numbers appear.

**Decisive premise.**

1. Does RULE 1.1 bind FrankenChemistry's runs?
2. Which MD workloads fit one run of at most 8 cores, 16 GiB and 1 hour?

**Check (cc_3).**

1. **Rule text.** RULE 1.1 is at `frankensim/AGENTS.md:127-144` (C096 VERIFIED): "No run on any host (Mac, ts1, ts2, hz4 or any other) may use more than 16 GiB of RAM, 8 cores, or 1 hour of wall time. Builds and test runs count."
   - Bigger runs need "the owner's explicit approval, in writing". "No agent can give it."
   - Grep finds no copy in `/Users/jemanuel/AGENTS.md` or `/Users/jemanuel/projects/AGENTS.md`, and `franken_chemistry/` has no `AGENTS.md`.
   - So the rule's literal home is FrankenSim, while its wording covers every host.
2. **What the planning figures measure.** B2's 4.4/20/44 ns/day are for **N = 30,000 all-atom on the 32-core / 64-thread reference box** (`B2_scale_ladder.md` §2.3 cost model, ":148"; β3 at ":338"). One "box-day" therefore uses four times the core cap.
3. **Derivation.** Assume linear scaling down to 8 cores, which is optimistic.
   - **All-atom, 30k atoms.** Throughput is 1.1 / 5 / 11 ns/day, or 0.046 / 0.21 / 0.46 ns per one-hour run. W1+W2+W3 (645 ns per candidate) then needs about 1,400 to 14,000 one-hour runs.
   - **W7, united-atom.** About 10k sites at about 0.1× the all-atom cost per site (B2 §2.3) is about 1/30 of the all-atom box. That gives 1.4 / 6.3 / 14 ns per one-hour run.
   - **What fits.** A liquid density and timing check of a few ns fits one run at the target figure. B2's 150 ns W7 melting run needs about 11 to 110 hours.

**Status.**

- **RESOLVED on the arithmetic.** Gemini's reading holds. Within one run, only a W7-class density and timing pilot fits. B2's box-day budgets and β3 (as written) assume runs that RULE 1.1 forbids without written approval.
- **OPEN on scope.** Whether RULE 1.1 binds this repository, and whether restart chains count as one bigger run (C113), are owner rulings.
- **Cheapest test.** Add the item to the week-1 owner packet.

**Plan effect.**

- Fail-closed default: RULE 1.1 binds every FrankenChemistry run, including builds, tests, gym runs and worker calls.
- `fchem-runtime` enforces 16 GiB, 8 cores and 1 h.
- Until C113 is ruled, retries and resumes are charged cumulatively. This is Gemini's IW-15 reading.
- The W7 pilot is sized to fit one run.
- β3 and every MD budget are restated per 8-core run.
- No W1, W2 or W3 runs on the default path.
- The owner is asked to copy RULE 1.1 into `franken_chemistry/AGENTS.md`.
- The M5 Ultra timing re-run (DR-X2-06) runs at 8 cores or fewer, under `timeout` of 1 hour or less.

## D-002 · What the first journeys are and when they run

**Positions.**

- **Gemini.** `by_agy.md` §2.3 and §5 item 3 call for two seed journeys in "M0 weeks 2–4" (IW-01), both running on every merge within 10 crates or fewer, and shipped "regardless of C095/C041":
  - `J0-touch`: a PCM coupon through the worker's `PcmComposite` and fs-thermal;
  - `J0-network`: PU stoichiometry to R1b gel and plateau.
- **Claude.** `by_cc.md` §1.5 defines Wedge 1A for months 0–6 as "tooling and the PCM thermal handoff proven".
  - It runs the contact transient and the latent capacity, and labels neither "cooling".
  - A coating network coupon is a *candidate* for months 3–6, if DR-X2-04 resolves.
  - §1.2 puts R1b in months 2–7.
- **Codex.** `by_cod.md` §2.5 puts the PCM–polymer DSC/contact and the scoped DMA/WLF path through the actual owners in months 0–6, "with an executable coating observation/refusal".
  - §5 item 1: "A public journey by M0, a real worker-backed coupon by the first wedge exit … Run the narrow coating refusal journey on the same contract."
  - §4 row "Gemini · What a first coupon must prove".

**Decisive premise.**

1. How many crates does each candidate journey need under the canonical map?
2. Can the worker exist in month 1? It waits on the R002 probe, and C002 is open.

**Check (cc_3).** I computed the transitive closure over R1 §1.2's "fchem deps" column.

| Journey | Main-workspace crates | With X-R1-6's merges (polymer into molgraph, wire into claim, fsim-client into runtime) |
|---|---|---|
| `J0-touch` (protocol + fsim-client + formulation) | 12, plus the worker workspace | 9 |
| `J0-network` (rung-network) | 9 | — |
| Both | 13 | 10 |

- R1 creates the worker at month 6 (G-WEDGE-01) and `fchem-rung-network` at month 12 (G-WEDGE-02).
- Codex's coating refusal needs no `fchem-durability` if the refusal is emitted by `fchem-claim`/`fchem-admit` (a missing probe-tack endpoint makes the claim Indeterminate). It then uses the J0 crates.

**Status.**

- **BOTH-NARROWED on feasibility.** Gemini's two journeys fit within 10 crates only with X-R1-6's three merges. `J0-touch` by week 4 is possible only if the R002 probe passes in week 1.
- Claude's and Codex's "by month 6" for the worker-backed coupon matches R1.
- **OPEN on content and order.** This is an operator and owner choice, tied to X-R1-6.
- **Cheapest decisive test.** The R002 probe (G-B1-0) in week 1.

**Plan effect.**

- Fail-closed default: the journey that needs no worker (identity → formulation → network or stoichiometry, Rank-capped beside R∅) runs from month 1.
- `J0-touch` follows as soon as R002 passes, and by month 6 at the latest.
- The coating refusal runs on the same contract from the first claim crate.
- `fchem-rung-network` is created ahead of R1's month-12 row only if the operator accepts the merges or restates KILL-PORT-02.

## D-003 · Whether missing flagship data stops rung construction

**Positions.**

- **Gemini.** `by_agy.md` §2.3 calls for a "hard M3 flagship-data gate … M3 MUST gate M6+ physics expansion".
  - It pushes back on MOR X005 ("flagship data … IS the irreversible bottleneck").
  - §4 item 5 and §5 item 6.
- **Claude.** `by_cc.md` §1.2 says of R0–R2: "We build it anyway, because it is cheap (µs per candidate), K1 can kill it at M9."
  - §1.5 agrees with MOR X005 that "data is on the critical path for any *value* claim, but not for tooling".
  - §4 row 6.
- **Codex.** `by_cod.md` §2.5 has "M2 data, M3 decision". From month 12 it adds "physics and optional rungs only with a measured bottleneck or evidence gain", and freezes "new lanes after a failed journey or integrity gate".
  - §2.2 admits network statistics only "where functionality, stoichiometry and conversion support them".
  - §4 last row.

**Decisive premise.**

1. What do the two month-2 searches return? These are DR-X2-04 (a crosslinked-PU series) and DR-X2-17 (six rights-cleared PCM-composite DOIs).
2. What does it cost to build rungs that then sit unscored? R1 budgets 6–12k lines each for `fchem-rung-network` and `fchem-rung-meso`.

**Status.** OPEN. No check I can run shows whether such series exist (DR-X2-04 is itself OPEN).

**Cheapest decisive test.** The two-engineer-day curation search and the one-to-two-day DOI search, both by month 2.

**Plan effect.** Branch at month 3.

- **Series found.** Build `fchem-rung-network`/`fchem-rung-meso` in months 6–12, with K1 per D-004. This is Claude's path.
- **None found, and the owner funds OPEN-B5-LAB.** Same as above, timed to the batch.
- **None found and no lab.** Create no new physics crate beyond R1's month-6 row. This is Gemini's freeze.
  - Crates already on a live journey receipt continue. This is Gemini's own 14-day rule, `by_agy.md` §5 item 3.
  - Network outputs stay Prior/Estimated with no value claim.

## D-004 · K1, sample-size rules, and what missing data means

**Positions.**

- **Claude.** `by_cc.md` §1.2: "Kill K1 (M9). If β1 fails (meso does not beat R∅ on a ≥8-member measured PU series)". §2 OPEN: "Holdout. At least 25%".
- **Gemini.** `by_agy.md` §2.3 wants a "≥8-formulation crosslinked-PU series" and would "let K1 fail closed at M6 (E036)". §1.2 would "replace ad hoc n=8 Kendall gate with powered paired cohort comparisons (DR-X3-11)".
- **Codex.** `by_cod.md` §2.2 would "replace B2 K1 and a universal pair count with a frozen paired test". In its view, missing data "stops advancement by E036 and leaves efficacy unmeasured".
  - §2.5: "eight members is a search target, with inference subject to power".
  - §3.1: "Holdout fractions do not settle leakage or power".

**Decisive premise.**

1. Is a member count a sufficiency rule?
2. What does E036 say about a kill criterion that was never measured?

**Settlement.** RESOLVED by cited adjudications and one recomputation.

- **DR-X3-11 (ADJ_cod1).** There is no universal n. Admission locks cohorts, paired losses, coverage and power per intended use, and K1 and the B3/B5 gates use one comparable protocol.
- **DR-X2-04 (ADJ_cc3).** "If no series exists by M6, B2's K1 is unmeasured and therefore counts as killed under E036."
- **E036** (`MOR_CASE.md:105`): "unmeasured kill criteria count as killed".
- **Check (cc_3).** The Kendall null SD at n = 8 is √(2(2n+5)/(9n(n−1))) = √(42/504) = 0.2887. This reproduces Codex's 0.28868. With n = 8, a one-sided 5% test needs τ of about 0.47 against *zero*, which says nothing about power against the cheaper provider.

**Plan effect.**

- K1 becomes a frozen paired test against R∅ and Null-R. It declares the effect, ties and censoring, lot/source clusters and power.
- The E036 deadline is month 6.
- The record keeps `UNMEASURED-KILLED` (governance) separate from `MEASURED-MISS` (evidence). Codex's distinction survives inside DR-X2-04's wording.
- "≥8" is a search target. The ≥25% holdout is a floor beside grouped splits and power.
- Promotion counts follow C149: at least 14 independent clusters with zero failures at p0 = 0.8, and about 30–37 for 80% power.

## D-005 · When the admission verifier may admit anything

**Positions.**

- **Gemini.** `by_agy.md` §2.2 rejects "DR-X1-3 passive deny-all until RECONV". It wants a `FchemAdmissionVerifier` in `fchem-ledger` "at M2", so that IW-09 promotion and IW-08 refusal are live-tested.
  - §4 item 4. §5 item 4 adds "requiring external pre-seal proof".
- **Claude.** `by_cc.md` §1.4 puts the `AdmissionVerifier` in `fchem-ledger`: "Until it exists, everything is deny-all, which is correct for M0–M12."
  - §5 item 3: no L4 claim in M0–M12.
- **Codex.** `by_cod.md` §2.4 wants each trust boundary to "reverify positive authority from exact receipts and policy … default deny". "A local ledger verifier still needs authentic metrology and governance"; keep "a local verifier option with deny-all pending proof".
  - §5 item 4.

**Decisive premise.** Can any claim made before measured data earn a positive colour?

**Check (cc_3).** I read `fs-evidence/CONTRACT.md`.

- **Lines 447-466.** The positive colours are `Verified{lo,hi}` and `Validated{regime, dataset}`.
  - `verified_from` is "the only door to a verified color", and non-enclosure certificates are refused.
  - "Model-free enclosures may be `Verified`, while plain `ModelEvidence` is always `Estimated`."
  - Model cards and validity boxes "cannot mint `Validated`; promotion awaits a typed, independently checkable anchored-source receipt".
- **Lines 1153-1172.** `AdmittedColor` refuses Estimated at local gates, and the default `NoAdmissionVerifier` is deny-all.

**Status.** BOTH-NARROWED.

- A verifier has legitimate work before any data: `Verified` intervals for model-free enclosures. Examples are molar mass from atomic-weight intervals, and exact equivalent ratios from an exact simplex. So Gemini's early verifier is not idle.
- Model outputs (gel point, Fox Tg, effusivity bounds) remain `Estimated` whatever the verifier does.
- `Validated` needs an anchored-source receipt, and no source in months 0–12 supplies one. So Claude's deny-all holds for `Validated`. Codex's "authentic metrology and governance" is the condition for lifting it.

**Plan effect.**

- `fchem-admit` ships with the first R0 enclosure claims and admits `Verified` from enclosure certificates only. R1 ADR-004 puts it in its own crate, not in `fchem-ledger` as Gemini and Claude wrote.
- `Validated` stays deny-all until three things exist: an independent acquisition commitment (DR-X4-9), an anchored-source receipt, and the C149 cluster counts.
- Tests A-1, A-2 and A-9 run from the first merge.

## D-006 · The modulus screen's role in tack logic

**Positions.**

- **Claude.** `by_cc.md` §1.3: "G′ against the Dahlquist line is a Rank screen and covariate only (DR-X4-7, DR-X3-13)". §4 row 7: "Keep it as a Rank screen and mechanism covariate, never acceptance."
- **Codex.** `by_cod.md` §2.3: "I take DR-X3-13's scoped covariate reading over a default Rank cutoff under DR-X4-7." §4 row 1: "No default cutoff that orders or discards the target coating on tack."
- **Gemini.** `by_agy.md` §1.2 drops the binary modulus-tack acceptance and cites Dahlquist sensitivities of "1.4×–41.8× strand loss across mode/cutoff". §5 item 7: "Dahlquist is advisory screen only".

**Decisive premise.** Does G′ near 1 Hz at skin temperature, measured against the 0.1 MPa shear line (C069), order probe tack on oil-exposed soft-touch films at all? This is C070, a VERIFIED open question.

**Status.** OPEN.

- The two adjudications agree that G′ may never be *acceptance*: DR-X4-7 says "screen only", and DR-X3-13 says "a shared modulus-based acceptance cutoff fails".
- They differ only on *ordering*.
- No local data decides transfer.

**Cheapest test.**

- Paired DMA and probe tack (pull-off, work, residue, failure mode) on at least 8 oil-exposed films. This is Claude's version.
- It must be powered per D-004, on a matched contamination series with a reserved probe-tack hold-out. This is Codex's version.

**Plan effect.** This fail-closed default narrows both positions.

- G′ is reported as a covariate on every tack-relevant verdict.
- It may appear in a view labelled "Rank screen, unvalidated".
- It never removes a candidate from a campaign and never accepts.
- Acceptance needs the probe-tack endpoint (test A-5).

## D-007 · Interim owner of condensed-phase kinetics

**Positions.**

- **Gemini.** `by_agy.md` §2.2 would ship "`constitutive-v1` cards + local `fchem-durability`/`fchem-meso` evaluators (FrankenSim-shaped for graduation) rather than blocking on upstream placement", because 7sga6 has been idle since 2026-10-16 (C004).
- **Claude.** `by_cc.md` §1.1 (row MOR R009/C076) agrees that the ownership belongs upstream and files asks. "In the interim, the evaluation lives in `fchem-durability` / `fchem-rung-meso` … and carries a graduation bead."
- **Codex.** `by_cod.md` §2.1 would "leave kinetics algebra with `fs-thermochem` (E006)". §2.4: "E006 still fixes kinetics ownership". §5 item 2 has the same. It describes no local evaluator.
- **R1** (ADR-010, X-R1-1) sides with Codex: "No `fchem-*` rate-law algebra."

**Decisive premise.** Can fs-thermochem express the coating's hydrolysis forms today? X-R1-1 named this check and left it [U].

**Check (cc_3).** I read `fs-thermochem/CONTRACT.md:2943-2980` and `:2786-2800`.

- The module binds "up to 512 caller-authored elementary reactions" with Arrhenius or electron-impact forward rates "to the original NASA-9 bank".
- "Separate integer reactant/product orders retain explicit catalysts."
- Rates use concentrations normalized by 1 mol/m³, and reversible channels use the `p0/(R T)` standard.
- It "supplies no time integrator, empirical mechanism inference, unsupported pressure laws, fractional-order global reactions, or real-gas kinetics".
- Version 3 adds one caller-supplied dimensionless kinetic multiplier.

**Status.** BOTH-NARROWED.

- An integer-order acid-catalysed step can be written in this form.
- But every species needs a NASA-9 entry, and no such entry exists for a network-bound ester linkage.
- Reversible channels assume a gas-style concentration standard.
- Fractional-order global laws are excluded. Which order PU ester hydrolysis needs is [U].
- So UA-07/UA-08 are real gaps.
  - Codex's and R1's "no local algebra" leaves the coating lane without executable kinetics until the maintainers answer (C004).
  - Gemini's and Claude's local evaluator would duplicate an owner's job (loss 4, C001).
- The interim choice is OPEN.

**Cheapest decisive test.** File UA-07 (condensed standard state and fractional orders) and UA-08 (Flory–Huggins mixing) in week 1, and get the maintainers' answer.

**Plan effect.** The fail-closed default is R1 X-R1-1:

- no local rate-law algebra;
- mechanism claims are `MechanismDiscrimination` or `Ordinal`, from measured rate data only;
- time integration stays at L3, in the worker.

If the maintainers decline, the owner decides between a graduation-labelled local evaluator and no coating kinetics.

## D-008 · Order of the coating mechanism models

**Positions.**

- **Claude.** `by_cc.md` §1.4 (with MOR R009): "We agree with it as the build order for *mechanism models*" (water plasticization, then ester hydrolysis, then migrant uptake).
- **Codex.** `by_cod.md` §2.4: "Defer R009's water→hydrolysis→migration order (C076/C089) until competing marker evidence picks a first mechanism."
- **Gemini.** `by_agy.md` §2.2 carries "three separate coating states — water uptake, irreversible scission, non-volatile migrant (C067)". §4 OPEN-PQ4-1 would "keep all three IW-07 mechanisms competing".

**Decisive premise.** Which mechanism do matched clean and exposed specimen markers favour first? Candidate markers are gravimetric uptake, the FTIR ester band, and extractables.

**Status.** OPEN. Two audited claims narrow it:

- C067 (VERIFIED): a tack simulation must carry the reversible and irreversible contributions as separate state variables.
- C089 (PARTIALLY_SUPPORTED): the order is defensible, but its first step should be justified by MR46 and by reuse, not by MR47.

No marker data exist locally.

**Plan effect.**

- All three state variables are in the first coating schema (Gemini).
- Implementation order follows reuse: moisture first, via the MR46 machinery. This is an engineering order only (Claude, C089).
- No claim ranks mechanisms before marker evidence (Codex).

## D-009 · Breadth and timing of the interop formats

**Positions.**

- **Gemini.** `by_agy.md` §3.2: "Five mandatory interop codecs (`fchem-io`, fail-closed `FCHEM-IO-*`)". These are read and write for SMILES/BigSMILES, mol/SDF, CIF, XYZ/extXYZ and OPTIMADE JSON.
- **Codex.** `by_cod.md` §3.2 would adopt them "as consuming journeys need them", and "reject full-format and foreign canonical-string parity as M0–M12 commitments". §4 row "Gemini · Interchange and solver breadth".
- **Claude.** `by_cc.md` §3 amendment 3: "make `fchem-io` a module while the ≤10-crate cap holds".

**Decisive premise.** Does any flagship journey in months 0–12 consume CIF, extXYZ or OPTIMADE?

**Check (cc_3).** I read B7's own per-flagship minimum stacks (`B7_prior_art_adopt_adapt_reject.md` §4.1, §4.2).

- R0 in both flagships names only "OpenSMILES & BigSMILES" as input formats.
- extXYZ appears only with the gated R3 `fchem-md`.
- CIF's stated scope (B7 §0.2) is "PCM polymorphs & inorganic fillers". No flagship row uses it.
- OPTIMADE appears in no flagship row.
- R1 row 4 creates `fchem-io` at month 12, "split out of `fchem-molgraph` when the second format lands"; row 3 holds the SMILES subset.

**Status.** BOTH-NARROWED. All five formats stay in scope; the B7 marching order names them as formats FrankenChemistry must read and write. On timing, B7's own tables support Codex and Claude.

**Plan effect.**

- SMILES (subset) is in `fchem-molgraph` from month 0, and BigSMILES comes with `fchem-polymer`.
- extXYZ arrives with `fchem-rung-md`.
- CIF and OPTIMADE arrive when a pack or journey names a consumer.
- Each format ships with planted refusals and a supported-subset round trip (Codex).

## D-010 · Fallback when a git-rev pin is unavailable

**Positions.**

- **Claude.** `by_cc.md` §1.1 consumes by exact git+rev. Its fallback is "a path dependency plus a preflight that hashes the normal-build inputs … against `franken-stack.lock` (DR-X5-6)". The path points into the shared tree.
  - §1.1 OPEN default for "git-rev under rch": "path plus hash preflight".
- **Gemini.** `by_agy.md` §1.1 and §4 item 1: "Reject bare sibling paths into the 163-dirty-path shared `~/projects/frankensim` tree (C045)". Side-by-side paths are only for the worker.
- **Codex.** `by_cod.md` §2.1: "Prefer exact git revs for the sibling-free leaf and use content-locked read-only paths where needed."

**Decisive premise.** Can a path into the shared tree, guarded by a hash, hold a pin while FrankenSim moves?

**Check (cc_3).** Read-only `git log` and `git status` in `frankensim` at HEAD `fc82b4ab2e`.

- Over 30 days (2026-10-28 to 2026-11-27), the V0 crates' `src/`, `build.rs` and `Cargo.toml` changed in 26 commits on 12 distinct days. By crate: fs-math 11, fs-matdb 10, fs-ivl 3, fs-qty 2, and fs-evidence, fs-blake3 and fs-obs 0.
- The last change was 2026-11-13.
- This is an upper bound: `src/` includes test modules and `Cargo.toml` includes dev-dependencies.
- One uncommitted V0 edit exists now (`crates/fs-math/Cargo.toml`).
- rch fetches git dependencies into a durable per-worker `CARGO_HOME` (`~/.claude/skills/rch/references/DISK_AND_PRESSURE.md:28`).

**Status.**

- **RESOLVED against the shared-tree path as a pin.** This side goes to Gemini and Codex, and to R1 ADR-012. Once the shared tree moves past the pinned rev, which happened on 12 of the last 30 days, a hash-checked path can only refuse or follow HEAD. It cannot hold the pin. C045 (VERIFIED) shows the same tree dirty at every audit moment.
- **OPEN on git-rev under rch.** Whether rch workers can reach the frankensim git remote is [U].

**Cheapest test.** The G-B1-0 probe with a git-rev dependency.

**Plan effect.**

- The primary pin is an exact git rev.
- The fallback is a FrankenChemistry-owned pinned clone. Its sync cost is about 784 MiB (ADJ_cc2 P-2), and C059 has the rch root rule.
- Claude's normal-build hash preflight survives as a drift tripwire on that clone, not as the pin.

## D-011 · The definition of RECONV (worker to in-process)

**Positions.** All three keep the worker even if the C002 probe compiles, against MOR R002.

- **Gemini.** `by_agy.md` §1.1: "Keep the worker airlock until RECONV (`churn < 50/30d`, contract v1)".
- **Claude.** `by_cc.md` §1.1 (row MOR R002): "Compile health is one of five RECONV conditions". The others are fs-material churn (1,343–1,370 commits per 30 days), `COMPONENT_CONTRACT_VERSION = 0`, the toolchain split, and a single asupersync id. It gives no thresholds.
- **Codex.** `by_cod.md` §2.1 and §4 (worker row): reopen in-process "only with RECONV and a measured need". That means "an actual integration bottleneck or required concurrent coupling which batching cannot satisfy, plus terminal locked compile and compatible closure and interface receipts".

**Decisive premise.** Must a measured need exist, and what churn level counts as converged?

**Status.** OPEN. The families differ on whether a measured need is required (Codex) and whether there is a numeric threshold (Gemini). No check decides what churn an in-process consumer can absorb.

**Cheapest test.** G-B1-4, run quarterly. It records churn, the contract version, the toolchain, the asupersync id count and the measured worker cost (cold/warm, cancellation, batch).

**Plan effect.**

- RECONV is one gate whose conditions are the union of all three: compile receipt (C002), one asupersync id (A-10), contract version ≥ 1, matching toolchain, churn below a threshold, and a measured need.
- Gemini's 50 per 30 days is the starting threshold. It is unvalidated (DESIGN).
- The union is the fail-closed choice, because it makes in-process harder to reach.

## D-012 · TraPPE parameters: transcribe or hold out

**Positions.**

- **Claude.** `by_cc.md` §3 OPEN: "TraPPE parameter redistribution [U]. Default: transcribe from primary tables under the two-source rule (B6 CGO-03), with no bundled MCCCS files."
- **Codex.** `by_cod.md` §3.2 Open: "Hold unresolved TraPPE table rights … outside shipped support". §2.2 runs the W7 pilot "with licensed parameters".
- **Gemini.** `by_agy.md` §3.2 OPEN-B7-1 sends "UMN TraPPE commercial bundling" to counsel and would "bundle only explicit `T-OPEN` (`OpenFF Sage`) + user-supplied packs". OPEN-B7-2 would "start R3 on nonpolar TraPPE-UA".

**Decisive premise.** May published TraPPE parameter values be transcribed and shipped?

**Check (cc_3).** I fetched `http://trappe.oit.umn.edu/` (2026-11-27; copy in the session scratchpad).

- The page carries only a site footer, "© 2017 Regents of the University of Minnesota. All rights reserved.", and citation information.
- It states no licence for the parameter tables.
- This decides nothing about transcribing published values.

**Status.** OPEN.

**Cheapest test.** A counsel note on transcribing published parameter values, plus a written query to the TraPPE maintainers.

**Plan effect.**

- The W7 pilot's parameters live as dev-only test fixtures. They are not a pack and not shipped.
- Shipped support excludes TraPPE until counsel answers.
- OpenFF Sage (CC-BY-4.0 per B7) is the shippable alternative. Whether it suits n-alkane PCM liquids is [U].

## D-013 · Which B6 gates are live at month 2

**Positions.**

- **Claude.** `by_cc.md` §4 row 9: "~15 at M0": CG0-01/04/12, CG3-01/02/04, CG5-01/03 and CGR-01..07.
- **Gemini.** `by_agy.md` §3.1: "Activate **10 journey-coupled gates + `G-B7-LIC`** at M0–M2". The list that follows names **13** ids: CG0-01/03/04/11, CG2-01, CG3-01/04, CGR-01/03/04/06 and CG5-01/03.
- **Codex.** `by_cod.md` §3.1: "Implement wedge obligations before the full 64-ID register". §4 row 2: "Publish the applicable gate floor upfront and implement wedge rows first".

**Decisive premise.** B6's rule that "gates belong to the crate under test" (`by_cc.md` §2 OPEN; B6 §5.2) applied to the month-2 crate list.

**Check (cc_3).** I matched B6's 64 gate rows against R1's G-WEDGE-00 list, made dependency-closed: 12 crates plus xtask (see D-002).

- 29 gates have an owner crate present.
- All 15 of Claude's are among them.
- Two of Gemini's are not: CG0-11 (owner `fchem-rung-network`) and CG2-01 (owners `fchem-protocol` and `fchem-arena`). Both follow from Gemini's `J0-network` and `J0-touch`.

**Status.** RESOLVED as derived. The gate set follows from the crate list, so this is not an independent disagreement. It inherits D-002 and X-R1-6.

**Plan effect.**

- Publish all 64 rows with owners and due months (Codex).
- Activate each row when its owner crate exists, in the PR that creates the crate (Gemini).
- K-B6-1 applies at month 6.

## D-014 · Tight-binding in months 0–12

**Positions.**

- **Gemini.** `by_agy.md` §1.2: "Reject tight-binding in v1. Median 2.67 kcal/mol error = **88× rate error at 300 K** (C106)". It adds that cross-class ranking "is already solved by one-line rule `Null-R`". §3.2 excludes QM from M0–M12. §4 item 2.
- **Claude.** `by_cc.md` §1.2 (row MOR R011): "Off the critical path until a within-family test passes. We accept that our 28–154× figure overstated the error, because within-family errors correlate." §4 row 12.
- **Codex.** `by_cod.md` §2.2: "reserve a quantum linkage prior for a specific blocked decision and a matched reference", and "Keep … QM … off the critical path".

**Decisive premise.** Within a homologous linkage family, how does the relative barrier error compare with the spread of rate ratios between candidates?

**Settlement.** RESOLVED on the argument, by DR-X3-12 (ADJ_cod1): "`exp(δ/RT)` arithmetic passes and its inference to independent relative errors fails". The first test is "relative method discrepancy against a pinned independent homologous reference and one experimentally identified mechanism".

- **Check (cc_3).** At 300 K, RT = 0.596 kcal/mol, and exp(2.67 / 0.596) ≈ 88. C106 reproduces.
- So 88× bounds *absolute* rates and says nothing on its own about within-family *ranking*.
- The shared verdict stands: no QM crate before month 12 (B7 §4.2 exclusion; R1 `[M]` lane).

**Plan effect.**

- No Rust QM crate in months 0–12 (Gemini).
- One offline within-family relative-error test is allowed when a named decision is blocked (Codex, Claude). It uses B7's offline oracles where their licences permit.

## D-015 · The durability calendar floor: 36 months or the claim's horizon

**Positions.**

- **Claude.** `by_cc.md` §0 and §1.4: "No R4 'years' claim before about 36 months of real-time or field exposure on ≥59 representative units". §5 item 8.
- **Codex.** `by_cod.md` §2.4: the "zero-failure 5% limit needs 59 independent representative units through the agreed horizon … The proposed horizon governs the calendar floor."
- **Gemini.** `by_agy.md` §2.2 and §5 item 7: "59-unit calendar floor (DR-X1-8)".

**Decisive premise.** Is the floor tied to 36 months, or to the horizon the claim states?

**Settlement.** RESOLVED by DR-X1-8's own text (ADJ_cc2).

- Its decisive premise is "≥59 units observed through the full horizon".
- "About 36 months" is its plan effect for B5's horizon.
- R1 X-R1-5 notes that the owner has not committed to 36 months.

**Plan effect.**

- Every DUR4 claim states its horizon. The floor is that horizon on at least 59 units, for the illustrative zero-failure bound of 5% or less.
- The owner sets the horizon (24–36 months).

---

## Settled or dissolved before Phase 6

These were disagreements in the B, X or ADJ files, or predictions in a family's §4. The distillations now agree, so they get no D entry.

| Item | Where it was | Now |
|---|---|---|
| PolyMetriX tier | B7 put it in T-QUARANTINE; DR-X2-13 found Zenodo 15210035 under CC-BY-4.0 | All three hold T-OPEN at the dataset level, with evidence use after MOR R007's lineage audit (`by_agy.md` §3.2, `by_cc.md` §1.5, `by_cod.md` §2.5) |
| In-process Tier B after a compile pass | `by_agy.md` §4 item 1 expected Codex to push it | `by_cod.md` §2.1: "A passing check licenses a worker experiment"; all three are against MOR R002 |
| Early `fs-bo` | `by_agy.md` §4 item 5 expected Claude to want it | `by_cc.md` §1.3: "M1 needs no fs-bo"; `by_cod.md` §3.2 defers it |
| 3-D voxel conduction | `by_agy.md` §4 item 3 expected Codex to push MOR R010 | `by_cod.md` §2.2/§2.5 gate cellular models on morphology and ask for no voxel solver. **Check (cc_3):** `fs-lattice` is a "2D smoke tier" (`Cargo.toml` description), so Gemini's FACT holds. `fs-conduction` (steady conduction on tet complexes) exists and is Tier B (46 internal crates plus asupersync by path parse), so the 3-D fallback is a worker consumer, not a new solver |
| Full 64 gates at M0 | `by_agy.md` §4 item 4 expected Claude to want them | `by_cc.md` §4 row 9 says about 15 at M0 (see D-013) |
| "Oracles validate" | B7 rule 2 | All three now treat oracles as convention-matched verification fixtures (`by_cc.md` §2, `by_agy.md` §3.1 CGO, `by_cod.md` §3.2) |
| B5's maturity labels, 0.2 ns/day kill, `ClaimOriginClass`, private solver | B5 versus X2 (DR-X2-05/10/11/15) | Conceded in `by_agy.md` §2.3; carried in `by_cc.md` §1.5 |
| Homopolymer Tg QSPR reopening | DR-X3-03 | All three agree it is a homopolymer comparator only (`by_cc.md` §4 row 8, `by_cod.md` §2.2, `by_agy.md` §1.2) |
| Waiting on C095 before the first journey | MOR S002/C151 is conditional | None of the three waits; all score both observables, labelled (`by_agy.md` §2.3, `by_cc.md` §1.5, `by_cod.md` §2.2) |
| Specimen and durability folded into `fchem-registry` | B7 §1.2 | Rejected by R1 ADR-006; `by_agy.md` does not restate it |

## Residual doubts (no counter-position yet)

- **Owner-packet order.**
  - `by_agy.md` §5 item 1 follows C152 (C044 asked together with C041).
  - `by_cc.md` §5 item 10 puts C042 fifth and C044 sixth.
  - C152 puts C042 last. The meta-synthesis uses C152's order plus the additions from D-001, D-002 and D-015.
- **R1's creation table is not dependency-closed.**
  - G-WEDGE-00's ten crates need `fchem-polymer` and `fchem-specimen`, because formulation → polymer, registry → polymer and claim → specimen. That makes 12.
  - `fchem-gym` (month 6) depends on `fchem-arena` and `fchem-ledger` (month 12) and on `fchem-ir` (M3+).
  - Cheapest fix: R1 moves either the edges or the rows.
- **Toolchain.**
  - R1 ADR-013 closes DR-X5-3 in favour of nightly-2026-08-31, citing C007/C008.
  - `by_cod.md` §2.1 says "the leaf-only nightly checks do not settle the application".
  - All three families keep the week-1 check, which settles it.
- **The four V0 additions** beyond C005's 11 (fs-eproc, fs-package, fs-checker, fs-govern, X-R1-8).
  - `by_cod.md` §2.1 gates them "individually".
  - `by_cc.md` §1.1 and `by_agy.md` §1.1 list them as V0.
  - Cheapest decisive test: one `cargo metadata` against `rev =`.
- **Month labels.** `by_cc.md` §1.2 puts R1b at "M2–M7" (months), while R1 creates `fchem-rung-network` at month 12. This links to D-002 and D-003.

## Hygiene

- `by_agy.md` §3.1 says "10 journey-coupled gates" and lists 13 ids (D-013).
- `by_agy.md` §1.1 says "expanded 15-crate … V0" and lists 14 normal crates plus 3 dev-only ones. The lock should settle the count.
- X-B2-1 ran at 64 threads on a 32-core host (`B2_scale_ladder.md` header and §2.3, ":140"). That is above RULE 1.1's 8-core cap, if the rule applies (D-001). Future timing receipts run at 8 cores or fewer, under `timeout` of 1 hour or less.
- R1 was rewritten during this pass (63 KB at 17:03, then 48 KB at 17:12). This register cites R1 by ADR and X-R1 id. The closure checks were re-run on the 17:12 text and gave the same counts.
