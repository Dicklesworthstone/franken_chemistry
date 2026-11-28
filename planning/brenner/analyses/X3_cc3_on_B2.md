# X3: cc_3 cross-examines B2 (scale ladder)

| Field | Value |
|---|---|
| Pass | X3, pane cc_3 (attacker). Target: `analyses/B2_scale_ladder.md` (413 lines; read end to end) |
| Also read | `intake/question_of_record.md`, `MOR_CASE.md`, `intake/MO-X-cross-exam.md`. For integration only: B1 crate map and verdicts, B4 keys and admission sections, B5 wedge rows, B3 (my own pass) |
| Commits | frankensim `6383b27aa3`; frankenscipy `67351c891`; frankentorch `ad57e72b`. These match B2's header |
| Method | I reproduced every number below or traced it to source. **[U]** marks literature I could not verify locally. **DERIVATION** marks my own arithmetic, with its inputs stated. No builds were run. |

## 1. Locator audit (22 claims sampled; load-bearing ones first)

| # | B2 claim (location) | Check performed | Result |
|---|---|---|---|
| 1 | X-B2-2 census table (§2.1): Tg 2, storage/loss modulus 0, latent 7, compression set 7, prony 2, WLF 0, tack/hydrolysis/solubility parameter/crosslink/gel/effusivity/permeability 0, diffusiv 18 | Re-ran B2's exact command in bash from `frankensim/data/matdb`. Repeated over all directory depths, because `*/*/manifest.tsv` misses kitchen-v1, whose packs sit at depth 3 (`kitchen-v1/foods/beef-brisket-flat/manifest.tsv`) | **VERIFIED**. Every count reproduces, including at full depth. Caveats: "No DMA data anywhere" is too strong. `string-nylon-woodhouse-lynch-aird-2019` carries `young_modulus_storage_intercept` (1–10 kHz) and `vocalfold-felid-rheometry` carries `shear_storage_modulus_*` (Pa) under non-matching key names. Kitchen constitutive cards carry Darcy `permeability_k`. None of these bears on a flagship |
| 2 | Latent heat only for metals and solders; no paraffin or PCM | `rg -i paraffin` in matdb | **VERIFIED**. The hits are rosin and oil-interface notes; there is no PCM pack |
| 3 | `hongda-pu65` Prony pack has unstated uncertainty and test temperature flagged unknown | `properties.tsv:6,20`: `validity … source_test_temperature_known 0 0 1` | **VERIFIED** |
| 4 | `visco/temperature.rs:30-50`: WLF `{c1, c2_k}`, Arrhenius `{activation_energy_j_mol}`, declared calibration band | sed 28–52 | **VERIFIED** (enum at 32–45, band struct at 47–52) |
| 5 | `thermovisco.rs:1-21, 91`: "no glass-transition plateau … calibration … inferred" | sed | **VERIFIED** (lines 20–21; `ThermoMaxwell` at 90–91) |
| 6 | `coating.rs:1-8`; `phase.rs:1-11`; `phase/composite.rs:1-12`; `phase/crystallization.rs:1-8`; `healing.rs:1-14` | sed | **VERIFIED**. All quotes match |
| 7 | `visco.rs:276, 391, 805` (FractionalZener, GeneralizedMaxwell, LoweredModel); `:25` `FS-MAT-VISCO-OUT-OF-BAND` | sed | **VERIFIED** |
| 8 | Absent consumers: only Flory–Rehner at `fs-porous/src/solver1d.rs:2068`; nothing for Gibson/Ashby/cellular solid or Dahlquist/tack | `rg -i 'flory\|stockmayer\|gel point\|crosslink density\|rubber elasticity\|phantom network\|affine network\|macosko'` and the two other patterns over `crates/**/*.rs` | **VERIFIED**. One hit, then zero, then zero |
| 9 | `fs-evidence/src/color.rs:209-239` supports "a computed slot is `Estimated` by construction and can never become `Validated` without an in-regime measurement" (§0); `color.rs:217-224` is "fs-evidence's regime-bound path" (§5.2 inv. 1) | sed 196–239; `fs-evidence/CONTRACT.md:1152-1165` | **WRONG in implication.** Lines 209–239 define a plain `pub enum Color` whose `Validated { regime, dataset: String }` variant has public fields. The contract says: "`Color` is a DECLARATION: publicly constructible, structurally validated, never authority. `AdmittedColor` is the opaque positive-evidence handle … single constructor `AdmittedColor::from_receipt`" (`CONTRACT.md:1154-1156`; struct at `src/admitted.rs:221`). The contract also says "promotion awaits a typed, independently checkable anchored-source receipt" (`CONTRACT.md:466-467`). So fs-evidence does not stop a provider from writing `Validated` into a `Color` field. B2's no-laundering invariant must be enforced by FrankenChemistry |
| 10 | `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:1707`: calibration data not reused as validation evidence | sed 1700–1712 | **VERIFIED**. The scope is narrower than cited: the sentence sits in the reactive-flow "Tier 3" ladder about a calibrated Wiebe lane. B2 generalizes it as a principle, which is fine if labelled |
| 11 | `fs-evidence/src/lib.rs:181-196` (NumericalKind weakest-wins); `:705-708` (explicit +∞ discrepancy band) | sed | **VERIFIED** |
| 12 | `discrepancy.rs:1-11, 331, 386` (out-of-domain refusal); `:13-16, 645` (ModelBracket) | sed | **VERIFIED** (struct `DiscrepancyModel` 331, `fit` 386, `ModelBracket` 645) |
| 13 | `claim_class.rs:1` "Closed E09"; `:18-19` LongHorizonMeanLoad | sed; my B3 read | **VERIFIED**. The doc reads "a long-horizon mean load or other statistical observable", so MD ensemble averages fit |
| 14 | `MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1431-1445`: MR46 at [F] | sed | **VERIFIED** |
| 15 | `moonshot-portfolio.json` `status_quo_cap: 5`, line 10; K4 "each [M] lane enters [its] cap of 5" | sed; parsed `inventory_snapshot` | **Number VERIFIED; application WRONG.** The file is FrankenSim's own governance (read-only to this program), and its snapshot shows `"active": 5`, so it is already at the cap. FrankenChemistry lanes cannot enter it without displacing FrankenSim's work. They need a FrankenChemistry portfolio |
| 16 | `frankenscipy/README.md:95-103`: `eigh`, `eig`, fft, spatial, special | sed; grep line 95 | **VERIFIED** |
| 17 | `ft-autograd/src/lib.rs:754, 1619` (`create_graph`) | sed | **VERIFIED** (`with_create_graph`; "tape-building backward enabling create_graph") |
| 18 | Owner hardware: Apple M5 Ultra, 36 cores (12 + 24), 256 GiB | `sysctl -n machdep.cpu.brand_string hw.ncpu hw.perflevel0.physicalcpu hw.perflevel1.physicalcpu hw.memsize` | **VERIFIED** (memory 274877906944 B) |
| 19 | X-B2-1 timings: 1891.7 / 807.9 / 28430.0 / 7372.1 ns per atom-step on a Threadripper PRO 5975WX | Source lives in cc_2's session scratchpad and ran on a remote rch worker | **UNVERIFIABLE** (not re-run). Derived arithmetic **VERIFIED**: 28.43 × 0.770 = 21.9 µs; 7.372 × 0.116 = 0.855 µs; speedup 25.6×; 0.86 × 1.4 × 1.1 = 1.32 µs; 39 ms/step; 4.4 ns/day at 2 fs |
| 20 | W4–W6 shortfalls (3.2×10⁶, 2.6×10¹¹, 2×10¹⁴) and the cooling-rate gap (2.4×10¹⁰, 10.4 decades, ΔT ≈ 76 K) | Recomputed | **VERIFIED as arithmetic**. The 76 K uses universal WLF constants across 10.4 of a maximum 17.44 decades, deep in the poorly constrained part of the law. B2 itself says reported offsets are smaller [U]. The conclusion (absolute MD Tg is NoClaim) does not depend on the exact figure |
| 21 | §2.5: 5.4×, 28.5×, 154× rate error for 1, 2, 3 kcal/mol at 300 K | Recomputed: exp(δ/0.596) | **VERIFIED** (5.35, 28.7, 153.5) |
| 22 | §2.6 network numbers: ν = 550 mol/m³, E_affine 4.2 MPa, E_phantom 1.4 MPa, 14–42× loss to reach 0.1 MPa | Recomputed | **VERIFIED as arithmetic. The threshold premise is fragile** (§2.3 below) |

Tally: 18 VERIFIED (3 with scope caveats), 2 WRONG (rows 9 and 15), 1 UNVERIFIABLE (row 19), 1 verified with a fragile premise (row 22). B2's citations are accurate as locations. The two defects are in what B2 infers from them.

## 2. Attacks on surviving verdicts and design elements

### 2.1 H-B2-E (middle-out slot ladder, SURVIVE amended): survives, but untested and with four defects

**Falsifier status.** B2's own falsifier is "meso rungs change no ranking vs R∅ on held-out measured pairs". It has not been attempted, and it cannot be with local data. The census (row 1) shows no PU modulus or Tg series, and B2 says so (§3 item 5). The only test run, X-B2-3, is a feasibility census of consumer slots, not a value test. The verdict therefore rests on plausibility, not on a survived kill attempt. **Disposition: AMEND, with confidence lowered to low-medium until K1 runs.**

**Defect E-1: the colour field (from row 9).** `SlotClaim.color: fs_evidence::Color` is a publicly constructible declaration. Invariant 1 ("`color = Estimated` at construction") is a constructor convention that nothing enforces. A provider bug, or a deserialized SlotClaim, can carry `Validated`. K3 would then catch it only after the fact. The fix:

- SlotClaim stores no `Color`.
- A sealed function in B1's `fchem-claim` derives the colour from `(provider kind, CalibrationReceipt)`.
- Any `Validated` goes through `AdmittedColor::from_receipt`.

B1 has the same exposure: its `fchem-claim` row cites `color.rs:226-234` for "always Estimated". So does my own B3 `ObservationRecord`. This is a cross-pass amendment, not a B2-only flaw.

**Defect E-2: the subject key ignores history.** `SlotClaim.subject: CandidateId` is "content hash of B4's candidate representation". But B2's own R1b slots are functions of state: conversion p, scission p_s, plasticizer content after loss. B4's surviving H-B4-D makes specimen history and state checkpoints part of identity. B4's falsifier is "two materially distinct admitted histories collide in a claim/cache key". A formulation-level key fails it: one formulation at p = 0.95 versus p = 0.85, or before and after damp heat, gets one `subject`. **Amend:** `subject` must be B4's state-qualified key (SpecimenRef or StateCheckpoint) whenever the slot depends on route or exposure. A formulation-level key is allowed only for state-independent slots (R0 identity, GC sums).

**Defect E-3: the handoff crosses a process boundary B2 does not price.** FACT:

- `fs-material` depends on `fs-exec` and `fs-fft` (`crates/fs-material/Cargo.toml` `[dependencies]`).
- Both declare `asupersync = { path = "../../../asupersync" }` (`crates/fs-exec/Cargo.toml:26`, `crates/fs-fft/Cargo.toml:48`).
- So every consuming law in B2's table §2.2 (visco, temperature shift, thermovisco, coating, phase, composite, crystallization, healing) is Cx-bearing.

B1's surviving posture (H-B1-D/E) keeps Cx-bearing L3 off the main graph and evaluates fs-material laws in `fchem-fsim-worker`, a separate workspace reached over a pipe.

Consequences for B2:

- (a) `fchem-meso`'s tack predicate "evaluated through `GeneralizedMaxwell` + `TemperatureShift`" cannot be a main-graph call. It must either be batched to the worker or re-implemented as data-level closed forms. The second option duplicates fs-material, which is MOR loss item 4.
- (b) B2's "µs per candidate" screening holds for R1, but not for any R2 slot that needs a fs-material evaluation per candidate, unless calls are batched.
- (c) `SlotSpec.consumer: LawRef` must be a data identity (law id string or constitutive-v1 model id), never an fs-material type.

**Amend:** declare per R2 adapter whether it is main-graph closed-form or worker-evaluated, and charge IPC cost in `estimate_cost`.

**Defect E-4: "computed SlotClaims never enter the matdb corpus" (inv. 1) conflicts with B1.** B1's net answer is "Computed values are exported only as observation-free claims". B1's worker consumes FSMATPK packs. A computed Prony spectrum for a candidate must reach the worker as a matdb-format pack, so it does enter a matdb-format corpus. **Amend:** computed SlotClaims may be serialized as observation-free packs in a FrankenChemistry-owned, separately sealed corpus. They are never merged into FrankenSim's `seed-v1` or `kitchen-v1`. fs-matdb already bars observation-free claims from `Validated` (`fs-matdb/CONTRACT.md:122-124`).

### 2.2 R3 MD retained "for four named slots" (part of H-B2-B's verdict): AMEND

The kill of atoms-first is sound (§3). The retained MD slot list does not follow from B2's own numbers.

- **W2 (Tg AnchoredDelta) has no expected edge by B2's own inputs.** B2 gives the MD delta resolution as √2 × 7 K ≈ 10 K, i.e. about 20 K at 2σ, "the same ~20 K (2σ) resolution group contribution gives in microseconds" (§2.3). W2 costs 6.8 box-days at the 44 ns/day stretch. At β3's gate target of 20 ns/day it costs 15 box-days. A slot whose best case equals the free alternative is a pilot question, not a plan slot.
- **The throughput claim uses the stretch figure.** §2.4's "~25 MD-characterized candidates per year" assumes 44 ns/day. At β3's 20 ns/day, W1 + W2 + W3 take 2.25 + 15 + 15 = 32.25 box-days per candidate, so **≈11 candidates per year** (DERIVATION).
- **β2's own test is unbudgeted.** "≥6 held-out pairs" means 12 W2 runs, or **180 box-days at 20 ns/day**: half a year of the only reference box, for a bet whose expected value by B2's numbers is a tie.
- **MD's unique slot is W3**, small-molecule D in the matrix above Tg. No GC method gives it, and free-volume theory needs parameters. W1 (δ, χ) competes with µs GC methods (Fedors, Hoy) that B2 already lists in R1a. W7 is, in B2's words, "data wins".

**Amend:**

- R3 is admitted first for W3, and for W1 only where GC lacks groups.
- W2 becomes a funded pilot of at most two in-family pairs, cancelled unless it beats GC.
- The §2.4 throughput is restated at the gate target.

**Integration amend.** `fchem-md` "depends on … asupersync `Cx`" (§5.5), and §5.6 makes "every rung run … an asupersync region". B1 requires rung kernels to be Cx-free and allows only `fchem-runtime`, `fchem-gym`, `fchem-fsim-client`, `fchem-ledger` and `fchem-cli` to name `asupersync::Cx` (B1 I-2, I-3, line 398). So `fchem-md` should expose a cancellation and budget token supplied by `fchem-runtime`, not a `Cx`.

### 2.3 Mechanism discrimination (§2.6) and β4 "surface-first tack": DOWNGRADE the quantitative support

B2 computes the strand loss needed to reach the Dahlquist threshold with E′ against 0.1 MPa. E040 is EXTERNAL-UNVERIFIED and says only "storage modulus at ~1 Hz … roughly 0.1 MPa". It does not say whether that is shear (G′) or tensile (E′). Common statements of the criterion use shear modulus, and some cite ~0.3 MPa [U]. Since E = 3G for a rubber, the conclusion swings with that choice.

DERIVATION, using B2's own inputs (ρ = 1100 kg/m³, M_c = 2 kg/mol, T = 305 K, ν = 550 mol/m³):

| Threshold read as | ν_eff needed (affine / phantom f = 3), mol/m³ | Strand loss to tack (affine / phantom) |
|---|---|---|
| E′ < 0.1 MPa (B2) | 13.1 / 39.4 | 42× / 14× |
| G′ < 0.1 MPa (E′ < 0.3) | 39.4 / 118.3 | 14× / 4.7× |
| G′ < 0.3 MPa (E′ < 0.9) | 118.3 / 354.9 | 4.7× / **1.55×** |

Under the third reading, a phantom network with B2's own M_c is already within a factor of 1.55 of bulk tack (G_phantom ≈ 0.46 MPa). A 35% loss of effective strands from hydrolytic scission then produces bulk Dahlquist softening, far from "near-total network breakdown". Soft-touch coatings are formulated to be soft, so a low-plateau baseline is plausible [U].

The two-branch hypothesis (early surface-layer tack versus late bulk collapse) stays testable and useful. But B2 cannot use it to rank the surface mechanism first, and §2.5 cannot use §2.6 to argue against bulk scission and QM.

**Amend:**

- Declare the modulus mode and threshold as a sourced, typed constant (one card, shared with B3's tack atom, which uses G′).
- Carry the 1.5–42× range, not 14–42×.
- Make β4 a B4 aging-lane discrimination test with no prior ordering.

A related gap: R2(d) applies the predicate "of the surface layer", but no rung computes a surface-layer modulus. A migrated sol or plasticizer film is a liquid, and any liquid fails Dahlquist. The predicate therefore reduces to "is there a liquid surface layer above thickness X?", which needs R2(c) output and a threshold that no source in hand supplies. **Amend:** R2(d) emits a bulk-Dahlquist Rank and a surface-layer existence flag. A surface-tack verdict stays Indeterminate.

### 2.4 Rung Admission Gate (§5.3) and K1 (n_min = 8): AMEND, underpowered by construction

The RAG requires "the lower 95% bound of Kendall τ [to] exceed the comparator's point estimate" on n_min = 8 pairs, and K1 abandons the middle-out ladder on that test at M9.

Normal approximation (DERIVATION): under the null, var(τ) = 2(2n + 5)/[9n(n − 1)].

- At n = 8 that is 42/504 = 0.083, sd ≈ 0.29, so the one-sided lower bound ≈ τ̂ − 0.47. To beat an R∅ point estimate of 0.3, the rung needs τ̂ ≳ 0.78. A rung with true τ = 0.6 would usually fail. K1 would then kill the ladder for statistical rather than physical reasons.
- At n = 20 the sd is ≈ 0.16 and the margin ≈ 0.27.

**Amend:**

- Compare rung and R∅ on the *same* pairs with a paired concordance test.
- Set n ≥ 20, the same figure as B3's GATE-CONTRAST-01.
- Use one admission metric across B2, B3 and B5. Today B2 uses Kendall τ with n ≥ 8 at M9, B3 uses sign accuracy ≥ 0.75 with n ≥ 20 at M4, and B5 uses Spearman ρ ≥ 0.75 or a ≥ 25% MAE gain at M6. These are three tests of one concept.

### 2.5 SlotClaim, UseClass, monotone maps (§5.2): UPHOLD the concept, AMEND the placement

The use-class lattice (Rank < Prior < AnchoredDelta < Absolute) and "rank crosses scales only through declared monotone maps" are sound. I found no counter-example in code.

B3's `ClaimForm` covers the same ground: Absolute, AnchoredContrast, Ordinal, MechanismDiscrimination and NoUsefulBound. B3 has no `Prior`, and B2 has no `MechanismDiscrimination` or `NoUsefulBound`. B1's `fchem-claim` claims ownership of claim classes mapped onto Color.

**Amend:** one vocabulary owned by `fchem-claim`, namely B2's four classes plus B3's MechanismDiscrimination and NoUsefulBound. AnchoredDelta is a synonym of AnchoredContrast, and Rank of Ordinal.

### 2.6 Flagship A (§2.6 Fermi, β5): UPHOLD, with one omitted lever

Arithmetic is verified: e_f = 51 → T_c = 33.6 °C; with 30 wt% PCM, e_f = 170 → 32.8 °C; buffering 30 kJ/m² lasts 5–10 min. The hypothesis attributes cooling to PCM loading alone. Effusivity scales as √k, and conductive fillers are a separate R2(b) lever. With PCM plus k raised fivefold (0.175 W/m·K), e_f ≈ 380 and T_c ≈ 31.6 °C (DERIVATION; inputs [U]). That is a 2.0 K drop from the unfilled foam, against 0.8 K for PCM alone. **Amend β5:** declare k_eff a co-decisive variable of the touch slot. The direction of B2's conclusion (continuum and composite physics dominates; there is no molecular origin) stands.

### 2.7 Malformed verdict (§6) and the rung table (§5.1): UPHOLD

Five of seven decisive properties have a published model. This is consistent with B3 §7 and with B4's flagship-falsifier section, and I found nothing local contradicting it. Every model claim is correctly marked [U].

## 3. KILL and DOWNGRADE verdicts re-checked

| H | B2 verdict | Re-check | My disposition |
|---|---|---|---|
| A, data-only | KILL as architecture; R∅ comparator | Census reproduces exactly (row 1). Novel formulations are unanswerable by construction. Not weak | **UPHOLD** |
| B, atoms-first | KILL as order | Fermi arithmetic verified (rows 19 and 20). A direct E′(1 Hz) or year-scale tack is out of reach by 10⁶–10¹⁴ even if the timing were 10× off | **UPHOLD** (retention amended, §2.2) |
| C, learned-first | KILL as primary; [M] emulator of own rung outputs, nothing before M12 | **Killed on weak grounds for Tg.** The falsifier asks about *licence-admissible* labelled data, but the test only counted the *local* matdb corpus. B2 itself defers external datasets to B5. B5 cites open Tg corpora: "PolyMetriX (7,367 experimental Tg), and RadonPy PI1070" (B5 line 70; counts and licences [U]). Tg is a decisive Q-001 property. For tack, hydrolysis and E′(1 Hz) the kill stands | **RESURRECT (partial):** a measured-data Tg (and ρ, c_p) QSPR provider competes at R1a under the RAG from M3–M6 if B5 admits a licence. It is not deferred to the post-M12 [M] lane. Durability QoIs stay killed |
| D, QM-led durability | DOWNGRADE to [M] ranking prior, ≥ M12 | The accuracy argument treats barrier error as if it were independent per candidate. Relative barriers among homologous linkages partly cancel [U], the same logic B2 uses for MD AnchoredDelta. Part of the argument rests on §2.6, which §2.3 above weakens. The mechanism-coverage argument (water uptake, acid autocatalysis, catalyst residue [U]) still carries the downgrade | **UPHOLD downgrade; AMEND reasoning** (relative-barrier error; drop the §2.6 support) |

## 4. Integration incompatibilities

1. **Crate names collide with B1's map, and B1 owns the map.**

   | B2 crate | B1 crate | Relationship |
   |---|---|---|
   | `fchem-graph` | `fchem-molgraph` | Duplicate ownership. B1 consumes `franken_networkx` cycle and isomorphism functions; B2 has fchem-graph owning canonicalization and rings |
   | `fchem-network` | `fchem-polymer` (network topology fields) | Representation versus computation; should be `fchem-rung-network` per B1 row 319 |
   | `fchem-ladder` | `fchem-claim` | Two owners of claim and use-class semantics |
   | `fchem-gc` | (none) | Should be `fchem-rung-gc` |
   | `fchem-md` | (none) | Should be `fchem-rung-md` |
   | `fchem-meso` | `fchem-laws`, `fchem-fsim-worker` | The parts that call fs-material must sit on B1's worker side |
   | `fchem-elements` | `fchem-elements` | Matches |

2. **Cx ownership.** B2's `fchem-md` and §5.6 use `asupersync::Cx`. B1 I-2 and I-3 require Cx-free kernels (§2.2 above).
3. **The fs-material handoff is Cx-bearing** (fs-exec and fs-fft path deps). B2's slot consumers are reachable only through B1's worker (§2.1 E-3).
4. **Computed values in matdb format.** B2 says "never enter the matdb corpus"; B1 says "exported only as observation-free claims" (§2.1 E-4).
5. **The subject key versus B4 history identity** (§2.1 E-2).
6. **Claim vocabularies** differ between B2 UseClass, B3 ClaimForm and B1 fchem-claim (§2.5).
7. **Calendar conflict with B5.** B5's surviving Wedge 1A (M0–M6) includes "a bounded pure-Rust MD pilot" (B5 line 77). B2 places R3 at M6–M15. **Resolve:** the M0–M6 pilot is W7 (TraPPE-UA n-alkane PCM, ~1 box-day) and the timing probe, both B2-consistent. No polymer MD before β3.
8. **Admission thresholds** differ across B2, B3 and B5 (§2.4).
9. **Moonshot cap.** B2 K4 uses FrankenSim's full portfolio (row 15). B2 names five [M] lanes (R4–R7 and the emulator), which alone would fill any 5-cap. **Resolve:** a FrankenChemistry `moonshot-portfolio.json` with its own cap, shared with B4 and B5 lanes, and at most two active before M24 (DESIGN suggestion).
10. **Tack modulus mode.** B2 uses E′ against 0.1 MPa; B3's tack atom uses G′ ≥ 0.3 MPa as a design margin. The two must share one sourced threshold card (§2.3).

## 5. Lead re-verified (MO step 6)

- `git -C frankensim status --short Cargo.lock` → ` M Cargo.lock`: the lock is modified and uncommitted. The last commit touching it is `d2a4438708` (2026-11-22).
- The working copy resolves asupersync `0.6.2` and `0.7.0`. **The committed `HEAD:Cargo.lock` resolves a single `0.6.2`.** It does not resolve 0.7.0, so the lead's "fresh resolution gives a single 0.7.0" is not confirmed by the committed lock. I did not run a fresh resolution.
- **VERIFIED:** fs-qty depends on fs-blake3; fs-evidence on fs-blake3, fs-obs and fs-qty; fs-matdb on fs-blake3, fs-evidence, fs-ivl and fs-qty; fs-thermochem on fs-math, fs-matdb and fs-qty. None of these, nor fs-obs, fs-ivl, fs-math or fs-blake3, names asupersync. fs-qty needs `#![feature(generic_const_exprs)]` (`crates/fs-qty/src/lib.rs:20`).
- **What matters for B2:** fs-material *does* pull asupersync (via fs-exec and fs-fft), and fs-material hosts every B2 consumer. B2's verdicts do not depend on the version question, but its handoff design depends on the fs-material fact (incompatibility 3).

## 6. Disposition table

| ID | Target verdict | My disposition | Decisive evidence | What the plan should do |
|---|---|---|---|---|
| H-B2-A (`bb-ky3`) | KILL (arch.); R∅ survives | **UPHOLD** | Census reproduced exactly (row 1) | Keep R∅ as the mandatory comparator. Soften "no DMA data anywhere" |
| H-B2-B (`bb-9z9`) | KILL (order); R3 retained for W1, W2, W3, W7 | **UPHOLD kill; AMEND R3** | W2 ties GC by B2's own resolution; ≈11 candidates/yr at the 20 ns/day gate; β2 costs ≈180 box-days | R3 starts with W3 (and W1 where GC lacks groups). W2 becomes a ≤2-pair pilot. The M0–M6 pilot is W7. `fchem-rung-md` is Cx-free |
| H-B2-C (`bb-mxt`) | KILL (primary); [M] emulator after M12 | **RESURRECT (partial)** | Falsifier tested on the local corpus only; B5 cites a large open Tg corpus [U] | Add a measured-data Tg/ρ/c_p QSPR provider competing at R1a under the RAG once a licence is admitted. Durability QoIs stay killed |
| H-B2-D (`bb-5rv`) | DOWNGRADE to [M] prior | **UPHOLD; AMEND reasoning** | Relative-barrier cancellation ignored; §2.6 support fragile; mechanism coverage holds | Keep it ≥ M12 and [M]. Restate the accuracy argument as relative-barrier error |
| H-B2-E (`bb-rhm`) | SURVIVE (amended) | **AMEND; confidence low-medium** | Value falsifier unattempted; defects E-1 to E-4 | Adopt the ladder with sealed colour derivation, a state-qualified subject, a declared worker/main split per R2 adapter, and a separately sealed fchem corpus |
| SlotClaim / UseClass | DESIGN | **AMEND** | `Color` publicly constructible (`fs-evidence/CONTRACT.md:1154-1156`) | No `Color` field. One claim vocabulary in `fchem-claim` |
| RAG and K1 | DESIGN / gate | **AMEND** | n = 8 Kendall bound needs τ̂ ≳ 0.78 (DERIVATION) | Paired concordance test with n ≥ 20; one metric across B2, B3, B5 |
| §2.6 mechanism branch, β4 | HYPOTHESIS | **DOWNGRADE** | Strand loss to tack is 1.5–42× depending on G′/E′ and 0.1/0.3 MPa | Use a typed threshold card. No prior ordering of surface versus bulk. R2(d) surface tack stays Indeterminate |
| β5 Flagship A cooling | HYPOTHESIS | **UPHOLD; AMEND** | k_eff ×5 adds ≈1.2 K beyond PCM (T_c 32.8 → 31.6 °C) | Make k_eff a co-decisive slot |
| X-B2-1 Fermi and cost model | FACT + DERIVATION | **UPHOLD** (timings unverifiable) | Arithmetic reproduced | Re-measure in-repo once a sanctioned build path exists. State throughput at the gate target |
| K4 moonshot cap | Gate | **AMEND** | FrankenSim portfolio is 5/5 active, and read-only | Create a FrankenChemistry portfolio |
| §5.5 crate map | DESIGN | **AMEND** | Ten incompatibilities (§4) | Adopt B1's names: `fchem-molgraph`, `fchem-polymer`, `fchem-claim`, `fchem-rung-{gc,network,md}`; worker-side meso |
| Malformed verdict (§6) | Not malformed | **UPHOLD** | Consistent with B3 and B4 | — |

## 7. Decisive premises the adjudicator must check (each is one cheap check)

1. `sed -n 1152,1157p frankensim/crates/fs-evidence/CONTRACT.md`: confirm `Color` is "publicly constructible … never authority". If so, no pass may treat a `Color` field as enforcement (B1, B2, B3).
2. `grep -n asupersync frankensim/crates/fs-exec/Cargo.toml frankensim/crates/fs-fft/Cargo.toml` together with the fs-material `[dependencies]`: confirm that every B2 consuming law is Cx-bearing and therefore behind B1's worker.
3. `python3 -c "import json;print(json.load(open('frankensim/moonshot-portfolio.json'))['inventory_snapshot']['active'])"` → 5: FrankenSim's cap is full, so K4 needs a FrankenChemistry portfolio.
4. Primary-source check [U] of the Dahlquist criterion: shear or tensile, 0.1 or 0.3 MPa. It decides whether §2.6's "near-total breakdown" conclusion holds or collapses to a 1.5× strand loss.
5. The Kendall τ power at n = 8 versus n = 20, from var = 2(2n + 5)/[9n(n − 1)]. It decides whether K1 is a physics test or a coin toss.
6. The licence and count of the open Tg corpora B5 cites (PolyMetriX, RadonPy) [U]. They decide the partial resurrection of H-B2-C.
7. `git -C frankensim show HEAD:Cargo.lock | grep -A1 'name = "asupersync"'` → a single 0.6.2. The two-version state is working-copy only.
8. B5 line 77 (MD pilot at M0–M6) against B2 §5.1 (R3 at M6–M15): pick one calendar.

## 8. Bead updates

Each bead's description has a `cross_exam: X3 <disposition> <one line>` line appended:

- `bb-ky3`: UPHOLD.
- `bb-9z9`: UPHOLD the kill; AMEND R3.
- `bb-mxt`: RESURRECT (partial).
- `bb-5rv`: UPHOLD with amended reasoning.
- `bb-rhm`: AMEND.
