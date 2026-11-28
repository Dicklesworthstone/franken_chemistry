# ADJ: cc_3 adjudicates X2 (cc_2's cross-examination of B5)

| Field | Value |
|---|---|
| Task | Phase 5b adjudication, pane cc_3, session `RS-20261127-how-should-frankenchemistry-be` |
| Target pair | Pass `analyses/B5_wedge_data_premortem.md` (agy_1, 463 lines) and attack `analyses/X2_cc2_on_B5.md` (cc_2, 231 lines). I read both end to end and authored neither. |
| Also read | `intake/MO-ADJ-B6-B7.md`; `intake/question_of_record.md`; `MOR_CASE.md` (A2, E036); B1 X-B1-3 and the crate map; `analyses/ADJ_cod1_X3.md` (the register only, so that rulings that touch B2 do not contradict cod_1). |
| Commits | frankensim `f3656d0ebd`. That is 6 commits past X2's `6383b27aa3`, and `git diff --stat` shows none of them touching any file cited below. asupersync `9c64d5d89`; frankensqlite `7579d6a82`. |
| Method | I re-ran every decisive premise myself, with read-only commands, a manifest-closure parser in my session scratchpad, and four public web fetches made with no project data sent. Nothing in FrankenSim or any sibling repo was written, and no cargo command was run. **[U]** marks what I did not verify. |

---

## 0. Bottom line

Of X2's eight decisive premises:

- **Six hold, and one holds with narrowing.** P1, P3, P4, P5, P6 and P8 are VERIFIED. P2 holds only for a consumer that carries the asupersync patch.
- **One fails.** PolyMetriX's Tg dataset does carry a CC-BY-4.0 licence. It is Zenodo record 15210035, and the library's own loader downloads from it.
- **X2 made a second factual error.** The "40 of 47" claim-integrity precedent exists, at FrankenSim `README.md:152`.
- **I found two target errors that X2 did not report.**
  - RadonPy `PI1070.csv` has no Tg column, which agrees with cod_1's DR-X3-04.
  - fs-material's own manifest comment, "the default build has no dependency on … fs-exec" (`Cargo.toml:43`), is true only of direct edges. It is probably the source of B5's substrate error.

**Net.** H-B5-E survives (amended) with confidence lowered from high to medium. A–D keep their verdicts. Thirteen of the 22 disputes are RESOLVED-for-attacker, two are RESOLVED-for-target, five are BOTH-NARROWED and two are OPEN. The two OPEN items both concern data that nobody has named yet: a crosslinked-PU formulation series, and the CC-BY PCM-composite coupon benchmarks.

---

## 1. Decisive premises from X2 §7, re-run

**P1. fs-material is not asupersync-free.** VERIFIED.
- `crates/fs-material/Cargo.toml:18` makes `fs-exec` optional, and `:44` adds it only through the `component` feature.
- Two non-optional edges reach asupersync anyway:
  - `:27` `fs-thermal = { path = "../fs-thermal" }`, then `crates/fs-thermal/Cargo.toml:14` `fs-exec = { path = "../fs-exec" }`, then `crates/fs-exec/Cargo.toml:25-26` `asupersync = { path = "../../../asupersync" }` under `cfg(not(target_arch = "wasm32"))`.
  - `:19` `fs-fft`, which names asupersync directly (`fs-fft/Cargo.toml:48`).
- fs-la (`:16`), fs-solver (`:14`), fs-modal (`:15`) and fs-fft (`:23`) also list fs-exec without `optional`.
- My closure parser follows `[dependencies]` plus non-wasm target dependencies and skips optional and dev entries. It finds fs-material reaching 40 internal crates plus external asupersync, i.e. 41, which matches X2. The crates that name asupersync directly are fs-exec and fs-fft. The closures for the L1 leaf contain no fs-exec and no asupersync: fs-qty (1 crate), fs-evidence (3), fs-matdb (6), fs-thermochem (7) and fs-vvreg (4).
- **New finding.** fs-material's own comment at `:43`, "Off by default; the default build has no dependency on fs-ports or fs-exec", is true only of direct edges. It is the likeliest source of B5 §3.5 FACT 1.
- **Erratum to my own X3** (§2.1 E-3). I wrote that fs-material "depends on fs-exec and fs-fft". The fs-exec edge is optional, so the conclusion that fs-material is Cx-bearing holds through fs-fft and fs-thermal, not through a direct fs-exec edge.

**P2. Dual asupersync only in the uncommitted lock.** VERIFIED as stated, then NARROWED.
- `git status --short Cargo.lock` shows ` M`.
- `git show HEAD:Cargo.lock` has one `asupersync 0.6.2` entry with no `source` line, i.e. the path package.
- The working lock has a registry `0.6.2` entry (`:117-119`) whose only dependents are 8 path packages at `fsqlite* 0.5.1`. It also has a path `0.7.0` entry (`:169-170`) with 24 dependents, including fs-exec and fs-fft.
- **Narrowing.** B1's X-B1-3 did run a fresh resolution in a scratch consumer:
  - unpatched: **two** asupersync package ids, both `0.7.0` (path and registry);
  - patched: one.
- So version skew is a stale-lock artefact, as X2 says, but a two-id hazard is real for any consumer that lacks `[patch.crates-io]` (`frankensim/Cargo.toml:200-201`). X2's line that PM-4's signal "would likely *not* fire in a fresh consumer workspace" is true only for a patched consumer.

**P3. frankensqlite requires 0.7.0.** VERIFIED.
- `frankensqlite/Cargo.toml:216` reads `asupersync = { version = "0.7.0", default-features = false }`.
- A drift tell: the comment just above (`:213-214`) still says "The engine uses Asupersync 0.6 throughout".

**P4. KILL-B5-03's threshold cannot bind.** VERIFIED, with an independent bound.
- Source line `B2_scale_ladder.md:134`: `aa-equiv-rc5.88+erfc N=32000 threads=1 … neigh_per_atom=886.0 ns_per_atom_step=28430.0`. X2 says "~720 neighbours"; the list holds 886 with skin. This does not change the conclusion.
- Recompute: 2,000 × 28.43 µs × 1.4 = 79.6 ms per step, so **2.17 ns/day at 2 fs or 1.09 ns/day at 1 fs**. That is 5.4–10.9× above 0.2 ns/day on one naive core.
- Using the 64-thread line (7.37 µs) gives 4.2–8.4 ns/day, before any parallel-efficiency loss at 2,000 atoms [U].
- **Independent bound, not relying on cc_2's own timing.** For 0.2 ns/day to bind at 1 fs, a step must cost ≥ 216 µs per atom, which is ≥ 244 ns per listed pair. A correct LJ + erfc pair loop does not run that slow [U order of magnitude].
- The raw timing still comes from the attacker's own run on a remote Threadripper. It is not independently reproduced (X3 row 19; DR-X3-18), but the conclusion does not depend on it.

**P5. MVC-0 has no crosslinked-PU formulation series.** VERIFIED.
- B5 §5.3 MVC-0 items 1–4 cover pure substances and PCMs; PolyMetriX and RadonPy homopolymers; ≥10 coupons (4 seed-v1 anchors and 6 unnamed PCM-in-polymer composites); and synthetic oracles.
- None of these varies M_c, NCO:OH index, conversion or crosslinker functionality.
- PolyMetriX labels classes per repeat unit. `Polyurethanes` has 123 entries (`docs/datasets.md:55` at `lamalab-org/PolyMetriX@main`), all linear.

**P6. NIST WebBook is SRD-copyrighted.** VERIFIED.
- The page fetched 2026-11-27 reads: "© 2026 by the U.S. Secretary of Commerce on behalf of the United States of America. All rights reserved. Copyright for NIST Standard Reference Data is governed by the Standard Reference Data Act". Its JSON-LD names it "NIST Chemistry WebBook - SRD 69".
- NIST's licensing statement (nist.gov/open/copyright-fair-use-and-licensing-statements-srd-data-software-and-technical-series-publications) says: "The Standard Reference Data Act, 15 U.S.C. § 290e, empowers the Secretary of Commerce to secure copyright on behalf of the United States in Standard Reference Data (SRD) prepared by NIST."
- The same statement gives the other side: NIST works not covered by the Act "are subject to 17 U.S.C. §105 and generally are not subject to copyright protection within the United States" and "may be subject to copyright protection in foreign countries".

**P7. No PolyMetriX dataset licence.** **WRONG.**
- The repo licence is MIT (GitHub API), and the README names no dataset licence. Up to there, X2 is right.
- But `src/polymetrix/datasets/curated_tg_dataset.py:21` reads `DEFAULT_URL = "https://zenodo.org/records/15210035/files/LAMALAB_CURATED_Tg_structured_polymerclass.csv?download=1"`.
- The Zenodo API for record 15210035 returns:
  - title "Curated Glass Transition Temperature for Polymers";
  - `license: cc-by-4.0`, open access, published 2025-04-14, DOI `10.5281/zenodo.15210035`;
  - one file, 5,296,460 B, `md5:833ca70192089b0613b3292394b91c57`.
- The 22 per-class counts on the datasets page sum to exactly 7,367.
- B5's "CC-BY-4.0 (dataset)" FACT is therefore correct. X2 checked the README and docs but not the loader.

**P8. 44 crate names across B1–B5.** VERIFIED.
- `cat B[1-5]_*.md | grep -o '`fchem-[a-z0-9-]*`' | sort -u` gives 45 tokens: 44 names plus the bare `` `fchem-` `` prefix.
- Per pass: B1 24, B2 11, B3 8, B4 0, B5 7. Adding the X files gives 48.
- B1's crate map alone has 18 `fchem-*` rows.

## 2. Further checks that decide disputes

- **A-21 / PM-2 precedent.** `grep 47 docs/CLAIM_INTEGRITY.md` hits only bead id `frankensim-0547u` (`:74`, `:245`). But `frankensim/README.md:152` reads "one full sweep (40 of 47 defects closed)". B5's locator is wrong and its paraphrase is loose. X2's claim that there is "no local hit" is also wrong: its search covered `docs/` and `.beads/` but not the README.
- **A-10.** `grep -c -i 'supercool\|shell\|leak' composite.rs` returns 0. Lines `:3-7` state local thermal equilibrium, retained original masses, additive volume and enthalpy. B5's three exclusions therefore follow from that text, but they are not quotes from it.
- **E-07.** `docs/MATURITY_LEVELS.md:55-62` defines L3 as an e2e lane, real types across a crate boundary, and a typed failure, with no skill criterion. `:105-110` says staleness "is reported, never fatal". B5 §6.2 adds both a null-beating condition and a fatal 30-day freshness window to L3.
- **E-09.** `fs-thermal/src/enthalpy/conduction.rs:1-10` provides "State-dependent spatial conduction on the existing enthalpy timeline": finite-volume links with contact resistance and surface reservoirs at a prescribed face temperature. `composite.rs:9-10` registers `PcmComposite` on that timeline.
- **E-10 / A2.** `MOR_CASE.md:269-270`, A2: "Pure-Rust classical molecular dynamics and semi-empirical electronic structure can reach useful throughput on **the reference hardware**". X-B2-1 ran on a rch Threadripper worker, as a nonbonded proxy only.
- **RadonPy (A-24).**
  - The repo licence is BSD-3-Clause (GitHub API; README `:202-204`).
  - `data/PI1070.csv` (1,598,888 B, branch `develop`) has a **157-column header with no Tg column**. It does include density, Cp, Cv, thermal_conductivity, bulk_modulus and self-diffusion.
  - B5 §5.2 and §5.3 item 2 list Tg among PI1070's roles. **WRONG**, and in agreement with DR-X3-04.
  - B5's "Zenodo/paper tables CC-BY" was not found [U].
- **MR47.** `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1461` reads "Do not claim service-life prediction from a constitutive formula or one accelerated test." VERIFIED.
- **Coating adapter (A-13).** `coating.rs:1` reads "Source-bound, isotropic viscoelastic films on layered structures." VERIFIED.
- **EV table (E-06).** At p_lab = 0, EV(E) = 7.5 − 1.5 × 0.5 = 6.75. EV(D) ties when V_OD(D) = 6.75 + 1.5 × 1.0 = 8.25, against an elicited 5.5. VERIFIED.
- **B5's own Tg error range.** B5 `:106` gives "~30–50 K global RMSE" for group contribution, and `:462` marks it [U]. G-FC-1's "MAE ≤ 35 K global" sits inside that range.
- **PU slice (B5 MVC-0 item 2).**
  - PolyMetriX class counts: Polyurethanes 123, Polyesters 660, Polycarbonates 160, Polyethers 1, Polyoxides 1,748 (`docs/datasets.md`). The four classes B5 names total 944, and a 15% sealed holdout of that is ≈142.
  - "≥150 held-out" is reachable only if "held-out" includes the validation split, or if Polyoxides count as polyethers.

---

## 3. Dispute register

| DR id | Topic | Positions | Decisive premise | Status and settlement | Plan effect |
|---|---|---|---|---|---|
| DR-X2-01 | Substrate: is fs-material asupersync-free? | B5 §3.5 FACT 1, §6.3 M0, PM-4 countermeasure / X2 §1 A-01, §2, §3 E-01 | P1: the `:27` and `:19` non-optional edges reach fs-exec and asupersync. The closure is 40 crates plus asupersync. The `:43` comment covers direct edges only. | **RESOLVED-for-attacker.** Only the L1 leaf (fs-qty, fs-evidence, fs-matdb, fs-thermochem, fs-vvreg) is asupersync-free. | Wedge 1A consumes the leaf by pinned path. `PcmComposite`, `visco`, `thermovisco` and fs-thermal go through B1's adjudicated posture, i.e. the worker, consistent with DR-X3-07. GATE-B5-SUBSTRATE times the fs-material closure in a patched scratch consumer. KILL-B5-01's lift-plus-out-of-process fallback becomes the default route for continuum physics, not an emergency fallback. |
| DR-X2-02 | Dual asupersync and the PM-4 signal | B5 §3.5, §7 PM-4 / X2 A-03, §2, §5 PM-4 | P2 and P3. HEAD lock: one path 0.6.2. Working lock: registry 0.6.2 ← 8 path fsqlite crates, path 0.7.0 ← 24 crates. B1 X-B1-3: unpatched gives 2 ids (both 0.7.0), patched gives 1. | **BOTH-NARROWED.** Attacker: the 0.6.2 + 0.7.0 skew is a stale working-tree lock. Target, in substance: a dual-id hazard exists for any unpatched consumer. | PM-4's signal becomes "more than one `asupersync` package id in the FrankenChemistry lock". The consumer workspace carries `[patch.crates-io]` as `frankensim/Cargo.toml:200-201` does. B1's single-id CI check is mandatory from commit 1. Record the stale `frankensqlite/Cargo.toml:213-214` comment as an upstream note. |
| DR-X2-03 | G-FC-1 measures proxies | B5 §5.3 MVC-0, §6.3 G-FC-1 / X2 §3 E-02 | P5. PU class = 123 linear repeat units. MAE ≤ 35 K lies inside B5's own [U] 30–50 K range (`:106`). | **BOTH-NARROWED.** Attacker: no gate touches a network variable, and the Tg bar is a correctness bar, not evidence of added value. Target: G-FC-1's coupon design loop and F-E2 (±25% on PCM-composite thermal benchmarks) do exercise Flagship A's cooling half through the real handoff. | Relabel G-FC-1's claim as "tooling and PCM thermal handoff proven". Keep its Tg and PCM metrics as correctness gates. Define the ≥150 PU-family slice by PolyMetriX class labels, and state whether "held-out" includes validation (944 × 0.15 ≈ 142). Any network-level value claim waits for DR-X2-04. |
| DR-X2-04 | A measured crosslinked-PU formulation series | X2 E-02, §4 row C, §6 item 6 / B5 §5.3 (MVC-2 contingent on OPEN-B5-LAB); B2 K1 at M9 | No cheap check can show whether an admissible open series exists. MVC-0 and MVC-1 name none (P5). | **OPEN.** Cheapest decisive test: a two-engineer-day curation search by M2 for ≥8-member series that vary index, polyol M_n or crosslinker functionality, with DSC Tg and DMA rubbery plateau in CC-BY or T-FACTS-admissible tables. Report the series found and their licences. | **Fail-closed default:** network rungs carry no value claim. The OPEN-B5-LAB decision for this one series moves from M6 to M3. If no series exists by M6, B2's K1 is unmeasured and therefore counts as killed under E036 (`MOR_CASE.md:105`). The plan must not let K1 pass silently. The comparison protocol follows DR-X3-11, with no universal n. |
| DR-X2-05 | MD throughput and accuracy kill (KILL-B5-03, BET-B5-4) | B5 §6.4, §3.5 Amendment A1 / X2 §3 E-03 | P4: 1.09–2.17 ns/day on one naive core. Binding needs ≥ 244 ns per listed pair. | **RESOLVED-for-attacker.** The throughput arm cannot fire on a correct implementation. The density arm mostly tests force-field and implementation correctness, so it can fire only on a bug. | Delete the 0.2 ns/day arm. Move the ±5–10% liquid-density check into B6's verification gauntlet as a correctness gate. Admit MD per slot, as DR-X3-08 settles, never through a throughput floor. |
| DR-X2-06 | MD pilot in M1 versus B2's R3 calendar | B5 §3.5 A1, §6.3 M1 / X2 §3 E-10; B2 R3 M6–M15; DR-X3-08 | `MOR_CASE.md:269-270` (A2 is stated "on the reference hardware"); X-B2-1 is a Threadripper nonbonded proxy. | **BOTH-NARROWED.** Attacker: a pilot whose job is throughput adds nothing at this decision margin. Target: A2 is not retired as written, because it names different hardware, covers only a proxy kernel, and leaves the semi-empirical half untouched. | M0–M2: re-run the X-B2-1 kernel on the owner's M5 Ultra and retain a receipt, a few hours' work, which retires A2's throughput half. Keep only a W7-class TraPPE-UA liquid pilot, as DR-X3-08 does. No OPLS/GAFF plus PME oligomer pilot as an M1 hero deliverable. The semi-empirical half of A2 stays OPEN off the critical path. |
| DR-X2-07 | Virtual DMA/WLF protocol has no anchor | B5 §6.3 M1, §5.3 item 3 / X2 §3 E-04 | 0 storage-modulus and 0 WLF PU packs (X3 row 1). `hongda-pu65` validity rows show `source_test_temperature_known 0`. | **RESOLVED-for-attacker.** | Keep the protocol in Wedge 1A. It is verified by MVC-0 item 4's Generalized Maxwell harmonic and WLF oracle, and it exercises the consumer the coating coupon needs. Its outputs are capped at ordinal or no-useful-bound until an in-family measured master curve exists. Per DR-X3-13, it never gives a binary modulus-based tack verdict. |
| DR-X2-08 | Coating screen gate is trivially satisfiable (G-FC-2 item 2) | B5 §6.3 G-FC-2, §6.4 BET-B5-5, §5.3 MVC-1 / X2 §3 E-05 | B5's own BET-B5-5 names the rule "never use ester polyols in humid environments". MVC-1's pairs are cross-class, so that rule decides every one. | **RESOLVED-for-attacker.** | Add a rule-of-thumb null (Null-R) to Null-0/1/2. Score G-FC-2 item 2 only on pairs the rule cannot decide: same linkage class with different M_c, index, catalyst residue or plasticizer M_w. BET-B5-5's falsifier becomes part of the gate. |
| DR-X2-09 | GB-B5-01 EV table as evidence | B5 §4 / X2 §3 E-06 | The scores are elicited (B5 §4: "scores 0–10 elicited from §3 evidence"). D ties E when V_OD(D) = 8.25. | **RESOLVED-for-attacker.** | Present the table as judgment with a one-line sensitivity check. Never cite it as evidence for H-B5-E. |
| DR-X2-10 | Maturity vocabulary (`L3IntegratedRanked`, "L3-RANK", "L4-COUPON") | B5 §6.2, §6.1 `fchem-wedge` / X2 §3 E-07 | `MATURITY_LEVELS.md:55-62` has no skill criterion for L3. `:105-110` says staleness is "reported, never fatal". | **RESOLVED-for-attacker.** B5 says it inherits the levels "verbatim", but it changes two rules. | Keep L1–L5 verbatim. Carry rank skill as a claim attribute. A stricter FrankenChemistry freshness rule may exist, but it is named as program policy, not as a maturity level. Drop "L3-RANK" and "L4-COUPON" from user-facing text. |
| DR-X2-11 | `ClaimOriginClass` versus other vocabularies | B5 §6.1 `fchem-provenance`, PM-2 countermeasure / X2 §6 item 2 | It fuses origin (measured or computed) with form (screen or ranking) in one enum. | **RESOLVED-for-attacker** in direction. The shape of the one shared vocabulary is settled in DR-X3-09 and in cc_2's X4/X5 rulings, not here. | Do not adopt `ClaimOriginClass`. Keep B5's two invariants: `ComputedScreen` and `MechanismRanking` never reach Validated, and a positive use requires a governed receipt (DR-X3-05). Carry both inside `fchem-claim`. |
| DR-X2-12 | T-OPEN admits "NIST-Public" | B5 §5.1 `LicenseTier::OpenRedistributable` / X2 §3 E-08 | P6: the SRD Act (15 U.S.C. § 290e), the WebBook footer, and "SRD 69" in the page metadata. | **RESOLVED-for-attacker.** B5's dataset row already routes WebBook and ThermoML to T-FACTS or T-QUARANTINE (OPEN-B5-LIC-1), so MVC-0 is unaffected. | Rewrite the T-OPEN entry as "NIST works outside the SRD Act, 17 U.S.C. § 105, US jurisdiction recorded", because NIST notes possible foreign copyright. Every SRD source goes to T-FACTS or T-QUARANTINE by rule, not case by case. The 3 SRM-certificate packs X2 found stay as they are. |
| DR-X2-13 | PolyMetriX dataset licence | B5 §5.2 row 1 (FACT: CC-BY-4.0) / X2 A-23, E-08 | P7: loader `:21` points to Zenodo 15210035, licensed `cc-by-4.0`, `md5:833ca701…b91c57`. | **RESOLVED-for-target.** | Keep PolyMetriX in T-OPEN. Pin DOI `10.5281/zenodo.15210035` and the md5 in the MVC-0 manifest, and attribute per CC-BY-4.0. Record that its labels are linear repeat units (DR-X2-03). Not checked: whether its upstream literature sources impose further terms [U]. |
| DR-X2-14 | RadonPy PI1070 licence and content | B5 §5.2 row 2, §5.3 item 2 / X2 A-24 | BSD-3-Clause repo; `data/PI1070.csv` in the repo; a 157-column header with no Tg. | **BOTH-NARROWED, plus a target error X2 missed.** The licence is adequately evidenced at repo level. "CC-BY tables" is unverified. The Tg role is **WRONG** (agrees with DR-X3-04). | Use PI1070 as T-OPEN under BSD-3, pinned to a commit and tagged `Computed-MD`, for ρ, Cp and k cross-checks only. Remove Tg from its role. Add a counsel note [U] on a data file distributed under a code licence. |
| DR-X2-15 | Gym-internal 1-D enthalpy conduction solver | B5 §3.5 FACT 1 implication, §6.3 M1 / X2 §3 E-09 | `fs-thermal/src/enthalpy/conduction.rs:1-10`; `composite.rs:9-10`; fs-thermal is in fs-material's mandatory closure (`:27`) and is itself Cx-bearing (`fs-thermal/Cargo.toml:14`). | **RESOLVED-for-attacker.** B5's reason for a private solver, avoiding fs-conduction's asupersync, falls away because fs-thermal arrives with fs-material anyway. | Use fs-thermal's enthalpy conduction through the same posture as DR-X2-01. Keep MVC-0 item 4's analytic Stefan and contact-temperature oracles as tests of it. Write no new solver. |
| DR-X2-16 | H-B5-C kill and the coating-network-coupon amendment | B5 §1, §3.3, §6.3 M2 / X2 §4 row C, A-13 | MR47 at `:1461` (verified). `coating.rs:1` is a generic film adapter, so kill ground (1) is overstated. Grounds (2) and (3) bind only the multi-year-durability version. | **BOTH-NARROWED.** The kill of coating-first is upheld. A no-aging coating network coupon is admitted as a *candidate* for M3–M6, conditional on DR-X2-04. | If a series is sourced by M3, add the coupon to Wedge 1A. It shares the DSC and DMA protocols. Its outputs are an ordinal Tg and plateau ranking, plus a sol-fraction screen, with no modulus-threshold tack verdict (DR-X3-13). Without a series it stays in M6–M12 as B5 has it. This is not a resurrection of H-B5-C. |
| DR-X2-17 | The 6+ CC-BY PCM-composite coupon benchmarks | B5 §5.2 "PMC/Zenodo" row, §5.3 item 3, F-E2 / X2 §4 row C (asymmetry), §8 | B5 names no DOI. I read both rows; neither cites a study. | **OPEN.** Cheapest decisive test: name six DOIs with CC-BY tables of DSC plus contact-cooling or effusivity data for paraffin-in-polymer composites (1–2 days). | **Fail-closed default:** F-E2 is unscored, and G-FC-1's thermal half rests only on synthetic oracles and seed-v1 anchors. PM-3's own signal (< 5 coupon benchmarks by M4) is the tripwire and must be tracked from M0. |
| DR-X2-18 | H-B5-E verdict and confidence | B5 §1, §3.5 (SURVIVE amended, high) / X2 §0, §7 (AMEND, medium) | DR-X2-01, -03, -05 and -08 each remove a stated support. X2's failed attacks still hold: MR47 typing, the metrology wall, and split versus full flagship. | **RESOLVED-for-attacker.** Survived (amended), confidence **medium**. | The shape stays: split horizon, licence firewall, an L3 ceiling without metrology. The amendments in DR-X2-01 to -17 are the plan text. |
| DR-X2-19 | PM-1 signal and the number of crate names | B5 §7 PM-1 / X2 §5 PM-1 | P8: 44 names, but PM-1 counts crates *created* before the round trip, and none exist. B1's map alone has 18 rows. | **BOTH-NARROWED.** The signal does not "already fire". It *would* fire if B1's full map were built before G-FC-1. | Adopt one map (B1's names, per DR-X3-14) and an explicit M0–M6 creation list of ≤ 10 crates, or restate PM-1's threshold against that list. |
| DR-X2-20 | PM-2 precedent ("40 of 47") | B5 §7 PM-2 (cites `CLAIM_INTEGRITY.md:7-15`) / X2 A-21, §5 PM-2 | `frankensim/README.md:152`: "one full sweep (40 of 47 defects closed)". | **RESOLVED-for-target** on substance. B5's locator is wrong. X2's "no local hit" was a search-scope error. | Fix the citation to `README.md:152` and the paraphrase to "47 defects found in one sweep, 40 closed". PM-2 keeps its rank. |
| DR-X2-21 | Missing pre-mortem cause: proxy-gate transfer failure | B5 §7, §6.4 BET-B5-1 / X2 §5 | Follows from DR-X2-03. BET-B5-1's falsifier measures transfer of machinery, not of prediction. | **RESOLVED-for-attacker.** | Add it as PM-6, or merge it into PM-1. Signal: at M4, zero formulation-level (crosslinked-PU or foam) measured pairs in MVC-0. Countermeasure: DR-X2-04. |
| DR-X2-22 | Locator hygiene (A-10, A-12, §3.1 FACT labels on [U] literature) | B5 §3.2, §3.1 / X2 §1 A-10, A-12, label hygiene | `composite.rs` has 0 hits for the three words. The thermovisco quote is at `:20-21`. B5 `:462` itself marks the 30–50 K range [U]. | **RESOLVED-for-attacker** on attribution and labels. B5's content is a faithful inference from `composite.rs:3-7`. | Cite the PcmComposite exclusions as inferences from LTE and mass retention. Fix the line numbers. Relabel the §3.1 literature ranges and the §5.1 legal conclusions as [U] or counsel opinions. |

**Undisputed; both sides agree and I re-checked the decisive fact:**

| Hypothesis | Bead | Verdict upheld |
|---|---|---|
| H-B5-A | `bb-roe` | KILL → Null-0 |
| H-B5-B | `bb-xok` | DOWNGRADE |
| H-B5-D | `bb-f3y` | DOWNGRADE |

Also upheld without dispute:
- **The T-FACTS ≤ 32 cap.** It is compatible with the existing corpus, although it rests on policy, not on a cited law.
- **MR47 typing of every coating output.**
- **The metrology wall** (`fs-vvreg` cap; `acquisition-log-v1.tsv`). No L4 from open data alone by M12.

---

## 4. Bead updates

`state:` is set to the adjudicated value and an `adjudication:` line is appended. Only bb-zvu changes confidence.

| Bead | state | confidence | adjudication line (abridged) |
|---|---|---|---|
| `bb-roe` H-B5-A | killed | high (unchanged) | Upheld: kill, kept as Null-0; add Null-R (DR-X2-08). |
| `bb-xok` H-B5-B | downgraded | high (unchanged) | Upheld. The PcmComposite exclusions are inferences, not quotes (DR-X2-22). |
| `bb-x82` H-B5-C | killed | high (unchanged) | Kill upheld for coating-first. A no-aging network coupon is admitted conditionally (DR-X2-16, -04). |
| `bb-f3y` H-B5-D | downgraded | high (unchanged) | Upheld. PolyMetriX CC-BY-4.0 is confirmed (Zenodo 15210035); PI1070 has no Tg (DR-X2-13, -14). |
| `bb-zvu` H-B5-E | survived | **medium** (was high) | Survives amended: L1-leaf-only substrate, worker route for fs-material and fs-thermal, MD kill replaced, Null-R added, two data OPENs (DR-X2-01 to -18). |

## 5. Handback to synthesis (plan text that follows from the register)

1. **Substrate.** Consume the asupersync-free L1 leaf by pinned path. All fs-material and fs-thermal physics goes through B1's worker. The consumer carries the asupersync patch, and CI enforces a single package id (DR-X2-01, -02, -15).
2. **Wedge 1A claim scope.** It proves tooling and the PCM thermal handoff. It makes no network-level value claim until DR-X2-04 resolves (DR-X2-03, -07).
3. **Two data tasks in M0–M2, each with a fail-closed default:**
   - the crosslinked-PU series (DR-X2-04);
   - six named CC-BY PCM-composite coupon DOIs (DR-X2-17).

   OPEN-B5-LAB is decided by M3 for the PU series.
4. **MD.**
   - Retire A2's throughput half with an M5 Ultra timing receipt.
   - Build only a W7-class liquid pilot early.
   - The density check is a B6 gauntlet gate.
   - Delete the 0.2 ns/day kill (DR-X2-05, -06).
5. **Gates.**
   - Add Null-R to the coating screen and score only on rule-undecidable pairs (DR-X2-08).
   - Present the EV table as judgment (DR-X2-09).
   - Use the maturity levels verbatim (DR-X2-10).
6. **Licences.**
   - SRD is excluded from T-OPEN by rule (DR-X2-12).
   - PolyMetriX is pinned by DOI and md5 (DR-X2-13).
   - PI1070 is used for ρ, Cp and k under BSD-3, with no Tg role (DR-X2-14).
7. **Pre-mortem.**
   - Add PM-6, proxy transfer (DR-X2-21).
   - Fix the PM-2 locator (DR-X2-20).
   - Change PM-4's signal to package ids (DR-X2-02).
   - Cap M0–M6 crate creation at ≤ 10 from one map (DR-X2-19).

## 6. Not checked

- **A fresh Cargo resolution.** I relied on B1's X-B1-3 scratch execution and did not run one myself.
- **Upstream licence terms.** I did not check the terms of PolyMetriX's upstream literature sources, or whether the ThermoML or TRC archives are themselves SRD.
- **The CC-BY claim for RadonPy's paper and Zenodo tables.**
- **The MD timings on the reference hardware.** No benchmark has been run on the M5 Ultra, so DR-X2-06's receipt is still to be produced.
- **Whether any open crosslinked-PU series or CC-BY PCM-composite coupon set exists.** These are DR-X2-04 and -17, and are OPEN by design.
