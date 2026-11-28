# X2 — cc_2 cross-examines B5 (wedge, data, build order, kill criteria, pre-mortem)

| Field | Value |
|---|---|
| Pass | **X2** (pane cc_2), Phase 5 cross-examination, session `RS-20261127-how-should-frankenchemistry-be` |
| Target | `analyses/B5_wedge_data_premortem.md` (pane agy_1), read end to end (463 lines) |
| Also read | `intake/MO-X-cross-exam.md`, `intake/question_of_record.md`, `MOR_CASE.md`. Read for consistency only: B1 (crate map, `ChemClaimOrigin`), B2 (my own pass), B3 (`ClaimForm`), B4 (claim projection) |
| Commits | frankensim `6383b27aa3` (HEAD unchanged since B5; `git rev-list --count HEAD` = 20,951); asupersync `f7ef0be32`; frankensqlite workspace manifest read at its current checkout |
| Operators | † Theory-Kill on every SURVIVE; ✂ Exclusion-Test on the KILLs; ⊘ Level-Split on claim and maturity types |
| Labels | **VERIFIED** / **WRONG** / **UNVERIFIABLE** for locators. **[U]** marks a claim not checked here. Every command below was run read-only. Nothing in FrankenSim or a sibling repo was written. No cargo command was run inside FrankenSim, which would rewrite its lock. |

---

## 0. Bottom line

B5's split-horizon wedge (H-B5-E) **survives in shape but not in its stated substrate premise or its gates**. Five findings matter:

1. **B5's central substrate FACT is wrong for the crate Wedge 1A actually consumes.** `fs-material`'s default build is *not* asupersync-free. It reaches `fs-exec`, and through it asupersync, via the non-optional `fs-thermal`, `fs-la`, `fs-solver`, `fs-modal` and `fs-fft` (§2, A-01). `PcmComposite` itself implements `fs_thermal`'s `ThermalLaw` (`fs-material/src/phase/composite.rs:669`). B1 already found the fs-fft route. B5 contradicts B1. The asupersync-free set is the L1 leaf only: fs-qty, fs-evidence, fs-matdb, fs-thermochem, fs-vvreg.
2. **The "double-linked asupersync" hazard B5 leans on (PM-4, §3.5) is a stale, uncommitted working-tree lock.** The committed `Cargo.lock` has one asupersync. The working lock's registry 0.6.2 is pulled only by path-`fsqlite` 0.5.1 entries, but frankensqlite's manifest now requires `asupersync = "0.7.0"`. So the MOR lead is right as far as it can be traced without re-resolving (§2).
3. **Wedge 1A's exit gate G-FC-1 measures proxies that can all pass while flagship value stays zero.** The proxies are linear-homopolymer Tg (PolyMetriX), n-alkane PCM ranking, and alkane MD density. Both flagships' matrices are *crosslinked PU networks*, whose Tg and modulus are set by M_c, index and conversion. MVC-0 contains none of these (§3, E-02).
4. **Two kill criteria cannot fire on a correct implementation.** KILL-B5-03's and BET-B5-4's 0.2 ns/day threshold at 2,000 atoms sits about 5–11× *below* what a naive std-only single-core Rust kernel measured on 2026-11-27 already achieves (§3, E-03). The coating gate's ≥80% pairwise accuracy on ester-vs-ether/carbonate pairs is met by a one-line textbook rule (§3, E-05). Under E036, a kill criterion that cannot fire should be treated as missing.
5. **The licence firewall puts "NIST-Public" in T-OPEN, but the NIST WebBook is copyrighted under the Standard Reference Data Act.** Its page says: "© 2026 by the U.S. Secretary of Commerce … All rights reserved", and "Copyright for NIST Standard Reference Data is governed by the Standard Reference Data Act" (webbook.nist.gov/chemistry, fetched 2026-11-27). The PolyMetriX "CC-BY-4.0 dataset" licence that MVC-0 is anchored on was **not found** (§3, E-08).

The three KILL/DOWNGRADE verdicts (A, B, D) stand. C's kill stands for the version B5 tested, but that version is the hardest reading of Flagship B. A narrow, no-aging **coating network coupon** (Tg, rubbery plateau, Dahlquist margin) was never considered. It deserves entry into Wedge 1A as an amendment, not a resurrection (§4).

---

## 1. Locator audit (24 FACT claims sampled, load-bearing first)

| # | B5 claim (section) | Check run | Result |
|---|---|---|---|
| A-01 | `fs-material` default build is zero-asupersync; `fs-exec` is optional (`fs-material/Cargo.toml:16,38`) (§3.5 FACT 1, PM-4, §6.3) | Parsed `[dependencies]` closure; read `fs-thermal`, `fs-la`, `fs-solver`, `fs-modal`, `fs-fft` and `fs-exec` manifests | **WRONG.** The direct edge is optional (`fs-material/Cargo.toml:18`, feature `component` at `:44`). But `fs-thermal = { path = "../fs-thermal" }` (`:27`) is non-optional, and fs-thermal, fs-la, fs-solver, fs-modal and fs-fft each list `fs-exec` non-optionally. `fs-exec/Cargo.toml:25-26`: `[target.'cfg(not(target_arch = "wasm32"))'.dependencies] asupersync = { path = "../../../asupersync" }`. The non-optional closure has 41 crates and includes asupersync via fs-ad → fs-la → fs-exec. The cited lines are also off (`:16` and `:38` are not the `fs-exec` or `[features]` lines). |
| A-02 | fs-qty, fs-evidence, fs-matdb, fs-thermochem, fs-vvreg depend only on intra-repo leaf crates (§3.5) | Same closure parse | **VERIFIED.** The closures are {fs-blake3}; {fs-blake3, fs-obs, fs-qty}; 6 crates; 7 crates; 4 crates. None contains fs-exec, fsqlite or asupersync. |
| A-03 | Double-linked asupersync 0.6.2 + 0.7.0 is a current hazard (§3.5, PM-4) | `git -C frankensim status --short Cargo.lock` → ` M Cargo.lock`; `git show HEAD:Cargo.lock` | **WRONG as a statement about committed state.** The committed lock has one `asupersync` 0.6.2, a path package with no `source`. Only the uncommitted working lock (+285/−89) has 0.6.2 (registry) *and* 0.7.0 (path). §2 covers the rest. |
| A-04 | 873 seed-v1 manifests, 118 kitchen-v1 (§3.1) | `glob` count | **VERIFIED** (873 / 118). MOR_CASE E013's 874 counts directories via `find`; there are 873 directories today. |
| A-05 | 6,397 uncertainty rows, 179 stated (2.80%), across 35 packs (§3.1) | Python scan of all seed-v1 TSVs | **VERIFIED** exactly. |
| A-06 | 461 facts-only, 103 published-facts and 2 CC BY-NC-ND manifests (§3.5, §5.1) | Licence-field tally | **VERIFIED**: 461 `Attributed-Numerical-Facts-Only-No-Source-Document-License`, 103 `Published-Scientific-Facts-Attribution-Retained`, NC-ND = `yilmaz-2026-a2017-seiken-llc-ra{005,3}-wetting`. |
| A-07 | Tg packs: 2 (borosilicate glass, Loctite EA9466); latent heat: 5 metals + 2 solders; compression set: 7 datasheet packs (§3.1) | My B2 census X-B2-2, same packs | **VERIFIED.** |
| A-08 | `seed-v1/README.md:659-662`: compression set "discrete observations, not a recovery differential equation …" | `sed -n 659,662p` | **VERIFIED** verbatim. |
| A-09 | `PcmComposite` in `composite.rs:1-718`, implements `fs_thermal::enthalpy::ThermalLaw` | `wc -l`; grep | **VERIFIED**: 718 lines, `pub struct PcmComposite<'a>` at `:101`, `impl ThermalLaw for PcmComposite<'_>` at `:669`. |
| A-10 | `PcmComposite` explicitly assumes "no supercooling hysteresis, no microcapsule shell resistance, no leakage" (`composite.rs:3-18`) | `sed -n 1,18p`; `grep -n 'supercool\|shell\|leak'` | **WRONG (embellished).** The header states local thermal equilibrium, original masses, additive volume and enthalpy, no reaction or mixing heat, and free expansion. The words supercooling, shell and leak do not occur in the file. B5's inference is reasonable, but it is not what the source says. |
| A-11 | `crystallization.rs:6-16` refuses supercooled extrapolation; Nakamura kinetics | `sed -n 6,16p`; grep | **VERIFIED**: "No supercooled branch, phase datum, melting point or density is extrapolated" (`:9`); Nakamura rates at `:18`. |
| A-12 | `thermovisco.rs:14-16` "No glass-transition plateau …"; `thermovisco.rs:41-47` strain ≤ 0.05 | `sed`; grep | **WRONG lines, right content.** The quote is at `:20-21`; the 0.05 bound is at `:51` and `:115-116`. |
| A-13 | `coating.rs` is 184 lines, keyed to six varnish parameters | `wc -l`; grep | **VERIFIED** (184 lines; `varnish_{e0,einf,alpha,beta,tau}` + density). The module doc itself reads "Source-bound, isotropic viscoelastic films on layered structures" (`:1`). It is a generic film adapter with varnish-named pack keys, not violin-only physics. This weakens kill ground (1) of H-B5-C (§4). |
| A-14 | `capability-maturity.json:22-29`: `thermal.conduction-solve` demoted L3 → L2 on 2026-11-24; 0/27 at L3+ | `sed`; Counter | **VERIFIED** (17 L2, 10 L1; the demotion text cites "over 13k subsequent commits"). |
| A-15 | `acquisition-log-v1.tsv`: 8 candidates, 5 rejected, all 3 admitted capped at Estimated | `awk` on decision and reason | **VERIFIED**: 3 admit, 5 reject. Each admitted reason states "unavailable so authority remains Estimated", or that raw histories and calibration certificates are unavailable. |
| A-16 | `moonshot-portfolio.json:31-36`: 514 tagged, 487 open | `sed -n 31,36p` | **VERIFIED** (514 / 5 active / 487 open backlog / 22 closed). |
| A-17 | 4,513 beads (1,919 closed, 1,164 open, 1,186 deferred) | Status tally of `.beads/issues.jsonl` | **VERIFIED with drift**: 4,516 today (1,921 / 1,163 / 1,186 + 162 in progress, 51 blocked, 33 tombstones). |
| A-18 | `xtask/src/matdb_pack.rs:1221-1254` requires `redistribution permitted`; `fs-matdb/src/lib.rs:738-762` checks non-blank source and licence | `sed` + grep | **VERIFIED** (`redistribution_refused`; `MissingSource` / `MissingLicense` at `:751-756`). No SPDX parsing is visible in either range, which supports B5's "no licence taxonomy". |
| A-19 | `fs-vvreg/CONTRACT.md:161-197`: 15 mandatory fields, cap demotes to Estimated; `PartitionLedger` / `ModelTaint` / `validate_model` | grep | **VERIFIED** ("Fifteen top-level fields are mandatory"; the cap-to-Estimated language; `PartitionLedger` at `:176`, `ModelTaint` at `:204`, `validate_model` at `:209`). |
| A-20 | `fs-porous` implements Gordon–Taylor (`CONTRACT.md:43,130`) | grep | **VERIFIED**: `fs-porous/src/kinetics.rs:901 pub fn gordon_taylor_tg_k`. Scope is crust glass transition with water, wet basis (food), so it is a usable precedent, not a polymer consumer. |
| A-21 | `docs/CLAIM_INTEGRITY.md:7-15` "40 of 47 defects in first sweep" (PM-2); `:19-42` severity:default-path | `sed`; `grep -n '47'` over the doc; grep of docs and `.beads/issues.jsonl` for "40 of 47" / "40/47" | **WRONG.** No "47" appears anywhere in the doc, and no local hit exists for the phrase. `severity:default-path` exists, but at `:168-178`, not `:19-42`. |
| A-22 | `frankensim/LICENSE` is MIT with an OpenAI/Anthropic rider | `head`; grep | **VERIFIED** (`:1`, `:12`, `:18`). |
| A-23 | PolyMetriX: 7,367 experimental Tg, **CC-BY-4.0 (dataset)**, MIT (code) (§5.2) | Web fetch of github.com/lamalab-org/PolyMetriX and its docs | **Partly UNVERIFIABLE.** The repo licence is MIT (VERIFIED). **No separate dataset licence was found** in the README or docs, and no Zenodo or HF record is linked. 7,367 is the *sum of 22 per-class polymer counts* on the datasets page; that total is not stated. B5 labelled the CC-BY-4.0 claim FACT. |
| A-24 | RadonPy PI1070: BSD-3 repo; "Zenodo/paper tables CC-BY" | Web fetch of github.com/RadonPy/RadonPy | **Partly VERIFIED.** README: "Released under the BSD-3 license". PI1070.csv is hosted in the repo at `data/PI1070.csv` (develop branch). No separate CC-BY statement was found. |

Also checked: `MATERIAL_DATA_EXPANSION_PLAN.md:325` heading "Define completeness by the calculation" (**VERIFIED**); `:109` "after a 13m41s build" (**VERIFIED**); `MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1461` MR47 sentence (**VERIFIED**); the `hongda-pu65` Hyperfoam disclaimer (**VERIFIED**); `rch status` percentages (**UNVERIFIABLE**: volatile; my own read the same day gave 15% build success).

**Label hygiene.** In §3.1, B5 labels the literature ranges "~30–50 K global RMSE" and the RadonPy/PolyMetriX accuracy as `FACT` "from literature summaries". Its own legend makes those **[U]**. In §5.1, legal conclusions ("legally fatal", "US Feist facts-only") are stated without [U]. They are opinions for counsel, which B5's own OPEN-B5-RIDER and OPEN-B5-LIC-1 acknowledge.

---

## 2. The MOR lead (step 6), re-verified rather than assumed

- **FACT** (`git -C frankensim status --short Cargo.lock` → ` M Cargo.lock`; last commit touching it `d2a4438708` on 2026-11-22). The working lock is modified and uncommitted.
- **FACT** (`git show HEAD:Cargo.lock`). The committed lock has a single `name = "asupersync" version = "0.6.2"` with no `source` line, i.e. the path package.
- **FACT** (working lock). It has `asupersync 0.6.2` (registry) and `0.7.0` (path). The *only* dependents of 0.6.2 are `fsqlite`, `fsqlite-core`, `-mvcc`, `-pager`, `-types`, `-vdbe`, `-vfs` and `-wal`, all version 0.5.1, all **path** packages.
- **FACT**. FrankenSim consumes fsqlite by path (`crates/fs-matdb-store/Cargo.toml:17,22`, `crates/fs-ledger/Cargo.toml:19-23` → `../../../frankensqlite/crates/fsqlite`). The frankensqlite workspace now declares `asupersync = { version = "0.7.0", default-features = false }` (`frankensqlite/Cargo.toml:216`). FrankenSim patches `asupersync` to the 0.7.0 path (`frankensim/Cargo.toml` `[patch.crates-io]`).
- **DERIVATION, not executed.** A fresh resolution should unify on a single asupersync 0.7.0 path package, because the 0.6.2 edge is a lock recorded against an older frankensqlite manifest. I did not run `cargo update` or `cargo tree`, because either would rewrite FrankenSim's lock (read-only rule). Confirmation belongs in a FrankenChemistry-owned scratch workspace that path-depends on the crates.
- **FACT**. The asupersync-free claim holds for fs-qty, fs-evidence, fs-matdb, fs-thermochem and fs-vvreg (A-02), but **not** for fs-material (A-01).

**Consequence for B5.** PM-4's earliest signal ("`cargo tree` shows 2 asupersync versions") would likely *not* fire in a fresh consumer workspace, so it is a weak early-warning signal. But the real coupling B5 tried to avoid is present in every consumer of `PcmComposite`, `visco` and `thermovisco`: a Cx-bearing `fs-exec` executor plus the pinned nightly (E012). Wedge 1A therefore cannot "build immediately against the asupersync-free L1/L3 core". It needs one of three postures, which is a decision for B1:
- a pinned single-asupersync path consumption of fs-material, which is H-B1-B/D territory;
- lifting the specific laws, which is expensive because `PcmComposite` borrows fs-thermal's `ThermalLaw` and phase-curve types;
- B1's process airlock (H-B1-E).

---

## 3. Attacks on the SURVIVE verdict (H-B5-E) and its design elements

### E-01 Zero-asupersync substrate for Wedge 1A — **attack succeeds (premise WRONG)**
- **Evidence.** A-01 and §2.
- **Effect.** GATE-B5-SUBSTRATE as written ("time a clean isolated check of fs-qty + … + fs-material (default features)") will build asupersync and fs-exec, so it tests the wrong premise. KILL-B5-01's fallback ("lift the zero-asupersync L1 types + out-of-process frankensim CLI bridge") survives and becomes the *primary* route to fs-material physics, unless B1's reconvergence gate admits a single-Cx path dependency.
- **What the plan should do.** Restate the asupersync-free set as the L1 leaf only. Route `PcmComposite`, `visco` and `thermovisco` through B1's posture decision. Make GATE-B5-SUBSTRATE measure the fs-material closure explicitly (41 non-optional crates, by my parse) with a fresh lock in a scratch consumer workspace.

### E-02 G-FC-1 measures linear-homopolymer and pure-PCM proxies — **attack succeeds (hidden assumption)**
- **Hidden assumption.** Rank skill on PolyMetriX linear-homopolymer Tg and n-alkane T_m/ΔH_f transfers to the flagship decision variables.
- **Why it is false for the matrices.** Both flagship matrices are crosslinked PU networks. Their Tg and rubbery modulus move with crosslink density, conversion (DiBenedetto-type) and NCO:OH index [U]. A homopolymer dataset carries none of these variables. My B2 §2.6 derivation shows the coating's tack margin is set by network strand density: 4.2 MPa affine plateau at M_c = 2 kg/mol versus the 0.1 MPa Dahlquist threshold, i.e. a 14–42× strand-loss margin. No MVC-0 entry tests that.
- **Gate looseness.** G-FC-1's own Tg threshold (MAE ≤ 35 K global) sits inside B5's own [U] literature range for standard group contribution (30–50 K RMSE, §3.1). Passing it shows that a known method was implemented, not that FrankenChemistry adds value.
- **Unverified slice.** The "≥150 held-out polyurethane/polyester/polyether/polycarbonate structures" slice is asserted without evidence (**[U]**).
- **Effect.** This is exactly PM-1's failure signature, green gates without a flagship journey, built into the plan's first gate.
- **What the plan should do.** Add to G-FC-1 a **formulation-level gate**: a crosslinked-PU coupon series of ≥8 formulations varying index, polyol M_n and crosslinker functionality, with measured DSC Tg and DMA plateau, ranked better than Null-0. This is the same series B2's K1 requires at M9. B5's corpus plan has **no source for it before MVC-2**, the contingent lab spend. So either OPEN-B5-LAB is decided by M3 for this series, or the claim is reduced to "Wedge 1A proves tooling, not flagship value".

### E-03 MD kill thresholds — **attack succeeds (falsifiers cannot fire)**
- **Measured.** B2 X-B2-1, 2026-11-27, rch worker AMD Threadripper PRO 5975WX, std-only Rust: all-atom-equivalent kernel (~720 neighbours in a 1.2 nm-equivalent cutoff, LJ + erfc Coulomb) at **28.4 µs/atom-step on one core, including the serial list build**, with NVE drift 1.6×10⁻⁵ relative over 1,000 steps.
- **DERIVATION** for a 2,000-atom box (cost per atom is unchanged at fixed density):
  - 2,000 × 28.4 µs × 1.4 (PME, bonded and constraints [U]) ≈ 80 ms/step;
  - that is 1.1×10⁶ steps/day, so **≈2.2 ns/day at 2 fs, or ≈1.1 ns/day at 1 fs, on one naive core**.
- **Effect.** KILL-B5-03 and BET-B5-4 kill below 0.2 ns/day. That is 5–11× below an unoptimized single core, and roughly 100× below the 32-core box. The density arm (±5% vs NIST) is mostly a force-field property; TraPPE- and OPLS-class sets are reported within a few percent [U]. Neither arm can fire on a correct implementation, so E036's "unmeasured kill criteria count as killed" applies in spirit.
- **What the plan should do.** Tie the MD kill to the workload that justifies MD. B2's β3/K2 does this: ≥20 ns/day at 30k atoms all-atom on the reference box by M12, and MD anchored-delta Tg must beat GC on ≥6 held-out pairs. Move the MD micro-rung's *admission* (not just its existence) behind that rung admission gate.

### E-04 Virtual Linear DMA/WLF protocol has no validation anchor in MVC-0 — **attack succeeds**
- **Evidence.** The corpus has 0 storage-modulus packs and 0 WLF packs. The 2 Prony packs carry unknown test temperature and moisture (`hongda-pu65` validity rows `source_test_temperature_known 0`; B2 X-B2-2).
- **Effect.** G-FC-1 scores Tg, PCM and MD density, but not DMA. Wedge 1A would ship a protocol whose E′(1 Hz, T_skin) output has no measured comparator. That invites the laundering PM-2 warns about.
- **What the plan should do.** Label the DMA protocol's outputs Prior / `NoUsefulBound` (B3 `ClaimForm`) until an in-family master curve exists. Alternatively, drop it from Wedge 1A's hero set.

### E-05 Coating mechanism-screen gate (G-FC-2 item 2) — **attack succeeds (trivially satisfiable)**
- **Evidence.** "≥80% pairwise ordinal accuracy on ester-vs-ether/carbonate hydrolysis" is met by the rule "ester is worse" (E041 [U]). B5's own BET-B5-5 names this risk, but the gate omits a rule comparator.
- **What the plan should do.** Add Null-R (rule of thumb) to Null-0/1/2 and require the screen to beat it on pairs the rule *cannot* decide: same linkage class with different M_c or index, catalyst residue, or plasticizer M_w.

### E-06 EV table "H-B5-E dominates for all p_lab" — **attack succeeds (circular)**
- **Evidence.** V and T scores are elicited by the author (§4: "scores 0–10 elicited from §3 evidence"). Dominance follows from the chosen numbers. No sensitivity analysis over λ or the scores is given.
- **What the plan should do.** Present it as judgment, not evidence, and add a one-line sensitivity check. For example, at p_lab = 0, EV(E) = 7.5 − 1.5 × 0.5 = 6.75. H-B5-D ties if its V(OpenData) is 8.25 rather than 5.5, with T unchanged. The ranking hangs on a 2.75-point elicited gap that no measurement anchors.

### E-07 `MaturityLevel::L3IntegratedRanked` and "L3-RANK / L4-COUPON" — **attack succeeds (level-split)**
- **Evidence.** `docs/MATURITY_LEVELS.md` defines L3 as integration: e2e lane, real types across a crate boundary, typed failure. Model-skill ranking is not part of L3. B5 says it "inherits L1–L5 verbatim" but redefines L3 to include "beating Null-0/1/2".
- **Effect.** Mixing workflow maturity with predictive skill is the category error FrankenSim keeps separate: capabilities are not claims.
- **What the plan should do.** Keep L1–L5 verbatim. Carry rank skill as a claim attribute: B3's `ClaimForm::Ordinal` with flip probabilities, or B2's `RankValidity`. Drop the "L3-RANK" and "L4-COUPON" labels from user-facing text.

### E-08 Licence firewall — **partial success**
- **NIST.** T-OPEN's allowlist includes "US-Gov-Public-Domain (… NIST-Public …)". The NIST WebBook states "© 2026 by the U.S. Secretary of Commerce … All rights reserved" and "Copyright for NIST Standard Reference Data is governed by the Standard Reference Data Act" (fetched 2026-11-27). NIST SRD is therefore **not** 17 U.S.C. §105 public domain.
  - B5's dataset row does route WebBook and ThermoML through T-FACTS / T-QUARANTINE (OPEN-B5-LIC-1), so the concrete MVC-0 plan is safe. The *tier definition* is not.
  - The 55 seed-v1 `NIST-Public-Information-Attribution-Requested` packs: a grep for webbook, SRD or "standard reference" in their manifests hits only 3, all SRM certificates (`glass-soda-lime-srm-1826b-nist`, `nist-srm-2728-…`, `nist-srm-1720-…`). No WebBook bulk was found in the corpus today.
- **PolyMetriX.** The CC-BY-4.0 dataset licence was not found (A-23). MVC-0's primary Tg corpus may be MIT-by-repo or unlicensed. That is admissible either way only after OPEN-B5-LIC-2-style pinning, and B5 marks it closed.
- **Failed attack.** I tested whether the T-FACTS cap (≤32 claims per source) conflicts with FrankenSim's existing facts-only corpus. It does not, materially: only 1 of 468 facts-only packs exceeds 32 scalar/knot rows (`steico-lvl-x-39mm-design-guide-2026`, 35). The cap is a policy knob with no cited legal basis, but it is compatible.
- **What the plan should do.** Make the T-OPEN allowlist exclude NIST SRD explicitly (SRD → T-FACTS or T-QUARANTINE). Move PolyMetriX into OPEN-B5-LIC-2 until a dataset licence is pinned by hash.

### E-09 A gym-internal "1D transient enthalpy-conduction coupon solver" — **attack succeeds (duplication, loss #4)**
- **Evidence.** `PcmComposite` already registers on fs-thermal's enthalpy timeline ("This law can be registered directly on the thermal timeline or its implicit residual through `ThermalLaw`", `composite.rs:9-10`). Consuming `PcmComposite` brings fs-thermal along anyway (A-01).
- **Effect.** A second conduction solver duplicates FrankenSim capability for no substrate gain.
- **What the plan should do.** Consume fs-thermal's enthalpy solver alongside `PcmComposite`, or route both through B1's worker. Do not write a solver.

### E-10 MD in M2–M6 versus B2's R3 at M6–M15 — **conflict, adjudicate**
- **Evidence.** B5 puts a ≤2,000-atom MD pilot in Wedge 1A to retire MOR_CASE A2 early. B2 places MD after R1/R2, behind a per-slot admission gate.
- **Assessment.** B2's X-B2-1 has already retired A2 at the throughput level (see E-03). A pilot whose purpose was to measure throughput is therefore largely redundant. What A2 still lacks is *accuracy on a slot that matters*, which needs the PU series of E-02.
- **What the plan should do.** Drop the M1 MD pilot as a throughput test. Keep a small TraPPE-UA alkane rung only if it serves the PCM–matrix compatibility slot (B2 W1/W7).

### Failed attacks (the verdict holds on these points)
- **MR47 compliance.** Every B5 coating output is typed `MechanismRanking` / `ComputedScreen`, with planted "5-year" queries refused (G-FC-2 item 2). The MR47 text is VERIFIED (A-21 context, `:1461`). No laundering path found.
- **Metrology wall.** The `L3`-only-without-raw-metrology ceiling matches `fs-vvreg` law exactly (A-15, A-19). The attack fails; B5 is right that open data alone does not reach L4 by M12.
- **Split versus full flagship.** No counter-example found. FrankenSim has no cellular, compression-set or tack law (B2 X-B2-3), so full-A-first carries the breadth risk B5 states.

---

## 4. KILL and DOWNGRADE verdicts re-checked (✂)

| H | B5 verdict | Re-check | Disposition |
|---|---|---|---|
| H-B5-A data-only | KILL → Null-0 | Same census as B2 X-B2-2; falsifier half (1) reproduces. Half (2), that bottom-up beats lookup, is asserted from [U] literature and remains untested, so the KILL rests on coverage alone. That is sufficient, because lookup cannot evaluate an unmade formulation. | **UPHOLD** |
| H-B5-B full foam first | DOWNGRADE | No cellular, compression-set or cell-gas law exists (A-08, B2 X-B2-3); `PcmComposite` is LTE-only (A-09, A-10). | **UPHOLD** |
| H-B5-C full coating first | KILL | Ground (1) is overstated: `coating.rs` is a generic film adapter (A-13), and the decisive coating meso physics (network ν_e, w_sol, plateau, Dahlquist margin) is closed-form and needs neither `coating.rs` nor aging. Grounds (2) MR47 and (3) no aging/tack datasets hold **for the multi-year-durability version only**. Ground (3) is applied asymmetrically: absence was asserted for coatings by "open-literature search", while B5 *assumes the presence* of "6+ CC-BY-4.0 … paraffin-in-polymer/PU composite" touch/DSC benchmarks for Wedge 1A without naming one (**[U]**). | **UPHOLD for the version tested; AMEND H-B5-E** to admit a no-aging *coating network coupon* (Tg, plateau, sol fraction, Dahlquist margin as Rank) into Wedge 1A or M3–M6. It shares the DSC and DMA protocols, tests the GeneralizedMaxwell plateau consumer, and supplies the formulation-level gate E-02 requires. Not a resurrection of "coating first". |
| H-B5-D informatics first | DOWNGRADE | The L3-stall base rate (A-14, A-16) and "completeness by the calculation" (VERIFIED `:325`) reproduce. | **UPHOLD** |

---

## 5. Pre-mortem audit

- **PM-1 (breadth death).** Its earliest signal ("> 10 crates created before G-FC-0/G-FC-1") **already fires on the union of the Phase-3 designs**. The five passes together name **44 distinct `fchem-*` crates**: `grep -o '\`fchem-[a-z0-9-]*\`' analyses/B{1..5}*.md | sort -u | wc -l` → 44 (B5 alone names 7). The plan must pick one crate map before M0. Otherwise the signal is meaningless, or the program starts in failure state.
- **PM-4 (substrate quicksand).** Its likelihood is supported partly by the stale-lock dual asupersync (§2), which is weak. The real drivers are the Cx-bearing fs-exec under fs-material and the nightly pin. Keep the rank, but correct the mechanism text and its signal: "cargo tree shows 2 versions" becomes "fs-material closure requires fs-exec / nightly in the consumer workspace".
- **PM-2 (laundering).** Its precedent citation is WRONG (A-21: the "40 of 47" quote was not found). The cause stands on MR47 and on the 97.2% unstated uncertainty (A-05).
- **Missing cause (should displace or merge with PM-5): proxy-gate transfer failure.** All Wedge 1A gates pass on homopolymer and pure-PCM proxies. M6–M12 then finds that network and cellular rungs needed for both flagships were never validated, so nothing transfers (E-02). **Earliest signal:** at M4, zero formulation-level (crosslinked-PU or foam) measured pairs exist in MVC-0. BET-B5-1 tests "transfer > 50% of machinery", which measures code reuse, not predictive transfer.
- **Owner-expectation risk.** E002 asks for a complete bottom-up system. B5's Attack 2 covers L4 expectations but not the "where is the molecular simulation" question. This is minor and covered by OPEN-B5-LAB-style owner decisions.

---

## 6. Integration incompatibilities with the other passes and FrankenSim code

1. **Substrate premise.** B5 §3.5 says fs-material is asupersync-free. B1 (`B1_substrate_and_consumption.md:52`) and this audit (A-01) say it is not. *Resolve with B1's version.*
2. **Four claim vocabularies** for the same concept:
   - B1 `ChemClaimOrigin {Computed, Calibrated, Measured}` (`B1:423-427`);
   - B2 `UseClass {Rank, Prior, AnchoredDelta, Absolute}`;
   - B3 `ClaimForm {Absolute, AnchoredContrast, Ordinal, MechanismDiscrimination, NoUsefulBound}` (`B3:330-336`);
   - B5 `ClaimOriginClass {MeasuredCertified, MeasuredEstimated, ComputedCalibrated, ComputedScreen, MechanismRanking, NoClaim}`.

   B5 fuses *origin* (measured or computed) with *form* (screen or ranking) in one enum. B1 owns origin and B3 owns form; B2's `UseClass` maps onto B3's `ClaimForm`. *Adopt B1 origin × B3 form; delete `ClaimOriginClass`; map B2 `UseClass` into `ClaimForm`.*
3. **Maturity.** B5's `L3IntegratedRanked` / `L4-COUPON` conflict with `docs/MATURITY_LEVELS.md` (E-07).
4. **Crate names for one function**:
   - molecular graph: B5 `fchem-mol`, B1 `fchem-molgraph`, B2 `fchem-graph`, B3 `fchem-structure`;
   - packs: B5 `fchem-corpus` / `fchem-corpus-pack`, B1 `fchem-packs`;
   - gym harness: B5 `fchem-wedge`, B1 and B3 `fchem-gym` (+ B3 `fchem-arena`);
   - MD: B5 `fchem-md`, B1 `fchem-rung-md` + `fchem-rung-ff`, B2 `fchem-md`;
   - claims and ledger: B5 `fchem-provenance` + `fchem-claims.json`, B1 `fchem-claim` + `fchem-ledger`.
5. **Order.** MD sits at M2–M6 in B5 and M6–M15 in B2 (E-10). Network/meso rungs are absent from Wedge 1A in B5 and sit at M3–M7 in B2 (E-02). The coating network enters at M6–M12 in B5 and at M3–M7 in B2.
6. **Corpus.** B2's K1 (M9) needs a ≥8-member measured PU series; B5's MVC-0 and MVC-1 contain none (only MVC-2, contingent on lab spend). There is no data path for B2's central kill test.
7. **Duplicate solver.** The B5 gym-internal 1-D enthalpy solver duplicates fs-thermal, which `PcmComposite` already requires (E-09).
8. **DMA anchor.** B3's protocol scoring requires a measured anchor for `AnchoredContrast`. B5's Virtual DMA has none (E-04), so it can only emit `NoUsefulBound` or Prior under B3's own types.

---

## 7. Disposition table

| ID | Target verdict | Disposition | Decisive evidence | What the plan should do |
|---|---|---|---|---|
| H-B5-A (`bb-roe`) | KILL → Null-0 | **UPHOLD** | A-05, A-07; lookup cannot evaluate unmade candidates | Keep Null-0; add Null-R (rule of thumb) |
| H-B5-B (`bb-xok`) | DOWNGRADE | **UPHOLD** | No cellular, compression-set or cell-gas law; `PcmComposite` LTE-only (A-09, A-10) | As B5 |
| H-B5-C (`bb-x82`) | KILL | **UPHOLD (version tested)**, with an amendment to E | A-13: `coating.rs` is generic; network physics is closed-form; MR47 binds only the durability claim | Admit a no-aging coating network coupon as a Rank output in Wedge 1A or M3–M6 |
| H-B5-D (`bb-f3y`) | DOWNGRADE | **UPHOLD** | A-14, A-16; `:325` completeness by calculation | As B5 |
| H-B5-E (`bb-zvu`) | SURVIVE (amended) | **AMEND (downgrade confidence high → medium)** | A-01 / E-01 substrate premise wrong; E-02 proxy gates; E-03 vacuous MD kill; E-05 trivial coating gate | Re-found on the L1-leaf-only substrate + B1 posture; add the formulation-level PU gate; replace the MD kills with workload-tied gates; add Null-R |
| GATE-B5-SUBSTRATE / KILL-B5-01 | Adopted | **AMEND** | A-01, §2 | Measure the fs-material closure explicitly with a fresh lock in a scratch consumer; the lift/worker fallback becomes primary unless B1's reconvergence admits single-Cx |
| G-FC-1 | Adopted | **AMEND** | E-02, E-04 | Add a ≥8 crosslinked-PU coupon ranking gate; demote DMA output to Prior until anchored |
| KILL-B5-03 / BET-B5-4 | Adopted | **KILL as written; replace** | E-03: 0.2 ns/day is 5–11× below a measured naive single core | Use B2 β3/K2 (≥20 ns/day @30k atoms by M12; MD-delta beats GC on ≥6 pairs) |
| G-FC-2 item 2 | Adopted | **AMEND** | E-05 | Require beating Null-R on rule-undecidable pairs |
| LicenseTier T-OPEN | Adopted | **AMEND** | E-08: WebBook SRD copyright; PolyMetriX dataset licence not found | Exclude NIST SRD from T-OPEN; move PolyMetriX to the pinned-licence OPEN |
| `MaturityLevel` / L3-RANK / L4-COUPON | Adopted | **KILL (level-split)** | E-07 | Keep L1–L5 verbatim; rank skill as a claim attribute (B3 `Ordinal`) |
| `ClaimOriginClass` | Adopted | **KILL (merge)** | §6 item 2 | B1 origin × B3 form |
| Gym 1-D enthalpy solver | Adopted | **KILL (duplication)** | E-09 | Consume fs-thermal via the B1 posture |
| M1 MD pilot | Adopted | **DOWNGRADE** | E-10, E-03 | Keep only a TraPPE-UA compatibility rung if it serves a slot |
| EV table GB-B5-01 | Evidence for E | **DOWNGRADE to judgment** | E-06 | Add sensitivity; do not cite as evidence |
| Pre-mortem PM-1 to PM-5 | — | **AMEND** | §5 | Add proxy-transfer failure; fix the PM-2 citation and the PM-4 mechanism; pick one crate map before M0 |

### Decisive premises the adjudicator must check (one cheap check each)

1. **fs-material is not asupersync-free.** Read the dependency sections of `crates/fs-material/Cargo.toml` (`fs-thermal` non-optional, `:27`), `crates/fs-thermal/Cargo.toml` (`fs-exec`) and `crates/fs-exec/Cargo.toml:25-26` (`asupersync` path).
2. **The dual asupersync exists only in the uncommitted lock.** `git -C ~/projects/frankensim status --short Cargo.lock` (` M`), then `git show HEAD:Cargo.lock | grep -A1 'name = "asupersync"'` (one entry).
3. **frankensqlite now requires 0.7.0.** `grep -n asupersync ~/projects/frankensqlite/Cargo.toml` (`:216`, `version = "0.7.0"`).
4. **The KILL-B5-03 threshold is non-binding.** Recompute from B2's X-B2-1 line `aa-equiv-rc5.88+erfc N=32000 threads=1 … ns_per_atom_step=28430.0`: 2000 × 28.43 µs × 1.4 ≈ 80 ms/step ⇒ ≈2.2 ns/day at 2 fs, which is above 0.2.
5. **MVC-0 has no crosslinked-PU formulation series.** Read B5 §5.3 MVC-0 items 1–4 (homopolymer, PCM, 10 coupons from seed-v1 and [U] literature).
6. **NIST WebBook is SRD-copyrighted.** Open https://webbook.nist.gov/chemistry/ and read the footer copyright line.
7. **No PolyMetriX dataset licence.** Open https://github.com/lamalab-org/PolyMetriX: LICENSE is MIT; look for any dataset-specific licence statement.
8. **44 crate names across B1–B5.** `cat analyses/B[1-5]_*.md | grep -o '\`fchem-[a-z0-9-]*\`' | sort -u | wc -l`.

---

## 8. What I could not check

- A fresh Cargo resolution of FrankenSim or of a consumer workspace. Running one inside FrankenSim would rewrite its lock; a scratch consumer workspace was out of time scope.
- Licences of the "CC-BY-4.0 PMC/Zenodo" PCM-composite, hydrolysis and compression-set studies B5 plans to curate (none were named).
- ThermoML publisher terms, and the SRD Act page itself (only the WebBook footer was fetched).
- PolyMetriX's npj paper or any Zenodo deposit that might carry a dataset licence. The README and docs had none.
- Whether ≥150 PU/polyester/polyether/polycarbonate structures exist in PolyMetriX.
