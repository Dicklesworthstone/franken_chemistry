# ADJ — cc_2 adjudicates X1 (on B4), X4 (on B3) and X5 (on B1)

| Field | Value |
|---|---|
| Task | Phase 5b adjudication, pane cc_2, session `RS-20261127-how-should-frankenchemistry-be`, per `intake/MO-ADJ-B6-B7.md` |
| Files adjudicated | `analyses/X1_cc1_on_B4.md` (cc_1 attacking B4), `analyses/X4_cod1_on_B3.md` (cod_1 attacking B3), `analyses/X5_agy1_on_B1.md` (agy_1 attacking B1), each read end to end |
| Also read | B1, B3 and B4 at the cited lines; B2 §5.2 and §5.5 (my own pass, cited as the opposing position in four disputes) |
| Pins at adjudication | frankensim HEAD `f3656d0ebd` (moved again after X1's `0b3e064440`); frankensqlite `7579d6a82`; asupersync `Cargo.toml:24` = `0.7.0`; franken_robotics `4ae4b6ee` |
| Conflict of interest | I authored B2 and X2. I authored none of B1, B3, B4, X1, X4 or X5. Four disputes have B2 as the opposing position (DR-X1-3, DR-X1-5, DR-X5-11, DR-X5-12). They are marked **COI**, and in each the evidence goes against B2 where it points that way. |
| Method | Every premise was re-run read-only. I made no writes to FrankenSim or any sibling repo, ran no cargo command, and touched no lockfile. Closures came from a Python parse of each crate's `[dependencies]` and non-wasm `[target.*.dependencies]`, skipping `optional = true`. The script is in my scratchpad, `adj/closure.py`, and each count includes the root crate. |
| Status words | **RESOLVED-for-attacker**, **RESOLVED-for-target**, **BOTH-NARROWED**, **OPEN** (with the cheapest decisive test and a fail-closed default) |
| Labels | **FACT** = I re-ran or reopened it. **(†X)** = taken from the attacker without my re-check. **[U]** = literature, or anything not checked locally. |

---

## 0. Result

**Adjudicated bead states (15 H beads):**

| Bead | H | Target verdict | Attacker | **Adjudicated state** | Net change from the target |
|---|---|---|---|---|---|
| `bb-9iz` | H-B1-A lift-only | DOWNGRADE | UPHOLD | **downgraded** | none |
| `bb-w2k` | H-B1-B full path L1+L3 | DOWNGRADE | UPHOLD, rationale amended | **downgraded** | The supply-chain reason is struck. The asupersync-skew reason is narrowed: it was live until 03:33 today and recurs on every sibling bump. |
| `bb-iyg` | H-B1-C upstream-first | KILL (Q1) | UPHOLD | **killed** | none |
| `bb-mpy` | H-B1-D closure-split | SURVIVE (amended) | AMEND | **survived** | V0 widened by 7 asupersync-free crates. The clean-tree preflight is replaced by input hashing. The toolchain test runs on -08-31 first. |
| `bb-c8i` | H-B1-E worker airlock | SURVIVE (amended) | AMEND | **survived** | Typed trace response frame. Laws are domain-trait adapters, not `LawNode`. No fs-matdb-store in the worker. |
| `bb-v47` | H-B3-A data-only gym | KILL as gym, null survives | UPHOLD | **killed** | Absence claim corrected (varnish carrier exists); the verdict stands |
| `bb-5h8` | H-B3-B RL step | KILL as unit, annex | UPHOLD | **killed** | none |
| `bb-9qn` | H-B3-C protocol run | SURVIVE (amended) | AMEND | **survived** | Bind the run receipt and checkpoint. Hongda is evaluator-parity only. G′ no-tack acceptance is removed. |
| `bb-olb` | H-B3-D typed study IR | SURVIVE | AMEND | **survived** | Canonical AST plus a bounded worker opcode set. No fs-ir or fs-session in the main graph. |
| `bb-7zf` | H-B3-E anchored contrast | DOWNGRADE | AMEND | **downgraded** | A separate magnitude gate; no `StatisticalObservableWithModelEvidence` mapping |
| `bb-e4z` | H-B3-F evidence purchase | SURVIVE | DOWNGRADE | **downgraded** | B3's own KILL-VOI fallback (a deterministic gap ladder) becomes the M1 default |
| `bb-5uk` | H-B4-A card sufficiency | KILL | UPHOLD | **killed** | Second refuter dropped |
| `bb-4dm` | H-B4-B structure → absolute durability | KILL | UPHOLD, re-based | **killed** | The doctrinal refuter becomes the decisive one |
| `bb-l2c` | H-B4-C one equivalent-age clock | DOWNGRADE | UPHOLD | **downgraded** | none |
| `bb-xaq` | H-B4-D specimen histories | SURVIVE (amended) | UPHOLD + AMEND | **survived** | Positive authority must be `AdmittedColor` plan-wide. That needs a FrankenChemistry admission verifier, because FrankenSim's lives in fs-ledger (L3). |

No verdict was reversed in direction. One SURVIVE became downgraded (H-B3-F).

**Settled facts the synthesis must carry:**

1. **E011 was true until this morning, not merely stale.**
   - frankensqlite required `asupersync = "0.6.2"` until commit `2fd94f0f7`, dated 2026-11-27 03:33 -0500. The parent's `Cargo.toml:216` reads `0.6.2`; HEAD's reads `0.7.0`.
   - asupersync 0.7.0 was released on 2026-11-21 (`d6364ac47`).
   - For those six days, FrankenSim's working lock, with 0.6.2 from the registry and 0.7.0 by path, was a faithful resolution. It became stale only today.
   - All three X files call it "stale" without this timing. The hazard class, sibling version skew across live repos, is real and recurring (DR-X5-1).
2. **fs-material's default closure is Cx-bearing, by two routes.** fs-fft at `fs-material/Cargo.toml:19` leads to `fs-fft/Cargo.toml:48`. fs-thermal, fs-la, fs-modal and fs-solver each lead to fs-exec, which leads to `fs-exec/Cargo.toml:26`. The closure has 41 crates, and its only out-of-repo package is asupersync. It has **no fsqlite**.
3. **The asupersync-free tier is wider than B1's V0.** These closures contain no asupersync and no out-of-repo package:

   | Crate | Closure size |
   |---|---|
   | fs-vvreg | 5 |
   | fs-voi | 6 |
   | fs-eproc | 2 |
   | fs-package | 6 |
   | fs-checker | 7 |
   | fs-crosswalk | 1 |
   | fs-govern | 7 |

   fs-govern is the owner of CR-07; X5 did not list it.
4. **Positive authority has no verifier in the main graph.** `AdmittedColor`'s authenticating verifier is `fs_ledger::LedgerColorAdmissionVerifier`, and the default `NoAdmissionVerifier` is deny-all (`fs-evidence/CONTRACT.md:1167-1172`). fs-ledger is L3: its closure has 10 crates, including fs-exec, asupersync and fsqlite. So X1's plan-wide `AdmittedColor` rule means nothing in the main graph can reach positive authority until FrankenChemistry owns a verifier or passes RECONV (DR-X1-3).

---

## 1. Premise checks

### 1.1 X1's eight premises (target B4)

| # | Premise | Check I ran | Result |
|---|---|---|---|
| 1 | DOWSIL 732 has 6 properties; `compression_set` is in 7 packs, none PU or PCM | `grep -c '^property'`; `grep -lP '^property\tcompression_set\t'` | **FACT.** 6, and 7: parker-n0674-nbr, parker-e3609-epdm, rogers-bisco-ht800, zotefoams-evazote-ev30 and ev50, zotefoams-plastazote-ld33 and ld45 |
| 2 | Containment fails a query that omits a declared axis; undeclared axes are unconstrained | `fs-evidence/src/lib.rs:469-470` (doc: "Missing parameters are unconstrained"), `:564-576` | **FACT.** `bounds.iter().all(… point.get(k).is_some_and(…))` |
| 3 | `material_answer` defaults | `fs-matdb/src/query.rs:1971-1992` | **FACT.** `discrepancy_rel: 0.0`, `in_domain: true`, provenance = first 8 bytes of the receipt hash |
| 4 | `Color` is a declaration | `fs-evidence/CONTRACT.md:1155-1162` | **FACT.** It adds that local gates refuse Estimated (a non-positive rank) even under an accept-all verifier |
| 5 | Raw `Color` in sibling interfaces | `B2_scale_ladder.md:258`, `B3_gym.md:331` | **FACT.** B2 has `pub color: fs_evidence::Color`; B3 has `Absolute { color: Color }` |
| 6 | An R4 owner exists upstream | `fs-govern/src/certificate_regimes.rs:224-230` | **FACT.** CR-07 maps `DutyCycleReliability` to `SequentialRareEventStatistics`, with the scope and no-claim quoted by X1 |
| 7 | Coating carrier | `fs-material/src/coating.rs:18-26`; `ls -d seed-v1/varnish-*lammlein2021*` | **FACT.** `varnish_{e0,einf,alpha,beta,tau}` plus density; 6 packs; validity temperature 293.15 K |
| 8 | Lockfile lead | `git show HEAD:Cargo.lock`; the working lock | **FACT**, but see DR-X5-1 for the timing X1 lacks |

I also re-ran X1 §3.1 (claims with `*_known = 0` axes). Result: **3,805 of 6,397 (59.5%)**, an exact match. The 59-unit calendar floor is ln 0.05 / ln 0.95 = 58.40, which rounds up to 59. That is **FACT**.

### 1.2 X4's eight premises (target B3)

Most of X4's premises are fixtures or acceptance tests to be run against code that does not exist yet. I checked the factual premise beneath each one and converted the rest into plan acceptance tests (§3).

| # | Premise | Check | Result |
|---|---|---|---|
| 1 | Hongda is a fitted branch set, not a raw trace | `hongda-pu65…/properties.tsv:2` | **FACT.** The observation is "Deng et al. 2025 Table 1 density and Table 3 absolute axial Prony coefficients; Eq. 12 E(t)". The 32–34 °C shear-refusal fixture cannot be run yet, so it becomes an acceptance test (A-3). |
| 2 | Wet→hot and hot→wet runs under one protocol hash must bind distinct readouts | B4 order-reversal construction; X1 §2.3 reproduced it | **FACT** (arithmetic: (1,½) vs (1,0)). The fixture is an acceptance test (A-4). |
| 3 | An equal-G′ pair with a different counterface needs a probe result or a refusal | `fs-tribo/CONTRACT.md:2016-2020` excludes "normal adhesion or adhesion-induced contact-area evolution" | **FACT.** No upstream adhesion owner exists. Settled in DR-X4-7. |
| 4 | fs-voi gives Unpriced without caller action values | `fs-voi/src/lib.rs:517-547` | **FACT.** Candidates are filtered by `unknown.kind()`. The value and cost come from the caller's `action_value`; with none, it returns `Unpriced { suggested_action }` |
| 5 | Late-ingested pre-acquired data, and raw caller `Color` | `B3_gym.md:595` (INV-GYM-06 orders by *ledger* position); `fs-evidence/CONTRACT.md:1155-1172` | **FACT.** Ledger order is not acquisition order, so the loophole is constructible (DR-X4-9) |
| 6 | Three-point grid witness; shared batch; power control | My own arithmetic | **FACT.** m(±1, 0) = 56/25, 6/25, 6/25, and m(½) = −1/100. 1 − 0.95¹⁴ = 0.51233. Binom(2000, 0.05) upper tails at 123 and 124 are 0.012282 and 0.009533. 1 − 0.9¹⁰⁰ = 0.999973. 1 − 0.05^(1/10) = 0.25887. I could not open the robotics power-control lines, so that citation is **(†X)**. |
| 7 | End-to-end trace from the IR through the worker | No code exists | **OPEN.** Acceptance test A-6 |
| 8 | Lock, eight manifest edges, FastMCP pin | Lock as in §1.1; leaf closure of fs-thermochem = 8 crates | **FACT** (the FastMCP pin is **(†X)**, consistent with B1 X-B1-7) |

### 1.3 X5's seven premises (target B1)

| # | Premise | Check | Result |
|---|---|---|---|
| P-1 | Does V0+V1 compile on nightly-2026-08-31? | Not compiled. A scratch consumer outside the canonical root is refused by rch (B1 X-B1-4, RCH-E413), and this task may write only its analyses file. Indirect evidence instead (DR-X5-3). | **OPEN, tilted toward -08-31.** A commit-message receipt reports `cargo check --locked -p frob-fsim … --features ledger` passing in franken_robotics on its pinned `nightly-2026-08-31` (`franken_robotics/rust-toolchain.toml:7`). That closure contains fs-qty (`generic_const_exprs`), fs-evidence, fs-exec, asupersync 0.7.0 and fsqlite. Robotics' own ledger still lists `INT-TOOLCHAIN-01` and `INT-FSIM-01` as "not run" (`DEPENDENCY_ADMISSION.md:16-17`). |
| P-2 | Does a Cargo `git`+`rev` dependency on the V0 leaf resolve? | Not run. It would clone a 784 MiB pack (`git count-objects -vH`) into `~/.cargo/git` | **OPEN.** Fail-closed default in DR-X5-6 |
| P-3 | Registry weight with vs without L3 | Closure parse | **FACT** (DR-X5-2). fs-material's only out-of-repo package is asupersync, which B1's main graph already links (Runtime tier). L3 via fs-material adds **no** registry package beyond asupersync's. fs-matdb-store adds fsqlite, which B1's main graph also links (Persistence tier, `B1:297`, `:299`). Feature-set differences are [U]. |
| P-4 | HEAD lock has 1 entry; frankensqlite is at 0.7.0 | `git show HEAD:Cargo.lock`; `frankensqlite/Cargo.toml:216`; `git log` | **FACT, with a correction**: frankensqlite moved 0.6.2 → 0.7.0 today at `2fd94f0f7` (DR-X5-1) |
| P-5 | Only 3 `LawNode` impls | `grep -rn 'impl.*LawNode for' crates/fs-material/src/` | **FACT.** `thermoelectric/graph.rs:366`, `conductor/graph.rs:760`, `hyper/cards.rs:496` (agrees with MOR_CASE E019) |
| P-6 | Computed claims in matdb packs: B1 vs B2 | Policy, settled by evidence in DR-X5-11 | **BOTH-NARROWED** |
| P-7 | `Cx` in fchem-md: B1 vs B2 | Policy, settled in DR-X5-12 | **RESOLVED-for-attacker** (against my B2) |

---

## 2. Register

### 2.1 X1 on B4

| DR id | Topic | Positions | Decisive premise | Status and settlement | Plan effect |
|---|---|---|---|---|---|
| DR-X1-1 | H-B4-A refuter "two interventions, same lookup identity" | B4 uses it as its second refuter; X1 §2.1 says drop it | `MaterialStateId { chemistry, phase, process, revision }` (`fs-matdb/src/cards.rs:428-437`) distinguishes recorded process states | **RESOLVED-for-attacker.** The refuter holds only for unrecorded interventions, which is a tautology. The kill rests on the whole-corpus key scan (§1.1 #1): no record for any flagship candidate. | Keep A as the matched-observation null. Cite only the coverage refuter. |
| DR-X1-2 | H-B4-B decisive refuter | B4 leads with the effusivity contact counterexample; X1 §2.2 calls it a ⊘ level-split and substitutes the doctrinal refuter | `fs-matdb/CONTRACT.md:118-124`: a citation-only claim "can never be Validated-class downstream" | **RESOLVED-for-attacker.** Fixing the protocol, which B4's own admission step 1 requires, removes the contact counterexample. The doctrinal bar and the fs-tribo adhesion exclusion (`fs-tribo/CONTRACT.md:2016-2020`) are what kill. | The kill stands on doctrine. The bounded rank use moves to H-B4-D, B2 `UseClass::Rank` and H-000. |
| DR-X1-3 **COI** | Raw `Color` in cross-pass structs | X1 §3.3 and I-1: every cross-pass struct carries `AdmittedColor`, never `Color`. B2:258 and B3:331 carry raw `Color`. | `Color` is publicly constructible (`CONTRACT:1155-1157`). `AdmittedColor` refuses Estimated at local gates (`:1159-1162`). The authenticating verifier is `fs_ledger::LedgerColorAdmissionVerifier`, and the default is deny-all (`:1167-1172`). | **BOTH-NARROWED.** X1 is right that positive authority can only be `AdmittedColor`, so B2's and B3's raw field is a laundering surface. X1's literal rule ("never `Color`") cannot be implemented for computed claims, because `AdmittedColor` cannot hold Estimated. Settlement: (a) `authority: Option<AdmittedColor>` carries every positive claim; (b) a computed or virtual record carries an `EstimatedDeclaration` newtype, constructible only from `Color::Estimated` via a private constructor; (c) an xtask grep gate refuses `Color::Validated` / `Color::Verified` outside the admission adapter. | New plan item: **FrankenChemistry needs its own `AdmissionVerifier`** (in `fchem-ledger`, on fsqlite), or nothing in the main graph admits before RECONV. Until then every L4 claim is deny-all, which is the correct fail-closed state at M0–M12. |
| DR-X1-4 | Where required-context axes live | B4: consumer endpoints require history and protocol joins. X1 §3.2: declare axes on the card first; containment already fails closed. | §1.1 #2; 3,805 claims already use the `*_known [0,0]` convention | **RESOLVED-for-attacker.** B4's toy accepts an omitted oil axis only because the card never declares it. | Durability-endpoint cards declare their required axes (`skin_oil_exposure`, `sebum_condition_known`, `recovery_time`, `counterface_class`). Consumer-side checks only for legacy cards. `fchem-packs lint` refuses a durability card that lacks its endpoint's axes. |
| DR-X1-5 **COI** | `SlotClaim.subject` keyed only by candidate | X1 I-2: two aged states of one candidate collide. B2:254 has `subject: CandidateId`. | B2:254 verified. WLF T_ref and Mc depend on achieved cure and aging state (B4's `StateCheckpoint`). | **RESOLVED-for-attacker.** H-B4-D's falsifier ("distinct histories collide") fires on B2's type as written. | `subject: (CandidateDesign, Option<StateCheckpointRef>)`. A slot whose consuming law is state-sensitive refuses without the state ref. |
| DR-X1-6 | Achieved state as an action | X1 I-3: B3:375 lists "crosslink-density target" and "molecular-weight target" as edits; B4 forbids direct edits of achieved state | B3:375 verified | **RESOLVED-for-attacker.** Crosslink density is an outcome of index, functionality, conversion and cure. Editing it directly lets an agent select unrealizable states. | Edits are NCO:OH index, polyol choice, functionality, catalyst and cure schedule. Crosslink density and MW are predicted-state outputs or constraints. X4 §5 reaches the same conclusion independently. |
| DR-X1-7 | fs-eproc closure (X1 OPEN) vs X5 (asupersync-free) | X1 §3.4: fs-eproc depends on fs-surrogate, whose asupersync is optional, so OPEN. X5 D-2: fs-math only. | `fs-eproc/Cargo.toml`: `[dependencies]` is `fs-math` only; `fs-surrogate` appears at `:19` under `[dev-dependencies]`. Normal closure = 2 crates. | **RESOLVED for X5; X1's OPEN closes** in the direction X1 hoped. fs-govern's closure (7) is also asupersync-free. | Bind R4 to CR-07 (fs-govern) and R2 sequential lots to the fs-eproc Bernoulli confidence sequence (`fs-eproc/src/bernoulli.rs:1-10`). Both are V0-tier. |
| DR-X1-8 | Calendar floor for R4 | X1 §3.4: a zero-failure 95% demonstration of ≤5% failure needs ≥59 units observed through the full horizon. B4 already has the arithmetic but not the schedule consequence. | ln 0.05 / ln 0.95 = 58.40 ⇒ 59. MR47 (`MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1461`; X1 cites `:1460`) bars accelerated substitution without a validated multi-stress mechanism. | **RESOLVED-for-attacker.** It is a schedule constraint, not a new hypothesis. | B5's horizon has no R4 "years" claim before about 36 months of real-time or field exposure on ≥59 representative units. Earlier claims are R2/R3 at most. |
| DR-X1-9 | Existing coating carrier | X1 §3.6 and X4 #6 found it independently; B3 and B4 missed it | §1.1 #7 | **RESOLVED-for-attacker.** The carrier is uniaxial, at 293.15 K, with varnish-named keys. | Never store PU spectra under `varnish_*`. Use `GeneralizedMaxwell` plus a WLF shift, or file an upstream ask to generalize key names (keys are data, so the ratchet is unaffected). The endpoint contract records which. |
| DR-X1-10 | Mixture closure: tolerance vs exact | B1:314 "closure tolerance"; B4 and B3 require exact rationals | B1:314 verified | **RESOLVED-for-attacker** (B4's rule). A tolerance lets a simplex leak mass silently. | `fchem-formulation` checks the closure exactly, on decimals or rationals. |
| DR-X1-11 | Compression-set key pooling | X1 §3.7: methods are pooled under one key | Parker `properties.tsv:38,48` carry axis `source_method_iso815_1_b_a`. The Plastazote observation (`properties.tsv:2`) names ISO 7214 / ISO 8067 method B / ISO 8301, a different method family. | **RESOLVED-for-attacker** on pooling. The PU-foam basis convention (original thickness vs `(h0−hr)/(h0−hs)`) stays **[U]**. | One `PropertyKey` per method convention, so values can never pool |

### 2.2 X4 on B3

| DR id | Topic | Positions | Decisive premise | Status and settlement | Plan effect |
|---|---|---|---|---|---|
| DR-X4-1 | "No coating modulus in matdb" | B3:82, :86, :693 say it is absent; X4 #6 calls that WRONG | 6 varnish packs with executable film-modulus keys (§1.1 #7) | **RESOLVED-for-attacker** on the absence claim. **RESOLVED-for-target** on the verdict: the packs are oil, spirit and mineral varnishes at 293.15 K, not an aged PU soft-touch near 1 Hz. | Correct B3 §3.1. H-B3-A stays killed. |
| DR-X4-2 | "None is citation-only" | B3:170 infers it from directory-level observation rows; X4 #12 says observations attach per claim | `PropertyClaim.observations: Vec<ObservationId>`, "may be empty" (`fs-matdb/src/lib.rs:1038-1041`) | **RESOLVED-for-attacker.** A directory with one observation row says nothing about any particular claim. | Anchor eligibility is checked per claim and per method, never per pack |
| DR-X4-3 | Contrast mapped to `StatisticalObservableWithModelEvidence` | B3:350; X4 #18 | `claim_class.rs:94`: that regime belongs to `LongHorizonMeanLoad` | **RESOLVED-for-attacker.** The mapping borrows another class's doctrine. | Contrasts carry a local outcome tag (B3 `ClaimForm`) until an upstream class exists (B3's own UA-4). They map to no `ClaimClass`. |
| DR-X4-4 | Out-of-band refusal | B3:358 and GF-1's negative control (B3:614) expect `FS-MAT-VISCO-OUT-OF-BAND`; X4 #19 says only the lowered model refuses | `visco.rs:21-27` (the band is on `LoweredModel`); `GeneralizedMaxwell::modulus` (`impl` at `:398`, fn at `:486`) returns `(f64, f64)`; `modulus_checked` at `:826` returns `Result` | **RESOLVED-for-attacker.** GF-1 against bare `GeneralizedMaxwell` would *pass* an out-of-band query. | GF-1's negative control goes through `lower_to_prony` → `LoweredModel::modulus_checked`, or a source guard |
| DR-X4-5 | "Two-parameter Arrhenius only" | B3:361 (citing E018); X4 #20 | MOR_CASE E018 (`MOR_CASE.md:87`) is about the `kinetics-v1` *importer*. `fs-thermochem/CONTRACT.md:3043-3054` has `TroeFalloffV1` and Lindemann falloff at runtime. B1's tier table also cites Troe. | **RESOLVED-for-attacker** | `isothermal_hold` names fs-thermochem kinetics, via B1's `fchem-thermo-bridge`, as the runtime owner. The no-claim is "no specified coating/TGA degradation closure", not "solver limited". |
| DR-X4-6 | H-B3-F evidence purchase | B3 says SURVIVE, with KILL-VOI fallback = fixed per-requirement ladders and an untested GATE-VOI-01 (B3 §3.6, bead `bb-e4z`). X4 says DOWNGRADE: no calibrated loss, effect model or STOP. | `fs-voi/src/lib.rs:517-547` ranks caller-supplied `(value, cost)`. X4's two-state counterexample (equal costs and gap; values 9/1 vs 1/9 as Pr(H) flips 0.9 ↔ 0.1) re-derives correctly. | **BOTH-NARROWED → downgraded.** The session semantics survive: Assess → Recommend → Choose, Indeterminate as an honest terminal, explicit STOP. "Purchase" is unearned, because no chemistry source of `action_value` exists. B3's own fallback becomes the default. | M1 ships a deterministic gap ladder bound to named unknown witnesses, specimen and assay. Value-based scheduling unlocks only after GATE-VOI-01 beats `heuristic_choice` on a sealed pilot with frozen loss, effects and costs. |
| DR-X4-7 | No-tack acceptance by G′ ≥ 0.3 MPa | B3:432-433, :693 use a Dahlquist design margin; X4 #24 and B4 say Dahlquist is a PSA wetting screen and tack needs a probe endpoint | fs-tribo excludes normal adhesion (§1.2 #3). E040 is itself [U]. Probe-tack literature (Lakrout et al.) is [U] locally. | **BOTH-NARROWED.** G′ against the Dahlquist line may be a **Rank screen and mechanism covariate**. This matches the network-coupon amendment in my X2 E-02 and §4, where I proposed the Dahlquist margin "as Rank". It may never be requirement *acceptance*, because the QoI is a surface response under contamination and rate, which no owner computes. | The no-tack requirement's acceptance atom is a probe-tack endpoint (pull-off, work per area, residue or failure mode), else Indeterminate or a typed refusal. G′ ≥ threshold is a screen only. |
| DR-X4-8 | Hongda parity | B3:640 uses it for M1 DMA parity; X4 §2-C says it replays a fit | §1.2 #1 | **RESOLVED-for-attacker** | Hongda is source-bound *evaluator* parity only. Extraction backends are tested on independent synthetic raw traces. Real parity waits for a licensed raw trace with a matching method. |
| DR-X4-9 | Ledger-order qualification loophole | B3:595 INV-GYM-06 (the seal precedes ingest *in ledger order*); X4 §4 says measure first, seal, then ingest late | INV-GYM-06's wording is verified. The construction needs no code. | **RESOLVED-for-attacker** | The physical-qualification gate needs an independent acquisition commitment: an external timestamp, pre-access registration, or a proven blinded holdout. Ledger order alone is insufficient. Deny-all until admitted, which matches DR-X1-3. |
| DR-X4-10 | Null-only virtual qualification | X4 §4: an always-refuse model passes B3's null-only gate | The arithmetic reproduces (§1.2 #6); the robotics power-control lines are **(†X)** | **RESOLVED-for-attacker.** An always-refuse arm passes any test that only bounds false acceptance. | Add a planted positive (power) control, cluster accounting for shared batch, lot or solver, and planted leakage/reuse cases |
| DR-X4-11 | p90 preflight as a budget | B3:458 checks `estimate()` against budget; X4 says a quantile is not a cap | `fs-session/CONTRACT.md:239-250` returns quantiles **(†X)**. 1 − 0.9¹⁰⁰ = 0.99997. | **RESOLVED-for-attacker** | Hard resource envelopes enforced at run time by `fchem-runtime`; failures and retries are charged |
| DR-X4-12 | GF-5 constant | B3:619, :693 write G = νk_BT with ν in mol/m³ | 1e6 / (R · 300) = 400.9 mol/m³ and 0.3e6 / (R · 313.15) = 115.2 mol/m³ reproduce **with R**, not k_B | **RESOLVED-for-attacker** (unit label only; the numbers are right) | GF-5 reads G = νRT (ν in mol/m³). Phantom vs affine stays a declared model-form variant, as B3 says. |
| DR-X4-13 | fs-session / fs-ir in the main gym graph | B3:54 ("studies run in fs-session and are recorded in fs-ledger") and B3 §3.4 (fs-ir lowering); X4 §2-D and X5 IC-4 object | `fs-session/Cargo.toml:16,20` (fs-exec, fs-ledger). fs-ir closure = 34 crates, including fs-exec, fs-ledger, asupersync, fsqlite and fsqlite-ext-json. | **RESOLVED-for-attacker** | `fchem-ir` is a canonical JSON AST plus schema, with no fs-ir link. Lowering targets a bounded worker opcode set (B1 I-W4 caps request kinds at 12). Unknown operations refuse. Keep fs-session's identity and error *pattern*. |

### 2.3 X5 on B1

| DR id | Topic | Positions | Decisive premise | Status and settlement | Plan effect |
|---|---|---|---|---|---|
| DR-X5-1 | Lock state and E011 | B1 X-B1-1 (B1:36-41): the committed and working locks disagree. X5 L-01: "WRONG (misleading omission)": the committed lock has one entry and the dual state is stale. | Committed lock: one `asupersync 0.6.2`, no `source` line. Working lock: 0.6.2 registry + 0.7.0 path. frankensqlite `:216` was `0.6.2` until `2fd94f0f7` (2026-11-27 03:33 -0500). asupersync 0.7.0 was released 2026-11-21. | **BOTH-NARROWED.** B1's FACT is literally correct, so not WRONG. X5's addition is correct. Neither saw that the dual entry was a *correct* resolution for six days and went stale only this morning. B1's X-B1-3 unpatched result (two 0.7.0 package ids, path vs registry) shows the hazard persists even now without the patch. | B1 I-1 (one `[patch.crates-io]` plus a CI singleton proof) is **necessary, not belt-and-braces**. Every sibling bump re-opens the skew. `franken-stack.lock` records the frankensqlite rev alongside the asupersync rev. |
| DR-X5-2 | "218 registry packages" against H-B1-B | B1:204; X5 L-10 calls it self-contradictory | fs-material closure = 41 crates, and its only out-of-repo package is asupersync. B1's main graph already links asupersync (Runtime, `B1:297`) and fsqlite (Persistence, `B1:299`). | **RESOLVED-for-attacker.** L3 in the main graph adds no registry package beyond what B1's own design links. Residual: feature-set deltas [U]. | Strike the supply-chain reason. H-B1-B stays downgraded on the reasons that survive (DR-X5-1 skew; fs-material at 1,343 commits since 2026-10-28; `COMPONENT_CONTRACT_VERSION = 0` at `fs-ports/src/component.rs:97`; the fs-la salt; compile health unverified). |
| DR-X5-3 | Toolchain (OPEN-T1) | B1:231 cites X-B1-3 as "weak evidence" that 0.7.0 builds on -07-06, with -07-06 as the fail-closed default (B1:407). X5 D-3 / L-04: resolution ≠ compile, so test -08-31 first. | X-B1-3 is `cargo tree`. FrankenSim has no committed adoption of asupersync 0.7.0 (its committed lock is still 0.6.2). Robotics receipt as in §1.3 P-1. Suite pins: asupersync, frankensqlite and robotics are all on `nightly-2026-08-31`; FrankenSim alone is on `-07-06` (`rust-toolchain.toml:15`). | **RESOLVED-for-attacker** on the citation (it shows no compile). **OPEN** on the result. Evidence tilts to -08-31: the only compile receipt found (informal) is -08-31 with fs-qty and asupersync 0.7.0 together, and none exists for 0.7.0 on -07-06. | Cheapest test: at M0 week 1, `cargo +nightly-2026-08-31 check` of a V0+V1 consumer inside `franken_chemistry/`. **Fail-closed default flips:** if that passes, the main workspace pins -08-31. If it fails, fall back to -07-06 only after a second check shows asupersync 0.7.0 and frankensqlite build there; otherwise take UA-9 (fs-qty's stable fallback). The worker keeps FrankenSim's pin, so shared fchem L1 crates get a dual-toolchain CI check (X5 E-3a). |
| DR-X5-4 | fs-cli `--json` | B1 X-B1-9: only in `cht_command.rs:50`; X5 L-05: 29 files | `grep -rl -- '--json' crates/fs-cli/src/` → 29 | **RESOLVED-for-attacker.** B1's conclusion ("no generic constitutive-card robot verb") is not refuted; X5 agrees. | Correct the FACT. "fs-cli as a library: never" stands. |
| DR-X5-5 | `COMPONENT_CONTRACT_VERSION` line | B1:202 copies robotics' `:52`; X5 L-09 says `:97` | `component.rs:97` = `0`; `:52` is the enthalpy-reference doc | **RESOLVED-for-attacker** (value unchanged) | Correct the locator |
| DR-X5-6 | Clean-tree pin preflight | B1:239 Amendment 3 checks sibling HEAD plus a clean tree for consumed crate directories; X5 D-1 says it fails on day 1 | Today: ` M crates/fs-math/Cargo.toml` (V0; a dev-dependency widening `fsci-special =0.4.0` → `>=0.4.0, <0.6.0`), ` M crates/fs-fft/Cargo.toml`, ` M …/fs-thermochem/…/discovery/tests.rs` (V1). 163 dirty paths repo-wide; 8,222 commits since 2026-11-01. | **BOTH-NARROWED.** The preflight concept is right; the "clean tree" criterion is wrong, because it trips on a dev-dependency edit that changes no normal build. X5's "CI breaks several times per hour" is **[U]**. X5 reads `AGENTS.md:195-196` as forbidding a pinned checkout. That rule forbids FrankenSim contributors isolating *their work* in scratch clones; a consumer's read-only source pin is a different act. Still avoid the `~/projects/frankensim-*` pattern. | Preflight hashes each consumed crate's **normal-build inputs** (`src/`, `build.rs`, `[dependencies]` and `[features]` tables) against `franken-stack.lock`, and refuses on mismatch. Dev-dependency edits do not trip it. P-2 (`git`+`rev`) stays OPEN; it is the preferred end state if it resolves. |
| DR-X5-7 | V0 membership | B1:294 lists 8 crates; X5 D-2 adds 5 (+ fs-crosswalk) | §0 fact 3. My parse adds fs-govern (7), which X1 needs for CR-07. | **RESOLVED-for-attacker**, widened by me | V0 = B1's 8 + fs-vvreg, fs-voi, fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern. Each still passes B1's drift gate G-B1-2 on its own churn. I did not measure their churn [U]. |
| DR-X5-8 | `fchem-laws` as `LawNode` | B1 §5.2 worker table; X5 E-1 | §1.3 P-5: 3 impls, none in visco, thermovisco, phase, coating or porous | **RESOLVED-for-attacker.** A new `LawNode` has no consumer in the modules the flagships use. | `fchem-laws` holds plain adapters on the owners' own traits (for example `fs_thermal`'s `ThermalLaw`, which `PcmComposite` implements at `composite.rs:669`, my X2 A-09), called by the worker's protocol drivers. `LawNode` only where a `ConstitutiveGraph` consumer exists. |
| DR-X5-9 | Worker wire format | B1 §5.7: `EvalItem { specimen, model_pack, protocol }`, response `FSMATPK` + one uncertainty blob; X5 E-2 / IC-6 | B1 §5.7 text verified. B3's protocol observables are traces with per-observable budgets and outcomes. B4 keys (`SpecimenRef`, `ExposureHistory`, `StateCheckpoint`) are absent. | **RESOLVED-for-attacker, narrowed.** FSMODPK/FSMATPK remain correct for content-addressed *inputs*. The *response* must be a typed, versioned trace frame. | Request adds the B4 keys, the seed and determinism class, and input `SlotClaim` refs. Response: `ProtocolTrace` + per-observable fs-evidence codecs + `DetectorFlags` + `RunOutcome`. No computed output is ever re-encoded as a corpus pack (ties to DR-X5-11). |
| DR-X5-10 | fs-matdb-store in the worker | B1 worker deps include it "for the sealed-corpus check"; X5 E-3b says drop it | fs-material closure has no fsqlite; fs-matdb-store's (42) adds `fsqlite`. X5 attributes "4 red GC tests" to it via `capability-maturity.json:386`, but that entry's ref is `crates/fs-ledger/CONTRACT.md`, a FrankenSQLite FK-cascade root cause. | **RESOLVED-for-attacker** on removal: the worker sheds fsqlite. X5's attribution of the red tests is **WRONG** (they are fs-ledger's). | The worker verifies the corpus seal in memory through fs-matdb L1, as B1's main graph already does. No fsqlite in the worker. |
| DR-X5-11 **COI** | Computed values in matdb-format packs | B1:369 exports computed rung values as zero-observation `material-tsv-v1` claims in `data/chemdb/`. B2:284 invariant 1 and B2:350 K3 (mine): computed SlotClaims never enter the matdb corpus. X5 IC-1 sides with B2. | `material_answer` returns *every* claim with `discrepancy_rel: 0.0` and `in_domain: true` (`query.rs:1984-1985`). A computed claim with stated dispersion would therefore be served with a zero model-discrepancy certificate; only an `Unstated` claim degrades to no-claim (`:1474-1484`). Counterpoint for B1: FrankenSim's corpus itself admits one documented model-derived input (`fs-matdb/CONTRACT.md:1190-1193`). | **BOTH-NARROWED.** B1's "structurally never Validated" is true but insufficient: the danger is not Validated colour but a zero-discrepancy Estimated answer indistinguishable at the query surface. FrankenSim's single curated derived input is a reviewed exception, not a precedent for rung output at volume. | The sealed `data/chemdb/` corpus holds measured or reference packs only. Computed values reach FrankenSim laws only as content-addressed worker *inputs* (FSMODPK or constitutive-v1 bytes) bound to a run record in `fchem-ledger`. They are never queryable through `query` or `material_answer`, and never promoted upstream. B1 I-M1 stays; add I-M5: `fchem-packs lint` refuses any chemdb claim whose provenance artifact resolves to a run record. |
| DR-X5-12 **COI** | `asupersync::Cx` in `fchem-md` | B1:397-398 I-2/I-3: rung kernels are Cx-free (`&mut dyn Checkpoint` + `KernelBudget`). B2:321 (mine) lists asupersync `Cx` as a dependency of fchem-md. X5 IC-2 and X1 I-8 side with B1. | B1 §5.5: three unrelated `Cx` types (X5 L-17 verified the lines; I did not re-open them **(†X)**). The policy question is decidable on design grounds: one grep-gated owner of `Cx`, and kernels testable without a runtime. | **RESOLVED-for-attacker** (against my B2). B2 §5.6's *semantics* survive: a region per run, drain then finalize, a checkpoint artifact on cancel, partial averages NoClaim. They live in `fchem-runtime`, which adapts `Cx::checkpoint()` to the kernel's closure. | Edit B2's `fchem-md` row: depends on `fchem_runtime::{Checkpoint, KernelBudget}`, not asupersync |
| DR-X5-13 | `MaterialStateId` mapping | B1:418 `material_state_chemistry()` is "the only string FrankenChemistry writes into MaterialStateId.chemistry", and `StructureKind` includes `ProcessRoute`. X5 IC-3: use `.phase` and `.process`. | `cards.rs:428-437` has distinct `phase` and `process` fields. B1 never writes them. | **RESOLVED-for-attacker** | Formulation hash → `.chemistry`; achieved phase/morphology tag → `.phase`; process-route digest → `.process`. `SpecimenRef` and `ExposureHistory` stay outside `MaterialStateId` (in `fchem-specimen`, per X1 I-6). |
| DR-X5-14 | Crate atlas | 44 distinct `fchem-*` names across B1–B5 (my X2 §5); X1 I-6 and X5 IC-5 propose merges | Text only; no cheap check decides naming | **OPEN.** Cheapest decisive test: the synthesis freezes one atlas table before any crate is created. **Fail-closed default:** zero crates exist before the atlas is frozen (B5 PM-1's signal is "> 10 crates before G-FC-0/1"). Proposed atlas below. | See below |

**Proposed atlas, consolidating X1 I-6 and X5 IC-5 with the settlements above.** These are recommendations, not settled facts:

- **Identity:** `fchem-elements`, `fchem-formula`, `fchem-graph` (absorbs `fchem-molgraph` and B3's `fchem-structure`), `fchem-polymer` (network topology included), `fchem-formulation`, `fchem-registry`.
- **History and endpoints:** `fchem-specimen` (B4: `SpecimenRef`, `ExposureHistory`, `StateCheckpoint`, `ObservationRef`) and `fchem-durability` (endpoint contracts, R-ladder adapters).
- **Claims:**
  - `fchem-claim` absorbs `fchem-provenance` and B2's `fchem-ladder` types. It owns B1's `ChemClaimOrigin` (origin), B3's `ClaimForm` (form; B2's `UseClass` maps into it) and the authority split of DR-X1-3.
  - B5's `ClaimOriginClass` is deleted (my X2 §6 item 2).
- **Data:** `fchem-packs` (absorbs `fchem-corpus`).
- **Rungs:** `fchem-gc`, `fchem-network`, `fchem-meso`, `fchem-md`.
- **Gym and runtime:**
  - `fchem-protocol`, `fchem-ir` (AST only), `fchem-gym` (absorbs `fchem-wedge`; `fchem-arena` is a module of it);
  - `fchem-thermo-bridge`, `fchem-fsim-client`, `fchem-ledger` (plus the admission verifier), `fchem-runtime`;
  - `fchem-cli`, with the MCP adapter as a separate binary.
- **Worker:** `fchem-fsim-worker` and `fchem-laws` (adapters).

Count: 25 names, against B5's own PM-1 budget of ≤ 10 created before the first gate. The atlas must therefore also name which subset exists at M0. My suggestion: elements, formula, graph, registry, claim, packs, runtime, protocol, gym and fsim-client/worker.

---

## 3. Acceptance tests carried into the plan (X4's design premises; not decidable now)

Each is a fixture that the plan must contain and that must fail closed until it passes. The owner crates use the proposed atlas.

| ID | Test | Pass condition | Owner | Source |
|---|---|---|---|---|
| A-1 | Late-ingest attack | A measurement acquired before the prediction seal but ingested after it is refused despite a valid checksum and ledger order | `fchem-gym` qualification + `fchem-ledger` verifier | DR-X4-9 |
| A-2 | Raw-colour promotion | A caller-minted `Color::Validated` is rejected at every cross-pass boundary; the xtask grep gate fails on any `Color::Validated`/`Verified` outside the admission adapter | `fchem-claim` | DR-X1-3 |
| A-3 | Hongda scope | Prony evaluation reproduces the source fit (evaluator parity). A 32–34 °C *shear* query refuses (axial fit, unknown test T and RH). | `fchem-protocol` (`oscillatory_sweep`) | DR-X4-8 |
| A-4 | Order-reversal identity | Wet→hot and hot→wet specimens under one protocol hash produce distinct readout bindings and cache keys | `fchem-specimen` | DR-X1-5, X4 premise 2 |
| A-5 | Tack acceptance | An equal-G′ pair with a different counterface or contamination returns Indeterminate or a typed refusal unless probe results exist | `fchem-durability` | DR-X4-7 |
| A-6 | End-to-end refusal | An unsupported assay or an unequal source state, traced IR → worker → reply, refuses without labelling a model trace as an observation | `fchem-ir` → `fchem-fsim-client` → worker | X4 premise 7, DR-X5-9 |
| A-7 | Power and clustering | The virtual-qualification gate fails an always-refuse model on a planted positive, and charges shared-batch variants as one cluster | `fchem-gym` | DR-X4-10 |
| A-8 | Out-of-band | The GF-1 negative control refuses through `LoweredModel::modulus_checked` | `fchem-protocol` | DR-X4-4 |
| A-9 | Chemdb purity | `fchem-packs lint` refuses a chemdb claim whose provenance resolves to a run record (I-M5) | `fchem-packs` | DR-X5-11 |
| A-10 | Singleton | `cargo metadata --locked` in the main and worker workspaces each show exactly one `asupersync` package id after every sibling bump | `xtask` | DR-X5-1 |

---

## 4. Cross-file consistency of the attacks

- **X1, X4 and X5 agree** on the lock lead, on fs-material being Cx-bearing, and on the varnish carrier (X1 and X4, independently).
- **One conflict:** fs-eproc's closure (X1 OPEN vs X5 asupersync-free). It is settled for X5 in DR-X1-7.
- **X5's commit pin** (`6383b27aa3`) predates FrankenSim's HEAD at adjudication (`f3656d0ebd`). None of X5's FrankenSim line citations that I re-opened had moved, but its "clean tree" observation is time-sensitive by nature.
- **Attacker errors found on adjudication:**
  - X5's attribution of the red GC tests to fs-matdb-store (DR-X5-10);
  - X5 calling B1's lock FACT "WRONG" (DR-X5-1);
  - X5's "breaks several times per hour" [U] (DR-X5-6);
  - X1's fs-eproc OPEN (DR-X1-7).

  None changes a disposition. I found no invented citations in X1, X4 or X5. Citations I could not reopen are marked (†X).
- **Effect on X2 (my attack on B5; adjudicated by cc_3, not here).** DR-X5-1's timing correction applies equally to my X2 §2: "stale" holds only since 2026-11-27 03:33. My X2 conclusion that fs-material is Cx-bearing is independently confirmed by X5 L-03 and by the closure parse here.

---

## 5. Bead updates applied

For each of the 15 H beads, the `state:` line was set to the adjudicated value in §0 and one `adjudication:` line was appended. The original description and the `cross_exam:` lines are otherwise preserved. The applied lines:

- `bb-9iz` downgraded: X5 UPHOLD confirmed; lift stays K-B1-1 fallback (fs-qty macro path) only.
- `bb-w2k` downgraded: supply-chain reason struck (fs-material adds no registry pkg beyond asupersync, DR-X5-2). Skew reason narrowed: real until frankensqlite 2fd94f0f7 (2026-11-27 03:33), recurs per sibling bump (DR-X5-1). Churn, COMPONENT_CONTRACT_VERSION 0 (component.rs:97), salt and unverified compile remain.
- `bb-iyg` killed: KILL (Q1) confirmed; graduation path only.
- `bb-mpy` survived: V0 += fs-vvreg/voi/eproc/package/checker/crosswalk/govern (all asupersync-free closures); preflight hashes normal-build inputs instead of clean tree (DR-X5-6); toolchain test -08-31 first (DR-X5-3).
- `bb-c8i` survived: typed trace response frame with B4 keys; fchem-laws = adapters on owner traits (3 LawNode impls only); worker drops fs-matdb-store/fsqlite (DR-X5-8..10).
- `bb-v47` killed: absence claim corrected (6 varnish packs, 293.15 K); null arm survives.
- `bb-5h8` killed: KILL as unit confirmed; annex only.
- `bb-9qn` survived: bind run receipt and checkpoint; Hongda = evaluator parity; G′ is screen-only for no-tack (DR-X4-7/8).
- `bb-olb` survived: canonical AST + bounded worker opcodes; no fs-ir (34-crate Cx+fsqlite closure) or fs-session in main graph (DR-X4-13).
- `bb-7zf` downgraded: separate magnitude gate; no StatisticalObservableWithModelEvidence mapping (claim_class.rs:94).
- `bb-e4z` downgraded: fs-voi ranks caller-supplied value/cost (lib.rs:517-547); deterministic gap ladder is the M1 default; VOI only after GATE-VOI-01.
- `bb-5uk` killed: coverage refuter only; "same lookup identity" refuter dropped (MaterialStateId.process).
- `bb-4dm` killed: doctrinal refuter (fs-matdb CONTRACT:118-124) decisive; contact example is a level-split.
- `bb-l2c` downgraded: confirmed; a scalar clock is a null inside an admitted WLF window.
- `bb-xaq` survived: AdmittedColor plan-wide, but its verifier lives in fs-ledger (L3), so FrankenChemistry needs its own verifier or stays deny-all until RECONV (DR-X1-3); R4 → fs-govern CR-07, R2 → fs-eproc (both V0-tier).
