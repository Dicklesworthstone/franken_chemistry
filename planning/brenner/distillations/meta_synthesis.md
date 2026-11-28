# Meta-synthesis — how FrankenChemistry should be built

| Field | Value |
|---|---|
| Session | `RS-20261127-how-should-frankenchemistry-be`, Phase 6, pane cc_3. Marching order `intake/MO-06-distill-reconcile.md`. |
| Inputs | Family distillations `by_agy.md`, `by_cc.md`, `by_cod.md`; the disagreement register `disagreement_register.md` (D-001 to D-015); R1 `analyses/R1_unified_crate_map_and_schema.md` (ADR-001 to ADR-014, X-R1-1 to X-R1-10); adjudications ADJ_cc2_X1_X4_X5, ADJ_cc3_X2 and ADJ_cod1_X3 (DR-X*); MOR claims C###, cases E### and recommendations R###/S###; idea wizard IW-##. |
| Method | Where the three families agree and an adjudication or audited MOR claim supports them, this file states the position as the session's. Where they disagree, it states the register's settlement or its fail-closed default and names the D entry. cc_3 ran the checks marked "(check)" in the register. Nothing here is a new hypothesis that no pass tested. |
| Labels | **FACT**: verified by a cited file, command, adjudication or VERIFIED MOR claim. **DESIGN**: recommended. **OPEN**: unresolved, with a fail-closed default. **[U]**: unverified. |
| Notation | Months are "month n". R1's milestones M0 to M6 are phases: M0 is months 0–2, M1 is months 2–6, M2 is months 6–12, then six-month steps to month 36 (ADR-014). The family files' "Mn" means month n. Scale rungs are SR0–SR3 and durability rungs DUR0–DUR4 (ADR-014). |

---

## 0. Bottom line

The session's position in brief:

- **What to build.** A journey-first, middle-out chemistry layer on FrankenSim's asupersync-free vocabulary leaf. It owns:
  - identity (molecule, polymer, formulation, specimen, history);
  - claim authority;
  - protocol-run virtual experiments.
- **The worker.** FrankenSim's continuum solvers run in a separate, batched worker until a measured reconvergence gate says otherwise.
- **The molecular layer** earns its place per parameter slot, against a data-only null.
- **Claim status.** Every claim carries one of:
  - `Verified`, for model-free enclosures only;
  - `Estimated`, with an `EstimatedDeclaration`;
  - a typed refusal.
  `Validated` stays deny-all until independent, anchored measurements exist.
- **Durability** is stated as forecasts, comparisons and refusals, never lifetimes.
- **The bottleneck** is not code. It is three things:
  - whether rights-cleared, stated-uncertainty data exist for crosslinked PU and PCM composites;
  - whether the owner will rule on a short list of decisions;
  - the RULE 1.1 run envelope, which removes MD from the default path.

---

## 1. The session's answer to Q-001

### 1.1 The paradox

Q-001 offers three readings. All three families hold reading **(iii), narrowed by (ii)**: `by_cc.md` §0, `by_cod.md` §1 and `by_agy.md` §0.

1. **What "bottom-up" means.** It means mechanism-first and middle-out, not atoms-first. The decisive physics of both flagships is mesoscale:
   - for the foam: network strand density, cellular scaling, PCM composite calorics and contact effusivity;
   - for the coating: network strand density, sol fraction and gel statistics.

   Each has a published closed-form or recursive model costing microseconds per candidate (B2 §5.1). Molecular methods enter through named parameter slots of a consuming law. Each slot has:
   - a permitted use;
   - a cheaper comparator;
   - a test that can remove it (`by_cod.md` §1; DR-X3-19).

   MOR C041 (VERIFIED) records that the owner's exact words were not inspectable. Middle-out is therefore the **default** until the owner rules (§6, item 4).
2. **How computed claims are carried.** The answer is FrankenSim's own colour algebra, used honestly (D-005, check of `fs-evidence/CONTRACT.md:447-466`).
   - `Verified{lo,hi}` is reachable only for model-free enclosures, such as molar mass from atomic-weight intervals or exact stoichiometric ratios.
   - Every model output is `Estimated`, sealed in an `EstimatedDeclaration` (DR-X1-3).
   - `Validated` needs an anchored-source receipt. No source in months 0–12 supplies one.
   - The second Q-001 reading (a way to carry uncalibrated claims usefully) is met in three ways:
     - claim *forms* (Rank, AnchoredDelta, MechanismDiscrimination, refusal), not new colours (DR-X4-3);
     - a mandatory null arm beside every computed claim: Null-0/1/2 and Null-R (DR-X2-08);
     - C121's "Estimated, benchmark-scored" label for preregistered literature blind sets.
3. **The hidden mechanism** is ranking, screening, mechanism discrimination and *refusal that fires*. Where no verifiable predictive model exists, the system's output is a refusal plus the measurement that would decide the question (`by_cc.md` §0). That applies to tack beyond a screen and to chemical compression set.

**Second tension (dependency state).** This is resolved by consuming per closure tier, not by lifting.

- The L1 leaf is asupersync-free (C005).
- fs-material's default closure is Cx-bearing through fs-fft and fs-thermal (DR-X2-01).
- A root patch gives one asupersync id (X-B1-3; C002 at resolution level).
- E011's dual-version state was true until frankensqlite `2fd94f0f7` (2026-11-27 03:33; C011).
- FrankenSim's continuing churn is the reason the worker airlock exists (PQ-1).

### 1.2 The falsifiers

**Already answered? No.**

- No suite document specifies a molecule or formulation data model or a virtual-experiment protocol model. C137 (VERIFIED) cites E026: "no polymer or molecule identity in the suite".
- E006 fixes only the ownership of species, kinetics algebra and conservation (fs-thermochem).

**Malformed? No, for both flagships** (`by_cc.md` §0; `by_cod.md` §1; ADJ_cod1 DR-X3-21, RESOLVED-for-target). Each decisive property lands as follows.

| Decisive property (Q-001) | Published quantitative model | Plan's honest output |
|---|---|---|
| Storage modulus near 1 Hz at skin temperature | Prony/WLF on measured master curves (fs-material, in the worker); network theory for plateau change (C109). No MD route: 7.5–8.2 decades beyond one run (C107). | Estimated from measured spectra; Rank for formulation edits |
| Tg and its drift | Fox, DiBenedetto, group contribution; homopolymer QSPR (DR-X3-03); method-keyed `Tg_DSC_mid` (C122, C124) | Estimated/Rank beside R∅; Prior until calibrated |
| Hydrolysis or oxidation rate | Arrhenius with moisture; competing-channel mechanism cards. The owner gap is in fs-thermochem (D-007). MR47 and C140–C144 bar life claims. | Durability forecast objects (C143), comparisons, MechanismDiscrimination |
| Plasticizer migration | Fick with partition; free volume; D above Tg from MD only by owner ruling (D-001) | Rank/Prior |
| Thermal effusivity and latent heat | Hashin–Shtrikman/Maxwell–Eucken bounds; `PcmComposite` calorics plus fs-thermal enthalpy conduction (C079) | Estimated; benchmark-scored if PCM-composite benchmarks exist (DR-X2-17) |
| Compression set | Physical part via Prony recovery. Chemical part (network rearrangement, C086) has no verifiable predictive model. | Physical part Estimated; chemical part refused |
| Foam cell-gas diffusion | Narrow models needing measured gas, skin, morphology and transport (`by_cod.md` §2.4) | Refusal unless measured inputs exist |

The coating's actual target, perceived tack, has no verified predictive model beyond a screen (C070 is OPEN; D-006). "A model exists" does not establish uplift over the null. That remains OPEN (DR-X3-20) and is the session's largest scientific unknown (§5, BET-1).

### 1.3 What the system may claim, by horizon

| Horizon | Highest honest claim |
|---|---|
| Months 0–6 | Numerical `Verified` enclosures (R0). Tooling correctness: G-FC-1 relabelled "tooling + PCM thermal handoff proven" (DR-X2-03). Rank-capped `Estimated` beside R∅. Typed refusals. |
| Months 6–12 | "Estimated, benchmark-scored" on a preregistered literature blind set (C121), and only where a rights-cleared set exists (D-003). |
| Months 12–24 | Scoped L4 only through MVC-2, with raw metrology, complete fs-vvreg metadata, blind eligible lots and quantified discrepancy (`by_cod.md` §2.5; C149). Wet-lab spend defaults to zero. |
| Years | A DUR4 claim only after the stated horizon on ≥59 representative units (DR-X1-8; D-015). Before that, DUR2/DUR3 forecasts at most. |

---

## 2. Verdict per pivotal question

Confidence reflects family agreement, adjudication status and how much the verdict rests on unmeasured value.

| PQ | Survives | Killed | Downgraded | Confidence | Open seams |
|---|---|---|---|---|---|
| **PQ-1** Substrate and consumption | H-B1-D (closure split) + H-B1-E (worker airlock) | H-B1-C (upstream-first) for Q1, kept as the graduation path | A (lift-only) → K-B1-1 fallback; B (full path consumption) → later, via RECONV | **High.** All three families agree; closures verified (ADJ_cc2, ADJ_cc3) | D-010 fallback pin; D-011 RECONV definition; X-R1-8 four extra V0 crates |
| **PQ-2** Scale ladder | H-B2-E middle-out parameter-slot ladder, amended: state-keyed slots, sealed authority (DR-X3-05/06) | A as architecture (kept as R∅); B as ladder order (MD kept as a bounded W7 pilot) | C: homopolymer Tg QSPR reopened as a GC competitor (DR-X3-03). D: optional linkage prior (DR-X3-12) | **Medium.** The architecture is agreed; its value over nulls is OPEN (DR-X3-20) | D-001 RULE 1.1; D-003 build-before-data; D-004 K1; D-014 tight-binding |
| **PQ-3** Gym | H-B3-C (protocol run is the atom) and D (typed study IR: `fchem-ir` canonical JSON AST, no fs-ir link; DR-X4-13) | A as the gym (kept as the null arm); B as the unit (annex behind KILL-RLPROC) | E → claim form with no `ClaimClass` mapping (DR-X4-3). F → deterministic gap ladder; VOI only after GATE-VOI-01 (DR-X4-6) | **Medium-high** | D-006 modulus screen |
| **PQ-4** Representation and durability | H-B4-D specimen histories plus mechanism comparisons, with required-axis cards and opaque authority (DR-X1-1 to -11) | A (card sufficiency); B (structure → absolute durability) | C (one equivalent-age clock) → endpoint-specific null challenger | **High** on representation; **low** on durability data (C003) | D-005 verifier; D-007 kinetics owner; D-008 mechanism order; D-015 calendar floor |
| **PQ-5** Wedge, data and pre-mortem | H-B5-E coupon-first split horizon, amended, **medium** (DR-X2-18) | A (→ Null-0); C as full coating-first (a no-aging network coupon stays a candidate; DR-X2-16) | B (foam-first) split at its seam; D (informatics-first) | **Medium** | D-002 first journeys; D-003; D-004 |
| **B6** Verification | H-B6-E: claim rows select gate batteries by ClaimClass and rung; a gate counts only while its planted defect keeps failing | A (inherit G0–G5 as sufficient) | B → offline CGO lane; C → construct-then-gate-residue; D → CG3 with per-law domains | **High** on structure; medium on cost | D-013 month-2 gate set |
| **B7** Prior art | Native Rust on the Franken suite; external tools only as offline, convention-matched fixtures; four-tier licence firewall; PolyMetriX T-OPEN with lineage audit (DR-X2-13) | Foreign chemistry FFI and runtime; copyleft translation; restricted parameters or weights; transfer of external computed rows into measured evidence | Five interop formats stay in scope, journey-gated (D-009) | **Medium.** Several licence items are [U] | D-009 formats; D-012 TraPPE |

**Where the session departs from the MOR report** (all three families agree unless a D entry is named):

- **R001** (Tier A by exact git rev): adopted (ADR-012). The fallback is a FrankenChemistry-owned pinned clone, never the shared tree (D-010).
- **R002** (in-process Tier B behind one airlock crate once the probe compiles): **rejected as the default.** The worker stays until RECONV (D-011). The probe licenses a worker experiment (`by_cod.md` §2.1).
- **R009 / C076** (hydrolysis and mixing physics in fs-thermochem or new crates via LawNode):
  - ownership agreed (E006);
  - LawNode rejected without a consumer (DR-X5-8; ADR-011);
  - the interim owner is OPEN (D-007).
- **R010** (two-scale voxel homogenisation for foam conduction): deferred. Analytic bounds come first; the 3-D fallback is a worker consumer of fs-conduction, not a new solver (register, settled table).
- **R011** (tight-binding barriers now): deferred. No QM crate in months 0–12; one offline within-family test is allowed (D-014).
- **R013 / H002** (an experiment request answered by Evidence plus a receipt): adopted as the protocol run. fs-bo is worker-only, and M1 needs none.
- **S002 / C151** (first journey conditional on C095): not waited on. Both observables are scored and labelled.
- **X005** (data and code in parallel): kept for tooling. For physics expansion it becomes a month-3 branch (D-003).
- **C042:** the default is no-claim below the lowest tested temperature.

---

## 3. Recommended architecture in one screen (DESIGN)

```
franken_chemistry/            main workspace · nightly-2026-08-31 (week-1 check) · ONE asupersync id (A-10)
├─ identity      fchem-elements · -formula · -molgraph (+SMILES subset) · -polymer (+BigSMILES) ·
│                -formulation (exact simplex, formulator-native knobs, IW-05) · -registry · -specimen
├─ authority     fchem-claim (origin × form × permission; SlotClaim; EstimatedDeclaration)
│                fchem-admit (the ONLY AdmissionVerifier: Verified from enclosures; Validated deny-all)
├─ data          fchem-packs (licence tiers T-OPEN/-SHAREALIKE/-FACTS/-QUARANTINE; sealed data/chemdb:
│                measured/reference ONLY) · fchem-wire (FCHEMWK v1, Cx-free, builds in both workspaces)
├─ rungs         rung-gc (SR1a) · rung-network (SR1b) · rung-meso (SR2) · durability (DUR0–DUR4, 3 states)
│                thermo-bridge → fs-thermochem (kinetics algebra stays upstream, E006)
├─ gym           protocol (cards, 7 kernels) · arena (Null-0/1/2, Null-R) · gym (gap ladder, prediction
│                registry + independent acquisition commitment) · ledger (receipts) · ir (JSON AST)
├─ runtime       fchem-runtime (sole Cx owner; RULE 1.1 envelopes, retries charged) · fsim-client · cli --json
├─ verification  fchem-vv (fchem-claims.json; CG0–CG5, CGX, CGR, CGO) · xtask (colour gate, ratchet, liveness)
│  Tier A pins (exact rev): fs-qty fs-evidence fs-matdb fs-blake3 fs-obs fs-ivl fs-math fs-vvreg fs-voi
│                           (+ fs-eproc fs-package fs-checker fs-crosswalk fs-govern after cargo metadata)
├─ workers/fsim-worker/  separate workspace · FrankenSim pin, salt, root patch · no fsqlite · R002 probe first
│    fchem-fsim-worker + fchem-laws (adapters on owners' traits, e.g. ThermalLaw; no new LawNode)
│    → fs-material (Prony/WLF, PcmComposite) · fs-thermal (enthalpy conduction) · fs-conduction only if bounds fail
│    request: specimen, checkpoint, protocol, inputs by hash, seed, determinism, budget   (batched)
│    response: ProtocolTrace + per-observable evidence + DetectorFlags + RunOutcome + receipt (never a pack)
└─ adapters/mcp/         separate workspace while fastmcp_rust pins asupersync =0.6.2 (C019)
```

**Rules the layout enforces.**

1. **Authority.**
   - No raw `Color` in cross-pass structs. A positive claim is `Option<AdmittedColor>`, minted only by `fchem-admit`.
   - A computed record carries an `EstimatedDeclaration`.
   - An xtask gate (CGR-03) rejects `Color::Validated` or `Color::Verified` construction outside `fchem-admit` (DR-X1-3; ADR-004).
2. **Data.**
   - Computed values never enter `data/chemdb`. They reach laws only as receipt-bound worker inputs (DR-X5-11; A-9).
   - Licence tiers are pack properties (ADR-005).
   - NIST SRD is excluded from T-OPEN by rule (DR-X2-12).
   - PolyMetriX is pinned by DOI and md5 (DR-X2-13), and RadonPy PI1070 is used only for ρ, c_p and k (DR-X2-14).
3. **Identity.**
   - Recipe, route, specimen, ordered exposure history, checkpoint, protocol, task, study and observation are distinct keys, each with one owner crate.
   - Wet→hot and hot→wet can never share a state-dependent claim or cache entry (A-4).
   - Property keys bind method, as in `Tg_DSC_mid(q_h, q_c, history)` versus DMA Tg (C124).
4. **Scoring.**
   - Every claim sits beside R∅ and the Null-0/1/2/Null-R arms.
   - Coating screens are scored only on pairs that Null-R cannot decide (DR-X2-08).
   - Foil materials are audited before every campaign (IW-04).
   - Verdicts are tri-state with typed refusals.
   - Qualification needs an independent acquisition commitment and planted positive controls (A-1, A-7).
5. **Durability.**
   - Coating outputs are MR47-typed forecasts (C143).
   - Water uptake, irreversible scission and non-volatile migrant are three separate state variables (C067).
   - Detector power is reported against a stated competing channel (C142).
   - No claim below the lowest tested temperature (C042 default).
6. **Envelopes.**
   - RULE 1.1 (16 GiB, 8 cores, 1 h) is binding for every run until the owner rules otherwise (D-001).
   - Enforcement is a hard cap, not a p90 estimate (DR-X4-11).
7. **Ratchet.**
   - Zero edits to fs-material and fs-couple.
   - Chemistry enters FrankenSim as data (cards and parameters) or as worker adapters (ADR-011).

---

## 4. Build order (DESIGN; dependency-ordered per C150)

The week-1 packet goes first, but no robust move waits on its answers (C150). Crate counts are main-workspace counts, made dependency-closed by the register's check (D-002, residual doubts).

| When (R1 phase) | Work | Exit or decision | Depends on |
|---|---|---|---|
| **Week 1** | Send the owner-ruling packet (§6). Run the G-B1-0 compile of a V0+V1 consumer on nightly-2026-08-31 inside `franken_chemistry/` (DR-X5-3). Run the R002 Tier B probe (C002). Run the A-10 single-asupersync-id check. Run one `cargo metadata` against `rev =` for the four extra V0 crates (X-R1-8). Re-run the M5 Ultra timing receipt at ≤8 cores under ≤1 h (DR-X2-06; D-001). File UA-07/UA-08 and the other asks (C004; D-007). Start the PU-series search (DR-X2-04), the PCM-composite DOI search (DR-X2-17) and the licence survey (C003, C139). | Probe receipts; asks filed | Workspace approval (C059) |
| **Months 0–2** (M0 → G-WEDGE-00) | Identity crates: elements, formula, molgraph, polymer, formulation, registry, specimen. Authority: claim, admit (Verified enclosures only). Data: packs with the licence firewall and a sealed chemdb. Plus runtime with RULE 1.1 envelopes, vv and xtask. Build the method-keyed Tg model early, because re-keying costs grow with data (C150 item 2; C124, C128). Activate the gates whose owner crate exists (D-013). Run the worker-free journey (identity → formulation → network or stoichiometry, Rank-capped beside R∅) on every merge (D-002). | G-WEDGE-00. The dependency-closed count is 12, or 11 if polymer merges into molgraph (X-R1-6) | Week-1 compile receipt |
| **Month 2** | Data searches report: series found, licences, DOIs. | Input to the month-3 branch | — |
| **Month 3** | The OPEN-B5-LAB decision for the PU series (DR-X2-04). Branch per D-003. | Owner decision | Month-2 searches |
| **Months 2–6** (M1 → G-WEDGE-01) | Worker round trip: wire, fsim-client, protocol and the worker. `J0-touch`: a PCM coupon through `PcmComposite` and fs-thermal, scoring the contact transient and latent capacity separately labelled (C095 unresolved). The coating refusal journey on the same contract. The identity-collision test (A-4). The W7 density/timing pilot within one run, with parameters as dev-only fixtures (D-012). The gym with the gap ladder. CLI `--json` with a Claim Passport (IW-03). | G-WEDGE-01: worker receipt, replay, an unsupported assay refused, and a same-recipe history collision (G-FC-1 relabelled). **Month 4 tripwire:** fewer than 5 PCM coupon benchmarks (PM-3), or zero matched formulation evidence | R002 probe passes |
| **Month 6** | The E036 deadline: with no PU series and no lab, K1 is recorded as `UNMEASURED-KILLED` (D-004). K-B6-1: if fewer than half the wedge rows are green, new crates freeze. | Freeze or continue | — |
| **Months 6–12** (M2 → G-WEDGE-02) | **If data exist:** rung-network (Macosko–Miller, kinetic-MC brackets), rung-meso (cellular scaling, composite bounds, film migration), durability (three state variables, forecast objects), arena with Null-R, ledger and io. **If not:** no new physics crate beyond the month-6 row; network outputs stay Prior (D-003). Foam scaling; a coating screen that must beat Null-R. | G-WEDGE-02. K1 at month 9, as the frozen paired test (D-004) | Month-3 branch |
| **Month 12** | The B2 K2 decision on the MD lane, restated per 8-core run (D-001). The C113/C116 rulings decide whether any SR3 slot opens. No QM crate before this point (D-014). | MD lane open or frozen | Owner rulings |
| **Months 12–24** (M3–M4) | MVC-2 scoped L4 only with raw metrology and governance (C149; `by_cod.md` §2.5). MD per-slot admission only if C113/C116 allow it. Dual-flagship co-design. First ER-V attempts. | G-WEDGE-03 and -04 | Data and owner |
| **Months 24–36** (M5–M6) | DUR2/DUR3 checkpoint forecasts (C144). The earliest DUR4 claim comes at the stated horizon (D-015). | G-WEDGE-05 and -06 | ≥59 units, if any |

**Crate discipline.**

- The ≤10 rule (DR-X2-19, PM-1) fails against R1's own map.
  - Even month 2 needs 12 dependency-closed crates.
  - R1's month-6 list is 18 plus the worker.
- The operator must either:
  - accept R1's count and its KILL-PORT-02 signal ("any crate created ahead of its row"); or
  - take X-R1-6's merges (polymer into molgraph, wire into claim, fsim-client into runtime, the cli binary hosted in gym), which reach 15.
- Under either choice, Gemini's rule also applies: a product crate missing from a journey receipt for 14 days freezes (`by_agy.md` §5 item 3).

---

## 5. Bets, each with its falsifier

Each bet names the test that can kill it, the date it is tested, and what happens if it fails. "Powered" means per DR-X3-11: frozen cohorts, paired losses, declared effect, cluster accounting and power for the intended use.

| Bet | Claim | Falsifier (what kills it) | Tested | If it fails |
|---|---|---|---|---|
| **BET-1** Middle-out has value | SR1b/SR2 outputs beat R∅ and Null-R on a decision-relevant ordering of crosslinked-PU formulations | A powered paired test shows no edge. Or no eligible series exists by month 6 (`UNMEASURED-KILLED`, E036) | Month 9, or month 6 if there are no data | The rungs stay as Prior/Rank tooling; no predictive claim; no further rung investment (K1) |
| **BET-2** The worker airlock is affordable | Batched worker calls meet the journey's declared budget, covering cold and warm start, cancellation and replay | Measured round trips break the budget after batching. Or the worker cannot pass R002 | Months 2–6 | Batch-only execution or refusal of online continuum (`by_cod.md` §2.1). In-process only through RECONV (D-011) |
| **BET-3** Journey-first holds the crate count | Every crate sits on a live journey receipt, and creation follows the agreed list | KILL-PORT-02 fires (a crate ahead of its row), or a crate sits off a receipt for 14 days | Every merge | Freeze the crate; merge or delete the plan row |
| **BET-4** The gauntlet catches real defects | CG gates with live planted defects catch real bugs in shipped claims (β-B6-1) | No bug bead cites a CG gate by month 6, or a fooled gate escapes (K-B6-2, Sev-0) | Month 6, continuously | K-B6-1 freezes new crates; withdraw the dependent rows, repair and re-execute |
| **BET-5** Flagship data exist | At least one rights-cleared crosslinked-PU series (varying index, polyol M_n or functionality, with DSC Tg and DMA plateau), plus six PCM-composite DOIs with DSC and contact/effusivity | Both searches return zero by month 2, and the owner declines OPEN-B5-LAB | Months 2–3 | No value claim on networks; F-E2 unscored; the D-003 freeze branch |
| **BET-6** The PCM thermal chain is faithful | Worker `PcmComposite` + fs-thermal reproduce coupon DSC and contact benchmarks within declared bands | Discrepancy beyond the band on the benchmark set | Months 4–6 | The thermal half of G-WEDGE-01 rests on synthetic oracles only. Report it so; never as evidence for formulation (PM-6) |
| **BET-7** A cheap learner competes with GC | Homopolymer Tg QSPR versus GC versus R∅ on a scaffold-grouped blind split (DR-X3-03/04) | QSPR does not beat GC. Or GC does not beat R∅ | Months 2–6 | Drop QSPR, or cap GC at Rank. Linear repeat units never inform networks (`by_cc.md` §4 row 8) |
| **BET-8** Chemistry beats the rule of thumb | Rule-undecidable within-class coating pairs exist, and the screen beats Null-R on them (DR-X2-08) | Zero undecidable pairs. Or no powered edge | Months 6–12 | Drop the coating screen; the coating flagship becomes a measurement plan plus refusals |
| **BET-9** W7 MD is correct and fits | Pure-Rust MD with admitted parameters reproduces a reference liquid density within one RULE 1.1 run | Density outside the reference band, or the run exceeds the envelope | Months 2–6 | MD stays a research lane at most (K2; C116) |
| **BET-10** G′ transfers to tack | G′ near 1 Hz at skin temperature orders probe tack on oil-exposed films (C070) | A powered paired DMA + probe-tack test shows no ordering | When the data exist | G′ stays a covariate only (D-006) |
| **BET-11** Within-family barriers rank | Tight-binding relative barrier error within a homologous family is below the candidates' rate-ratio spread (DR-X3-12) | Relative error at or above the spread on a pinned reference | Offline, only when a decision is blocked | No QM lane in the plan (D-014) |
| **BET-12** Authority cannot leak | No positive colour exists without a receipt-backed admission | Any A-1/A-2/A-9 failure. Or a raw `Color::Validated`/`Verified` outside `fchem-admit` (CGR-03). Or a run-derived anchor admitted | Every merge | Sev-0: withdraw the affected rows and audit every consumer |
| **BET-13** Value-based scheduling earns its place | VOI beats `heuristic_choice` on a sealed pilot with frozen loss, effect and cost (GATE-VOI-01, DR-X4-6) | It does not beat it | After M1 | The deterministic gap ladder stays |

---

## 6. Owner decisions required

These are ordered by what each answer unblocks (C152), with the items this session added. Each has a fail-closed default, so the plan runs without the answer.

| # | Decision | Unblocks | Default while unanswered | Source |
|---|---|---|---|---|
| 1 | Approve the FrankenChemistry Cargo workspace and probe crate under `~/projects` | All Tier A pins, the R002 probe, rch admission | Nothing builds | C059, C152(1) |
| 2 | **Does RULE 1.1 bind FrankenChemistry, and do restart chains count as one bigger run?** Also copy the rule into `franken_chemistry/AGENTS.md`. | Every MD budget; gym envelopes | Binding; retries and resumes charged cumulatively; no chained campaigns | D-001; C096, C113 |
| 3 | The matdb destination | Pack layout; emitter | A local sealed `data/chemdb` with a destination-agnostic emitter | C030 |
| 4 | The meaning of "bottom-up", asked together with the MD lane and the dependency policy | Whether molecular crates are on the critical path; non-Franken crates | Middle-out; MD a research lane at most; Franken-only runtime deps | C041, C116, C044 |
| 5 | The meaning of "cooling": initial touch or sustained absorption | The scored observable for the foam | Score both, labelled separately | C095 |
| 6 | Data source or acceptance of the Estimated ceiling; OPEN-B5-LAB (decided by month 3) | Whether any L4 or value claim is possible | Accept the Estimated ceiling; wet-lab spend zero | C149; DR-X2-04 |
| 7 | Ratify or amend the loss ordering | How posture is weighed against scope | Use the MOR weighting | C001 |
| 8 | **The horizon: 24 or 36 months** | DUR4 timing; the M5/M6 phases | No DUR4 claim within the plan | X-R1-5; D-015 |
| 9 | **The crate-count rule: accept 19 by month 6, or merge to 15** | The month-2 and month-6 creation lists | R1's list with KILL-PORT-02; merges preferred | X-R1-6; D-002 |
| 10 | Polyol and crosslinker class; PCM type, capsule size, nucleating agent and contact-layer latent capacity | Hydrolysis chain choice; the PCM capacity chain | Ester and ether as separate families; all PCM chains carried | C092, C094 |
| 11 | Requirement thresholds and duty definitions | Pass/fail verdicts | Bounds-only, Indeterminate | `by_cc.md` §5 item 10; IW-21 |
| 12 | Extrapolation below the lowest tested temperature | Life-type statements | No-claim | C042 |
| 13 | Counsel: TraPPE transcription (D-012); the `frankensim/LICENSE` rider; T-FACTS tables (van Krevelen/Bicerano); the PI1070 data licence; PolyMetriX upstream terms | What ships | Dev-only fixtures; quarantine; dataset-level T-OPEN with lineage audit | OPEN-B7-LIC; DR-X2-13/14; C133, C139 |
| 14 | Maintainer asks, routed through the owner: UA-07/UA-08 kinetics forms; LawNode versus adapters; the Tg key form; typed observation methods | The coating kinetics lane; key stability | No local rate-law algebra; adapters; local keys | C004; D-007; X-R1-2, X-R1-7 |

---

## 7. Residual risks

These survive the session's decisions. Each has a signal and a response.

| Risk | Why it survives | Signal | Response |
|---|---|---|---|
| **No flagship data exist** | No licence-aware survey has been done for these observables (C003). Seed-v1 polymer, foam and coating packs carry no stated uncertainty (C025). PolyMetriX has 123 PU entries, all linear (ADJ_cc3 P5). | Month-2 searches; month-4 tripwire | The month-3 branch; the Estimated ceiling stated in every output |
| **Middle-out adds nothing over nulls** | DR-X3-20 is OPEN; "a model exists" is not uplift | K1 at month 9 | The rungs stay as tooling; spend nothing more on value |
| **The owner wanted atoms-first** | C041 is unanswered; RULE 1.1 leaves MD with no default-path consumer beyond a W7 pilot (D-001) | The packet answer | Ask C041 with C113/C116; show the D-001 arithmetic |
| **The coating flagship ends as refusals** | Tack has no verified model (C070), and the kinetics owner gap is open (D-007, C004) | BET-8 and BET-10 fail; no maintainer answer | Report the coating as a measurement plan (probe-tack, markers) plus typed refusals. That is the honest output, not a failure of the system. |
| **FrankenSim churn** | fs-material churns 1,343–1,370 commits per 30 days at `COMPONENT_CONTRACT_VERSION = 0` (DR-X5-2/5). V0 inputs changed on 12 of 30 days (D-010). | Pin-bump cost per G-B1-4 | Exact-rev pins; bump on a schedule; the worker absorbs L3 churn |
| **Breadth death (PM-1)** | Coding agents create crates fast. R1's list is already above ≤10. | KILL-PORT-02; the 14-day rule | Freeze; merge; operator ruling (§6, item 9) |
| **Epistemic laundering (PM-2)** | `AdmittedColor` is "capability-gated, not cryptographically unforgeable" (`fs-evidence/CONTRACT.md:1173-1175`). Preregistration hashes are caller-supplied, not proof (C145). | A-1/A-2/A-9; CGR-03 | One verifier crate; an independent acquisition commitment; deny-all for Validated |
| **Proxy transfer (PM-6)** | Passing PCM-thermal or homopolymer gates can be misread as formulation evidence (DR-X2-21) | Any formulation claim citing G-FC-1 | G-FC-1 relabelled; claims name their evidence class |
| **Licence exposure** | CC-BY compilations may inherit upstream terms [U]; TraPPE is unresolved (D-012); NIST SRD is excluded by rule | The lineage audit (R007) | Quarantine on doubt; dev-only fixtures |
| **Schedule notation errors** | Families write Mn for month n while R1's M2 means months 6–12. R1's phase table is not dependency-closed (register, residual doubts). | Any plan row citing "M2" or "M3" | Write months as "month n" in the plan; fix R1's edges before freezing the atlas |
| **The worker never converges** | RECONV needs contract v1 and low churn, which FrankenSim has not signalled (D-011) | G-B1-4 quarterly | Stay on the worker indefinitely. That is an acceptable steady state. |
| **Qualification without a witness** | No external timestamp or nonce witness exists for prediction seals (C145; DR-X4-9) | — | No `Validated` and no L4 until one exists |

---

## 8. What Phase 6 added

These are the checks cc_3 ran for the register, all read-only. They were not in any earlier pass.

1. **RULE 1.1 against B2's MD budgets** (D-001).
   - B2's 4.4/20/44 ns/day are 32-core figures.
   - At 8 cores, a one-hour run gives 0.05–0.46 ns of 30k-atom all-atom MD, or 1.4–14 ns for the W7 united-atom liquid.
   - Only the W7 density/timing pilot fits one run.
   - The rule lives only in `frankensim/AGENTS.md`.
2. **Journey closures under R1's map** (D-002).
   - `J0-touch` needs 12 crates, `J0-network` 9, and both together 13; with X-R1-6's merges, 9 and 10.
   - R1's month-2 list is not dependency-closed: 12 crates are needed, not 10.
   - `fchem-gym` (month 6) depends on crates created at month 12.
3. **fs-evidence's colour algebra** (D-005). `Verified` is open to model-free enclosures before any data. `Validated` needs an anchored-source receipt.
4. **fs-thermochem's kinetics contract** (D-007).
   - Integer orders with explicit catalysts are expressible.
   - Every species must be in a NASA-9 bank.
   - Fractional-order global laws are excluded, and there is no time integrator.
   - So UA-07/UA-08 are real gaps.
5. **B7's per-flagship stacks** (D-009). Only SMILES/BigSMILES feed R0 in either flagship.
6. **V0 churn in the shared tree** (D-010). V0 crates changed in 26 commits on 12 of 30 days, so a hash-checked shared-tree path cannot hold a pin.
7. **B6 gate owners against the month-2 crate list** (D-013). 29 of 64 gates are ownable. All 15 of Claude's are; two of Gemini's are not.
8. **Smaller checks.**
   - The Kendall null SD at n = 8 is 0.2887 (D-004).
   - C106's 88× reproduces (D-014).
   - `fs-lattice` is a 2-D smoke tier, and `fs-conduction` is a Tier B 3-D steady-conduction solver (register, settled table).
   - The TraPPE home page states no parameter licence (D-012).
