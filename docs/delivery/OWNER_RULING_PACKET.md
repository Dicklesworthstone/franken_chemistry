# Owner-ruling packet (BD-001)

Extracted verbatim from `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` at commit `8f6e4af3de1d6702e46b7867ae860f9f21a7b885` (the plan as
committed before this packet). Nothing here changes a default: every OPEN-OWN default of §53.2 governs until the
owner answers in writing, and an answer closes its item as an ADR (§53.0 rules 2–4). OPEN-OWN-01 is answered by
ADR-120 (the owner's instruction of 2026-11-30); the other 18 rulings are on their defaults.

Contents: §53.2 in full (the 19 rulings, the OPEN-OWN-02 and -04 expansions with the D-001 arithmetic), §40.4
(the J-A and J-B effects beside the defaults), §17.4 (the D-001 arithmetic), and the D-002 and D-015 records.

### 53.2 The owner-ruling packet: OPEN-OWN-01 … OPEN-OWN-14, -40 … -43 and -100

**DESIGN.** One packet goes to the owner in week 1, in meta §6 order (what each answer unblocks, C152), with the
session's additions (D-001, D-002, D-015); no robust move waits on it (C150). Defaults are the meta synthesis's except
OPEN-OWN-04 (ADR-018) and OPEN-OWN-09 (ADR-016). Maintainer questions run in parallel through the owner (ADR-019) and
are listed in OPEN-OWN-14. OPEN-OWN-02 and -04 are expanded below the table. The R3X review added five rulings, sent
in the same packet, each with its own fail-closed default and deadline: OPEN-OWN-40 (cure kinetics for SRP, month 9),
-41 (a perception study, month 18), -42 (exploratory synthesis requests, month 18), -43 (declared prices and duties,
month 18) and -100 (the authority threat model and custodian, month 6).

| ID | Question (source) | Why it matters | Default while unanswered | What changes under each answer | Deadline |
|---|---|---|---|---|---|
| OPEN-OWN-01 | Approve the FrankenChemistry Cargo workspace and probe crate under `~/projects/franken_chemistry`, and say whether the approval carries §46.1's bootstrap build exception (C059; C152 item 1; R7 review) | rch refuses consumers outside `~/projects` (C059); every Tier A pin (R001), G-WK-00 (R002) and G-SUB-01 wait on it | Nothing builds; planning, data searches, the licence survey and upstream asks proceed | Yes → the week-1 receipts run (G-SUB-01…03, G-WK-00, the X-R1-8 metadata check, the Apple-silicon timing receipt) through BD-003's qualified build path, or under the bootstrap exception labelled `build-containment: cooperative-exception` until that path qualifies; Yes without the exception and with no qualified path → only metadata and bounded-by-construction work runs and the build-dependent receipts are `Unavailable` (§46.1). No → the program is a plan and a data survey, and every month-2 gate reaches its date unmeasured and fires under E036 | Week 1; closed_by: ADR-120 |
| OPEN-OWN-02 | Does RULE 1.1 bind FrankenChemistry; does a chain of runs count as one run; copy the rule into `franken_chemistry/AGENTS.md` (D-001; C096, C113) | It sets every MD budget, gym envelope and CI job (OPEN-VV-12) | Binding; a cap in `fchem-runtime`, hard only through a qualified host class's OS boundary (§46.6; ADR-100); retries and resumes charged cumulatively; no executed chained campaigns: campaigns are designed, refuse `FCHEM-SUB-CAMPAIGN-UNAPPROVED` and offer only a dry-run feasibility report (§46.8; ADR-102) | See below | Week 1; at the latest month 2 |
| OPEN-OWN-03 | Does "leverage and expand FrankenSim's materials database" mean (a) data lands in FrankenSim's corpus via upstream asks or PRs, (b) a sealed FrankenChemistry matdb-format corpus, or (c) a hybrid staging corpus emitted through the public fs-matdb API, then upstreamed? (C030; X001) | It fixes pack layout and the emitter. **FACT (X001, rejected claim):** no owner ruling governs FrankenChemistry's data location | A local sealed `data/chemdb`, a destination-agnostic emitter (ADR-019) and a replicated licence gate (C022); nothing under `frankensim/data/matdb/` (NL-03) | (a) → FrankenSim's xtask and maintainer coordination (C028), pack PRs via the owner. (b) → the default becomes permanent. (c) → the emitter runs xtask-equivalent checks and stages packs upstream | Month 2 (G-WEDGE-00) |
| OPEN-OWN-04 | The meaning of "bottom-up", asked with the MD lane (C116) and the dependency policy (C044) (C041) | It decides whether molecular crates sit on the critical path | ADR-018 (below) | See below | Requested week 1; latest month 6 |
| OPEN-OWN-05 | "Cooling": initial cool touch (effusivity, q_max, the contact transient near 1 s) or sustained heat absorption (latent capacity)? (C095) | It decides J-A's scored observable and whether the homogenised contact model is fit for purpose; homogenised contact near 1 s is unestablished (C111, C112) | Score both, labelled separately; neither is called "cooling" (`J0-touch`) | Sustained → the latent-capacity journey on existing modules (C079) becomes J-A's primary score. Initial touch → a measured contact transient precedes any use of the homogenised model (C112) | Month 6 |
| OPEN-OWN-06 | Which partner, open raw-data repository or owner-run lab supplies independent, method-matched, raw-retained measurements in one regime, or is the Estimated ceiling accepted? OPEN-OWN-LAB: a bounded coupon batch (B5: about $5K–$15K [U], 6–10 coupons with DSC, effusivity, DMA and 85 °C/85% RH aging, raw CSVs and calibration certificates) (C149, C003; DR-X2-04) | It decides whether any claim above Estimated, or any value claim, is possible: promotion needs ≥ 14 independent clusters with zero failures at p0 = 0.8, and in practice a G-CLM-05 design registered under §10.5 at the allocated αᵣ (worked cases 28/30 at αᵣ = 0.05, 38/41 at 0.025; C149; D-004; R1 review) | Accept the ceiling; wet-lab spend zero; the highest honest rung is "Estimated, benchmark-scored" (C121) | Source named → a raw-retained corpus (MVC-2) and an L4 attempt at G-WEDGE-03; the 6–10-coupon batch alone cannot pass G-CLM-05, so an ER-V attempt needs its own cohort, qualified before acquisition (§56.6; R2 review). Lab funded → network rungs built in time for the batch (D-003). Neither, and the searches return zero → the D-003 freeze branch | Month 3 |
| OPEN-OWN-07 | Ratify or amend the five-item loss ordering that weighs posture against scope (C001) | It weighs every recommendation (R001–R013) and the build order, and is a lead-agent HYPOTHESIS | The MOR weighting | Ratified → it stands. Amended → R001–R013 are re-ranked and the build order re-checked | Month 2 |
| OPEN-OWN-08 | Horizon: 24 months (B5) or 36 (ADR-017)? (X-R1-5; D-015) If a full 36-month duty claim is wanted, is a separate DUR4 enrollment funded and approved at launch? (R2 review) | A DUR4 cohort needs the §9.6 design's computed count of independent representative units (59 for zero failures at q_max = α = 0.05; DR-X1-8); the latest eligible enrollment for a horizon H in a 36-month plan is month 36 − H, so H = 36 needs units on test at month 0 and the ordinary MVC-2 calendar (from month 12) allows H ≤ 24 at most | No DUR4 claim within the plan | 36 → M5 and M6 run. DUR4 qualifies only with timely admissible enrollment and a passing bound; a later cohort supports only its own predeclared, shorter H. 24 → the plan ends at M4 with DUR2/DUR3 forecasts at most, plus a DUR4 claim only at a shorter predeclared H whose cohort was enrolled and fully ascertained in time (§9.6; R3X review, EP-19). Ordinary tooling never waits on enrollment | Horizon by month 6, with OPEN-OWN-06; for the optional DUR4 scope, funding, design and enrollment by month 36 − H (month 0 for H = 36) |
| OPEN-OWN-09 | Keep R1's separate crates on a dependency-closed schedule, or take the X-R1-6 merges (polymer into molgraph, wire into claim, fsim-client into runtime, the cli hosted in gym), reaching 18 by month 6 (rows 11 / 18 / 23 / 24, §54.10; R1 review)? (X-R1-6; D-002) | **FACT (D-002):** `J0-touch` needs 12 crates plus the worker and both journeys need 13; with the merges, 9 and 10. Merging saves crates now at a later refactor cost | ADR-016: separate crates, dependency-closed, with KILL-PORT-02 and the 14-day freeze (the meta default preferred merges; ADR-016 binds) | Merges → the §44 schedule shrinks and gate owners are renamed; the gate set is unchanged. Separate → the default holds | Month 2, before any crate beyond the month-2 list |
| OPEN-OWN-10 | The coating's polyol and crosslinker class; the foam's PCM type, capsule size, nucleating agent and contact-layer latent capacity. Capsule damage under cycling is a measurement (H005), not a ruling (C092, C094) | Polyol class gates the hydrolysis chain: polyester-PUD binders turned tacky while a crosslinked ether-PU showed negligible cleavage within a year (C092) | Ester, ether and polycarbonate as separate families (no cross-family pooling, §28A A09; beads R2); all PCM chains carried | Ester → hydrolysis is a first-class chain (C064). Ether or carbonate → plasticization and organics uptake dominate (C065, C066). A PCM specification narrows J-A to its dominant chain | Month 6 |
| OPEN-OWN-11 | Thresholds and duty distributions for tack, cooling, compression set, lot tails and retention (IW-21) | Without them no pass/fail verdict exists; B4 found none specified | Conditioned endpoints with bounds; verdicts Indeterminate; no conformance verdict | Given → task files carry binary requirements, and verdicts turn binary where the evidence suffices | Month 6 (the first J-A/J-B task files) |
| OPEN-OWN-12 | Extrapolated `DurabilityForecast` objects below the lowest tested temperature: an explicit no-claim, or allowed as Estimated? (C042; a conforming, unqualified `ConditionalPrognosis` is expressible under either answer, §9.7; R3X review, EP-18) | FrankenSim's rules cap an extrapolated life at Estimated but do not forbid it (C042) | No qualified claim or `DurabilityForecast` below the lowest tested temperature; regime-bounded comparisons and a conforming `ConditionalPrognosis` only (INV-DUR-02) | Allowed → `DurabilityForecast` objects there carry `Estimated` with C142's detector-power reporting; "service life" is never a qualified claim and appears only in refusal text and a `ConditionalPrognosis`'s conditional wording (INV-DUR-01; MR47) | Month 6 |
| OPEN-OWN-13 | (a) May TraPPE values be transcribed and shipped? (b) Does FrankenSim's MIT + OpenAI/Anthropic rider (`frankensim/LICENSE`) restrict external distribution of binaries or MCP tools (OPEN-OWN-RIDER)? (c) May T-FACTS tables be extracted from van Krevelen and Bicerano? (d) PI1070's data licence (data under a code licence)? (e) PolyMetriX's upstream terms? (f) Which purposes (compute, validate, train, commercial, derived redistribution) do the NIST SRD releases, the ThermoML archive and the two CC BY-NC-ND 4.0 packs grant (OPEN-DATA-90; §33.7; R3X review, D04; R6X review, ED-15)? (D-012; OPEN-B7-LIC; DR-X2-13, -14; C133, C139) | They decide what ships, and (f) what each source may be used for, shipped or not. **FACT:** the TraPPE home page states no licence for its parameter tables (D-012) | TraPPE only as dev-only fixtures, never shipped; OpenFF Sage (CC-BY-4.0 per B7; its fit for n-alkane PCM liquids [U]) as the shippable alternative; internal use only under the rider, with open packs kept apart from rider-licensed code; T-FACTS tables quarantined; PI1070 for ρ, c_p and k only; PolyMetriX at dataset-level T-OPEN with the lineage audit; (f) deny every purpose lacking a release-specific recorded basis or an explicit expiring `ProvisionalGrant` (§33.7; NIST SRD/ThermoML with `RightsBasis::Unknown` stay denied for compute/validate while metadata planning proceeds where permitted; `CC BY-NC-ND 4.0` keeps only its documented non-commercial licence grants) | Each item moves named packs between T-OPEN, T-FACTS, T-QUARANTINE, shipped and dev-only; a TraPPE clearance moves the W7 pilot's parameters into a pack | (c), (d), (e), (f) month 1 (MVC-0 freeze; (d) added, R1 review; (f) per OPEN-DATA-90, beads R2); (b) month 6, before any external sharing; (a) before the W7 parameters leave dev-only, and recorded at the month-12 K2 decision in any case |
| OPEN-OWN-14 | Maintainer asks, routed through the owner: UA-07/UA-08 (condensed-phase autocatalytic hydrolysis; Flory–Huggins with chain length in fs-thermochem), LawNode versus `fchem-laws` adapters, the Tg key form (UA-03), typed observation methods (UA-01) (C004; D-007; X-R1-2, X-R1-7) | **FACT (D-007, check by cc_3):** fs-thermochem binds integer-order elementary reactions with explicit catalysts, but every species needs a NASA-9 entry, reversible channels assume a gas-style concentration standard and fractional-order global laws are excluded, so the coating lane has no executable kinetics until the maintainers answer; the relevant items have been idle since 2026-10-16 (C004) | No local rate-law algebra (ADR-010); mechanism claims only as `MechanismDiscrimination` or `Ordinal` from measured rates; time integration at L3 in the worker, except lumped process balances in `fchem-process` (ADR-040); `fchem-laws` adapters, with LawNode only where a `ConstitutiveGraph` consumer exists (ADR-011); local method keys that re-key losslessly; NL-01/05/08 in place of UA-01 | Accepted → upstream placement and graduation. UA-07/08 declined → the owner chooses between a graduation-labelled local evaluator and no coating kinetics (D-007). LawNode preferred → adopted only where a consumer exists | Filed week 1; answer by month 6, before the M2 coating-kinetics work |
| OPEN-OWN-40 | Cure kinetics for SRP before UA-40 lands (extends D-007; §20A.3; R3X review, S01): (a) K0 through the bridge over `PseudoCondensed` species, forward rates only, with planted-query guards; (b) a graduation-labelled local Kamal–Sourour evaluator; (c) measured cure trajectories only | Decides whether route edits outside a measured temperature-history box get a prediction before upstream answers | (c): `CureTrajectory` cards inside their box; other forms refuse `FCHEM-RUNG-PROCESS-RATE-FORM` | (a) → route edits for integer-order mechanisms from M2; (b) → common cure laws locally, labelled for graduation; (c) → the default | Month 9 |
| OPEN-OWN-41 | Authorize a human-participant perception study for one population and protocol (ethics review, consent, budget)? (§28A, A06) | Without it no perception claim can be qualified | No study; instrumental claims only (NONGOAL-07 as amended) | Yes → G-CLM-40 design frozen in M4, study M5–M6; no → BET-46 recorded `UNMEASURED-KILLED` at M5 | Month 18 |
| OPEN-OWN-42 | Authorize exploratory synthesis laboratory requests with explicit unknowns? (§28A, A04) | Decides whether a generated route program can reach a bench | None issued; route programs stay NoClaim records | Yes → requests under the lab kit with unknowns stated; acceptance still needs the full evidence policy | Month 18 |
| OPEN-OWN-43 | Declared prices, duties and yield targets for decision economics (§28A, A08) | Without them expected decision loss is undefined | Cost reported as an unweighted axis; no economic objective | Declared intervals → G-GYM-46 runs; partial → only the declared inputs enter | Month 18 |
| OPEN-OWN-100 | The authority threat model and the custodian (§47.7; ADR-111): are agents trusted cooperative principals, or must the run principal be unable to mint owner authority and read sealed data? If the latter, which custodian (separate Unix users plus an OS keychain, DSR signing, or another external holder) keeps the owner channel and the blinded data? (R3X review, AR15) | Blindness and custody claims (§27) are only as strong as this boundary; owner-only sockets do not separate a human owner from an agent under the same Unix user | Cooperative agents: verb-level capability policy at `fchemd`, described as an accidental-misuse barrier; every confirmation record labelled `custody: cooperative`; no claim, gate or score asserts custody against the run principal | Strong separation → BD-608 builds the separate principals, sockets and custodian, and G-CLM-100's OS-level arm runs. Cooperative → the default becomes permanent and the labels stay | Month 6, before any confirmation lane records a blinded result |

**OPEN-OWN-02, expanded.** **FACT:** the rule's literal home is `frankensim/AGENTS.md:127-144` (≤ 16 GiB, ≤ 8 cores,
≤ 1 h per run, builds and tests included); its wording covers every host. This repository's `AGENTS.md` restates it
as RULE 1.1 under the default (binding, no chains), and BD-070 updates that section to the ruling or marks it
"default governs". Under each answer: *binding, chains disallowed* → MD stays at W7-class single runs. *Binding,
chains allowed* → MD descriptors become campaign-lane jobs, each chain charged to its lane's envelope (stepwise Tg
needs 8–74 runs per replica; a Bujok-type diffusion study needs 234 or more, C113). *Not binding* → the owner states
the replacement envelope in writing, and every budget row is re-derived from it.
**The campaign option, stated for the ruling (ADR-102; R3X review, AR03).** Under every answer, each execution
attempt stays inside the per-run RULE 1.1 envelope (§46.8). "Chains allowed" is offered as a typed `Campaign`: an
owner-approved, finite aggregate budget with its own identity, purpose, approval record, total and remaining budget,
admission rule, stop rule and receipts. Checkpoints carry state, never a fresh budget, and a resumable study's lineage
charge stays cumulative. Until the ruling, campaigns are designed but refuse `FCHEM-SUB-CAMPAIGN-UNAPPROVED`; only
their dry-run feasibility report runs, and an infeasible study is reported as a program constraint, not a scientific
impossibility. The deadline stands (week 1; at the latest month 2). Past it, the fail-closed default governs.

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
  hours. Only a W7 density/timing pilot fits one run; a direct E′(1 Hz) is 8.5–9.5 decades beyond one D-001 run
  (7.5–8.2 beyond C107's 1–5 ns).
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


### 40.4 What changes under owner rulings

| Ruling | Effect on J-A | Effect on J-B |
|---|---|---|
| OPEN-OWN-04 promotes the molecular rungs (gated campaign lanes, ADR-015) | Only PCM–matrix compatibility and leakage priors (δ, χ, D) gain a slot, through per-slot admission (BET-14). At 8 cores, one hour gives 0.05–0.46 ns of 30k-atom all-atom MD, or 1.4–14 ns for the W7 united-atom liquid (D-001). No contact or latent quantity changes. | E′(1 Hz) by MD stays structurally out of reach: one radian at 1 Hz is 0.16 s, 8.5–9.5 decades beyond one D-001 all-atom run (0.046–0.46 ns), or 7.5–8.2 beyond C107's 1–5 ns (R1 review). Migrant D at 300–340 K falls short by ≥ 3.5× for D ≤ 1e-11 m²/s, and by about 1e3–1e4× at the one anchored D (C114). Gains: Rank priors for δ and D at elevated T. |
| OPEN-OWN-02 counts restart chains as one run | Nothing on the critical path | Stepwise MD Tg needs 8–74 runs per replica; a Bujok-type diffusion study needs ≥ 234 (C113). Still descriptors needing calibration. |
| OPEN-OWN-06 funds the lab (B5 estimate ~$5K–$15K for 6–10 coupons [U]) | MVC-2 thermal coupons months 12–18; ER-V attempts at month 24 only on a separately qualified cohort (§56.6; R2 review) | MVC-2 coating coupons across 3 polyol families; DUR2 by month 24 |
| OPEN-OWN-08 caps at 24 months | G-WEDGE-05/-06 removed; no 36-month DUR4; a shorter fully ascertained H may qualify (§9.6) | Same |
| OPEN-OWN-10 specifies the PCM and the polyol | Drops chains that cannot dominate | Removes the hydrolysis chain if no ester linkage is present |
| OPEN-OWN-11 sets thresholds | Bounds-only verdicts become binary where bands allow | Same; probe-tack acceptance becomes decidable |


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


### RISK-09 (from §52.2), the risk OPEN-OWN-04 answers

| ID | Risk | Source | Signal | Response | Severity |
|---|---|---|---|---|---|
| RISK-09 | The owner wanted atoms-first (C041 unanswered) | meta §7 | The packet answer | Ask C041 with C113/C116; show D-001's arithmetic; ADR-015 lanes ready | Medium |

### D-002 (from §31, the journey closure check)

**FACT (closure check, D-002).** Over R1's dependency column, `J0-touch` needs 12 main-workspace crates plus the
worker workspace, `J0-network` needs 9, and both need 13. With X-R1-6's merges the figures are 9 and 10.

### D-015 (from §9.6, DUR4)

### 9.6 Temperature, horizon and unit floors
**FACT.** Under the declared i.i.d. Bernoulli sampling law, zero failures in n independent units gives a one-sided 95%
upper failure bound of 1 − 0.05^(1/n): n = 10 → 0.258866; 30 → 0.095034; 58 → 0.050339; 59 → 0.049508 (B4; reproduced
here). A zero-failure ≤ 5% claim at that 95% level needs ≥ 59 units through the full horizon (ln 0.05 / ln 0.95 =
58.40; DR-X1-8). The count alone is
not the criterion: one failure among 59 has lower binomial tail P[X ≤ 1 | q = 0.05] = 0.1991 and an exact upper bound
of 0.0779, and a one-failure design reaches ≤ 0.05 only at n ≥ 93 (two or three failures: n ≥ 124 or 153; computed
here; R1 review). With failures, the
bound inverts the lower binomial tail at the actual count. **DESIGN (D-015; ADR-017; R3X review, EP-19).** Every DUR4
claim states its horizon H, and H never exceeds the horizon through which every enrolled unit was fully ascertained
for the registered duty, whatever the project phase. A 3-year claim therefore needs units from month 0. Under a
24-month cap the 36-month flagship claim (G-WEDGE-06) cannot exist (OPEN-OWN-08), but a DUR4 claim at a shorter
registered horizon, for example 6 or 12 months of the registered duty, stands if its cohort was enrolled and ascertained
under this section; the unobserved longer horizon is refused (`FCHEM-DUR-OUT-OF-HORIZON`).
