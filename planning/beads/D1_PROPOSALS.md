# Round D1 Proposals and Questions Register (Phase A)

- **Consolidator:** `agy_r1` (Gemini; cross-family verification of `claude-only` D1 sources)
- **Baseline:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` verified against live working tree over `HEAD = ad30c71` (with `R2_PROPOSALS_FIX_cod_f1.md` applied; originally read at `5a782fe`; 17,221 lines; 258 beads, 689 edges, `check_beads_dag.py` `ALL OK`, `check_plan_ids.py` `defined=1853, dup_in_K=0, cycles=0, topo_order_violations=0`)
- **Sources:** All Proposals and Questions sections of the 8 D1 logs (`ROUND_D1_cc_d1.md`, `ROUND_D1_cc_d2.md`, `ROUND_D1b_cc_e1.md`, `ROUND_D1b_cc_e2.md`, `ROUND_D1b_cc_e3.md`, `ROUND_D1f_cc_f1.md`, `ROUND_D1f_cc_f2.md`, `ROUND_D1f_cc_f3.md`: **272** proposal bullets + **361** question bullets), plus the **6** items routed to this cycle by `D1_LEAD_RULINGS.md` (5 coverage-closure defects from `COVERAGE_CLOSURE.md` + §33.1 L7486 `RISK-17`), plus 3 uncopied `cc_e2` top-section ledger notes (`BD-401`, `BD-114`, `BD-350`) and 1 top-section stale-item note (`BD-125`).
- **Family marking:** All 8 decomposition logs and lead rulings are `claude-only`; every entry and question below is independently verified against the live plan, `plan_beads_parse.py`, `.beads/issues.jsonl`, and `python3` math here by `agy_r1` (Gemini).
- **New ID blocks reserved for D1 (`beads D1`):** `950–999` in every family and `PD-620…PD-659` (grep-verified 100% unused at `5a782fe`). Minted in this register: **14** planted defects (`PD-620`…`PD-633`) and **1** canonical refusal code (`FCHEM-SUB-CHECKPOINT-MISMATCH`). Every other refusal request reuses an existing §29.6 code or crate-local/gate outcome per `D1_LEAD_RULINGS.md` Q-4.
- **Categories (per `R1_PROPOSALS_BRIEF.md`):** 1 = Missing/wrong dependency edge or deadlock; 2 = Done-when / forward-row scope or hand-off; 3 = Missing/ambiguous spec, refusal rule, tolerance, or PD; 4 = Contradiction or factual/math defect; 5 = `br`-only container/label/superseded body or informational note; 6 = Coverage-closure / owner gap (folded into 2/3/4 where plan-editing); 7 = Policy / OPEN ruling.
- **Phase A discipline:** Read-only on `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` and `.beads/`; no file deleted. Container Done-when edits apply in Phase B strictly alongside the corresponding §56 plan row; child edits target `BD-NNN.NN` / `FW-NN.NN` directly. Every Done-when edit passes clause-survival verification.

---

## 1. Proposal Register (`D1P-001`…`D1P-065`)

### D1P-001 — §33.1 L7486 cites `RISK-17` where content is `RISK-12`
- **Sources:** D1_LEAD_RULINGS.md L73
- **Family:** claude-only (lead; verified here by Gemini)
- **Category:** 4
- **Verification:** Verified at §33.1 L7486: `FrankenSim's LICENSE is MIT with an OpenAI/Anthropic rider (B5; RISK-17 precedent).` §52.2 L12571 defines `RISK-17` as *Gates that never fire: planted sets grade themselves*, whereas `RISK-12` is the FrankenSim MIT/rider licence risk. Full grep across `.beads/issues.jsonl` (3,052 issues) confirms `BD-137` (`fc-bd-137-stzf`) and `BD-137.10` (`fc-bd-137-stzf.10`) legitimately cite `RISK-17` for mutation/CGR-08 signals, and `BD-052` does not cite `RISK-17`.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§33.1 L7486 RISK-17 -> RISK-12* (starts L7486):
    - Current:
      ```markdown
      (X2 A-06). FrankenSim's LICENSE is MIT with an OpenAI/Anthropic rider (B5; RISK-17 precedent). Whether the rider
      ```
    - Replacement:
      ```markdown
      (X2 A-06). FrankenSim's LICENSE is MIT with an OpenAI/Anthropic rider (B5; RISK-12 precedent). Whether the rider
      ```
- **Clause survival check:** N/A (prose typo in §33.1; no §56 Done-when change).
- **Granular `br` changes:** None (`BD-052` children do not repeat the mis-citation; `BD-137.10` legitimately cites `RISK-17`).

### D1P-002 — Define "atlas freeze" (`BD-017` `schedule.toml` commit) and `OPEN-VV-01` decider
- **Sources:** D1_LEAD_RULINGS.md L60; COVERAGE_CLOSURE.md L325–L326
- **Family:** claude-only (lead/closure; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified across all 3 occurrences of `atlas freeze` in the plan (§53.1 L12641 `OPEN-ID-06`, L12651 `OPEN-RUNG-17`, L12664 `OPEN-VV-01`): no section defined the event, and `OPEN-VV-01` had decider `—`. `BD-017` (`fc-bd-017-npz`) owns `registries/schedule.toml` and `BD-017.07` (`fc-bd-017-npz.7`) already records `OPEN-ID-06` and `OPEN-VV-01` closure on that commit.
- **Disposition:** **Accept**
- **Exact edit (plan):** (3 targeted replacements, each verified to match once at `5a782fe`)
  - *§53.1 OPEN-ID-06 atlas freeze definition* (starts L12641):
    - Current:
      ```markdown
      | OPEN-ID-06† | Specimen and durability placement (X-R1-3) | operator | Separate crates (ADR-006) | Confirm at atlas freeze | M0 |
      ```
    - Replacement:
      ```markdown
      | OPEN-ID-06† | Specimen and durability placement (X-R1-3) | operator | Separate crates (ADR-006) | Confirm at atlas freeze (BD-017's `registries/schedule.toml` commit; beads D1) | M0 |
      ```
  - *§53.1 OPEN-RUNG-17 atlas freeze definition* (starts L12651):
    - Current:
      ```markdown
      | Operator ruling at atlas freeze | Month 2 |
      ```
    - Replacement:
      ```markdown
      | Operator ruling at atlas freeze (BD-017's `registries/schedule.toml` commit; beads D1) | Month 2 |
      ```
  - *§53.1 OPEN-VV-01 decider & atlas freeze definition* (starts L12664):
    - Current:
      ```markdown
      | OPEN-VV-01 | One crate map (O-B6-1) | — | **Closed in substance by R1** (ADR-001…014); formally closes at atlas freeze | Atlas freeze | M0 |
      ```
    - Replacement:
      ```markdown
      | OPEN-VV-01 | One crate map (O-B6-1) | operator | **Closed in substance by R1** (ADR-001…014); formally closes at atlas freeze (BD-017's `registries/schedule.toml` commit; beads D1) | BD-017's committed `registries/schedule.toml` | M0 |
      ```
- **Clause survival check:** N/A (§53.1 OPEN rows only; no §56 Done-when change).
- **Granular `br` changes:** None beyond `BD-017.07` (`fc-bd-017-npz.7`), which already implements the confirmed definition.

### D1P-003 — Add `PROT-DSC-03` to `BD-088` (§56.4) and §54.3 Artifacts
- **Sources:** D1_LEAD_RULINGS.md L61; COVERAGE_CLOSURE.md L202, L330
- **Family:** claude-only (lead/closure; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified: §23.3 L4883 dates the DSC row to M1 and binds `thermal_scan` to `PROT-DSC-01/02/03`; §23.5 L4949 states J-A needs `PROT-DSC-02/03`. Yet §56.4 `BD-088` L13895 and §54.3 Artifacts L12989 listed only `PROT-DSC-01/02`.
- **Disposition:** **Accept**
- **Exact edit (plan):** (2 targeted replacements, each verified to match once at `5a782fe`)
  - *§56.4 BD-088 add PROT-DSC-03* (starts L13895):
    - Current:
      ```markdown
      | BD-088 | M1 instrument cards and known answers | WP-18 | BD-087, BD-081 | PROT-TOUCH-01/02, -DSC-01/02, -DMA-01/02,
      ```
    - Replacement:
      ```markdown
      | BD-088 | M1 instrument cards and known answers | WP-18 | BD-087, BD-081 | PROT-TOUCH-01/02, -DSC-01/02/03 (PROT-DSC-03 `thermal_scan` binding, §23.3; beads D1), -DMA-01/02,
      ```
  - *§54.3 L12989 Artifacts add PROT-DSC-03* (starts L12989):
    - Current:
      ```markdown
      with the M1 cards PROT-TOUCH-01/02, PROT-DSC-01/02, PROT-DMA-01/02,
      ```
    - Replacement:
      ```markdown
      with the M1 cards PROT-TOUCH-01/02, PROT-DSC-01/02/03, PROT-DMA-01/02,
      ```
- **Clause survival check:** All existing `BD-088` clauses survive verbatim; `PROT-DSC-03` is strictly additive.
- **Granular `br` changes:** Update `BD-088` (`fc-bd-088-m67`) container Done-when together with §56.4 L13895, and add `PROT-DSC-03` `thermal_scan` binding verification to `BD-088`'s DSC card child (`fc-bd-088-m67.*`).

### D1P-004 — Add raising rules and `fchem-formulation` owner for three catalogued `FCHEM-ID-*` codes
- **Sources:** D1_LEAD_RULINGS.md L62–L63; COVERAGE_CLOSURE.md L236–L238, L331–L333; cc_e2 BD-454 Q#93 (L758)
- **Family:** claude-only (lead/closure + cc_e2; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §29.6 L6414: `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-SOURCE-AMBIGUOUS` and `FCHEM-ID-JOINT-SUPPORT` appeared bare with no raising operation, and `fchem-formulation` (which owns `IngredientRef::OpaqueGrade`, §31.1, `BD-041`) was absent from the ID row's owning crates. `COVERAGE_CLOSURE.md` assigns `-UNKNOWN-COMPOSITION` to `BD-041` and `-SOURCE-AMBIGUOUS` / `-JOINT-SUPPORT` to `BD-454` (`fchem-registry`).
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§29.6 ID row owners & raising rules* (starts L6414):
    - Current:
      ```markdown
      | ID | `fchem-formula`, `fchem-registry`, `fchem-specimen`; `fchem-elements` (-UNKNOWN-ELEMENT; with `fchem-admit` for -ISOTOPE-CONVENTION) | §7.6, §8, §13.1, §13.2, §30.8 | FCHEM-ID-MISSING-AXIS · -HISTORY-MISMATCH · -STATE-REQUIRED · -POOLED-METHOD · -UNKNOWN-COMPOSITION · -SOURCE-AMBIGUOUS · -JOINT-SUPPORT ·
      ```
    - Replacement:
      ```markdown
      | ID | `fchem-formula`, `fchem-registry`, `fchem-specimen`; `fchem-formulation` (-UNKNOWN-COMPOSITION; beads D1); `fchem-elements` (-UNKNOWN-ELEMENT; with `fchem-admit` for -ISOTOPE-CONVENTION) | §7.6, §8, §13.1, §13.2, §30.8, §31.1 | FCHEM-ID-MISSING-AXIS · -HISTORY-MISMATCH · -STATE-REQUIRED · -POOLED-METHOD · -UNKNOWN-COMPOSITION (`fchem-formulation`: an `IngredientRef::OpaqueGrade` or unverified composition offered where resolved composition is required, §31.1; BD-041; beads D1) · -SOURCE-AMBIGUOUS (`fchem-registry`: multiple eligible cards match a query with no registered disambiguating selector, §8.1; BD-454; beads D1) · -JOINT-SUPPORT (`fchem-registry`: a comparison or model call requiring joint axis support where only disjoint marginal supports exist, §8.1; BD-454; beads D1) ·
      ```
- **Clause survival check:** N/A (§29.6 catalogue table; no §56 Done-when change).
- **Granular `br` changes:** Confirm `BD-041.03` (`fc-bd-041-dxy.3`) tests `FCHEM-ID-UNKNOWN-COMPOSITION` on `IngredientRef::OpaqueGrade` and `BD-454` (`fc-bd-454-fmvl`) children test `FCHEM-ID-SOURCE-AMBIGUOUS` and `FCHEM-ID-JOINT-SUPPORT` per §29.6.

### D1P-005 — Name M2 refusal owners (`BD-152`, `BD-144`) and M3 workflow owner for §36.5 sorption fitting
- **Sources:** D1_LEAD_RULINGS.md L64; COVERAGE_CLOSURE.md L240, L242, L334–L335
- **Family:** claude-only (lead/closure; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §36.5 L8081–L8084: equilibrium non-convergence (`FCHEM-PROT-NOT-EQUILIBRATED`) and unbridged Flory–Huggins fits (`FCHEM-PROT-FH-NO-BRIDGE`) were refused in prose without naming either refusal code or owning bead (`BD-128` noted owning beads unnamed). `COVERAGE_CLOSURE.md` assigns `FCHEM-PROT-NOT-EQUILIBRATED` to `BD-152` (owns `Equilibrate` and `PROT-SORP-01/02`) and `FCHEM-PROT-FH-NO-BRIDGE` to `BD-144` (owns `fchem-thermo-bridge` / `UA-08`); M3 `PROT-PERM-01` lands in §56.6 row 3 (`FW-03`).
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§36.5 sorption fitting refusal owners* (starts L8081):
    - Current:
      ```markdown
      **36.5 Sorption isotherm fitting (DESIGN).** Equilibrium is declared by a mass-change-rate criterion; points that fail
      it are refused. GAB fits reuse the kitchen law-id precedent `gab-sorption-isotherm` (parameters x_m, c0, delta_h_c,
      k0, delta_h_k; validity T). A Flory–Huggins fit with chain length runs only through `fchem-thermo-bridge` into
      fs-thermochem (UA-08). Without it, the fit is refused.
      ```
    - Replacement:
      ```markdown
      **36.5 Sorption isotherm fitting (DESIGN).** Equilibrium is declared by a mass-change-rate criterion; points that fail
      it are refused (`FCHEM-PROT-NOT-EQUILIBRATED`; owned at M2 by BD-152 on `Equilibrate` and `PROT-SORP-01/02`, beads D1).
      GAB fits reuse the kitchen law-id precedent `gab-sorption-isotherm` (parameters x_m, c0, delta_h_c,
      k0, delta_h_k; validity T). A Flory–Huggins fit with chain length runs only through `fchem-thermo-bridge` into
      fs-thermochem (UA-08). Without it, the fit is refused (`FCHEM-PROT-FH-NO-BRIDGE`; owned at M2 by BD-144, beads D1; the
      `PROT-PERM-01` sorption-and-diffusion workflow lands at M3 in §56.6 row 3).
      ```
- **Clause survival check:** N/A (§36.5 prose; no §56 Done-when change).
- **Granular `br` changes:** Confirm `BD-152` (`fc-bd-152-ukt7`) children test `FCHEM-PROT-NOT-EQUILIBRATED` and `BD-144` (`fc-bd-144-h1oh`) children test `FCHEM-PROT-FH-NO-BRIDGE`.

### D1P-006 — Assign `J-A-05`, `TASK-J-A-05-01` (M3 DUR1) and `KILL-DUR-02` (24-month cap) on §56.6 row 12 (`FW-12`)
- **Sources:** D1_LEAD_RULINGS.md L65; COVERAGE_CLOSURE.md L130, L195, L197, L324, L327–L328; cc_f1 FW-12 #53 (L342), #57 (L357)
- **Family:** claude-only (lead/closure + cc_f1; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified: §37.4 L8357 dates `J-A-05` to M3 (`fchem-durability`), §40.1 L9332 dates its DUR1 measured run to month 18, and §51.1 L12442 requires `KILL-DUR-02` no later than month 24 under a 24-month cap. Yet §56.6 row 12 (`FW-12`, L14171) opened only on `OPEN-OWN-08 sets 36 months`, stranding all three items when the 24-month cap governs.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.6 row 12 (FW-12) J-A-05 / TASK-J-A-05-01 & 24-month-cap disposition* (starts L14171):
    - Current:
      ```markdown
      | M5 | Registered DUR2/DUR3 checkpoint forecasts, sealed before each checkpoint | WP-07, WP-17, WP-32, WP-33 | OPEN-OWN-08 sets 36 months | G-WEDGE-05 (OPEN-WEDGE-09 default) |
      ```
    - Replacement:
      ```markdown
      | M5 (J-A-05 DUR1 measured at M3; KILL-DUR-02 by M4 exit under 24-month cap) | J-A-05 cycling retention (`TASK-J-A-05-01`, measured DUR1 on fixed original composite mass at M3); registered DUR2/DUR3 checkpoint forecasts sealed before each checkpoint (M5); KILL-DUR-02 qualification attempt (beads D1) | WP-07, WP-17, WP-32, WP-33 | M3 measured J-A-05 opens on BD-147 and cycling data; M5 forecasts open when OPEN-OWN-08 sets 36 months (under the 24-month cap, KILL-DUR-02 is recorded `UNMEASURED-KILLED` at the M4 exit, §54.10) | G-WEDGE-05 (OPEN-WEDGE-09 default), or M4-exit cap disposition |
      ```
- **Clause survival check:** N/A (§56.6 forward-work table; existing M5 DUR2/DUR3 and G-WEDGE-05 clauses survive intact).
- **Granular `br` changes:** Update `FW-12` (`fc-fw-12-aloe`) epic summary/Opens-on and `FW-12.01/.02/.03` (`fc-fw-12-aloe.1/.2/.3`) to reflect M3 DUR1 opening on `BD-147` + cycling data and M4-exit cap disposition for `KILL-DUR-02`.

### D1P-007 — General 24-month-cap M4-exit rule in §54.10 for M5/M6 kills, `OPEN-DUR-80` and shorter-H `DUR4`
- **Sources:** cc_f1 FW-12 #53 (L342), FW-13 #59 (L368), FW-14 #68 (L407); cc_f2 FW-31-P3 (L234), FW-32-P4 (L266)
- **Family:** claude-only (cc_f1 + cc_f2; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §54.10 L13128: under `OPEN-OWN-08` (24-month cap), M5 and M6 are removed, leaving three M5/M6 kills (`KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`), `OPEN-DUR-80` (month-30 review), and qualifying shorter-horizon `DUR4` claims (§9.6) without a closing M4 recorder. Adding one rule to §54.10 L13128 resolves all five proposals uniformly without weakening E036 (`UNMEASURED-KILLED`, `Unavailable`).
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§54.10 L13128 24-month-cap M4-exit rule for M5/M6 kills, OPEN-DUR-80, shorter-H DUR4* (starts L13128):
    - Current:
      ```markdown
      | OPEN-OWN-08 caps at 24 months | Month 6 | The plan ends at G-WEDGE-04; no 36-month DUR4 (a shorter fully ascertained H may qualify, §9.6); M5 and M6 are removed |
      ```
    - Replacement:
      ```markdown
      | OPEN-OWN-08 caps at 24 months | Month 6 | The plan ends at G-WEDGE-04; no 36-month DUR4 (a shorter fully ascertained H may qualify and is assembled in the M4 exit record, §9.6); M5 and M6 are removed, and every M5/M6 kill whose forward row does not open (`KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`) is recorded at the M4 exit as `UNMEASURED-KILLED` with status `Unavailable`, with `OPEN-DUR-80`'s governing default recorded beside them (beads D1) |
      ```
- **Clause survival check:** N/A (§54.10 branch table).
- **Granular `br` changes:** Record the M4-exit cap-check responsibility in `FW-10`'s M4 exit assembler child and confirm `FW-12.03`, `FW-13`, `FW-14`, `FW-31.06`, `FW-32.10` cite §54.10 L13128.

### D1P-008 — Pre-containment parent body & stale acceptance-item errors (superseded by containment)
- **Sources:** cc_d1 P-1 (L50), P-2 (L56), P-3 (L62), P-5 (L75); cc_e1 D1b-E1-P02 (L165), D1b-E1-P03 (L169), BD-046 Corr (L174), BD-049 Corr (L176), BD-081 Corr (L216), BD-089 Corr (L225); cc_e2 BD-452 #16 (L417), BD-125 top-section item 8 (L265)
- **Family:** claude-only (cc_d1 + cc_e1 + cc_e2; verified here by Gemini)
- **Category:** 5
- **Verification:** Verified across `.beads/issues.jsonl` (3,052 issues): all 258 plan beads are now containers (`**Container.**`, `type=epic`, 3-item acceptance) and their old pre-containment bodies and multi-item acceptance lists are frozen in `planning/beads/archive/`. Each cited error (`G-SUB-10`→`G-SUB-11`, `PD-27`→`PD-541`, `PD-540`, test LOC, `685`→`689` edges, `UA-26..28`, `CGX-06`, `G-GYM-09`, `PD-36/200`, `-CELLGAS`, `BD-452` item 9, `BD-125` item 8) is already corrected in the live children (`D1_LEAD_RULINGS.md` L49–L50). No plan defect exists.
- **Disposition:** **Reject**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (rejected; superseded by containment).
- **Granular `br` changes:** None (children already hold the corrected text; `BD-081.18`'s descendant wait on `BD-607` is fixed separately in `D1P-010`).

### D1P-009 — `BD-601` container Purpose cites stale longest chains "7, 27, 41 and 51"
- **Sources:** cc_e1 BD-601 Correction (L201)
- **Family:** claude-only (cc_e1; verified here by Gemini)
- **Category:** 5
- **Verification:** Verified in `.beads/issues.jsonl`: `BD-601` (`fc-bd-601-bsd`) container `## Purpose and background` still prints `7, 27, 41 and 51 vertices (§56.1)`, while live plan §54.16 L13340 (and the combined D1 projection with 693 edges) reads `7, 27, 42 and 52`. Plan text is already accurate.
- **Disposition:** **Accept**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (`br`-only container Purpose text; Done-when unchanged).
- **Granular `br` changes:** Edit `BD-601` (`fc-bd-601-bsd`) container `## Purpose and background`: replace `7, 27, 41 and 51` with `7, 27, 42 and 52`.

### D1P-010 — Eliminate descendant-wait deadlocks in `BD-005.04`, `BD-081.18` and proposed `BD-675.09`
- **Sources:** cc_e1 D1b-E1-P01 (L158), BD-081 Corr (L216), BD-675 Proposal (L220); full `.beads/issues.jsonl` audit
- **Family:** claude-only (cc_e1; deadlock caught cross-family by Gemini)
- **Category:** 1
- **Verification:** Verified via `plan_beads_parse.py` ancestry and a full audit of all 3,052 issues in `.beads/issues.jsonl`: (1) `BD-005.04` (`fc-bd-005-x6b.4`) states `cited when BD-020 closes`, but `BD-020` is a **descendant** of `BD-005` (deadlock: `BD-020` cannot run until `BD-005` closes); (2) `BD-081.18` (`fc-bd-081-xgi.18`) states `cited when BD-607 closes`, but `BD-607` is a **descendant** of `BD-081` (and `R1P-046` moved `PD-36`/`PD-200` to `BD-607`); (3) `cc_e1` proposed making `BD-675.09` (`fc-bd-675-7cf.9`) wait on `BD-109`, which is a **descendant** of `BD-675`! No other descendant-wait deadlock exists in `.beads/issues.jsonl`.
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (`br`-only child fixes; no §56 edge or Done-when change).
- **Granular `br` changes:** (1) In `BD-005.04` (`fc-bd-005-x6b.4`), replace the blocking wait on `BD-020` with a non-blocking hand-off note (`check-stack-lock` rev-less-row enforcement runs downstream in descendant `BD-020`); (2) In `BD-081.18` (`fc-bd-081-xgi.18`), replace the blocking wait on `BD-607` with a non-blocking hand-off note (`PD-36`/`PD-200` owned by descendant `BD-607` per `R1P-046`); (3) In `BD-675.09` (`fc-bd-675-7cf.9`), keep the fence record non-blocking (enforced downstream by descendant `BD-109`, never waited on).

### D1P-011 — Add out-of-git `cache/raw/<source>/` namespace to §32.4 for raw third-party downloads
- **Sources:** cc_d1 P-4 (L66)
- **Family:** claude-only (cc_d1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §32.4 L7227–L7243: `cache/upstream/<rev>/` is dedicated strictly to compiled FrankenSim packs from `fchem-pack import-upstream`. No gitignored namespace existed for raw third-party downloads (e.g., PolyMetriX Zenodo archives or operator-retrieved PubChem subsets in `BD-039`) prior to `BD-052`/`BD-054` tier clearance.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§32.4 add cache/raw/<source>/ row* (starts L7237):
    - Current:
      ```markdown
      | `cache/upstream/<rev>/` | FrankenSim packs compiled by the pinned xtask, by `UpstreamPackRef` | `fchem-pack import-upstream` | Derived; reproducible; not committed | — (already upstream) |
      ```
    - Replacement:
      ```markdown
      | `cache/upstream/<rev>/` | FrankenSim packs compiled by the pinned xtask, by `UpstreamPackRef` | `fchem-pack import-upstream` | Derived; reproducible; not committed | — (already upstream) |
      | `cache/raw/<source>/` | Raw third-party dataset downloads (e.g., PolyMetriX Zenodo archive, operator-retrieved PubChem subset) before licence-tier admission (§32.4; beads D1) | Operator retrieval / fixture fetchers | Out of git (gitignored); hash-pinned by sidecar; never committed until tier-cleared | `RightsRecord` sidecar + hash pin |
      ```
- **Clause survival check:** N/A (§32.4 namespace table).
- **Granular `br` changes:** Update `BD-003.04` (`fc-bd-003-1sz.4`) `.gitignore` rules to include `cache/raw/` and update `BD-039`'s download children (`fc-bd-039-mxu.*`) to store raw archives under `cache/raw/<source>/` (Phase B also notes `cache/raw/` for `BD-003.03`'s `AGENTS.md`).

### D1P-012 — Clarify `check-substrate` (`BD-019`) scope in §56.0 rule 2; remove non-ancestor waits (overturns `cc_d1` Q-1)
- **Sources:** cc_d1 P-6 (L79) & Q-1 (L88); cc_e1 D1b-E1-P04 (L170), P-044-1 (L172), P-046-1 (L173), P-049-1 (L175), P-051-1 (L178), P-056-1 (L180)
- **Family:** claude-only (cc_d1 + cc_e1; verified & overturned on new plan evidence by Gemini)
- **Category:** 1
- **Verification:** Verified against §56.0 rule 2 (L13550–L13556) and §55.1 Draws-on: (1) §56.0 rule 2 specifies `(a) check-schedule`, `(b) check-contracts`, `(c) #![forbid(unsafe_code)] + loc_budget.toml + Determinism class`, `(d) --locked build`, `(e) first owned gates`—it does NOT require `check-substrate` (`BD-019`) to close a row bead; (2) adding edges from `BD-044` (`WP-03`) or `BD-049` (`WP-06`) to `BD-019` (`WP-27`) violates §55.1 Draws-on (`WP-03` and `WP-06` do not draw on `WP-27`). This new plan evidence overturns `D1_LEAD_RULINGS.md` Q-1's temporary hold: clarify §56.0 rule 2 that `check-substrate` is enforced at `BD-019` and CI/phase exits, never as an ancestor wait on non-descendant M0 beads, and remove the blocking wait from all 7 children.
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.0 rule 2 clarify check-substrate scope* (starts L13556):
    - Current:
      ```markdown
      planted defects. Row beads carry no logic, so no code bead is untested.
      ```
    - Replacement:
      ```markdown
      planted defects. Row beads carry no logic, so no code bead is untested. `check-substrate` (BD-019) is enforced at BD-019 and CI/phase exits, never as an ancestor wait on non-descendant M0 row or code beads (beads D1).
      ```
- **Clause survival check:** All §56.0 rule 2 clauses (a)–(e) survive verbatim; clarifying sentence only.
- **Granular `br` changes:** Remove blocking `cited when BD-019 closes` waits (replacing with `run check-substrate if present at HEAD; enforced at BD-019 and CI/M0 exit`) in `BD-035.03` (`fc-bd-035-vuc.3`), `BD-031`'s close-out child, `BD-044.03`, `BD-046.03`, `BD-049.03`, `BD-051.03`, and `BD-056.03`. No plan edges added.

### D1P-013 — Define `.deps/` clone hash field `deps_clone_blake3` in §41.5 (`D2P-01`)
- **Sources:** cc_d2 D2P-01 (L31)
- **Family:** claude-only (cc_d2; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §41.5 L9570–L9608, `BD-004` L13745 and `BD-020` L13770: all three require `.deps/` clones to re-hash to `franken-stack.lock`, yet §41.5's TOML schema omitted the field name and hashing rule. Adding `deps_clone_blake3` (BLAKE3 over sorted `git ls-files` relative paths + raw file bytes) closes the gap cleanly.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§41.5 deps_clone_blake3 & normal_build_inputs_blake3 canonical form* (starts L9576):
    - Current:
      ```markdown
      normal_build_inputs_blake3 = "<hex>"        # src/, build.rs, [dependencies], [features] (DR-X5-6)
      ```
    - Replacement:
      ```markdown
      deps_clone_blake3 = "<hex>"                 # BLAKE3 over sorted `git ls-files` relative paths + raw bytes of the `.deps/` clone (beads D1)
      normal_build_inputs_blake3 = "<hex>"        # BLAKE3 over crates sorted by name: sorted `src/**` + `build.rs` paths/bytes and canonical TOML of `[dependencies]`/`[features]` (DR-X5-6; beads D1)
      ```
- **Clause survival check:** N/A (§41.5 schema).
- **Granular `br` changes:** Update `BD-004.02/.05`, `BD-020.03`, and `BD-605` children to use the exact field name `deps_clone_blake3` and definition.

### D1P-014 — Specify canonical serialization for `normal_build_inputs_blake3` in §41.5 (`D2P-02`)
- **Sources:** cc_d2 D2P-02 (L40)
- **Family:** claude-only (cc_d2; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §41.5 L9576: `normal_build_inputs_blake3` listed inputs (`src/`, `build.rs`, `[dependencies]`, `[features]`) without fixing crate order, file order, or TOML canonicalization for multi-crate rows (FD-01, FD-09, FD-11, FD-12, FD-15). Fixed alongside `D1P-013` on L9576.
- **Disposition:** **Accept**
- **Exact edit (plan):** Applied jointly with `D1P-013` on §41.5 L9576 (see `D1P-013` Exact edit above).
- **Clause survival check:** N/A (§41.5 schema comment).
- **Granular `br` changes:** Confirm `BD-004.04`, `BD-020`, and `BD-605` children implement the canonical crate/file/TOML ordering in §41.5 L9576.

### D1P-015 — Reconcile §41.3 V0+ admission gate cell with `X-R1-8`'s actual scope (`D2P-03`)
- **Sources:** cc_d2 D2P-03 (L46)
- **Family:** claude-only (cc_d2; verified here by Gemini)
- **Category:** 4
- **Verification:** Verified: §41.3 L9481 listed `X-R1-8 cargo metadata, week 1` for all of `FD-05–10, FD-18`, contradicting §41.4 L9517–L9527 and `BD-004` L13745 where `X-R1-8` covers `FD-08/09/10/18`, `FD-05` (`fs-vvreg`) is checked by `G-SUB-01` smoke (`BD-005`), `FD-06` (`fs-voi`) sits behind `G-GYM-08`, and `FD-07` (`fs-surrogate`) is consumer-gated.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§41.3 V0+ admission gate scope* (starts L9481):
    - Current:
      ```markdown
      | frankensim V0+ (FD-05–10, FD-18) | Consume, Tier A\* | fs-vvreg, fs-voi (behind G-GYM-08), fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern, fs-surrogate, fs-rand | same rev | X-R1-8 `cargo metadata`, week 1 | The consuming feature stays off (ADR-016.11) |
      ```
    - Replacement:
      ```markdown
      | frankensim V0+ (FD-05–10, FD-18) | Consume, Tier A\* | fs-vvreg, fs-voi (behind G-GYM-08), fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern, fs-surrogate, fs-rand | same rev | X-R1-8 `cargo metadata` (week 1: FD-08/09/10/18); G-SUB-01 smoke (FD-05); G-GYM-08 (FD-06); consumer-gated (FD-07; beads D1) | The consuming feature stays off (ADR-016.11) |
      ```
- **Clause survival check:** N/A (§41.3 summary table).
- **Granular `br` changes:** Confirm `BD-004.05` (`fc-bd-004-vhh.5`) aligns with the clarified §41.3 cell.

### D1P-016 — Clarify `BD-004` rev-less `Cargo.lock` clause hand-off to descendant `BD-020` (`D2P-04`)
- **Sources:** cc_d2 D2P-04 (L53)
- **Family:** claude-only (cc_d2; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified at `BD-004` L13745 and `BD-020` L13770: `BD-004` closes in Week 1 before its descendant `BD-020` builds `check-stack-lock`, yet `BD-004`'s Done-when said `and a Cargo.lock source on a rev-less row fails the check`. `BD-020`'s Done-when already owns that planted arm (`a planted source on a rev-less row … fail`).
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.3 BD-004 rev-less row hand-off to BD-020* (starts L13745):
    - Current:
      ```markdown
      the other suite rows (FD-17, FD-19, FD-21…35) stay rev-less until the bump PR that opens their first consumer (§41.6), and a `Cargo.lock` source on a rev-less row fails the check (R3 review).
      ```
    - Replacement:
      ```markdown
      the other suite rows (FD-17, FD-19, FD-21…35) stay rev-less until the bump PR that opens their first consumer (§41.6), verified here by lock-shape validation and enforced against `Cargo.lock` by `check-stack-lock` (BD-020's planted arm, where a `Cargo.lock` source on a rev-less row fails the check; R3 review; beads D1).
      ```
- **Clause survival check:** Full rev-less rule survives verbatim: `BD-004` verifies lock-shape; `BD-020` enforces the `Cargo.lock` planted arm.
- **Granular `br` changes:** Update `BD-004` (`fc-bd-004-vhh`) container Done-when together with §56.3 L13745; `BD-004.05/.08` already match.

### D1P-017 — Clarify §41.7 source-admission failures as gate `FAIL` outcomes, not §29.6 runtime refusal codes (`D2P-05`)
- **Sources:** cc_d2 D2P-05 (L61)
- **Family:** claude-only (cc_d2; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §41.7 L9774–L9775 and §29.6 L6422: §41.7 describes build/source admission (`G-SUB-01`), not runtime `fchem` claim refusal (`§6.0`). Runtime binary-attestation failures already have `FCHEM-WK-ATTESTATION` (§29.6 L6420). Per `D1_LEAD_RULINGS.md` Q-4, do not mint new §29.6 codes for build-gate failures; clarify §41.7 to state gate outcome `FAIL`.
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§41.7 clarify gate FAIL outcomes vs runtime refusal* (starts L9774):
    - Current:
      ```markdown
      revision with a usable branch HEAD returns `Unavailable` before compiling; a wrong blob is refused; the authorized
      bundle and matching API control pass. A changed relevant input rejects the old receipt, even when the new API compiles.
      ```
    - Replacement:
      ```markdown
      revision with a usable branch HEAD returns `Unavailable` before compiling; a wrong blob fails admission (gate outcome `FAIL`, no §29.6 runtime code minted; beads D1); the authorized
      bundle and matching API control pass. A changed relevant input fails old-receipt reuse (`FAIL`), even when the new API compiles.
      ```
- **Clause survival check:** N/A (§41.7 test specification).
- **Granular `br` changes:** None (`BD-004.07` already implements gate outcomes `Unavailable` and `FAIL` with no invented code).

### D1P-018 — Scope §41.5 `Cargo.lock` source-row check to git and path sources (`D2P-06`)
- **Sources:** cc_d2 D2P-06 (L68)
- **Family:** claude-only (cc_d2; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §41.5 L9606–L9607: literal `every source matches a row that carries a rev` would reject every transitive crates.io dependency of `fs-qty` or `asupersync`. Scoping row-matching to git and path sources while checking transitive registry packages via §41.6's lock-change rule and `forbidden_packages` matches `BD-020.03/.07`.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§41.5 Cargo.lock source check scoped to git/path sources* (starts L9606):
    - Current:
      ```markdown
      probe's lock through its recorded retirement (R6 review). It checks that every source
      matches a row that carries a rev (a suite row gets its rev in the bump PR that opens its first consumer, §41.6), that
      ```
    - Replacement:
      ```markdown
      probe's lock through its recorded retirement (R6 review). It checks that every git and path source
      matches a row that carries a rev (transitive crates.io registry packages are checked by the lock-change rule §41.6 and the forbidden-package list; a suite row gets its rev in the bump PR that opens its first consumer, §41.6; beads D1), that
      ```
- **Clause survival check:** N/A (§41.5 prose; strengthens clarity without loosening lock-change or forbidden-package checks).
- **Granular `br` changes:** None (`BD-020.03` and `BD-020.07` already implement this exact rule).

### D1P-019 — Assign `BD-088` to register the CGR-05 §38.1 ledger-closure tolerance in `fchem-gate-tolerances.toml` (`D2P-07`)
- **Sources:** cc_d2 D2P-07 (L76)
- **Family:** claude-only (cc_d2; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: `BD-130` L13982 requires §38.1's four ledgers to close within their CGR-05 tolerance in `fchem-gate-tolerances.toml`, `BD-088` L13895 is the first bead running GF-54's four-ledger closure, and `is_anc(BD-088, BD-130) == True`. Registering the row in `BD-088` before GF-54 runs satisfies CGR-05 for both.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.4 BD-088 register §38.1 CGR-05 ledger-closure tolerance* (starts L13895):
    - Current:
      ```markdown
      GF-54, the two-phase subcooled case, with its four ledgers closing (the 10 mm accounting-plane arm included, PD-222 failing)
      ```
    - Replacement:
      ```markdown
      GF-54, the two-phase subcooled case, with its four ledgers closing within the CGR-05 ledger-closure tolerance registered by BD-088 in `fchem-gate-tolerances.toml` before GF-54 runs and reused by BD-130 (the 10 mm accounting-plane arm included, PD-222 failing; beads D1)
      ```
- **Clause survival check:** All existing `BD-088` clauses survive verbatim; tolerance registration is additive.
- **Granular `br` changes:** Update `BD-088` (`fc-bd-088-m67`) container Done-when together with §56.4 L13895 and add the `fchem-gate-tolerances.toml` registration step to `BD-088`'s GF-54 child; `BD-130.05` reads it.

### D1P-020 — Add plan edge `BD-064 → BD-059` (`fchem-claims.json` for journey runner and `BD-065`)
- **Sources:** cc_e1 P-064-1 (L186), P-065-1 (L189)
- **Family:** claude-only (cc_e1; verified here by Gemini)
- **Category:** 1
- **Verification:** Verified via `plan_beads_parse.py` and combined projection: `BD-059` (WP-28, L13842) sits above `BD-064` (WP-31, L13854); WP-31 already draws on WP-28 (`DRAWS-OK`, 0 mismatches); `is_anc(BD-064, BD-065) == True` and `is_anc(BD-064, BD-068) == True`, so this single edge gives `fchem-claims.json` to `BD-064`, `BD-065`, and `BD-068` with zero cycles and unchanged longest chains (`7, 27, 42 and 52`).
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.3 BD-064 add dep BD-059* (starts L13854):
    - Current:
      ```markdown
      | BD-064 | `xtask journey` runner and the `fchem-vv` journey target | WP-31 | BD-018, BD-058, BD-029, BD-049 |
      ```
    - Replacement:
      ```markdown
      | BD-064 | `xtask journey` runner and the `fchem-vv` journey target | WP-31 | BD-018, BD-058, BD-029, BD-049, BD-059 |
      ```
- **Clause survival check:** No Done-when text changed; dependency edge strictly additive.
- **Granular `br` changes:** Run `br dep add fc-bd-064-qy5 fc-bd-059-14t`; update `BD-064.06` and `BD-065.06` to depend directly on `BD-059`'s `fchem-claims.json` (dropping non-ancestor waits).

### D1P-021 — Add plan edge `BD-074 → BD-064` (executed `xtask journey` example receipt); reject `BD-048`/`BD-054` edges
- **Sources:** cc_e1 D1b-E1-P05 (L171)
- **Family:** claude-only (cc_e1; verified here by Gemini)
- **Category:** 1
- **Verification:** Verified: `BD-074` (WP-39, L13864) Done-when requires the README to link the executed `xtask journey` example receipt produced by `BD-064` (WP-31, L13854). WP-39 draws on WP-31 (`DRAWS-OK`), L13854 < L13864, 0 cycles, chains unchanged. Reject edges to `BD-048` / `BD-054`: `BD-074` only documents their check names in developer docs, requiring no execution output from them.
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.3 BD-074 add dep BD-064* (starts L13864):
    - Current:
      ```markdown
      | BD-074 | Delivery records and developer docs, M0 | WP-39 | BD-027, BD-016 |
      ```
    - Replacement:
      ```markdown
      | BD-074 | Delivery records and developer docs, M0 | WP-39 | BD-027, BD-016, BD-064 |
      ```
- **Clause survival check:** No Done-when text changed; dependency edge strictly additive.
- **Granular `br` changes:** Run `br dep add fc-bd-074-sfc fc-bd-064-qy5`; remove non-ancestor wait for `BD-064` in `BD-074`'s README child.

### D1P-022 — Add plan edge `BD-071 → BD-017` (`check-schedule` for `OPEN-OWN-09`); reject `BD-071 → BD-054`
- **Sources:** cc_e1 P-071-1 (L197), P-071-2 (L199)
- **Family:** claude-only (cc_e1; verified here by Gemini)
- **Category:** 1
- **Verification:** Verified: `BD-071` (WP-37, L13861) Done-when explicitly requires `the §44.3 rows re-checked if -09 takes the merges` via `BD-017`'s `check-schedule` (WP-27, L13766). WP-37 draws on WP-27 (`DRAWS-OK`), L13766 < L13861, 0 cycles, chains unchanged. Reject `P-071-2` (`BD-071 → BD-054`): WP-37 does not draw on WP-08, and `BD-071` moves no pack itself (`BD-071.05` keeps its non-blocking hand-off note).
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.3 BD-071 add dep BD-017* (starts L13861):
    - Current:
      ```markdown
      | BD-071 | OPEN-OWN-03, -07, -09 and -13 (c), (d), (e) | WP-37 | BD-001, BD-013 |
      ```
    - Replacement:
      ```markdown
      | BD-071 | OPEN-OWN-03, -07, -09 and -13 (c), (d), (e) | WP-37 | BD-001, BD-013, BD-017 |
      ```
- **Clause survival check:** No Done-when text changed; `BD-071 → BD-017` edge strictly additive.
- **Granular `br` changes:** Run `br dep add fc-bd-071-05q fc-bd-017-npz`; remove non-ancestor wait in `BD-071.04` (`check-schedule` is now ancestor-backed); keep `BD-071.05` non-blocking.

### D1P-023 — Reword `BD-450` e2e fixture from `SlotClaim` to `ChemClaim` (reject `BD-450 → BD-048` edge)
- **Sources:** cc_e1 P-450-1 (L182)
- **Family:** claude-only (cc_e1; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified: `BD-450` (WP-05, L13843) builds `GrantSet` over `fchem-claim` (`BD-047`, its ancestor), while `SlotClaim` lives in `BD-048` (WP-10). Adding `BD-450 → BD-048` violates §55.1 Draws-on (`WP-05` does not draw on `WP-10`). Testing on a fixture `ChemClaim` in `BD-450` and rerunning on the live M1 `SlotClaim` plateau bracket at `BD-136` (already in `BD-450` and `BD-136` Done-when) preserves full coverage cleanly.
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.3 BD-450 SlotClaim -> ChemClaim* (starts L13843):
    - Current:
      ```markdown
      e2e: an integration test over a fixture `J0-network`/network `SlotClaim` with a test-only policy fingerprint
      ```
    - Replacement:
      ```markdown
      e2e: an integration test over a fixture `J0-network`/network `ChemClaim` (BD-047; `SlotClaim` lives in BD-048 and is rerun on the live plateau bracket at BD-136; beads D1) with a test-only policy fingerprint
      ```
- **Clause survival check:** All `BD-450` tests and the `BD-136` live plateau-bracket rerun survive intact; only the M0 fixture type shifts to ancestor `BD-047`'s `ChemClaim`.
- **Granular `br` changes:** Update `BD-450` (`fc-bd-450-bes`) container Done-when together with §56.3 L13843, and update `BD-450.10` to use `ChemClaim`.

### D1P-024 — Add plan edge `BD-106 → BD-102` (`INV-GYM-18` cumulative lineage charging)
- **Sources:** cc_e2 BD-106 #17 (L420)
- **Family:** claude-only (cc_e2; verified here by Gemini)
- **Category:** 1
- **Verification:** Verified: `BD-106` (WP-22, L13924) Done-when requires cumulative charging under `INV-GYM-18` (`FCHEM-GYM-CHUNKING`), which `BD-102` (same WP-22, L13920) builds. L13920 < L13924, `SAME-WP` (`DRAWS-OK`), 0 cycles, chains unchanged.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.4 BD-106 add dep BD-102* (starts L13924):
    - Current:
      ```markdown
      | BD-106 | Month-6 red-team campaign | WP-22 | BD-103, BD-105 |
      ```
    - Replacement:
      ```markdown
      | BD-106 | Month-6 red-team campaign | WP-22 | BD-103, BD-105, BD-102 |
      ```
- **Clause survival check:** No Done-when text changed; dependency edge strictly additive.
- **Granular `br` changes:** Run `br dep add fc-bd-106-st4 fc-bd-102-x36`; remove the unrelated-ancestor workaround in `BD-106`'s children.

### D1P-025 — Amend §50.0 L12112 for 26 M1 gate beads outside `BD-084`'s descendants (`gate_evidence` ingested at `BD-142`)
- **Sources:** cc_e2 #1 (BD-116 L359), #2 (BD-117 L365), #3 (BD-502 L369, withdrawn L95), #4 (BD-118 L372), #7 (BD-505 L384), #9 (BD-101 L389, withdrawn L95), #11 (BD-102 L397, withdrawn L95), #12 (BD-120 L401), #13 (BD-451 L406), #15 (BD-452 L413), #18 (BD-121 L423), #19 (BD-554 L426), #20 (BD-555 L429), #21 (BD-122 L432), #22 (BD-610 L435), #23 (BD-124 L438), #25 (BD-126 L444), #26 (BD-453 L447), #27 (BD-559 L450), #28 (BD-560 L453), #31 (BD-125 L463), #32 (BD-557 L466), #34 (BD-127 L473), #35 (BD-556 L477), #36 (BD-128 L480), #37 (BD-454 L483), plus uncopied top-section notes for BD-401 (L232), BD-114 (L236–237), BD-350 (L261)
- **Family:** claude-only (cc_e2; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified via `plan_beads_parse.py`: (1) `BD-084` IS already an ancestor of `BD-502`, `BD-101`, `BD-102` (withdrawn at `cc_e2` L95); (2) adding 26 edges to `BD-084` (WP-21, outside the 35-WP SCC) would violate §55.1 Draws-on across almost every M1 work package; (3) all 26 remaining M1 gate beads AND `BD-084` are verified ancestors of `BD-142` (`is_anc(..., BD-142) == True`). One sentence in §50.0 L12112 lets M1 beads outside `BD-084`'s descendants close on candidate-bound `docs/delivery/` `gate_evidence` records (`BD-063` form) ingested into `fchem-ledger` at `BD-142` (matching `D1P-027`).
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§50.0 M1 gate-record rule for beads outside BD-084's descendants* (starts L12112):
    - Current:
      ```markdown
      - Gate records are `fchem-ledger` entries from M1 and registry `gate_evidence` before; phases follow ADR-017.
      ```
    - Replacement:
      ```markdown
      - Gate records are `fchem-ledger` entries from M1 and registry `gate_evidence` before; phases follow ADR-017. M1 gate beads outside `BD-084`'s descendants close on candidate-bound `docs/delivery/` `gate_evidence` records (`BD-063` form) that `BD-142` ingests into `fchem-ledger` at the M1 exit (beads D1).
      ```
- **Clause survival check:** N/A (§50.0 rule; strengthens durability by guaranteeing `BD-142` ledger ingestion without false waits).
- **Granular `br` changes:** In the close-out/record children of those 26 M1 beads (`BD-116, 117, 118, 120, 451, 452, 121, 554, 555, 122, 610, 124, 126, 453, 559, 560, 125, 557, 127, 556, 128, 454, 505, 401, 114, 350`), drop any blocking `cited when BD-084 closes` wait in favour of `written as docs/delivery/ gate_evidence (BD-063 form), ingested into fchem-ledger at BD-142`.

### D1P-026 — Clarify minimal UA chain bonded terms in `BD-119` vs general all-atom bonded terms in `BD-188`
- **Sources:** cc_e2 BD-119 #5 (L375)
- **Family:** claude-only (cc_e2; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified: `BD-119` (§56.4 L13949) runs a 24-bead united-atom n-alkane chain, which requires minimal harmonic bonds/angles and Ryckaert–Bellemans torsions, while `BD-188` (§56.5 L14121) extends the probe to general all-atom bonded terms, electrostatics and all-atom force fields. Clarifying `BD-119` eliminates the apparent conflict.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.4 BD-119 UA chain bonded terms* (starts L13949):
    - Current:
      ```markdown
      | BD-119 | W7 pilot engine in `probes/w7-md-pilot/` | WP-15 | BD-072, BD-030, BD-009 | United atom, no Coulomb, NVT then NPT;
      ```
    - Replacement:
      ```markdown
      | BD-119 | W7 pilot engine in `probes/w7-md-pilot/` | WP-15 | BD-072, BD-030, BD-009 | United atom (minimal harmonic bonds/angles and Ryckaert–Bellemans torsions for the UA chain; general all-atom bonded terms and electrostatics stay in BD-188; beads D1), no Coulomb, NVT then NPT;
      ```
- **Clause survival check:** All existing `BD-119` and `BD-188` clauses survive verbatim.
- **Granular `br` changes:** Update `BD-119` (`fc-bd-119-cnj`) container Done-when together with §56.4 L13949; `BD-119`'s UA-chain children already implement this.

### D1P-027 — Designate `BD-135` as single F-E2 scorer / `KILL-WEDGE-11` decider and record `BD-142` M1 hand-offs
- **Sources:** cc_e2 BD-142 #29 (L456), #30 (L458); cc_d2 Q-09 (L108)
- **Family:** claude-only (cc_e2 + cc_d2; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified via `plan_beads_parse.py`: `BD-124` and `BD-125` are NOT ancestors of `BD-130`, so `BD-130` cannot score F-E2; however, `BD-124`, `BD-125`, `BD-130`, and `BD-082` are ALL ancestors of `BD-135` (`is_anc == True` for all 4). Designating `BD-135` in §37.5 row 6 and §56.4 `BD-135` aligns `BD-130`, `BD-135`, `BD-142`, and `D1_LEAD_RULINGS.md` Q-09, while updating `BD-142` records `BD-135`'s F-E2 disposition, M1 `gate_evidence` ledger ingestion (`D1P-025`), and ancestor M1 hand-offs.
- **Disposition:** **Accept**
- **Exact edit (plan):** (3 targeted replacements, each verified to match once at `5a782fe`)
  - *§37.5 row 6 name BD-135 as F-E2 scorer* (starts L8401):
    - Current:
      ```markdown
      | | 6 | F-E2 (±25% on held-out PCM-composite benchmarks) is scored, given an admitted worker and ≥ 5 rights-cleared benchmarks admitted by month 4 |
      ```
    - Replacement:
      ```markdown
      | | 6 | F-E2 (±25% on held-out PCM-composite benchmarks) is scored by BD-135 (the first bead with BD-124, BD-125, BD-130 and BD-082 as ancestors; beads D1), given an admitted worker and ≥ 5 rights-cleared benchmarks admitted by month 4 |
      ```
  - *§56.4 BD-135 add F-E2 scoring & KILL-WEDGE-11 disposition* (starts L13989):
    - Current:
      ```markdown
      The receipt census shows ≥ 3 distinct `PROT-*` protocol cards green at HEAD with INV-WEDGE-04 fresh receipts (BD-133's GC Tg coupon carries no `PROT-*` card and is not counted toward the 3 protocols; beads R1); otherwise KILL-WEDGE-06 fires.
      ```
    - Replacement:
      ```markdown
      The receipt census shows ≥ 3 distinct `PROT-*` protocol cards green at HEAD with INV-WEDGE-04 fresh receipts (BD-133's GC Tg coupon carries no `PROT-*` card and is not counted toward the 3 protocols; beads R1); otherwise KILL-WEDGE-06 fires. On the admitted-worker path with ≥ 5 benchmarks (BD-124), BD-135 scores F-E2 through BD-130's J-A-01 chain and records KILL-WEDGE-11's final M1 disposition (beads D1).
      ```
  - *§56.4 BD-142 add ledger ingestion & ancestor hand-offs* (starts L14004):
    - Current:
      ```markdown
      the phase review lists the defaults in force (R2 review) |
      ```
    - Replacement:
      ```markdown
      all M1 `docs/delivery/` `gate_evidence` records written outside BD-084's descendants are ingested into `fchem-ledger` (§50.0), BD-135's F-E2/KILL-WEDGE-11 disposition and ancestor M1 hand-offs recorded at exit, and the phase review lists the defaults in force (R2 review; beads D1) |
      ```
- **Clause survival check:** All existing §37.5 row 6, `BD-135`, and `BD-142` clauses survive verbatim; F-E2 scoring and ingestion are strictly additive.
- **Granular `br` changes:** Update `BD-135` (`fc-bd-135-qdmm`) and `BD-142` (`fc-bd-142-vjyv`) container Done-whens together with §56.4; move F-E2 scoring on the admitted path from `BD-142.02` into a `BD-135` child (with `BD-142.02` citing `BD-135`'s recorded F-E2/KILL-WEDGE-11 receipt).

### D1P-028 — Add explicit unadmitted-worker form to `BD-351` (`G-PROT-50` small-strain honest control)
- **Sources:** cc_e2 BD-351 #10 (L391)
- **Family:** claude-only (cc_e2; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified: §43.4 rule 1 forbids PASS on a continuum-backed result while the worker is unadmitted, yet `BD-082` is neither an ancestor nor a descendant of `BD-351` (L13987). Allowing the analytic closed-form GF-03 arm to pass in `BD-351` while recording the worker-backed continuum arm `Unavailable` until `BD-082` admits the worker respects §43.4 without adding an illegal cross-WP edge.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.4 BD-351 unadmitted-worker form* (starts L13987):
    - Current:
      ```markdown
      logs the 50% and 90% `FCHEM-PROT-STRAIN-DOMAIN` refusals and the small-strain pass in JSON-lines (adopted and rerun inside `data/journeys/j-a-04/` by BD-186; beads R1) |
      ```
    - Replacement:
      ```markdown
      logs the 50% and 90% `FCHEM-PROT-STRAIN-DOMAIN` refusals and the small-strain pass in JSON-lines (analytic closed-form GF-03 passes while the worker is unadmitted, with the worker-backed continuum arm recorded `Unavailable` under §43.4 until BD-082 admits the worker; adopted and rerun inside `data/journeys/j-a-04/` by BD-186; beads R1; beads D1) |
      ```
- **Clause survival check:** All existing `BD-351` clauses survive verbatim; unadmitted-worker branch is additive and fail-closed.
- **Granular `br` changes:** Update `BD-351` (`fc-bd-351-g315`) container Done-when together with §56.4 L13987; `BD-351`'s children already follow this default.

### D1P-029 — Reject remaining Lane 2 cross-WP / unrelated-bead edge proposals (`BD-505`, `BD-134`, `BD-104`, `BD-124`)
- **Sources:** cc_e2 #6 (BD-505 L380), #8 (BD-134 L386), #14 (BD-104 L409), #24 (BD-124 RISK-07 L441)
- **Family:** claude-only (cc_e2; verified here by Gemini)
- **Category:** 1
- **Verification:** Verified via `plan_beads_parse.py`: (1) `BD-505` (#6): `BD-402` and `BD-159` are descendants of `BD-505`—an edge would create a cycle; `BD-505.07`'s self-contained honest stochastic control stands; (2) `BD-134` (#8): `BD-096` (WP-19) is unrelated to `BD-134` (WP-33), and `BD-134`'s §56.4 row does not mandate `fchem-gym`'s moved harness (bead-owned harness fixture stands); (3) `BD-104` (#14): `BD-505` is unrelated to `BD-104`, and `BD-104` only needs a declared effect size (no CGR-80 code dep); (4) `BD-124` (#24): `BD-123` is unrelated to `BD-124`, and `BD-142` cites both `BD-123` and `BD-124` together.
- **Disposition:** **Reject**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (rejected; defaults in children stand).
- **Granular `br` changes:** None (existing fail-closed child defaults stand; drop any blocking wait on `BD-123` from `BD-124`'s RISK-07 child).

### D1P-030 — Codify shared L1 `fchem-claim`/`fchem-registry` registration rule in §56.0 rule 3 (`BD-147/148/187/303/304/504`)
- **Sources:** cc_e2 #33 (BD-148 L470), #39 (BD-147 L490); cc_e3 P-C-02 (BD-187 L107), P-C-05 (BD-304 L118)
- **Family:** claude-only (cc_e2 + cc_e3; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: (1) `BD-148` (L14075) sits ABOVE `BD-303` (L14134), so `BD-148 → BD-303` is topologically impossible; (2) `BD-147` and `BD-504` both cite §9.7 L1951's `ForecastRegistrationRef`/`MechanismBankRef`; (3) `BD-141` IS an ancestor of `BD-187` (`is_anc == True`), and `BD-187.04` registers `FCHEM-DUR-CHEMICAL-SET` in `fchem-claim`; (4) `BD-304.04` registers `initial_water`'s consumer `SlotSpec` in `fchem-claim`. Codifying the shared-L1 first-consumer registration rule in §56.0 rule 3 resolves all four without illegal edges.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.0 rule 3 shared L1 registration convention* (starts L13562):
    - Current:
      ```markdown
      the crate must appear in `crates_exercised` within 14 days of crate creation (§44.2;
      ```
    - Replacement:
      ```markdown
      the crate must appear in `crates_exercised` within 14 days of crate creation (§44.2; shared L1 `fchem-claim`/`fchem-registry` types, `SlotSpec` entries and refusal codes required by an M2 bead without an upstream owner—such as `ForecastRegistrationRef`/`MechanismBankRef` in BD-147/BD-504, `FCHEM-DUR-CHEMICAL-SET` in BD-187, `initial_water` in BD-304, and cellular input `SlotSpec`s in BD-148/BD-303—are registered by the first consuming bead in topological order under `crate:fchem-claim` and reused by later beads; beads D1;
      ```
- **Clause survival check:** All existing §56.0 rule 3 clauses survive verbatim; shared-L1 rule is purely additive.
- **Granular `br` changes:** Add `crate:fchem-claim` to `BD-187` (`fc-bd-187-ca5r`) and `BD-304` (`fc-bd-304-f8a3`) containers (`D1P-035`); remove any `cited when BD-303 closes` wait from `BD-148.03` (registers shared L1 cellular input `SlotSpec`s in `fchem-claim` directly).

### D1P-031 — Add missing M2/M3 journey directory names (`j-a-02/03/05`, `j-b-04/05`) to §37.2
- **Sources:** cc_e2 #38 (BD-145 L486); cc_e3 Q-A-02 (L134)
- **Family:** claude-only (cc_e2 + cc_e3; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §37.2 L8249–L8270: the directory tree listed `j-a-01-touch/`, `j-a-04/`, `j-a-rise/`, `j-b-01-network/`, `j-b-02-coating-refusal/`, `j-b-03-coating-dma/`, `j-b-film-cure/`, omitting `j-a-02/`, `j-a-03/`, `j-a-05/`, `j-b-04/`, and `j-b-05/`. Because `BD-170` is a descendant of `BD-145`, `BD-145` could not adopt a directory name from `BD-170`. Naming all five directories directly in §37.2 fixes both `BD-145` and `cc_e3` Q-A-02.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§37.2 canonical data/journeys/ directory names* (starts L8266):
    - Current:
      ```markdown
      ├── j-a-04/                        # J-A-04, compression set (BD-186, BD-187; beads R1)
      ├── j-a-rise/                      # J-A-03 process stage J0-rise (BD-305; beads R1)
      ```
    - Replacement:
      ```markdown
      ├── j-a-02/                        # J-A-02, PCM thermal recharge (BD-170, BD-400; beads D1)
      ├── j-a-03/                        # J-A-03, foam mechanical/network stage (BD-145, BD-170; beads D1)
      ├── j-a-04/                        # J-A-04, compression set (BD-186, BD-187; beads R1)
      ├── j-a-05/                        # J-A-05, cycling retention (FW-12; beads D1)
      ├── j-a-rise/                      # J-A-03 process stage J0-rise (BD-305; beads R1)
      ├── j-b-04/                        # J-B-04, tack / surface-haptics screening (BD-171; beads D1)
      ├── j-b-05/                        # J-B-05, coating durability & mechanism discrimination (BD-172; beads D1)
      ```
- **Clause survival check:** N/A (§37.2 directory tree).
- **Granular `br` changes:** Confirm `BD-145`, `BD-152.10`, `BD-153`, `BD-170`, `BD-171`, `BD-172`, and `FW-12.02` use these exact directory paths.

### D1P-032 — Fix `NS-08` chemical compression-set refusal code in §5 (L799, L913) to `FCHEM-DUR-CHEMICAL-SET`
- **Sources:** cc_e3 P-C-01 (L102) & Q-C-03 (L170)
- **Family:** claude-only (cc_e3; verified here by Gemini)
- **Category:** 4
- **Verification:** Verified: §5 L799 and L913 (`NS-08`) cited `FCHEM-PROT-NO-ADMITTED-RUNG` for the chemical part of compression set, directly contradicting `BD-187` §56.5 L14126 (`FCHEM-DUR-CHEMICAL-SET`). Updating §5 L799 & L913 aligns scenario and bead.
- **Disposition:** **Accept**
- **Exact edit (plan):** (2 targeted replacements, each verified to match once at `5a782fe`)
  - *§5 L799 NS-08 summary table code* (starts L799):
    - Current:
      ```markdown
      | NS-08 | "Give me years of life" for the foam | Product engineer | M2 shell; M5 scored | Forecast object; Estimated (physical set) | FCHEM-DUR-SERVICE-LIFE, FCHEM-PROT-NO-ADMITTED-RUNG, FCHEM-DUR-MECHANISM-CHANGE |
      ```
    - Replacement:
      ```markdown
      | NS-08 | "Give me years of life" for the foam | Product engineer | M2 shell; M5 scored | Forecast object; Estimated (physical set) | FCHEM-DUR-SERVICE-LIFE, FCHEM-DUR-CHEMICAL-SET, FCHEM-DUR-MECHANISM-CHANGE |
      ```
  - *§5 L913 NS-08 prose code* (starts L913):
    - Current:
      ```markdown
      part (network breakdown and re-formation under held strain; C086) refused with `FCHEM-PROT-NO-ADMITTED-RUNG`, naming
      the coupon test;
      ```
    - Replacement:
      ```markdown
      part (network breakdown and re-formation under held strain; C086) refused with `FCHEM-DUR-CHEMICAL-SET` (beads D1), naming
      the coupon test;
      ```
- **Clause survival check:** N/A (§5 scenario table and prose).
- **Granular `br` changes:** Confirm `BD-187.06` (`fc-bd-187-ca5r.6`) expects `FCHEM-DUR-CHEMICAL-SET` cleanly (no dual-code fallback needed).

### D1P-033 — Fix `KILL-WEDGE-06` §40.2 L9364 freeze scope from `[F]/[M]` to `[M]` (matching §51.1 & §54.10)
- **Sources:** cc_e2 BD-135 Q#33 (L586)
- **Family:** claude-only (cc_e2 Question upgraded to Plan defect by Gemini)
- **Category:** 4
- **Verification:** Verified: §40.2 L9364 read `Freeze new crates and all [F]/[M] lanes`, contradicting §51.1 (`KILL-WEDGE-06`), §54.3 L12991, and §54.10 L13125, all of which freeze `new crates, new rows and all [M] lanes` (never `[F]` flagship wedge lanes). Fixing L9364 removes a direct contradiction.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§40.2 L9364 KILL-WEDGE-06 [F]/[M] -> [M]* (starts L9364):
    - Current:
      ```markdown
      | Month 6 | KILL-WEDGE-06 (< 3 protocols green) and KILL-VV-01 (< half the wedge rows green) | Freeze new crates and all [F]/[M] lanes |
      ```
    - Replacement:
      ```markdown
      | Month 6 | KILL-WEDGE-06 (< 3 protocols green) and KILL-VV-01 (< half the wedge rows green) | Freeze new crates, new rows and all [M] lanes (per §54.10; beads D1) |
      ```
- **Clause survival check:** N/A (§40.2 summary table).
- **Granular `br` changes:** None (`BD-135.11` already implemented §51.1's wording).

### D1P-034 — Include `CG3-05` worker arm (`BD-089`) in `BD-136` L13995 & §54.3 L12990 KILL-WK-03 / No-runner deferrals
- **Sources:** cc_e2 BD-136 Q#36 (L593)
- **Family:** claude-only (cc_e2 Question upgraded to Plan defect by Gemini)
- **Category:** 2
- **Verification:** Verified: `CG3-05` has an M1 worker arm over `TemperatureShift` owned by `BD-089` (which already carries a No-runner form checked by `check_beads_dag.py`), yet `BD-136` L13995 and §54.3 L12990 listed only `CG1-01/03`, `CG2-01/02`, and `CG4-03/04` (and §54.3 L12990 omitted `BD-089` from the no-runner affected-beads list).
- **Disposition:** **Accept**
- **Exact edit (plan):** (3 targeted replacements, each verified to match once at `5a782fe`)
  - *§56.4 BD-136 include CG3-05 worker arm in KILL-WK-03 / No-runner deferrals* (starts L13995):
    - Current:
      ```markdown
      **KILL-WK-03 form:** after a G-WK-00 failure, the worker arms of CG1-01/03, CG2-01/02 and CG4-03/04 are published deferred with their blocked owners (BD-079 for CG1/CG2, BD-081 for CG4's live arms) and the live count is stated for the branch (§54.0 rule 2); under BD-183's **No-runner form**, close on the worker-free arms, list the process-backed arms of CG1-01/03, CG2-01/02 and CG4-03/04 as `Unavailable` and deferred,
      ```
    - Replacement:
      ```markdown
      **KILL-WK-03 form:** after a G-WK-00 failure, the worker arms of CG1-01/03, CG2-01/02, CG3-05 and CG4-03/04 are published deferred with their blocked owners (BD-079 for CG1/CG2, BD-089 for CG3-05's worker arm, BD-081 for CG4's live arms; beads D1) and the live count is stated for the branch (§54.0 rule 2); under BD-183's **No-runner form**, close on the worker-free arms, list the process-backed arms of CG1-01/03, CG2-01/02, CG3-05 and CG4-03/04 as `Unavailable` and deferred,
      ```
  - *§54.3 L12990 include CG3-05 worker arm & BD-089 in KILL-WK-03 / No-runner list* (starts L12990):
    - Current:
      ```markdown
      and, after a G-WK-00 failure, G-DATA-07 and the worker arms of CG1-01/03 and CG2-01/02 as deferred with owner BD-079, along with CG4-03/04's live arms with owner BD-081 (BD-136).
      ```
    - Replacement:
      ```markdown
      and, after a G-WK-00 failure, G-DATA-07 and the worker arms of CG1-01/03 and CG2-01/02 as deferred with owner BD-079, CG3-05's worker arm with owner BD-089, and CG4-03/04's live arms with owner BD-081 (BD-136; beads D1).
      ```
  - *§54.3 L12990 add BD-089 to no-runner affected-beads list* (starts L12990):
    - Current:
      ```markdown
      (§46.1; BD-183, BD-606, BD-081, BD-082, BD-088, BD-097, BD-110, BD-120, BD-130, BD-132, BD-136, BD-186 and BD-607).
      ```
    - Replacement:
      ```markdown
      (§46.1; BD-183, BD-606, BD-081, BD-082, BD-088, BD-089, BD-097, BD-110, BD-120, BD-130, BD-132, BD-136, BD-186 and BD-607).
      ```
- **Clause survival check:** All existing `BD-136` and §54.3 clauses survive verbatim; `CG3-05`/`BD-089` addition closes a deferral gap.
- **Granular `br` changes:** Update `BD-136` (`fc-bd-136-cez7`) container Done-when together with §56.4 L13995; `BD-136.07` already defers `CG3-05`'s worker arm.

### D1P-035 — Container `crate:*` label additions/fixes and `BD-606.13` live e2e hand-off across Lanes 1–3
- **Sources:** cc_e1 BD-079 (L209), BD-082 (L218), BD-087 (L222), BD-088 (L223), BD-089 (L226), BD-606 (L215), BD-192 Q#93 (L369); cc_e2 BD-146 Q#96 (L770); cc_e3 P-B-01 BD-191 (L98), P-C-03 BD-177 (L110), P-C-04 BD-302 (L114), Q-A-04 BD-501/BD-156 (L142), Q-A-07 BD-160 (L154), Q-A-08 BD-503 (L157)
- **Family:** claude-only (cc_e1 + cc_e2 + cc_e3; verified against .beads/issues.jsonl by Gemini)
- **Category:** 5
- **Verification:** Verified every container's current labels in `.beads/issues.jsonl`: each cited child legitimately modifies the named crate (e.g., `xtask` verbs in `BD-079/082/087/146/177`, `fchem-vv` worker test targets in `BD-088/089/160/503`, `fchem-admit`/`fchem-ledger` receipt isolation in `BD-191`, `fchem-gym` Cargo.toml edge in `BD-302`, `fchem-cli` verbs in `BD-156/501`, `fchem-claim` shared L1 registration in `BD-187/304` per `D1P-030`, while `BD-192` has no `BD-017` ancestor so its `crate:xtask` label is dropped). Also confirms `BD-606.13` runs `BD-183.10`'s deferred live e2e.
- **Disposition:** **Accept**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (`br`-only container labels and one child test scope; no §56 edit).
- **Granular `br` changes:** Add labels: `BD-079` (`fc-bd-079-qei`) `+crate:xtask`; `BD-082` (`fc-bd-082-lti`) `+crate:xtask`; `BD-087` (`fc-bd-087-s99`) `+crate:xtask`; `BD-088` (`fc-bd-088-m67`) `+crate:fchem-vv`; `BD-089` (`fc-bd-089-ysp`) `+crate:fchem-vv`; `BD-146` (`fc-bd-146-81wy`) `+crate:xtask`; `BD-156` (`fc-bd-156-ygmj`) `+crate:fchem-cli`; `BD-160` (`fc-bd-160-hvtp`) `+crate:fchem-vv`; `BD-177` (`fc-bd-177-metf`) `+crate:xtask`; `BD-187` (`fc-bd-187-ca5r`) `+crate:fchem-claim`; `BD-191` (`fc-bd-191-it56`) `+crate:fchem-admit, +crate:fchem-ledger`; `BD-302` (`fc-bd-302-yntd`) `+crate:fchem-gym`; `BD-304` (`fc-bd-304-f8a3`) `+crate:fchem-claim`; `BD-501` (`fc-bd-501-s1p3`) `+crate:fchem-cli`; `BD-503` (`fc-bd-503-hrir`) `+crate:fchem-vv`. Remove stale `crate:xtask` from `BD-192` (`fc-bd-192-f65`). Confirm `BD-606.13` includes `BD-183.10`'s deferred live child e2e.

### D1P-036 — Lane 1 & 3 scoping/parity notes (`BD-086` ratchet order, `BD-088` trace parity, `BD-091` refusals, `BD-310` §1.7)
- **Sources:** cc_e1 BD-086 (L221), BD-088 GF-01/GF-02b (L224), BD-091 (L227); cc_e3 P-C-06 BD-310 (L122)
- **Family:** claude-only (cc_e1 + cc_e3; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: (1) `BD-086` vs `BD-025` ratchet: `BD-086` tests `ProtocolCard` with a test-only dummy `Kernel` stub in `#[cfg(test)]` while the production ratchet stays at 0 until `BD-087` (default confirmed); (2) `BD-088` physical-trace parity: belongs to M3 lab round-trip / `MVC-2` (`FW-08`, §56.6 row 8), while `BD-088` runs synthetic trace parity (`G-GYM-02`); (3) `BD-091` psychophysical/forall-tol refusal: no new §29.6 code minted (`D1_LEAD_RULINGS.md` Q-4; not admitted / `FCHEM-GYM-GRID-SCOPE` stands); (4) `BD-310` vs `COVERAGE_CLOSURE.md` EXEMPT §1.7 row: §1.7 is an orientation summary; §28A.3's earned extension path is owned at M3–M5 by `FW-21`/`FW-24`/`FW-25`, not `BD-310` (M2 scope stays intact; note in `COVERAGE_CLOSURE.md`).
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (no plan edit required; confirms fail-closed child defaults and routes §28A.3 extension records to M3–M5).
- **Granular `br` changes:** Confirm `BD-086`, `BD-088`, `BD-091`, and `BD-310` child defaults stand; note `FW-08` owns physical-trace parity and `FW-21/24/25` own §28A.3 extension-path records.

### D1P-037 — Skipped §56.6 condition-phased rows (37, 48, 49) and ID-vs-row offset after row 36
- **Sources:** cc_f1 Cross-cutting #1 (L98), #2 (L104), FW-07 #32 (L249)
- **Family:** claude-only (cc_f1; already resolved by lead, verified here by Gemini)
- **Category:** 5
- **Verification:** Verified against `D1_LEAD_RULINGS.md` L84–L86 and `ROUND_D1f_cc_f3.md`: the lead already minted `FW-47` (row 37, SRM-QM entry), `FW-48` (row 48, budgeted campaigns), and `FW-49` (row 49, every phase) without renumbering `FW-37..46`, and `cc_f3` decomposed all three. `cc_f1` Cross-cutting Q1 is therefore **Overturned** so `FW-07.03` etc. cite `FW-47`/`FW-48`/`FW-49` by ID.
- **Disposition:** **Reject**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (already resolved in `br` and `docs/delivery/`).
- **Granular `br` changes:** Update `FW-07.03` (`fc-fw-07-qc1z.3`) and any `FW-01..23` children citing the three skipped rows as unminted to cite `FW-47`, `FW-48`, and `FW-49` by ID.

### D1P-038 — Resolve `FW-01` vs `FW-36` overlap, `FW-02` W2 network precondition, `PD-169` parity defect & `FD-19`
- **Sources:** cc_f1 Cross-cutting #3 (L108), FW-01 #4 (L118), #5 (L126), #7 (L133), #8 (L136), #9 (L139), FW-02 #14 (L162)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified at §56.6 L14160 (row 1 `FW-01`), L14161 (row 2 `FW-02`), and L14195 (row 36 `FW-36`): row 1 claimed `all 74 tier gates live` even though row 36 owns `CG2-60/61`, `CG3-60/61`, and `SpatialCure`, and row 2's W2 network pilot needs row 36's graph-first network builder. Also names `PD-169` (retyped `0.8333` on §17.1's >2.5% 1-4 Coulomb fixture) for OpenMM parity, notes `FD-19` `fsci-fft` admission before SPME builds, and assigns WP-15 to any post-kill `G-RUNG-07` re-run.
- **Disposition:** **Accept**
- **Exact edit (plan):** (2 targeted replacements, each verified to match once at `5a782fe`)
  - *§56.6 row 1 (FW-01) clarify overlap with row 36 (FW-36) & G-RUNG-07 re-run* (starts L14160):
    - Current:
      ```markdown
      | M3 | `fchem-rung-md` at united-atom scope (all-atom only if K2 granted entry), the G-RUNG-05 battery, the MD parts of CG3-09, CG4-02, CG5-05 and CGX-03 (CG3-09 and CG5-05 under their CGR-80 operating-characteristic envelopes with dispersed starting states; R3X review, EP-20); the probe folded in or frozen | WP-15, WP-28 | BD-120 (BET-09 passed) opens the row; BD-174 sets its scope; if KILL-RUNG-04 fired, the row stays gated until a passing G-RUNG-07 re-run | G-RUNG-05; all 74 tier gates live |
      ```
    - Replacement:
      ```markdown
      | M3 | `fchem-rung-md` at united-atom scope (all-atom only if K2 granted entry; FD-19 `fsci-fft` admitted before SPME builds), the core G-RUNG-05 battery (OpenMM parity planted defect PD-169, §17.1), the MD parts of CG3-09, CG4-02, CG5-05 and CGX-03 (CG3-09 and CG5-05 under their CGR-80 operating-characteristic envelopes with dispersed starting states; R3X review, EP-20); the probe folded in or frozen (row 36 adds CG2-60/61, CG3-60/61 and `SpatialCure`, and the 74-gate census closes jointly with row 36; beads D1) | WP-15, WP-28 | BD-120 (BET-09 passed) opens the row; BD-174 sets its scope; if KILL-RUNG-04 fired, the row stays gated until a passing G-RUNG-07 re-run owned by WP-15 | Core G-RUNG-05; 74 tier gates live jointly with row 36 |
      ```
  - *§56.6 row 2 (FW-02) W2 network-build precondition* (starts L14161):
    - Current:
      ```markdown
      | M3 | SR3 per-slot admission: W3 first, then W1; W2 a ≤ 2-pair advisory pilot | WP-10, WP-15 | G-RUNG-05 | G-RUNG-06 per slot; G-WEDGE-03 row 1 |
      ```
    - Replacement:
      ```markdown
      | M3 | SR3 per-slot admission: W3 first, then W1; W2 a ≤ 2-pair advisory pilot (network-cell W2 opens only after row 36's graph-first builder passes; beads D1) | WP-10, WP-15 | G-RUNG-05 (and row 36's builder for network W2) | G-RUNG-06 per slot; G-WEDGE-03 row 1 |
      ```
- **Clause survival check:** All row 1 and row 2 deliverables survive verbatim; scope split with row 36 prevents circular M3 exit.
- **Granular `br` changes:** Update `FW-01.14`, `FW-02.01`, and `FW-36` close-outs to reflect joint 74-gate closure and W2 network precondition; `FW-01` cites `PD-169` and gates SPME on `FD-19`.

### D1P-039 — Clarify §54.9 M3/M4 module recorder rule & unify M4 exit assembler (`FW-10`, `FW-11`, `FW-41`)
- **Sources:** cc_f1 FW-10 #47 (L316), FW-11 #52 (L336); cc_f2 FW-29-P3 (L175); cc_f3 FW-36-P1 (L88), FW-38-P2 (L111), FW-41-P1 (L138)
- **Family:** claude-only (cc_f1 + cc_f2 + cc_f3; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified at §54.9 L13087–L13104 and §56.6 L14169 (`FW-10`), L14170 (`FW-11`), L14201 (`FW-41`): M2/M3 beads (`BD-400`, `BD-403`, `FW-36`, `FW-38`) were listed as recorders for kills falling at month 24 (M4 exit), which would pin M3 epics open through M4, while `FW-10` and `FW-41` both covered K-PROMO and M4 exit assembly was split across `FW-07`/`FW-10`/`FW-11`. Designating §56.6 row 10 (`FW-10`) as the unified M4 exit assembler (coordinating K-PROMO with row 41) resolves all six proposals cleanly.
- **Disposition:** **Accept**
- **Exact edit (plan):** (2 targeted replacements, each verified to match once at `5a782fe`)
  - *§54.9 M3/M4 recorder rule & M2-bead rows* (starts L13088):
    - Current:
      ```markdown
      and G-WEDGE-04 row 5 checks it at the M4 exit for every module whose
      kill is due there; a module whose kill falls later is recorded as a design with its opening condition.
      ```
    - Replacement:
      ```markdown
      and G-WEDGE-04 row 5 checks it at the M4 exit for every module whose
      kill is due there (where an M2 or M3 bead builds the module, the M4 exit assembler in §56.6 row 10 records its month-24 graduation/shelving entry in BD-175's table, keeping the M3 bead free to close at M3; beads D1); a module whose kill falls later is recorded as a design with its opening condition.
      ```
  - *§56.6 row 10 (FW-10) clarify M4 assembler & row 41 K-PROMO link* (starts L14169):
    - Current:
      ```markdown
      K-PROMO after G-CLM-05, with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050) and its L12 arm; the verification bundle, completed independently of ER-V | WP-06, WP-07 | The sealed registration and outcome availability for each attempt | G-WEDGE-04 rows 1–4, row 4's no-ER-V fallback where needed |
      ```
    - Replacement:
      ```markdown
      K-PROMO admission after G-CLM-05 (coordinated with §56.6 row 41 for live endpoint confirmation), with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050) and its L12 arm; the verification bundle (exported via row 44's replay capsules when available), completed independently of ER-V; assembles the unified M4 exit record from rows 7, 11 and the §54.9 module verdicts (beads D1) | WP-06, WP-07 | The sealed registration and outcome availability for each attempt | G-WEDGE-04 rows 1–4, row 4's no-ER-V fallback where needed; unified M4 exit record |
      ```
- **Clause survival check:** All §54.9 and §56.6 row 10 obligations survive intact.
- **Granular `br` changes:** Update `FW-10`, `FW-11`, `FW-29.11`, `FW-36`, `FW-38`, and `FW-41` close-outs to coordinate through `FW-10`'s unified M4 exit record.

### D1P-040 — Add `c_p` and `k` MD analyses to §17.1 L3652 for `CG2-08`
- **Sources:** cc_f1 FW-01 #6 (L130)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: §48.5 `CG2-08` tests MD thermal properties including `c_p` and `k`, and §54.5 L13018 activates `CG2-08` at M3, yet §17.1 L3652's Analysis row listed only density, CED, MSD (`D_self`), and `Tg_MD` (and its Gate cell omitted `CG2-08`). Adding isobaric `c_p` and thermal conductivity `k` (Green–Kubo or NEMD) plus `CG2-08` closes the gap.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§17.1 add c_p and k MD analyses* (starts L3652):
    - Current:
      ```markdown
      and a Fickian-regime detector (log-log MSD slope near 1, else `FCHEM-RUNG-NON-FICKIAN`; Bujok's slopes were "significantly lower than 1", C104); Tg_MD(q, protocol) by bilinear fit | CG3-09; CG5-05 |
      ```
    - Replacement:
      ```markdown
      and a Fickian-regime detector (log-log MSD slope near 1, else `FCHEM-RUNG-NON-FICKIAN`; Bujok's slopes were "significantly lower than 1", C104); Tg_MD(q, protocol) by bilinear fit; isobaric heat capacity c_p (enthalpy fluctuation or finite-difference ⟨H⟩(T)) and thermal conductivity k (Green–Kubo heat-flux autocorrelation or NEMD) for CG2-08 (beads D1) | CG2-08; CG3-09; CG5-05 |
      ```
- **Clause survival check:** N/A (§17.1 MD analysis table).
- **Granular `br` changes:** Confirm `FW-01`'s `CG2-08` child includes `c_p` and `k` analyses per §17.1 L3652.

### D1P-041 — Seal `OPEN-RUNG-02` pass criteria; confirm `KILL-RUNG-07`, W1 refusal reuse & W3/W1 cohort defaults (`FW-02`)
- **Sources:** cc_f1 FW-02 #10 (L144), #11 (L150), #12 (L154), #13 (L157)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: (1) §53.1 L12643 `OPEN-RUNG-02` named the 15-molecule charge test without requiring pre-sealed thresholds—fixed in §53.1; (2) `KILL-RUNG-07` never-attempted under `OPEN-OWN-02` default is already governed by E036 (`UNMEASURED-KILLED`, `Unavailable`); (3) W1 ineligible candidate reuses `FCHEM-RUNG-OUT-OF-DOMAIN` (no new §29.6 code needed per `D1_LEAD_RULINGS.md` Q-4); (4) W3/W1 cohorts come from sealed `MVC-0`/`MVC-1`/`MVC-2` data (`Unavailable` if absent).
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§53.1 OPEN-RUNG-02 sealed pass criterion* (starts L12643):
    - Current:
      ```markdown
      | Offline test of library charges, QEq and NAGL-style charges against RESP/AM1-BCC fixtures on 15 urethane/ester/plasticizer molecules | Before W3 (≥ M3) |
      ```
    - Replacement:
      ```markdown
      | Offline test of library charges, QEq and NAGL-style charges against RESP/AM1-BCC fixtures on 15 urethane/ester/plasticizer molecules, with MAE/RMSE thresholds on partial charges, molecular dipole and condensed-phase density sealed before evaluation (beads D1) | Before W3 (≥ M3) |
      ```
- **Clause survival check:** N/A (§53.1 OPEN row; strengthens pre-registration).
- **Granular `br` changes:** Confirm `FW-02` children seal `OPEN-RUNG-02` thresholds pre-run and reuse `FCHEM-RUNG-OUT-OF-DOMAIN` for ineligible W1.

### D1P-042 — Add `PROT-PERM-01` §30.5 keys & `DiffusionKind::FickMutual`; clarify `G-ID-07` identity-partition parity (`FW-03`)
- **Sources:** cc_f1 FW-03 #15 (L169), #16 (L175), #17 (L179), #18 (L183), #19 (L187)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: (1) §23.3 L4901 marked `Permeability, D, S†` as new Part V keys, but §30.5 lacked their row and `DiffusionKind`—added `permeability_steady`, `diffusion_fick_mutual` (`DiffusionKind::FickMutual`, declared frame/basis), and `solubility_henry` to §30.5; (2) §50.1 L12138 `G-ID-07` left canonical-SMILES parity and fixture source ambiguous—clarified as exact **identity-partition equivalence** (plus ring/stereo/SMARTS semantics, never proprietary RDKit byte equality) on T-OPEN PolyMetriX + NIH-origin PubChem; (3) `fs-porous` (`FD-12`) stays gated until its worker admission.
- **Disposition:** **Accept**
- **Exact edit (plan):** (2 targeted replacements, each verified to match once at `5a782fe`)
  - *§30.5 add PROT-PERM-01 keys row* (starts L6715):
    - Current:
      ```markdown
      | `water_vapour_resistance`, `thermal_resistance`, `air_permeability`, `evaporative_heat_flux` | J-A's heat–moisture–airflow comfort mode (§38.10; R3X review, S23). Consumer: TASK-J-A-60-01 via PROT-COMF-60 | `temperature`, `relative_humidity`, `air_velocity`, `compressive_strain`, `specimen_thickness`, `sweat_rate` |
      ```
    - Replacement:
      ```markdown
      | `water_vapour_resistance`, `thermal_resistance`, `air_permeability`, `evaporative_heat_flux` | J-A's heat–moisture–airflow comfort mode (§38.10; R3X review, S23). Consumer: TASK-J-A-60-01 via PROT-COMF-60 | `temperature`, `relative_humidity`, `air_velocity`, `compressive_strain`, `specimen_thickness`, `sweat_rate` |
      | `permeability_steady`, `diffusion_fick_mutual`, `solubility_henry` | Permeation-cell steady flux, mutual Fick D (`DiffusionKind::FickMutual`, declared frame/basis) and solubility S (§23.3; beads D1). Consumer: PROT-PERM-01 on `diffusion_cell` | `permeant`, `temperature`, `upstream_pressure`, `downstream_pressure`, `relative_humidity`, `specimen_thickness`, `frame`, `concentration_basis` |
      ```
  - *§50.1 G-ID-07 identity-partition parity & fixture source* (starts L12138):
    - Current:
      ```markdown
      | G-ID-07† | Chemistry parity (G-B7-CHEM) | `fchem-molgraph`, `fchem-polymer`, `fchem-io` | M3 | 100% pass on ≥ 5,000-molecule offline RDKit fixtures (permutation-invariant canonical SMILES, rings, stereo, the SMARTS subset), the BigSMILES grammar suite, zero SD-tag laundering; fixtures per CGO-02 | Fixture run | Disagreement → bead (CGO-04); affected rows `ungated` |
      ```
    - Replacement:
      ```markdown
      | G-ID-07† | Chemistry parity (G-B7-CHEM) | `fchem-molgraph`, `fchem-polymer`, `fchem-io` | M3 | 100% pass on ≥ 5,000-molecule offline RDKit fixtures (T-OPEN pinned PolyMetriX + NIH-origin PubChem subset; parity is exact identity-partition equivalence—two inputs share canonical SMILES in FrankenChemistry iff they do in RDKit—plus identical ring, stereo and SMARTS-subset semantics, not RDKit byte equality; beads D1), the BigSMILES grammar suite, zero SD-tag laundering; fixtures per CGO-02 | Fixture run | Disagreement → bead (CGO-04); affected rows `ungated` |
      ```
- **Clause survival check:** N/A (§30.5 key table and §50.1 `G-ID-07` criterion; removes false byte-equality trap without weakening parity).
- **Granular `br` changes:** Confirm `FW-03` children register the three exact §30.5 keys, test identity-partition equivalence in `G-ID-07`, and keep `fs-porous` gated on `FD-12` admission.

### D1P-043 — Assign ordinal hydrolysis claims & `FCHEM-DUR-CHEMICAL-SET` refusal to §56.6 row 4 (`FW-04`)
- **Sources:** cc_f1 FW-04 #20 (L193), #21 (L199), #22 (L203), #23 (L206)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified at §56.6 L14163 (row 4 `FW-04`), §40.2, and §54.5: ordinal hydrolysis claims from measured rates had no §56.6 row owner, row 4's typed refusal code was unnamed (`FCHEM-DUR-CHEMICAL-SET` matches `BD-187` and `D1P-032`), and the minimum aging/exposure cohort and `J-A-04` physical/chemical/structural hypothesis signatures must be sealed before opening.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.6 row 4 (FW-04) ordinal hydrolysis claims* (starts L14163):
    - Current:
      ```markdown
      | M3 | Compression-set and coating mechanism discrimination journeys (J-A-04, J-B-05): the discrimination step only, since J-A-04's physical stage is M1 (BD-186) and its physical scoring or typed refusal M2 (BD-187) | WP-17, WP-32, WP-33 | Dry and humid aging data; exposure markers | G-WEDGE-03 rows 4–5 |
      ```
    - Replacement:
      ```markdown
      | M3 | Compression-set and coating mechanism discrimination journeys (J-A-04, J-B-05; ordinal hydrolysis claims from measured rates, §40.2, §54.5; row-4 refusal code `FCHEM-DUR-CHEMICAL-SET`; beads D1): the discrimination step only, since J-A-04's physical stage is M1 (BD-186) and its physical scoring or typed refusal M2 (BD-187) | WP-17, WP-32, WP-33 | Dry and humid aging data; exposure markers (minimum cohort and hypothesis signatures sealed before opening) | G-WEDGE-03 rows 4–5 |
      ```
- **Clause survival check:** All existing row 4 clauses survive verbatim; additions close ownership and pre-sealing gaps.
- **Granular `br` changes:** Confirm `FW-04` children carry ordinal hydrolysis claims, expect `FCHEM-DUR-CHEMICAL-SET`, and seal cohort/hypothesis signatures pre-run.

### D1P-044 — Add exact `CGR-80` ≤ 5% FPR binomial acceptance counts (`≤ 18/200`, `≤ 38/500`) to §48.2 (`FW-05`)
- **Sources:** cc_f1 FW-05 #24 (L211), #25 (L215), #26 (L219)
- **Family:** claude-only (cc_f1; binomial math verified via python3 by Gemini)
- **Category:** 3
- **Verification:** Verified via exact `python3` binomial calculation matching §48.2 L11478–L11481's `< 0.01` honest false-fail rule: at `p = 0.05` over `n = 200` seeds, accepting at `≤ 18` false positives has honest false-fail `P(X > 18) = 0.005824` and passes a 2× inflated `0.10`-FPR detector with `P(X ≤ 18) = 0.372419`; over `n = 500` seeds, accepting at `≤ 38` has `P(X > 38) = 0.004606` and passes a `0.10`-FPR detector with `P(X ≤ 38) = 0.039340`. `FW-05`'s 60/75/90 °C regression world and `BD-506` identifiability defaults are confirmed.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§48.2 add 0.05 FPR worked CGR-80 count (n=200 -> <=18; n=500 -> <=38)* (starts L11480):
    - Current:
      ```markdown
        0.181; a planted arm with power 0.90 over 200 seeds is accepted at ≥ 170 detections (P[X < 170] = 0.0095), and a
        power-0.8 detector passes with probability 0.043 (G-VV-CGR-80).
      ```
    - Replacement:
      ```markdown
        0.181; a planted arm with power 0.90 over 200 seeds is accepted at ≥ 170 detections (P[X < 170] = 0.0095), and a
        power-0.8 detector passes with probability 0.043; a ≤ 0.05 false-positive arm over 200 seeds is accepted at ≤ 18
        false positives (P[X > 18] = 0.0058 at p = 0.05; a 0.10-FPR detector passes with probability 0.372, or ≤ 38 over
        500 seeds, P[X > 38] = 0.0046, passing a 0.10-FPR detector with probability 0.039; G-VV-CGR-80; beads D1).
      ```
- **Clause survival check:** N/A (§48.2 worked-count addition; all existing CGR-80 counts survive verbatim).
- **Granular `br` changes:** Confirm `FW-05` children use the exact `≤ 18/200` (or `≤ 38/500`) binomial acceptance count for `G-DUR-02` arm (b) FPR.

### D1P-045 — Fix `KILL-WEDGE-07` `frankenjax` `FD-23` conflict; mint `PD-620` (`G-CLM-01`) and `PD-621` (`G-RUNG-08`) (`FW-06`, `FW-07`)
- **Sources:** cc_f1 FW-06 #27–#31 (L225–L242), FW-07 #33–#36 (L256–L269)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 4
- **Verification:** Verified: (1) `KILL-WEDGE-07` (§51.1 L12427) tested `frankenjax`, contradicting `FD-23` (`Not admitted`)—resolved by running any `frankenjax` arm in a separate off-graph evaluation workspace (reusing the expired W7 probe slot after month-12 K2) with benchmark target/split/tolerances sealed pre-run; (2) `G-CLM-01` (§50.2 L12198) and `G-RUNG-08` (§50.2 L12239) lacked planted defects required by §56.0 rule 4—minted `PD-620` and `PD-621` (and `G-RUNG-08` reuses an expired off-graph probe slot); (3) `PROT-CAL-01` reuses `FCHEM-PROT-NO-ADMITTED-RUNG` until SRM-QM passes; `OPEN-CLM-01` witness approval stays with `FW-06`/`FW-49`; `SRM-PF` `fs-flux` stays gated until its new `FD` row is admitted.
- **Disposition:** **Accept**
- **Exact edit (plan):** (3 targeted replacements, each verified to match once at `5a782fe`)
  - *§51.1 KILL-WEDGE-07 frankenjax FD-23 out-of-workspace rule & benchmark spec* (starts L12427):
    - Current:
      ```markdown
      | KILL-WEDGE-07 | KILL-B5-07 | frankentorch or frankenjax fails gradient check, determinism or API stability on a 1,000-polymer regression benchmark | Benchmark | Months 12–14 | ML surrogates and MLIPs stay off the critical path; native baselines only |
      ```
    - Replacement:
      ```markdown
      | KILL-WEDGE-07 | KILL-B5-07 | frankentorch (or frankenjax in a separate off-graph evaluation workspace, since FD-23 keeps frankenjax unadmitted in the main workspace; benchmark dataset, target, split and tolerances sealed before run, reusing the expired W7 probe slot after month-12 K2; beads D1) fails gradient check, determinism or API stability on a 1,000-polymer regression benchmark | Benchmark | Months 12–14 | ML surrogates and MLIPs stay off the critical path; native baselines only |
      ```
  - *§50.2 G-CLM-01 add PD-620* (starts L12198):
    - Current:
      ```markdown
      Magnitude arm, for `AnchoredDelta`: §25.8's predeclared δ, p₀ and exact lower bound | Sealed scored pairs and separate arm receipts | KILL-GYM-03 |
      ```
    - Replacement:
      ```markdown
      Magnitude arm, for `AnchoredDelta`: §25.8's predeclared δ, p₀ and exact lower bound; PD-620 (planted below-threshold scorer per arm) fails (beads D1) | Sealed scored pairs and separate arm receipts | KILL-GYM-03 |
      ```
  - *§50.2 G-RUNG-08 add PD-621* (starts L12239):
    - Current:
      ```markdown
      | G-RUNG-08† | SRM-QM within-family test (§18.4) | SRM-QM lane | After lane entry (G-RUNG-11) | SRM-QM offline within-family test (BET-11) | §18.1 | KILL-RUNG-05 |
      ```
    - Replacement:
      ```markdown
      | G-RUNG-08† | SRM-QM within-family test (§18.4) | SRM-QM lane | After lane entry (G-RUNG-11) | SRM-QM offline within-family test (BET-11; reference dataset pinned before run; PD-621 planted inverted/scrambled barrier ordering fails; harness reuses an expired off-graph probe slot under ADR-016.8; beads D1) | §18.1 | KILL-RUNG-05 |
      ```
- **Clause survival check:** N/A (§51.1, §50.2, App. K; strengthens liveness and resolves FD-23 conflict).
- **Granular `br` changes:** Update `FW-06` and `FW-07` children to cite `PD-620` and `PD-621` by ID and keep `frankenjax` off the main workspace.

### D1P-046 — Add unfunded Closes-on form & L4 assimilation owner to §56.6 row 8 (`FW-08`); confirm `FW-09` defaults
- **Sources:** cc_f1 FW-08 #37–#39 (L274–L282), FW-09 #40–#42 (L288–L295)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified at §56.6 L14167 (`FW-08`): Closes-on read only `MVC-2 sealed by month 24`, impossible to satisfy when `OPEN-OWN-06`'s default (`wet-lab spend zero`) governs; also `G-WEDGE-03` row 3's MVC-2 L4 assimilation had no §56.6 owner and MVC-2-only ER-V requests lacked a cited refusal code (`FCHEM-CLM-INSUFFICIENT-CLUSTERS` already exists in §29.6 L6412 and covers both `FW-08` and `FW-09`'s planted 10-coupon refusal). `FW-09`'s `p_1` pre-sealing and `BD-180` M2 candidate-source listing defaults are confirmed.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.6 row 8 (FW-08) add unfunded Closes-on form* (starts L14167):
    - Current:
      ```markdown
      | M3–M4 | MVC-2 if OPEN-OWN-06 funds it; the lab round-trip kit on real coupons (a pilot: its 6–10 coupons cannot pass G-CLM-05, §34.3) | WP-35 | OPEN-OWN-06 ruling | MVC-2 sealed by month 24 |
      ```
    - Replacement:
      ```markdown
      | M3–M4 | MVC-2 if OPEN-OWN-06 funds it (and G-WEDGE-03 row 3's L4 assimilation attempt on MVC-2); the lab round-trip kit on real coupons (a pilot: its 6–10 coupons cannot pass G-CLM-05, §34.3; ER-V or rate requests on MVC-2 coupons alone refuse `FCHEM-CLM-INSUFFICIENT-CLUSTERS`) | WP-35 | OPEN-OWN-06 ruling | MVC-2 sealed by month 24, or unfunded `NoClaim`/`Unavailable` disposition recorded when OPEN-OWN-06's default governs (beads D1) |
      ```
- **Clause survival check:** Existing funded `MVC-2 sealed by month 24` clause survives verbatim; unfunded branch is fail-closed.
- **Granular `br` changes:** Update `FW-08` close-out child with the unfunded `NoClaim`/`Unavailable` disposition and confirm `FW-08`/`FW-09` cite `FCHEM-CLM-INSUFFICIENT-CLUSTERS`.

### D1P-047 — Confirm `FW-10` (`G-WEDGE-04` rows 1/2/4, L4 maturity) and `FW-11` (`BET-10`, `KILL-RUNG-08`) fail-closed defaults
- **Sources:** cc_f1 FW-10 #43–#46 (L301–L312), FW-11 #48–#51 (L322–L334)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: (1) `FW-10` verification bundle's `FW-44` replay-capsule link is added in `D1P-039` (§56.6 row 10); rows 1/2/4 definitions and L4 capability-maturity recording from `fs-vvreg` pass in `FW-10` children stand; (2) `FW-11`'s `BET-10` pre-sealed paired statistic over `PROT-AGE-03` oil-exposed films, `KILL-RUNG-08` requiring both `INV-RUNG-11` Tg margin and `OPEN-WEDGE-04` in-band plateau trace, and reusing `FCHEM-RUNG-PLATEAU-PREMISE` / `FCHEM-RUNG-OFF-PLATEAU` (no new §29.6 code) are fail-closed and conform to `D1_LEAD_RULINGS.md` Q-4.
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (row 10 edit covered under `D1P-039`; child defaults confirmed).
- **Granular `br` changes:** Confirm `FW-10` and `FW-11` children carry these defaults; add polishing cross-reference `FW-10.07 → FW-44.07` (`D1P-063`).

### D1P-048 — Confirm `FW-12` & `FW-13` remaining operational defaults (non-vacuous row 1, CR-07 pre-seal, replay mismatch)
- **Sources:** cc_f1 FW-12 #54–#56 (L347–L354), FW-13 #58 (L363), #60–#61 (L372–L374)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: (1) under `OPEN-OWN-06` default (0 running exposure series), `FW-12` never passes `G-WEDGE-05` row 1 vacuously—it records `Unavailable` (consistent with E036); (2) non-original mass basis reuses `FCHEM-ID-MISSING-AXIS` (explicit `mass_basis = original` axis check, §30.5 L6706, no new §29.6 code needed); (3) CR-07 `DUR4` packet must be sealed before enrollment (recorded in `FW-13` / `FW-08` when units start on test); (4) `G-WEDGE-06` row 2 stays red on any non-replaying final receipt and exports archival capsules via `FW-44` when available.
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (plan 24-month-cap edits already covered in `D1P-006` and `D1P-007`).
- **Granular `br` changes:** Confirm `FW-12` and `FW-13` children enforce non-vacuous row-1 `Unavailable` and strict replay-mismatch blocking.

### D1P-049 — Break circular Opens-on `G-WEDGE-05` in §56.6 row 14 (`FW-14`) & clarify DUR3/amendment reach
- **Sources:** cc_f1 FW-14 #62–#67 (L380–L404)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified at §56.6 L14173 (`FW-14`): Opens-on required `G-WEDGE-05` (the M5 exit), while Closes-on recorded `OPEN-DUR-80`'s default at `the G-WEDGE-05 exit`, creating a self-blocking cycle. Changing Opens-on to M5 DUR2/DUR3 series under way (with DUR3 admission attempted in row 12 `FW-12`, and M4-exit cap fallback per §54.10) breaks the cycle and notes that any approved amendment must explicitly reconcile `NONGOAL-01`/`INV-DUR-01` and mint its own gate.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.6 row 14 (FW-14) break circular Opens-on G-WEDGE-05* (starts L14173):
    - Current:
      ```markdown
      | WP-17, WP-07 | G-DUR-80 green (BD-504); G-WEDGE-05; at least one DUR3 `AccelerationMapping` admitted for the endpoint and family | An owner-approved policy amendment with its own admission gate, or OPEN-DUR-80's default recorded at the G-WEDGE-05 exit |
      ```
    - Replacement:
      ```markdown
      | WP-17, WP-07 | G-DUR-80 green (BD-504); M5 DUR2/DUR3 checkpoint series under way (OPEN-OWN-08 sets 36 months; DUR3 `AccelerationMapping` admission attempted in §56.6 row 12; under the 24-month cap, OPEN-DUR-80's default is recorded at the M4 exit, §54.10; beads D1) | An owner-approved policy amendment with its own admission gate (explicitly reconciling NONGOAL-01/INV-DUR-01), or OPEN-DUR-80's default recorded at the G-WEDGE-05 exit |
      ```
- **Clause survival check:** All existing `FW-14` requirements (`G-DUR-80`, `ConditionalPrognosis`, no generic Arrhenius) survive verbatim.
- **Granular `br` changes:** Update `FW-14.01` Opens-on condition to match §56.6 L14173; keep `FW-14.06/.08` defaults.

### D1P-050 — Confirm `FW-15` sequential-design calibration defaults (`FCHEM-GYM-VOI-GATED`, MVC-1 release)
- **Sources:** cc_f1 FW-15 #69–#72 (L413–L424)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: `FW-15`'s fail-closed defaults—pre-sealed prospective calibration thresholds on probabilities/losses/effects, typed loss/effect forecast representation in `fchem-gym`, reusing `FCHEM-GYM-VOI-GATED` whenever physical calibration is missing (no new §29.6 code needed), and treating MVC-1 campaigns as sealed sequential-release benchmarks—keep the gap ladder as physical default until calibration passes.
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (no plan edit required; child defaults confirmed).
- **Granular `br` changes:** Confirm `FW-15` children reuse `FCHEM-GYM-VOI-GATED` and enforce pre-sealed calibration criteria.

### D1P-051 — Mint `PD-622` for `G-RUNG-50` coupled transport, add `1e-12` closure tolerances & row-16 host clause (`FW-16`)
- **Sources:** cc_f1 FW-16 #73–#76 (L431–L443)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §50.2 L12261 (`G-RUNG-50`) and §56.6 L14175 (`FW-16`): coupled-transport dissipation/mass closure lacked a planted defect (minted `PD-622`) and numeric fixture tolerance (`1e-12` relative, matching §9.8 `G-DUR-50`), moving-boundary balance lacked a tolerance (`1e-12` relative), and row 16 omitted the host-dependent worker clause for the `UA-50`/`fs-material` upstream path while keeping the 1-D local fallback worker-free.
- **Disposition:** **Accept**
- **Exact edit (plan):** (2 targeted replacements, each verified to match once at `5a782fe`)
  - *§50.2 G-RUNG-50 add coupled-transport PD-622* (starts L12261):
    - Current:
      ```markdown
      and the constrained virtual-work identity holds (R6X review, S01); mass closes; PD-150 and PD-410 fail | Fixture suite |
      ```
    - Replacement:
      ```markdown
      and the constrained virtual-work identity holds (R6X review, S01); mass closes to 1e-12 relative on computed fixtures and dissipation ≥ 0 once transport is coupled (PD-622 negative-dissipation / leaked-mass transport mutant fails; beads D1); PD-150 and PD-410 fail | Fixture suite |
      ```
  - *§56.6 row 16 host-dependent clause* (starts L14175):
    - Current:
      ```markdown
      | WP-13 | BD-352; OPEN-RUNG-50 ruling | G-RUNG-50 coupled-transport arm; G-RUNG-51 moving-domain arm (PD-417 fails) |
      ```
    - Replacement:
      ```markdown
      | WP-13 | BD-352; OPEN-RUNG-50 ruling (upstream UA-50 route also requires an admitted worker on a BD-606-qualified host; 1-D local fallback stays worker-free; beads D1) | G-RUNG-50 coupled-transport arm; G-RUNG-51 moving-domain arm (PD-417 fails; moving-boundary mass balance closes to 1e-12 relative on computed fixtures) |
      ```
- **Clause survival check:** All existing `G-RUNG-50`, `G-RUNG-51`, and row-16 clauses survive verbatim.
- **Granular `br` changes:** Update `FW-16` children to cite `PD-622`, enforce `1e-12` relative balance on computed fixtures, and gate upstream `UA-50` on a qualified runner.

### D1P-052 — Fix `GF-57` §23.5 L4941 surrogate contradiction & mint `PD-624` (`FW-17`)
- **Sources:** cc_f1 FW-17 #77–#80 (L450–L462)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 4
- **Verification:** Verified: §23.5 L4941 stated `GF-57 (the finite-strain owner recovers GF-03 as strain → 0) runs when UA-51 or a surrogate exists`, directly contradicting §36.4 L8077–L8078 (`a protocol surrogate serves only its own protocol strain`) and `G-PROT-50` (`PD-223`). Removing `or a surrogate` from `GF-57` in §23.5 & §50.2 and minting `PD-624` resolves the contradiction and supplies `GF-57`'s missing planted defect.
- **Disposition:** **Accept**
- **Exact edit (plan):** (2 targeted replacements, each verified to match once at `5a782fe`)
  - *§23.5 L4941 GF-57 finite-strain owner only (not surrogate) & PD-624* (starts L4941):
    - Current:
      ```markdown
      GF-57 (the finite-strain owner recovers GF-03 as strain → 0) runs when UA-51 or a surrogate exists (§56.6);
      ```
    - Replacement:
      ```markdown
      GF-57 (the finite-strain owner recovers GF-03 as strain → 0; PD-624 finite-strain provider failing the small-strain GF-03 limit fails; beads D1) runs when a finite-strain owner (UA-51) exists (a protocol surrogate serves only its own fixed strain and never runs GF-57; §56.6);
      ```
  - *§50.2 G-PROT-50 add PD-624* (starts L12266):
    - Current:
      ```markdown
      GF-57 (the finite-strain owner, when it exists, recovers GF-03 as strain → 0);
      ```
    - Replacement:
      ```markdown
      GF-57 (the finite-strain owner, when UA-51 exists, recovers GF-03 as strain → 0; PD-624 fails; protocol surrogates never run GF-57; beads D1);
      ```
- **Clause survival check:** All `G-PROT-50` high-strain and `PD-223` clauses survive verbatim.
- **Granular `br` changes:** Update `FW-17.03` to cite `PD-624` and run `GF-57` solely on finite-strain owners (`UA-51`), never protocol surrogates.

### D1P-053 — Mint `PD-625` for `G-DUR-50` arm (b) & add measured closure tolerance (`FW-18`)
- **Sources:** cc_f1 FW-18 #81–#84 (L467–L478)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §50.2 L12265 (`G-DUR-50`): computed arms close to `1e-12`, but measured arms stated no closure tolerance (now `combined measurement uncertainty sealed before scoring`), and arm (b) (oil wipe) had no PD (`PD-153` covers arm (a) only—minted `PD-625` for unbooked wipe mass). `FW-18`'s non-discriminating arm (a) (`Underpowered`) and exposure-data source (`MVC-2`/partner, else `Unavailable`) defaults are confirmed.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§50.2 G-DUR-50 add PD-625 & measured closure tolerance* (starts L12265):
    - Current:
      ```markdown
      GF-53: ethanol/IPA exposure and drying, oil and wipe, sealed reversible repartition; PD-153 fails both ways;
      ```
    - Replacement:
      ```markdown
      GF-53: ethanol/IPA exposure and drying, oil and wipe, sealed reversible repartition (measured-card closure within combined measurement uncertainty sealed before scoring; PD-625 unbooked wipe mass on arm (b) fails; beads D1); PD-153 fails both ways;
      ```
- **Clause survival check:** All existing `G-DUR-50` arms and `PD-153`/`PD-423` survive verbatim.
- **Granular `br` changes:** Update `FW-18` arm (b) child to cite `PD-625` and seal measured-card uncertainty tolerance pre-scoring.

### D1P-054 — Reconcile §20A.5 / `OPEN-RUNG-40` / §56.6 row 19 with §43.6 (`Describe` capability operation, not new frame kind) (`FW-19`)
- **Sources:** cc_f1 FW-19 #85–#89 (L484–L505)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 4
- **Verification:** Verified: §43.6 L10381–L10384 mandates `The seven request kinds stay as the transport's control verbs ... Extension is a manifest change under the §37.6 two-level contract, never a new frame kind`, yet §20A.5 L4325, `OPEN-RUNG-40` L12730, §56.6 row 19 L14178, and App. K L16413 all said `one new worker request kind`. Updating all four to `one new Describe-declared worker capability operation under §43.6` and fixing row 19's Opens-on so the `Unavailable` closure is not moot resolves both architectural contradictions.
- **Disposition:** **Accept**
- **Exact edit (plan):** (4 targeted replacements, each verified to match once at `5a782fe`)
  - *§20A.5 L4325 worker request kind -> Describe capability operation* (starts L4325):
    - Current:
      ```markdown
      reaction-source law node offered upstream as UA-20). It lowers through `worker.call` as one new worker request kind
      ```
    - Replacement:
      ```markdown
      reaction-source law node offered upstream as UA-20). It lowers through `worker.call` as one new `Describe`-declared worker capability operation under §43.6's seven control verbs (never a new frame kind; beads D1)
      ```
  - *§53.1 OPEN-RUNG-40 worker request kind -> capability operation* (starts L12730):
    - Current:
      ```markdown
      | OPEN-RUNG-40† | Does SRP's 1-D through-thickness path take one new worker request kind (fs-thermal scalar diffusion with a `fchem-laws` reaction source)? (§20A.5; R3X review, S01) |
      ```
    - Replacement:
      ```markdown
      | OPEN-RUNG-40† | Does SRP's 1-D through-thickness path take one new `Describe`-declared worker capability operation under §43.6 (fs-thermal scalar diffusion with a `fchem-laws` reaction source)? (§20A.5; R3X review, S01; beads D1) |
      ```
  - *§56.6 row 19 capability operation & non-moot Opens-on* (starts L14178):
    - Current:
      ```markdown
      | M3 | SRP's 1-D through-thickness path: one worker request kind over fs-thermal scalar diffusion with a `fchem-laws` reaction-source adapter, the per-balance reduction refusals narrowed accordingly, MMS rows for the coupled source declared as data (R3X review, S01); `UniformTSpatialSpecies` (0-D temperature with species and conversion profiles on a declared kinematic form) and G-RUNG-491's M3 arm (R6X review, S11) | WP-40, WP-26 | OPEN-RUNG-40 adds the kind (ADR naming consumer and journey step), and an admitted worker is available on a BD-606-qualified runner (§46.1) |
      ```
    - Replacement:
      ```markdown
      | M3 | SRP's 1-D through-thickness path: one new `Describe`-declared worker capability operation (§43.6; never a new control verb) over fs-thermal scalar diffusion with a `fchem-laws` reaction-source adapter, the per-balance reduction refusals narrowed accordingly, MMS rows for the coupled source declared as data (R3X review, S01; beads D1); `UniformTSpatialSpecies` (0-D temperature with species and conversion profiles on a declared kinematic form) and G-RUNG-491's M3 arm (R6X review, S11) | WP-40, WP-26 | OPEN-RUNG-40 adds the capability operation (ADR naming consumer and journey step); live worker measurements require an admitted worker on a BD-606-qualified runner (§46.1), else close `Unavailable` |
      ```
  - *App K OPEN-RUNG-40 meaning* (starts L16413):
    - Current:
      ```markdown
      | OPEN-RUNG-40 | One worker request kind for SRP's 1-D path | §20A.7 (also §53.1) |
      ```
    - Replacement:
      ```markdown
      | OPEN-RUNG-40 | One Describe worker capability operation for SRP's 1-D path | §20A.7 (also §53.1) |
      ```
- **Clause survival check:** All SRP 1-D, `UniformTSpatialSpecies`, `G-RUNG-40/41/491` clauses survive verbatim.
- **Granular `br` changes:** Update `FW-19` children to register the 1-D path as a `Describe` capability operation (never an 8th frame kind) and apply the non-moot no-runner `Unavailable` closure.

### D1P-055 — Mint `PD-623` & require sealed decision rule for `G-RUNG-42` (`FW-20`)
- **Sources:** cc_f1 FW-20 #90–#94 (L511–L524)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §50.2 L12271 (`G-RUNG-42`): lacked a planted defect (minted `PD-623`: over-inventory layered design or interface resistance folded into bulk `k`) and omitted pre-sealing of effect size, power, and units. `FW-20`'s defaults for interface-resistance card validation, exact inventory equality with recorded rounding, and worker/host conditioning for `fs-thermal` layered conduction are confirmed.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§50.2 G-RUNG-42 add PD-623 & sealed decision rule* (starts L12271):
    - Current:
      ```markdown
      GF-45 (the early-time contact transient of a layered body equals the semi-infinite top-layer transient) passes | Sealed test record |
      ```
    - Replacement:
      ```markdown
      GF-45 (the early-time contact transient of a layered body equals the semi-infinite top-layer transient) passes; PD-623 (over-inventory layered design or interface resistance folded into bulk k) fails; effect size, power and units sealed before scoring (beads D1) | Sealed test record |
      ```
- **Clause survival check:** All existing `G-RUNG-42` and `GF-45` clauses survive verbatim.
- **Granular `br` changes:** Update `FW-20.05` to cite `PD-623` and ensure `FW-20` seals effect size/power/units pre-run.

### D1P-056 — Fix §26.6 L5651 dense-τ-grid LP mathematical defect (outer interval relaxation for `Sound` `G-GYM-511`) (`FW-21`)
- **Sources:** cc_f1 FW-21 #95–#103 (L531–L567)
- **Family:** claude-only (cc_f1; math verified here by Gemini)
- **Category:** 4
- **Verification:** Verified mathematically at §26.6 L5651 & `G-GYM-511` L12295: restricting continuous nonnegative Prony measures to a finite τ-grid shrinks the feasible set, so its LP minimum is an **inner approximation** (upper bound on the true continuous infimum), NOT a `Sound` outer enclosure! Because `e^{-t/τ}` and `K'(ω,τ)` are monotone on `[τ_j, τ_{j+1}]` and `K''(ω,τ)` is unimodal with exact interval bounds, relaxing kernel constraints over each τ-interval `[τ_j, τ_{j+1}]` plus tail bounds (or a certified dual bound) produces a genuinely `Sound` outer enclosure. For `FW-21`'s remaining sequencing/baseline notes (#95–99, #101–103): A07 sits behind the 3-lane M3 cap (`G-IO-40` deferred if capped), `eval.knobflip` lands in `BD-108`/`FW-21`, `PD-437` is built once in `FW-21` and reused in `FW-38`, and `FW-21`'s sealed-quantity / `eval.voi` baseline defaults stand.
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§26.6 L5651 interval-relaxed outer LP for Sound enclosure* (starts L5650):
    - Current:
      ```markdown
      is compatible too, and a linear
        program over nonnegative spectral weights on a dense τ grid gives set minima of `1.49907` MPa for `E(10 s)` and
        `1.1464` MPa for `E(4,000 s)` (computed, python3; R7 review).
      ```
    - Replacement:
      ```markdown
      is compatible too, and a linear
        program over nonnegative spectral weights on a dense τ grid gives grid-restricted values of `1.49907` MPa for `E(10 s)` and
        `1.1464` MPa for `E(4,000 s)` (computed, python3; R7 review); because a finite grid is an inner restriction of the continuous cone, a `Sound` outer enclosure (`G-GYM-511`) relaxes the kernel constraints over each τ-interval `[τ_j, τ_{j+1}]` using monotone/interval bounds on `e^{-t/τ}` and the dynamic kernels plus tail bounds (or a certified dual bound; beads D1).
      ```
- **Clause survival check:** All existing `G-GYM-511` numbers (`1.49907`, `1.1464`, `PD-436`, `PD-482`) survive; outer-enclosure soundness is repaired.
- **Granular `br` changes:** Update `FW-21`'s `G-GYM-511` child to implement the interval-relaxed outer LP (or dual certificate) over `[τ_j, τ_{j+1}]` + tail bounds rather than bare point-grid LP.

### D1P-057 — Confirm `FW-22` & `FW-23` endpoint-validation, refusal-reuse and shared-analysis defaults
- **Sources:** cc_f1 FW-22 #104–#108 (L572–L587), FW-23 #109–#111 (L593–L599)
- **Family:** claude-only (cc_f1; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: (1) `FW-22`: K-PROMO threshold endpoints wait for `G-CLM-05` at M4 (`FW-10`/`FW-41`), so M3 `G-RUNG-140` runs on non-threshold arms / test-only policy boundary (`BD-459`), out-of-scope endpoint reuse already has `FCHEM-CLM-ENDPOINT-SCOPE` (§29.6 L6413; no new code needed), digest mismatches render runs ineligible, and sealing predictions beside pipeline digest is fail-closed; (2) `FW-23`: joint frozen analysis record shared between `FW-22` and `FW-23`, flagged contaminated clusters excluded per `EP-24`, and `BD-309`'s paired-budget check reused for `G-GYM-40`.
- **Disposition:** **Accept with correction**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (no plan edit required; confirms existing §29.6 `FCHEM-CLM-ENDPOINT-SCOPE` and fail-closed defaults).
- **Granular `br` changes:** Confirm `FW-22` cites `FCHEM-CLM-ENDPOINT-SCOPE` (not a newly invented code) and `FW-22`/`FW-23` share one sealed analysis record digest.

### D1P-058 — Clarify `FW-24` transfer-arm M5 closing date & MVC Opens-on, and `FW-26` MD engine naming
- **Sources:** cc_f2 FW-24-P1 (L65), FW-24-P2 (L71), FW-26-P1 (L90), FW-26-P2 (L96)
- **Family:** claude-only (cc_f2; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified at §56.6 L14183 (`FW-24`) and L14185 (`FW-26`): (1) `FW-24` listed `G-RUNG-40 transfer arm` undated on an M4 row even though §50.2 dates it `M4–M5` and §54.0 decides `KILL-RUNG-40`'s transfer arm at M5, and omitted `MVC-1/MVC-2` as flagship data input; (2) `FW-26` opened on `BD-120` without naming `fchem-rung-md` (row 1) vs the live probe engine or stating that the gas-phase enthalpy-of-vaporization leg is `Unavailable` if it exceeds RULE 1.1.
- **Disposition:** **Accept**
- **Exact edit (plan):** (2 targeted replacements, each verified to match once at `5a782fe`)
  - *§56.6 row 24 (FW-24) transfer-arm date & MVC Opens-on* (starts L14183):
    - Current:
      ```markdown
      | WP-40, WP-41 | BD-309; the relevant lane entries | G-GYM-40 (p) (KILL-GYM-40); G-GYM-43 (b); G-GYM-510 (KILL-GYM-510); G-GYM-511 (KILL-GYM-511); G-ID-40; G-RUNG-40 transfer arm; G-GYM-46; G-GYM-45 (synthetic; BET-180) |
      ```
    - Replacement:
      ```markdown
      | WP-40, WP-41 | BD-309; the relevant lane entries; measured cards from MVC-1 or MVC-2 (§56.6 row 8; else flagship arms `Unavailable`) | G-GYM-40 (p) (KILL-GYM-40); G-GYM-43 (b); G-GYM-510 (KILL-GYM-510); G-GYM-511 (KILL-GYM-511); G-ID-40; G-RUNG-40 transfer arm (scored by the M5 exit; KILL-RUNG-40's transfer arm decided there; beads D1); G-GYM-46; G-GYM-45 (synthetic; BET-180) |
      ```
  - *§56.6 row 26 (FW-26) name MD engine* (starts L14185):
    - Current:
      ```markdown
      | WP-15, WP-39 | BD-553; the SR3 row open (BD-120) | G-CLM-90 |
      ```
    - Replacement:
      ```markdown
      | WP-15, WP-39 | BD-553; `fchem-rung-md` (§56.6 row 1) or the live BD-402-passing probe engine (BD-120; gas-phase leg `Unavailable` if it exceeds RULE 1.1; beads D1) | G-CLM-90 |
      ```
- **Clause survival check:** All existing row 24 and row 26 deliverables survive verbatim.
- **Granular `br` changes:** Confirm `FW-24.13` and `FW-26.04` match the updated §56.6 L14183 and L14185 text.

### D1P-059 — Define §9.3.1 / §16.8 admission & §20.4 refusals; fix `PROT-DSC-60` §23.3 `≥ 2` → `≥ 3` size fractions (`FW-27..29`)
- **Sources:** cc_f2 FW-27-P1 (L111), FW-27-P2 (L116), FW-28-P1 (L132), FW-28-P2 (L138), FW-28-P3 (L141), FW-29-P1 (L167), FW-29-P2 (L171), FW-29-Q1 (L179)
- **Family:** claude-only (cc_f2; FW-29-Q1 upgraded to Plan defect by Gemini)
- **Category:** 3
- **Verification:** Verified: (1) §9.3.1 L1808 lacked the structural-relaxation card admission rule (`G-DUR-60` held-out measured family check, never synthetic-only) and readout refusal code (`FCHEM-PROT-NO-PHYSICS`); (2) §20.4 L4130 omitted `FCHEM-PROT-THROUGH-TG` and `FCHEM-RUNG-OUT-OF-DOMAIN` for stage-2 through-Tg and undeclared evolving-state evaluations (`FW-28.08` GF-61 log10-decade metric default confirmed); (3) §16.8 L3529 lacked the orthogonal-observation admission rule (separating GF-75 worlds (i) and (ii) on `BD-400`'s fixture with `weighting`, `method`, `sampled_volume` recorded; `FW-29.04` metric default confirmed); (4) **`FW-29-Q1` arithmetic defect**: §23.3 L4883 required `≥ 2 capsule size fractions ... one size fraction held out`, leaving only **1** fraction to fit a size law! Fixed to `≥ 3 capsule size fractions (≥ 2 fitted after holding one out)`.
- **Disposition:** **Accept**
- **Exact edit (plan):** (4 targeted replacements, each verified to match once at `5a782fe`)
  - *§9.3.1 structural-relaxation card admission & refusal* (starts L1808):
    - Current:
      ```markdown
      Without an admitted card the structural slot is a recorded state with no response coupling.
      ```
    - Replacement:
      ```markdown
      A structural-relaxation card is admitted for its family only when G-DUR-60's held-out check passes on measured family data (never on synthetic data alone); without an admitted card the structural slot is a recorded state with no response coupling, and any readout requiring coupling refuses `FCHEM-PROT-NO-PHYSICS` naming the missing card (beads D1).
      ```
  - *§20.4 stage 2 & evolving-state refusals* (starts L4130):
    - Current:
      ```markdown
      discrepancy, and never across a Tg band that no measured isotherm brackets.
      ```
    - Replacement:
      ```markdown
      discrepancy, and never across a Tg band that no measured isotherm brackets (else `FCHEM-PROT-THROUGH-TG`; an evolving-state evaluation without declared driving force and source/sink refuses `FCHEM-RUNG-OUT-OF-DOMAIN`; beads D1).
      ```
  - *§16.8 orthogonal observation model admission* (starts L3529):
    - Current:
      ```markdown
      retained core and crystallized fraction as well: integrity is unobservable by DSC there, and only the orthogonal
      ```
    - Replacement:
      ```markdown
      retained core and crystallized fraction as well: integrity is unobservable by DSC there, and only an orthogonal observation model admitted by separating GF-75's worlds (i) and (ii) on BD-400's planted fixture with `weighting`, `method` and `sampled_volume` recorded (beads D1)—only that orthogonal
      ```
  - *§23.3 L4883 PROT-DSC-60 >= 2 -> >= 3 capsule size fractions (FW-29-Q1)* (starts L4883):
    - Current:
      ```markdown
      PROT-DSC-60 recharge panel (R3X review, S12): repeated cool–hold–reheat at ≥ 3 hold temperatures × ≥ 2 capsule size fractions × ≥ 5 cycles at a fixed remelt, one size fraction and one hold protocol held out;
      ```
    - Replacement:
      ```markdown
      PROT-DSC-60 recharge panel (R3X review, S12): repeated cool–hold–reheat at ≥ 3 hold temperatures × ≥ 3 capsule size fractions (≥ 2 fitted after holding one out; beads D1) × ≥ 5 cycles at a fixed remelt, one size fraction and one hold protocol held out;
      ```
- **Clause survival check:** N/A (§9.3.1, §16.8, §20.4, §23.3 prose; no existing obligation weakened).
- **Granular `br` changes:** Confirm `FW-27.05/.07/.08`, `FW-28.05/.08/.09`, and `FW-29.01/.04/.09` match the updated plan text (3+ size fractions in `FW-29.01/.04`).

### D1P-060 — Replace `Indeterminate` with `Underpowered` in `G-RUNG-62`; add §39.3 Thiele/bulk rules & `PD-626..PD-629` (`FW-30..32`, `FW-35`)
- **Sources:** cc_f2 FW-30-P1 (L199), FW-30-P2 (L205), FW-30-P3 (L209), FW-31-P1 (L226), FW-31-P2 (L231), FW-32-P1 (L254), FW-32-P2 (L259), FW-32-P3 (L263), FW-35-P1 (L291), FW-35-P2 (L297)
- **Family:** claude-only (cc_f2; verified here by Gemini)
- **Category:** 4
- **Verification:** Verified: (1) `G-RUNG-62` (§16.9 L3603, §50.2 L12286) used `Indeterminate` as a test disposition, which is absent from §54.0 rule 7's disposition enum—fixed to `Underpowered` (conclusion `Inconclusive`), and minted `PD-626` for Kendall/JKR/energy-balance mutants; (2) `G-RUNG-492` (§50.2 L12301) now states drained/undrained limits and mints `PD-627`; (3) §39.3 L9079/L9083 now states Thiele `k` comes only from a fixture or measured `ConstitutiveFit` card (else `FCHEM-DUR-KINETICS-OWNER`), bulk-rate claims outside the boundary refuse `FCHEM-DUR-MECHANISM-CHANGE`, and `G-DUR-493` mints `PD-628`; (4) `G-DUR-61` arm (c) (§9.8 L2051, §50.2 L12283) now requires digest reservation and declared tolerance before fitting and mints `PD-629`. `FW-30-P3` (M4 transfer edge to `FW-35.03`) is informational.
- **Disposition:** **Accept**
- **Exact edit (plan):** (9 targeted replacements, each verified to match once at `5a782fe`)
  - *§16.9 G-RUNG-62 Indeterminate -> Underpowered* (starts L3603):
    - Current:
      ```markdown
      sealed synthetic pair, and on measured pairs under sealed tolerances, `Indeterminate` when none separates; held-out
      ```
    - Replacement:
      ```markdown
      sealed synthetic pair, and on measured pairs under sealed tolerances, `Underpowered` (conclusion `Inconclusive`, per §54.0 rule 7; beads D1) when none separates; held-out
      ```
  - *§50.2 G-RUNG-62 Underpowered & PD-626* (starts L12286):
    - Current:
      ```markdown
      | G-RUNG-62† | Normal-adhesion and debonding lane (§16.9; R3X review, S14) | `fchem-rung-meso` | M3 kernel; M4 transfer (§56.6) | Kendall and JKR limits; energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history;
      ```
    - Replacement:
      ```markdown
      | G-RUNG-62† | Normal-adhesion and debonding lane (§16.9; R3X review, S14) | `fchem-rung-meso` | M3 kernel; M4 transfer (§56.6) | Kendall and JKR limits and full-history energy balance/nonnegative dissipation (PD-626 geometry-swapped pull-off or omitted-dwell/negative-dissipation mutant fails; beads D1);
      ```
  - *§50.2 G-RUNG-62 Indeterminate -> Underpowered* (starts L12286):
    - Current:
      ```markdown
      measured equal-G′ discrimination with matching, contrast and combined-error tolerances and the modulus-only bound sealed before the holdout opens (§16.9), `Indeterminate` (never a pass) when no eligible measured pair separates from the tack-by-modulus null
      ```
    - Replacement:
      ```markdown
      measured equal-G′ discrimination with matching, contrast and combined-error tolerances and the modulus-only bound sealed before the holdout opens (§16.9), `Underpowered` (conclusion `Inconclusive`, never a pass; §54.0 rule 7; beads D1) when no eligible measured pair separates from the tack-by-modulus null
      ```
  - *§50.2 G-RUNG-492 drainage limits & PD-627* (starts L12301):
    - Current:
      ```markdown
      PD-429 (every liquid effect mapped into w: ×2.828 and ×1) fails; drained and undrained limits; debond-mode labels (liquid-bridge rupture, dry separation, solid cavitation, mixed);
      ```
    - Replacement:
      ```markdown
      PD-429 (every liquid effect mapped into w: ×2.828 and ×1) fails; drained (solid plus capillary, zero viscous suction) and undrained (Stefan term at conserved layer volume) limits; debond-mode labels (liquid-bridge rupture, dry separation, solid cavitation, mixed); PD-627 (drainage-blind branch or readout suppressing liquid-bridge rupture) fails (beads D1);
      ```
  - *§39.3 Thiele k source & bulk-rate refusal* (starts L9079):
    - Current:
      ```markdown
      or oxidized products: the Thiele modulus φ = L·√(k/D) for internal control and a Damköhler ratio for boundary supply,
      ```
    - Replacement:
      ```markdown
      or oxidized products: the Thiele modulus φ = L·√(k/D) for internal control (k comes only from a fixture or a `ConstitutiveFit` mechanism card calibrated on measured discovery markers, else `FCHEM-DUR-KINETICS-OWNER` under OPEN-DUR-02; beads D1) and a Damköhler ratio for boundary supply,
      ```
  - *§39.3 bulk-rate outside boundary refusal* (starts L9083):
    - Current:
      ```markdown
      contract, §39.2's ledger), and its marker forecast is a depth profile read through the marker's protocol, never a bulk
      ```
    - Replacement:
      ```markdown
      contract, §39.2's ledger), and its marker forecast is a depth profile read through the marker's protocol, never a bulk (a bulk-rate claim outside the regime boundary refuses `FCHEM-DUR-MECHANISM-CHANGE`; beads D1)
      ```
  - *§50.2 G-DUR-493 add PD-628* (starts L12302):
    - Current:
      ```markdown
      a cross-regime `AccelerationMapping` refuses; the total-acid autocatalysis law fails the buffered fixture;
      ```
    - Replacement:
      ```markdown
      a cross-regime `AccelerationMapping` refuses (PD-628 regime-blind `AccelerationMapping` fails; beads D1); the total-acid autocatalysis law fails the buffered fixture;
      ```
  - *§9.8 G-DUR-61 arm (c) sealed tolerance & PD-629* (starts L2051):
    - Current:
      ```markdown
      (c) a transition card predicts held-out rub or wipe counts inside its box and refuses outside it, before any tack transfer is attempted;
      ```
    - Replacement:
      ```markdown
      (c) a transition card, with tolerance declared and held-out counts reserved by digest before fitting, predicts held-out rub or wipe counts inside its box and refuses outside it (PD-629 in-sample-scored or out-of-box-extrapolating card fails; beads D1), before any tack transfer is attempted;
      ```
  - *§50.2 G-DUR-61 add PD-629* (starts L12283):
    - Current:
      ```markdown
      held-out rub or wipe count inside the card's box; friction never offered as tack;
      ```
    - Replacement:
      ```markdown
      held-out rub or wipe count (reserved by digest with declared tolerance before fitting) inside the card's box (PD-629 fails; beads D1); friction never offered as tack;
      ```
- **Clause survival check:** All existing gate criteria survive verbatim; planted defects and terminology strictly strengthened.
- **Granular `br` changes:** Update `FW-30.02/.03/.09` (`PD-626`, `Underpowered`), `FW-31.03` (`PD-627`), `FW-32.07` (`PD-628`), and `FW-35.03` (`PD-629`) to cite minted PD IDs; note `FW-32.01`'s edge to `FW-05` container can be narrowed to `FW-05`'s regression child in polishing.

### D1P-061 — Add A05 workbench row to §54.9, `PD-630` to `G-GYM-494`, `G-GYM-510` multi-task arm to `FW-25` (`FW-25, 33, 34, 36, 37`)
- **Sources:** cc_f3 FW-25-P1..P3 (L58–L65), FW-33-P1..P3 (L69–L75), FW-34-P1..P2 (L80–L84), FW-36-P2 (L94), FW-37-P1..P2 (L100–L103)
- **Family:** claude-only (cc_f3; verified here by Gemini)
- **Category:** 2
- **Verification:** Verified: (1) `KILL-GYM-494` shelves A05's workbench under ADR-063, yet §54.9's module table omitted it—added the row and minted `PD-630` for `G-GYM-494`'s marginal-fit selector / non-conserving amendment mutants; (2) `FW-25` (§56.6 L14184) omitted `G-GYM-510 multi-task arm (X02/A09)` from Closes-on despite §28A.1 requiring it at M4–M5—added it (and `FW-25`'s `br` epic title can be widened to cover A05/A06/A09/A10/views); (3) `FW-33-P3` candidate-count cap, `FW-34-P2` NONGOAL-08, and `FW-37-P2` unvalidated reduced-form refusals reuse existing §29.6 codes (`FCHEM-GYM-STUDY-MIXED` / `FCHEM-RUNG-OUT-OF-DOMAIN`, no new code needed); `FW-34.04` builds `annex/fchem-gymnasium`; `FW-36` owns `SpatialCure`'s `G-RUNG-06` comparison; `FW-37.03` declares its SR3 rate method.
- **Disposition:** **Accept**
- **Exact edit (plan):** (3 targeted replacements, each verified to match once at `5a782fe`)
  - *§54.9 add A05 model-revision workbench module row* (starts L13104):
    - Current:
      ```markdown
      | Identifiability design (§26.6; S23) | `fchem-gym` + `fchem-arena` (M3) | G-GYM-62 | KILL-GYM-152 (month 24) | Designs from the gap ladder only (§27.4) | The M3 bead from §56.6 |
      ```
    - Replacement:
      ```markdown
      | Identifiability design (§26.6; S23) | `fchem-gym` + `fchem-arena` (M3) | G-GYM-62 | KILL-GYM-152 (month 24) | Designs from the gap ladder only (§27.4) | The M3 bead from §56.6 |
      | Model-revision workbench (§28A.1, A05; X03) | `fchem-gym` + `fchem-arena` + `fchem-ir` (M4 synthetic, M5 physical) | G-GYM-494 | KILL-GYM-494 (tranche end) | A05 keeps catch-all response; amendments stay `HYPOTHESIS` | The M4–M5 bead from §56.6 (beads D1) |
      ```
  - *§50.2 G-GYM-494 add PD-630* (starts L12303):
    - Current:
      ```markdown
      and a planted selector that picks one by marginal fit fails; prospective improvement on newly held-out challenges
      ```
    - Replacement:
      ```markdown
      and a planted selector that picks one by marginal fit or proposes a non-conserving/dimensionally inconsistent amendment fails (PD-630; beads D1); prospective improvement on newly held-out challenges
      ```
  - *§56.6 row 25 add G-GYM-510 multi-task arm* (starts L14184):
    - Current:
      ```markdown
      G-GYM-42 (M5 physical), G-CLM-40 (M5–M6), G-GYM-44 (M5), G-GYM-45 (M5–M6 physical; longitudinal arm M5 synthetic, M6 physical, BET-550); KILL-PORT-40 |
      ```
    - Replacement:
      ```markdown
      G-GYM-42 (M5 physical), G-CLM-40 (M5–M6), G-GYM-44 (M5), G-GYM-510 multi-task arm (X02/A09; beads D1), G-GYM-45 (M5–M6 physical; longitudinal arm M5 synthetic, M6 physical, BET-550); KILL-PORT-40 |
      ```
- **Clause survival check:** All existing §54.9, §50.2, and §56.6 row 25 clauses survive verbatim.
- **Granular `br` changes:** Update `FW-25` epic title/Closes-on, `FW-33` (`PD-630` + §54.9 row), `FW-34.04` (`annex/fchem-gymnasium`), `FW-36`, and `FW-37` children.

### D1P-062 — Fix `FW-38` Opens-on `BD-152` → `§56.6 row 3` (`diffusion_cell`); confirm `FW-39`/`FW-40` defaults
- **Sources:** cc_f3 FW-38-P1 (L108), FW-39-P1..P2 (L117–L124), FW-40-P1..P2 (L129–L132)
- **Family:** claude-only (cc_f3; verified here by Gemini)
- **Category:** 4
- **Verification:** Verified at §56.6 L14198 (`FW-38`): Opens-on said `The diffusion_cell row (BD-152)`, but `BD-152` only reserves the kernel name while §56.6 row 3 (`FW-03`) actually implements `diffusion_cell`. Fixed L14198 to cite `§56.6 row 3, after BD-152`. `FW-39`'s `OPEN-CLM-70` fingerprinted bound-family registry/G-CLM-71 arm defaults and `FW-40`'s `JourneyReceipt` ambiguity/tipping-point defaults are confirmed.
- **Disposition:** **Accept**
- **Exact edit (plan):** (1 targeted replacement, each verified to match once at `5a782fe`)
  - *§56.6 row 38 (FW-38) Opens-on BD-152 -> §56.6 row 3* (starts L14198):
    - Current:
      ```markdown
      | WP-18, WP-20, WP-32, WP-41 | The `diffusion_cell` row (BD-152); BD-175's §54.9 module table for the module record | G-GYM-60, G-GYM-61, G-GYM-62 |
      ```
    - Replacement:
      ```markdown
      | WP-18, WP-20, WP-32, WP-41 | The `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1); BD-175's §54.9 module table for the module record | G-GYM-60, G-GYM-61, G-GYM-62 |
      ```
- **Clause survival check:** All existing `FW-38` deliverables survive verbatim.
- **Granular `br` changes:** Update `FW-38.01` Opens-on to cite `FW-03` (`§56.6 row 3`, after `BD-152`); keep `FW-39` and `FW-40` defaults.

### D1P-063 — Mint `PD-631`, `PD-632` (`G-GYM-102`) and `PD-633` (`G-GYM-103`) + non-smooth sensitivity refusal (`FW-42..44`)
- **Sources:** cc_f3 FW-42-P1..P2 (L144–L149), FW-43-P1..P3 (L154–L161), FW-44-P1..P2 (L165–L169)
- **Family:** claude-only (cc_f3; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified at §50.2 L12257 (`G-GYM-102`) and L12258 (`G-GYM-103`): neither gate named planted defects for level-2 extension packages, typed sensitivity arms, or replay capsules—minted `PD-631`, `PD-632`, and `PD-633`. Non-smooth sensitivity points leave the scope as `FCHEM-GYM-EXTENSION-GAP` (reusing existing code); invalid extension packages stay unadmitted (no new code); `FW-43.01` primal qualification default and `FW-10.07 → FW-44.07` polishing edge note are confirmed.
- **Disposition:** **Accept**
- **Exact edit (plan):** (2 targeted replacements, each verified to match once at `5a782fe`)
  - *§50.2 G-GYM-102 add PD-631 & PD-632* (starts L12257):
    - Current:
      ```markdown
      The data-only and generic-extension journey controls pass; each sensitivity scope, A01's compiled constrained-swelling operators (X01) as first consumer and then A03/SRP, passes its analytic, duality, replay and fixed-budget decision arms (§37.6; R6X review, E19) |
      ```
    - Replacement:
      ```markdown
      The data-only and generic-extension journey controls pass (PD-631 flagship-named crate or incomplete level-2 package fails; beads D1); each sensitivity scope, A01's compiled constrained-swelling operators (X01) as first consumer and then A03/SRP, passes its analytic, duality, replay and fixed-budget decision arms (§37.6; R6X review, E19; PD-632 wrong unit/checkpoint/law version or smooth sensitivity at a planted kink fails; non-smooth points leave scope `FCHEM-GYM-EXTENSION-GAP`; beads D1) |
      ```
  - *§50.2 G-GYM-103 add PD-633* (starts L12258):
    - Current:
      ```markdown
      a T-QUARANTINE member exports only its hash | Capsule battery |
      ```
    - Replacement:
      ```markdown
      a T-QUARANTINE member exports only its hash; PD-633 (replay tolerating missing dependency, stale calibration retained, or T-QUARANTINE bytes exported) fails (beads D1) | Capsule battery |
      ```
- **Clause survival check:** All existing `G-GYM-102` and `G-GYM-103` clauses survive verbatim.
- **Granular `br` changes:** Update `FW-42`, `FW-43.04/.05/.07`, and `FW-44.08` to cite `PD-631`, `PD-632`, and `PD-633`; note `BD-550` as the `RightsRecord` owner in `FW-44.07` (`FW-44-Q2`) and consider polishing edge `FW-10.07 → FW-44.07`.

### D1P-064 — Mint `FCHEM-SUB-CHECKPOINT-MISMATCH`; add §18.5 `G-RUNG-64` ratio, §24.3/§8.4 refusals & `G-SUB-102` reference (`FW-45..48`)
- **Sources:** cc_f3 FW-45-P1..P3 (L173–L180), FW-46-P1..P3 (L187–L192), FW-47-P1 (L196), FW-48-P1..P2 (L201–L205)
- **Family:** claude-only (cc_f3; verified here by Gemini)
- **Category:** 3
- **Verification:** Verified: (1) §46.8 L11067 (`ResumableStudy`) required checkpoint-hash verification with no §29.6 code—minted `FCHEM-SUB-CHECKPOINT-MISMATCH` in §29.6 SUB row L6422 (canonical count `163→164`, total `243→244`) and App. K (FCHEM `281→282`, Total `1,556→1,571`), and defined the multi-segment uninterrupted reference when RULE 1.1 caps a single run; (2) §18.5 L3943 (`G-RUNG-64`) omitted its declared bracketing ratio—set default conservative factor `[0.5×, 3×]` sealed per model family before evaluation; (3) §24.3 L5053 mass-conservation failure reuses `FCHEM-ID-COMPOSITION-UNCLOSED` and §8.4 L1675 calibration-as-product reuses `FCHEM-GYM-STUDY-MIXED`; (4) `FW-46` qualification/path-check/usage-error defaults and `FW-45` cost-per-bit pre-sealing are confirmed.
- **Disposition:** **Accept**
- **Exact edit (plan):** (6 targeted replacements, each verified to match once at `5a782fe`)
  - *§18.5 G-RUNG-64 default declared bracketing ratio* (starts L3943):
    - Current:
      ```markdown
      on ≥ 3 measured pathways the preflight estimate brackets the measured wall time within its declared ratio.
      ```
    - Replacement:
      ```markdown
      on ≥ 3 measured pathways the preflight estimate brackets the measured wall time within its declared ratio (sealed per model family before evaluation; default conservative factor [0.5×, 3×] unless tightened by ADR; beads D1).
      ```
  - *§46.8 ResumableStudy checkpoint mismatch refusal* (starts L11067):
    - Current:
      ```markdown
      numerical restart-equivalence tests (resuming at checkpoint k reproduces the uninterrupted result within the declared criterion) and no free retries |
      ```
    - Replacement:
      ```markdown
      numerical restart-equivalence tests (resuming at checkpoint k reproduces the uninterrupted result—a single-run reference for small benchmarks, or a checkpoint-free multi-segment reference at matched tolerances where RULE 1.1 caps a single run—within the declared criterion), refusal `FCHEM-SUB-CHECKPOINT-MISMATCH` on saved-state hash mismatch (beads D1), and no free retries |
      ```
  - *§29.6 canonical code count 163->164, 243->244* (starts L6407):
    - Current:
      ```markdown
      The first table holds 80 canonical codes and the
      register 163: 243 canonical codes, with 6 named aliases and 32 numeric ones.
      ```
    - Replacement:
      ```markdown
      The first table holds 80 canonical codes and the
      register 164: 244 canonical codes, with 6 named aliases and 32 numeric ones.
      ```
  - *§29.6 SUB row add FCHEM-SUB-CHECKPOINT-MISMATCH* (starts L6422):
    - Current:
      ```markdown
      -RUNTIME-PROFILE (ambient-default, inline-fallback or effective-config mismatch on a RuntimeProfile at admission, §42.2; beads R1) |
      ```
    - Replacement:
      ```markdown
      -RUNTIME-PROFILE (ambient-default, inline-fallback or effective-config mismatch on a RuntimeProfile at admission, §42.2; beads R1) · -CHECKPOINT-MISMATCH (a `ResumableStudy` resume whose saved-state content hash does not match the recorded checkpoint identity, §46.8; beads D1) |
      ```
  - *§24.3 item 4(b) mass-conservation refusal* (starts L5053):
    - Current:
      ```markdown
      species conservation closing against parent mass (`parent = Σ descendants + registered UnretainedLoss`),
      ```
    - Replacement:
      ```markdown
      species conservation closing against parent mass (`parent = Σ descendants + registered UnretainedLoss`, else `FCHEM-ID-COMPOSITION-UNCLOSED`; beads D1),
      ```
  - *§8.4 calibration action offered as product refusal* (starts L1675):
    - Current:
      ```markdown
      actions resolve measurement confounds and never enter the terminal product set or relax any requirement (§23.1,
      ```
    - Replacement:
      ```markdown
      actions resolve measurement confounds and never enter the terminal product set or relax any requirement (offering a calibration action as a terminal product refuses `FCHEM-GYM-STUDY-MIXED`; beads D1; §23.1,
      ```
- **Clause survival check:** All existing §18.5, §24.3, §8.4, §29.6, and §46.8 clauses survive verbatim.
- **Granular `br` changes:** Update `FW-45`, `FW-47.03` (`[0.5×, 3×]` default ratio), and `FW-48` (`FCHEM-SUB-CHECKPOINT-MISMATCH` + multi-segment reference) children to cite the plan updates directly.

### D1P-065 — Non-proposal status notes, inline `Q:` items and `- None.` placeholder inside `## Proposals` sections
- **Sources:** cc_e1 BD-050 Note (L177), BD-053 Note (L179), BD-057 (L181), BD-067 Closure (L192), BD-070 (L194), BD-601 Evidence (L203), BD-075 Closure (L205), BD-076 (L207), BD-080 (L212), BD-606 Q (L214), BD-081 Q (L217), BD-083 (L219), BD-091 Q (L227 [in D1P-036]); cc_f3 FW-49 `- None.` (L210)
- **Family:** claude-only (cc_e1 + cc_f3; verified here by Gemini)
- **Category:** 5
- **Verification:** Verified: these 13 bullets inside `## Proposals` are status/closure confirmations or a `- None.` placeholder rather than plan defects. The two inline `Q:` items (`BD-606` deferred linux-cgroup2 owner = WP-24; `BD-081` deferred arms owner = WP-26) have sound fail-closed defaults and are confirmed (`BD-091` Q is covered in `D1P-036`).
- **Disposition:** **Reject**
- **Exact edit (plan):** None.
- **Clause survival check:** N/A (no defect; informational).
- **Granular `br` changes:** None.

### Register-Wide Plan Bookkeeping Edits (Applied with Accepted Entries in Phase B)

These 7 exact-string bookkeeping edits keep §56.1 edge counts/history and Appendix K totals/indexes in exact lockstep with the 4 accepted edges (`D1P-020`, `D1P-021`, `D1P-022`, `D1P-024`) and 15 newly minted IDs (`PD-620`…`PD-633`, `FCHEM-SUB-CHECKPOINT-MISMATCH`):

- *§56.1 FACT header & 689 -> 693 edges* (starts L13588):
  - Current:
    ```markdown
    after beads R1 proposals, 2026-11-29, and after beads R2 proposals, 2026-11-29).** A graph check over this part's tables (the drafter's script; after import into
    `br` the polishing round reruns the same checks on the exported graph [U]) finds 258 beads (week 1: 17; M0: 72; M1: 95;
    M2 outline: 74) and 689 dependency edges.
    ```
  - Replacement:
    ```markdown
    after beads R1 proposals, 2026-11-29, after beads R2 proposals, 2026-11-29, and after beads D1 proposals, 2026-11-29).** A graph check over this part's tables (the drafter's script; after import into
    `br` the polishing round reruns the same checks on the exported graph [U]) finds 258 beads (week 1: 17; M0: 72; M1: 95;
    M2 outline: 74) and 693 dependency edges.
    ```
- *§56.1 record four beads D1 edges* (starts L13594):
  - Current:
    ```markdown
    beads R2 added four edges (BD-132 → BD-128, BD-172 → BD-506, BD-185 → BD-089, BD-553 → BD-018; beads R2).
    ```
  - Replacement:
    ```markdown
    beads R2 added four edges (BD-132 → BD-128, BD-172 → BD-506, BD-185 → BD-089, BD-553 → BD-018; beads R2); beads D1 added four edges (BD-064 → BD-059, BD-074 → BD-064, BD-071 → BD-017, BD-106 → BD-102; beads D1).
    ```
- *App K Total IDs 1,556 -> 1,571* (starts L15531):
  - Current:
    ```markdown
    Total: 1,556 IDs (counting the two gate aliases G-FC-0 and G-FC-1, the 6 named refusal aliases and the 32 numeric
    ```
  - Replacement:
    ```markdown
    Total: 1,571 IDs (counting the two gate aliases G-FC-0 and G-FC-1, the 6 named refusal aliases and the 32 numeric
    ```
- *App K PD heading 205 -> 219* (starts L16705):
  - Current:
    ```markdown
    ### PD — Planted defects (205)
    ```
  - Replacement:
    ```markdown
    ### PD — Planted defects (219)
    ```
- *App K append PD-620..PD-633* (starts L16913):
  - Current:
    ```markdown
    | PD-550 | post-freeze edited `g-rung-15.toml` or W7/micro-benchmark receipt offered as G-RUNG-15's timing receipt | §50.2 (G-RUNG-15; BD-189; beads R1) |
    ```
  - Replacement:
    ```markdown
    | PD-550 | post-freeze edited `g-rung-15.toml` or W7/micro-benchmark receipt offered as G-RUNG-15's timing receipt | §50.2 (G-RUNG-15; BD-189; beads R1) |
    | PD-620 | below-threshold contrast scorer offered per G-CLM-01 arm | §50.2 (G-CLM-01; FW-06; beads D1) |
    | PD-621 | inverted or scrambled barrier ordering in SRM-QM within-family test | §50.2 (G-RUNG-08; FW-07; beads D1) |
    | PD-622 | negative-dissipation or leaked-mass coupled-transport mutant | §50.2 (G-RUNG-50; FW-16; beads D1) |
    | PD-623 | over-inventory layered design or interface resistance folded into bulk k | §50.2 (G-RUNG-42; FW-20; beads D1) |
    | PD-624 | finite-strain provider failing the small-strain GF-03 limit | §23.5 (also §50.2, GF-57; FW-17; beads D1) |
    | PD-625 | unbooked wipe mass on G-DUR-50 arm (b) | §50.2 (G-DUR-50; FW-18; beads D1) |
    | PD-626 | geometry-swapped pull-off or omitted-dwell/negative-dissipation debond mutant | §50.2 (G-RUNG-62; FW-30; beads D1) |
    | PD-627 | drainage-blind wet-contact branch or readout suppressing liquid-bridge rupture | §50.2 (G-RUNG-492; FW-31; beads D1) |
    | PD-628 | regime-blind `AccelerationMapping` across reaction–diffusion boundary | §50.2 (G-DUR-493; FW-32; beads D1) |
    | PD-629 | surface transition card scored in-sample or extrapolating outside its box | §9.8 (also §50.2, G-DUR-61; FW-35; beads D1) |
    | PD-630 | A05 marginal-fit selector or non-conserving/dimensionally inconsistent amendment | §50.2 (G-GYM-494; FW-33; beads D1) |
    | PD-631 | flagship-named crate or incomplete level-2 extension package | §50.2 (G-GYM-102; FW-42; beads D1) |
    | PD-632 | wrong unit/checkpoint/law version or smooth sensitivity at a planted kink | §50.2 (G-GYM-102; FW-43; beads D1) |
    | PD-633 | replay capsule missing dependency, retaining stale calibration or exporting quarantine bytes | §50.2 (G-GYM-103; FW-44; beads D1) |
    ```
- *App K FCHEM heading 281 -> 282* (starts L16932):
  - Current:
    ```markdown
    ### FCHEM — Refusal codes (FCHEM-*) (281)
    ```
  - Replacement:
    ```markdown
    ### FCHEM — Refusal codes (FCHEM-*) (282)
    ```
- *App K add FCHEM-SUB-CHECKPOINT-MISMATCH* (starts L17209):
  - Current:
    ```markdown
    | FCHEM-SUB-RUNTIME-PROFILE | Ambient-default, inline-fallback or effective-config mismatch on a `RuntimeProfile` at admission | §29.6 (also §42.2; BD-029; beads R1) |
    ```
  - Replacement:
    ```markdown
    | FCHEM-SUB-CHECKPOINT-MISMATCH | `ResumableStudy` resume whose saved-state hash mismatches checkpoint identity | §29.6 (also §46.8; FW-48; beads D1) |
    | FCHEM-SUB-RUNTIME-PROFILE | Ambient-default, inline-fallback or effective-config mismatch on a `RuntimeProfile` at admission | §29.6 (also §42.2; BD-029; beads R1) |
    ```

---

## 2. Questions Register (All 361 Questions Across All 8 D1 Logs)

Every question bullet from all eight D1 logs has a dedicated row below with one of three verdicts: **Default confirmed**, **Overturned** (naming the exact fix and touched beads), or **Plan defect** (pointing to its `D1P-NNN` entry above). Pilot rulings from `D1_LEAD_RULINGS.md` stand except where overturned by new plan evidence (`cc_d1` Q-1 → `D1P-012`) or already overturned by the lead (`cc_d1` Q-11). `cc_f1` Cross-cutting Q1 is overturned because the lead minted `FW-47`–`FW-49`. Every non-pilot question's fail-closed default was checked against the live plan and prior R1/R2 rulings.

### 2.1 `cc_d1` — `ROUND_D1_cc_d1.md` (Pilot (`BD-035`, `BD-036`, `BD-039`); 11 questions)

| Ref | Family | Question & Default in Force | Verdict | Verification / Fix |
|---|---|---|---|---|
| cc_d1 Q#1 (L88) | claude-only | **Q-1 BD-035 needs `check-substrate` (BD-019), which is not an ancestor.** Default: BD-035.03 requires a green `check-substrate` log; while BD-019 is open, BD-035.03 and… | **Overturned** | Overturns `D1_LEAD_RULINGS.md` Q-1 on new plan evidence (`D1P-012`): §56.0 rule 2 does not require `check-substrate` (`BD-019`) to close a row bead, and `BD-044`/`BD-049` fail §55.1 Draws-on into `WP-27`. Fix: remove blocking `BD-019` wait from `BD-035.03` (and `BD-031`, `BD-044.03`, `BD-046.03`, `BD-049.03`, `BD-051.03`, `BD-056.03`). |
| cc_d1 Q#2 (L91) | claude-only | **Q-2 Evidence infrastructure outside the ancestry.** The `gate_evidence` registry (BD-059) is named by BD-036's and BD-039's evidence lists, and `xtask bench` (`fchem-v… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-2; no contradicting plan evidence. |
| cc_d1 Q#3 (L99) | claude-only | **Q-3 Checks owned by non-ancestors.** BD-020's `check-stack-lock` (FD-20's direct confinement of `fnx-algorithms`) and BD-026's `check-licenses` and clean-room lint (G-… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-3; no contradicting plan evidence. |
| cc_d1 Q#4 (L103) | claude-only | **Q-4 No `FCHEM-*` code for API-level malformed input.** Examples: a bond to a missing atom in the builder (BD-036.01), a short id string (BD-036.14). Default: a crate-l… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-4; no contradicting plan evidence. |
| cc_d1 Q#5 (L106) | claude-only | **Q-5 The aromaticity model.** Neither the plan nor an OPEN item fixes it. Default (BD-036.04): one declared model at M0, with a stable id and version hashed into every… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-5; no contradicting plan evidence. |
| cc_d1 Q#6 (L110) | claude-only | **Q-6 Activation of shared M0 gates.** D-013: a gate goes live in the PR that creates its first owner crate. That crate is `fchem-formula` for CG3-01, and `fchem-molgrap… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-6; no contradicting plan evidence. |
| cc_d1 Q#7 (L113) | claude-only | **Q-7 What the BD-039 run comparison excludes.** BD-039 excludes `ts`, `run` and `elapsed_ms`, but §56.0's example line shows `budget` as measured values (`"wall_s":0.00… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-7; no contradicting plan evidence. |
| cc_d1 Q#8 (L116) | claude-only | **Q-8 The PubChem subset.** The plan names neither its fields nor its compounds. Default (BD-039.04): - Fields: CID and the PubChem-computed SMILES only. Every depositor… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-8; no contradicting plan evidence. |
| cc_d1 Q#9 (L122) | claude-only | **Q-9 The md5 pin check.** No md5 crate is admitted and §44.5's external tools include no md5 tool; no `FCHEM-*` code covers a source-file pin mismatch. Default (BD-039.… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-9; no contradicting plan evidence. |
| cc_d1 Q#10 (L126) | claude-only | **Q-10 Checkouts without the pinned file.** Default (BD-039.01): the real-file check logs "pinned file not configured" as `Refused` and the test passes, so CI stays gree… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-10; no contradicting plan evidence. |
| cc_d1 Q#11 (L129) | claude-only | **Q-11 Smaller [U] defaults recorded in the children:** - the allowed-valence table, as data with its source named, refusing an element without a row (BD-036.02); - the… | **Overturned** | Overturned per `D1_LEAD_RULINGS.md` L44–L47: the `bead` log field carries the **child's own ref** (not the plan bead's), and close-out children `BD-035.03`, `BD-036.17`, `BD-039.06` are relabelled `kind:receipt` (all other smaller defaults in Q-11 confirmed). |

### 2.2 `cc_d2` — `ROUND_D1_cc_d2.md` (Pilot (`BD-002`, `BD-004`, `BD-020`, `BD-130`); 12 questions)

| Ref | Family | Question & Default in Force | Verdict | Verification / Fix |
|---|---|---|---|---|
| cc_d2 Q#1 (L90) | claude-only | **Q-01 (BD-004.01).** Who authorizes the git bundle of plan-cited FrankenSim revisions? Default: the owner, whose local clone holds them, in writing, with the name and d… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-01; no contradicting plan evidence. |
| cc_d2 Q#2 (L93) | claude-only | **Q-02 (BD-004.06).** Does the §41.7 source-admission record cover the five sibling clones, which are inputs to FrankenSim's workspace load but not FD pins? Default: yes… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-02; no contradicting plan evidence. |
| cc_d2 Q#3 (L95) | claude-only | **Q-03 (all children).** What does the §56.0 `bead` log field hold for a child? Default: the child ref (`"BD-020.03"`), so a log line names the task that wrote it. The c… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-03; no contradicting plan evidence. |
| cc_d2 Q#4 (L97) | claude-only | **Q-04 (BD-004.01, BD-004.06).** Where are the bundle and the source-admission record stored? Default: the bundle outside git and never committed, with its path and dige… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-04; no contradicting plan evidence. |
| cc_d2 Q#5 (L99) | claude-only | **Q-05 (BD-020.06).** How does std-only xtask compute BLAKE3? Default: an in-house std-only implementation, checked against the published BLAKE3 test vectors. | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-05; no contradicting plan evidence. |
| cc_d2 Q#6 (L101) | claude-only | **Q-06 (BD-020.07).** How is the lock-diff base given, and how is a §41.6 bump PR recognized? Default: a `--base <rev>` argument that CI sets to bare `main`'s head, fail… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-06; no contradicting plan evidence. |
| cc_d2 Q#7 (L104) | claude-only | **Q-07 (BD-020.02).** Does `adapters/mcp/` join the active workspace set? Default: yes, when present (§41.5 "every active workspace"). | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-07; no contradicting plan evidence. |
| cc_d2 Q#8 (L106) | claude-only | **Q-08 (BD-130.07).** Which code does the `recharge` stage return in the unadmitted forms? The plan gives `FCHEM-PROT-SUPERCOOL-UNMODELLED` only after G-WK-01. Default:… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-08; no contradicting plan evidence. |
| cc_d2 Q#9 (L109) | claude-only | **Q-09 (BD-130.13).** Which unmeasured disposition does KILL-WEDGE-11's `UNMEASURED-KILLED` carry, and what is its status in the admitted form? Defaults: - `Unavailable`… | **Default confirmed** | Confirmed (`D1_LEAD_RULINGS.md` Q-09) and aligned with `D1P-027`, which designates `BD-135` as the single F-E2 scorer and `KILL-WEDGE-11` decider. |
| cc_d2 Q#10 (L115) | claude-only | **Q-10 (BD-130.05).** Which §38.1 ledger does TASK-J-A-01-02's `contact_heat_integral` read? Default: ledger (1), the total heat in at the contact surface. | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-10; no contradicting plan evidence. |
| cc_d2 Q#11 (L117) | claude-only | **Q-11 (BD-130.12).** If the branch manifest under `docs/delivery/` and BD-130's deferred solver-arm list disagree, who fixes it? Default: BD-130.12 reports the mismatch… | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-11; no contradicting plan evidence. |
| cc_d2 Q#12 (L120) | claude-only | **Q-12 (BD-130.08).** NULL-2 is listed in §38.8 stage 9 but not in BD-130's Done-when. Default: out of scope here; BD-154 joins it at M2. | **Default confirmed** | Confirmed per `D1_LEAD_RULINGS.md` Q-12; no contradicting plan evidence. |

### 2.3 `cc_e1` — `ROUND_D1b_cc_e1.md` (Lane 1 (plan beads); 111 questions)

| Ref | Family | Question & Default in Force | Verdict | Verification / Fix |
|---|---|---|---|---|
| cc_e1 Q#1 (L233) | claude-only | [lane 1 (main agent)] **D1b-E1-Q01.** Plan beads whose work is metadata-only or record-only (BD-003.01–.05) still list BD-002 as their dependency through the parent. Def… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#2 (L236) | claude-only | [lane 1 (main agent)] D1b-E1-Q02 (BD-012, COVERAGE_CLOSURE row §39.5): the row says UA-20 and UA-50 are "filed here", but neither is among BD-012's 22 ids (UA-20 needed… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#3 (L237) | claude-only | [lane 1 (main agent)] D1b-E1-Q03 (BD-073, children of a data bead): BD-073 names no planted arm for G-DATA-17. Default used: BD-073.04's record check shows its own negat… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#4 (L238) | claude-only | [BD-043; lane 2 (fork)] No proposal. Questions: none beyond the parent's own [U] defaults (vocabulary file, pack compiler, refusal code), carried into BD-043.03, .06 and… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#5 (L239) | claude-only | [BD-045; lane 2 (fork)] **Q-045-1.** §24.1 says `specimen.new` takes a mandatory conditioning stage (FCHEM-PROT-NO-CONDITIONING) but no bead names where the verb lives a… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#6 (L240) | claude-only | [BD-552; lane 2 (fork)] **Q-552-1.** `FormulationConceptId`'s hashed content is not stated beyond "links FormulationId versions without rewriting history" (§30.2). Defau… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#7 (L241) | claude-only | [BD-552; lane 2 (fork)] **Q-552-2.** `PolymerSpec` sequence-architecture variants beyond block and alternating are not listed. Default (BD-552.05): the variants §30.8 na… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#8 (L242) | claude-only | [BD-047; lane 2 (fork)] **Q-047-1.** OPEN-GYM-05's default names "B4's representation edit types" as the EditClassId vocabulary, but the plan gives no list and no refusa… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#9 (L243) | claude-only | [BD-047; lane 2 (fork)] **Q-047-2.** INV-CLM-05's "calibration receipt for the edit class" has no named type or M0 producer. Default: an opaque receipt reference bound t… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#10 (L244) | claude-only | [BD-047; lane 2 (fork)] **Q-047-3.** Cross-edit-class composition outcome is not stated in §6.7. Default (BD-047.05): Ordinal or AnchoredContrast inputs across edit clas… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#11 (L245) | claude-only | [BD-048; lane 2 (fork)] **Q-048-1.** G-RUNG-09 needs "every rung output type", but no bead defines how the lint recognises one. Default (BD-048.05): types implementing t… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#12 (L246) | claude-only | [BD-048; lane 2 (fork)] **Q-048-2.** `SlotValue` has no stated shape. Default (BD-048.04): a unit-checked fs_qty quantity of the slot's kind. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#13 (L247) | claude-only | [BD-050; lane 2 (fork)] **Q-050-1.** The INV-CLM-02 resolved-path check has no stated xtask subcommand. Default (BD-050.04): a sub-check of check-color, run in CI on eve… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#14 (L248) | claude-only | [BD-050; lane 2 (fork)] **Q-050-2.** L12 verdict and passport boundaries are owned by later beads. Default (BD-050.06): a harness calling the same re-resolution function… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#15 (L249) | claude-only | [BD-551; lane 2 (fork)] **Q-551-1.** Which isotopes the M0 nuclide-mass table must row is not stated. Default (BD-551.02): those the M0 journey fixtures use plus [2]H, e… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#16 (L250) | claude-only | [BD-551; lane 2 (fork)] **Q-551-2.** Where a material's predicate status (normal vs enriched) is declared is not stated. Default (BD-551.03): a request field, "undeclare… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#17 (L251) | claude-only | [BD-052; lane 2 (fork)] **Q-052-1.** The licence-map row schema is not stated (§33.3 gives only string → tier and "two curators sign each row"). Default (BD-052.02): str… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#18 (L252) | claude-only | [BD-052; lane 2 (fork)] **Q-052-2.** The J0-touch stage-2 cards (GF-02a, synthetic matrix, n-octadecane MVC-0, fsri-memory-foam-pad) may not all exist in the corpus at M… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#19 (L253) | claude-only | [BD-053; lane 2 (fork)] **Q-053-1.** The M0 provenance-chain root type is not stated (parent [U]; BD-557 adds ChainRoot at M1). Default (BD-053.04): declare the minimal… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#20 (L254) | claude-only | [BD-054; lane 2 (fork)] **Q-054-1.** Checks (9)-(10) "present as the hooks BD-550 fills": what a hook reports at M0 is not stated. Default (BD-054.07): registered, runs,… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#21 (L255) | claude-only | [BD-054; lane 2 (fork)] **Q-054-2.** How "before every fchem-pack seal" is enforced is not stated. Default (BD-054.09): the seal runs only from an xtask CI step that run… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#22 (L256) | claude-only | [BD-054; lane 2 (fork)] **Q-054-3.** Whether the T-FACTS cap is per pack or per corpus for one source document. Default (BD-054.04): per corpus (fail-closed); splitting… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#23 (L257) | claude-only | [BD-054; lane 2 (fork)] **Q-054-4.** KILL-DATA-05 deny-list provenance. Default (BD-054.08): a committed list of names and BLAKE3 digests, holding no artefact bytes. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#24 (L258) | claude-only | [BD-550; lane 2 (fork)] **Q-550-1.** Grant-scope order for the per-purpose meet is not stated. Default (BD-550.03): AnyUse ⊃ NonCommercialOnly ⊃ InternalOnly; Named(..)… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#25 (L259) | claude-only | [BD-550; lane 2 (fork)] **Q-550-2.** Tier mapping from a RightsRecord is not stated. Default (BD-550.04): RedistributeRaw AnyUse without share-alike → T-OPEN; share-alik… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#26 (L260) | claude-only | [BD-550; lane 2 (fork)] **Q-550-3.** Whether std-only xtask may depend on fchem-packs for checks (9)-(10). Default (BD-550.08): no; the hooks read the records' serialise… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#27 (L261) | claude-only | [BD-550; lane 2 (fork)] **Q-550-4.** Where uses (CI jobs, journeys, exports) declare their purpose for check (9). Default (BD-550.08): a purpose field on each, read by t… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#28 (L262) | claude-only | [BD-550; lane 2 (fork)] **Q-550-5.** KILL-DATA-90's "grants freeze to deny-all" mechanism. Default (BD-550.08): a curator-signed superseding record with empty grants. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#29 (L263) | claude-only | [BD-561; lane 2 (fork)] **Q-561-1.** The record-check tool for the reports is not named (parent: "its checks are record checks"). Default (BD-561.01): a checklist applie… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#30 (L264) | claude-only | [BD-561; lane 2 (fork)] **Q-561-2.** The census form for G-DATA-95 is not named (parent [U]). Default (BD-561.07): a recorded census table per gate, MVC tier and cluster… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#31 (L265) | claude-only | [BD-055; lane 2 (fork)] **Q-055-1.** The refusal code for a Tg query missing heating_rate (OPEN-ID-01) is not named. Default (BD-055.01): the registered §29.6 ID code fo… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#32 (L266) | claude-only | [BD-056; lane 2 (fork)] **Q-056-1.** The refusal-baseline query set for §11.1 is not stated. Default (BD-056.03): one query per key with every mandatory axis supplied, s… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#33 (L267) | claude-only | [BD-058; lane 2 (fork)] **Q-058-1.** How the harness detects ignored and missing planted tests is not stated. Default (BD-058.04): enumerate the test binary's tests with… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#34 (L268) | claude-only | [BD-058; lane 2 (fork)] **Q-058-2.** Where row state (ungated) is written is not stated. Default (BD-058.04): the registry record BD-063 reads. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#35 (L269) | claude-only | [BD-059; lane 2 (fork)] Q-059-1: parent [U] on the J0-network plateau-modulus row; default it enters with the 13 seed rows (BD-059.02). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#36 (L270) | claude-only | [BD-059; lane 2 (fork)] Q-059-2: "pinned consumers" of fchem-claims.json are not listed; default xtask's reader plus any pinned tool reading it. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#37 (L271) | claude-only | [BD-059; lane 2 (fork)] Q-059-3: how a proxy row is marked (§49.5) is unstated; default a `proxy` tag in notes requiring journeys and subject_family. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#38 (L273) | claude-only | [BD-059; lane 2 (fork)] Q-059-4: KILL-VV-01 freeze signal unstated; default a registry-header flag set by the KILL-VV-01 record. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#39 (L274) | claude-only | [BD-059; lane 2 (fork)] Q-059-5: owner of chem-v1.tsv creation unstated; default BD-059.07 creates it with the kitchen header, no rows. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#40 (L275) | claude-only | [BD-450; lane 2 (fork)] Q-450-1: INV-CLM-70's `xtask` lint (enforcement column, L1299) has no owner named in BD-450's text beyond the failure row "compile-fail and lint"… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#41 (L277) | claude-only | [BD-450; lane 2 (fork)] Q-450-2: `authority` and `dur` on ChemClaim may be declared by later beads; default BD-450.01's privacy test lists all four names and fails if an… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#42 (L279) | claude-only | [BD-450; lane 2 (fork)] Q-450-3: policy-load failure refusal code unstated; default FCHEM-CLM-PERMISSION-EXCEEDED with the load error. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#43 (L280) | claude-only | [BD-060; lane 2 (fork)] Q-060-1: CGR-05's crate split is unstated (owner `xtask`, `fchem-vv`; xtask std-only); default the diff and history rules in xtask, the requalifi… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#44 (L282) | claude-only | [BD-060; lane 2 (fork)] Q-060-2: CGR-08 "gated crate" and "bug bead" are unstated; default issue type `bug`, every first-party crate gated (fail-closed); disposition reg… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#45 (L284) | claude-only | [BD-060; lane 2 (fork)] Q-060-3: CGR-07's registry set is unstated; default fchem-claims.json, fchem-gate-tolerances.toml, chem-v1.tsv and the GateId enum; a "moved" CON… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#46 (L286) | claude-only | [BD-061; lane 2 (fork)] Q-061-1: where the "visible xtask note" per external dev-dependency lives is unstated; default a line per dependency in registries/trusted-bounda… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#47 (L288) | claude-only | [BD-061; lane 2 (fork)] Q-061-2: oracle inventory file and fixture-header format unstated; defaults registries/oracles.toml and one TOML header per fixture under tests/o… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#48 (L290) | claude-only | [BD-604; lane 2 (fork)] Q-604-1: fchem-elements' own `## Determinism class` rows: its first public-operation bead (BD-032) precedes the property types; default BD-604.07… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#49 (L292) | claude-only | [BD-604; lane 2 (fork)] Q-604-2: xtask is std-only, so check-contracts mirrors the property value sets as strings; default a fchem-elements test asserts the mirror equal… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#50 (L294) | claude-only | [BD-604; lane 2 (fork)] Q-604-3: rule 4 (mixed replay scopes compare only under §45.6) before §45.6's beads land; default refuse. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#51 (L295) | claude-only | [BD-062; lane 2 (fork)] Q-062-1: which crate raises FCHEM-NUM-OVERFLOW (i128 overflow, §45.4) is not named; default the exact-rational owner, and CG5-02 never freezes a… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#52 (L297) | claude-only | [BD-062; lane 2 (fork)] Q-062-2: CG5-01 owner ceilings need each row to name its owners; default the evidence-reference column lists them. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#53 (L298) | claude-only | [BD-062; lane 2 (fork)] Q-062-3: deferred arm owner/date values; default the OPEN-SUB-102 operator and the BD-063 decision point. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#54 (L299) | claude-only | [BD-063; lane 2 (fork)] Q-063-1: record file layout unstated; default docs/delivery/gate_evidence/<gate>.json. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#55 (L300) | claude-only | [BD-063; lane 2 (fork)] Q-063-2: the wedge-1 manifest's key-selection rule is not stated in BD-063; default fchem-claims.json rows whose journeys name the M1 wedge journ… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#56 (L302) | claude-only | [BD-064; lane 2 (fork)] Q-064-1: how std-only `xtask` invokes the `fchem-vv` journey target; default a `cargo test` run of the target through rch, reading its JSON-lines… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#57 (L304) | claude-only | [BD-064; lane 2 (fork)] Q-064-2: where the `check-layers` table lives; default the table BD-022 created (.03). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#58 (L305) | claude-only | [BD-064; lane 2 (fork)] Q-064-3: the M0 receipt's `replay` field; default empty with a reason string naming the M1 ledger beads (.02). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#59 (L306) | claude-only | [BD-064; lane 2 (fork)] Q-064-4: the journey-spec `spec_hash` domain tag; default a fixed tag naming the schema version, in CONTRACT.md (.02). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#60 (L307) | claude-only | [BD-064; lane 2 (fork)] Q-064-5: which crate holds the §30.1 canonical encoder; default `fchem-elements`' canonical-encoding module (.02). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#61 (L308) | claude-only | [BD-064; lane 2 (fork)] Q-064-6: the fixture journey's id and directory for the e2e (.08) are not named; default a test-only fixture under `crates/fchem-vv/tests/`, neve… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#62 (L310) | claude-only | [BD-065; lane 2 (fork)] Q-065-1: merge-receipt evidence before BD-068 (a descendant) wires every-merge CI; default the receipts written by the merges that land BD-065's… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#63 (L312) | claude-only | [BD-065; lane 2 (fork)] Q-065-2: the plan does not name the three ingredients; default illustrative, labelled cards with licence tiers (.02). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#64 (L313) | claude-only | [BD-065; lane 2 (fork)] Q-065-3: whether water is counted in the index; default `recipe.toml` states `count_water` explicitly (.03). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#65 (L314) | claude-only | [BD-065; lane 2 (fork)] Q-065-4: stage 6 (passport and receipt) at M0 and nulls/foils contents; default stage 6 `Absent` like stages 3–5, and the R∅ null and foil entrie… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#66 (L316) | claude-only | [BD-066; lane 2 (fork)] Q-066-1: §56.3 gives `EvidenceActionPlan` to BD-502 (M1), a descendant, but BD-066 needs a well-formed `Actions` at M0. Default (the parent's own… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#67 (L320) | claude-only | [BD-066; lane 2 (fork)] Q-066-2: no ancestor defines the refusal value `{code, what, fix}` (the parent cites "transitively BD-047/BD-048"; BD-048 is not an ancestor and… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#68 (L322) | claude-only | [BD-066; lane 2 (fork)] Q-066-3: the §39.11 variant's expected code; default `FCHEM-DUR-SERVICE-LIFE`, `FCHEM-DUR-BELOW-TESTED-T` also accepted (parent's own [U] default… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#69 (L324) | claude-only | [BD-066; lane 2 (fork)] Q-066-4: how the product question becomes a requirement at M0 (no arena, no free-text parsing); default a structured `tasks/` requirement carryin… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#70 (L326) | claude-only | [BD-066; lane 2 (fork)] Q-066-5: the §23.3 register at M0 (no `fchem-protocol`); default a checked-in id list under `expected/`, each id citing its §23.3 row, superseded… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#71 (L328) | claude-only | [BD-066; lane 2 (fork)] Q-066-6: "well-formed `Actions`" at M0; default non-empty steps, contingencies and residual, every cost with a range, every `Measure` id register… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#72 (L331) | claude-only | [BD-066; lane 2 (fork)] Q-066-7: the passport part of stage 5 at M0; default `Absent { crate_name: fchem-gym }` until M1 (BD-100), receipt written regardless (.01). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#73 (L333) | claude-only | [BD-067; lane 2 (fork)] Q-067-1: §40.1 month 0–1 says "worker stage refused", BD-067 says worker stages `Absent` at M0 and BD-130 returns `Refused(FCHEM-WK-NOT-ADMITTED)… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#74 (L336) | claude-only | [BD-067; lane 2 (fork)] Q-067-2: where synthetic cards live; default journey fixtures under `data/journeys/j-a-01-touch/`, labelled, never in `data/chemdb` (parent's own… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#75 (L338) | claude-only | [BD-067; lane 2 (fork)] Q-067-3: layer ρ and thickness; default per-area value only when both declared (parent's [U] default, .05). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#76 (L339) | claude-only | [BD-067; lane 2 (fork)] Q-067-4: the log's `grants` at M0; default `grants` = [] since `grant()` is BD-450's, not an ancestor (.08). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#77 (L340) | claude-only | [BD-067; lane 2 (fork)] Q-067-5: nulls/foils contents at M0; default NULL-0/1/2 entries marked inactive until stage 9 (.01). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#78 (L341) | claude-only | [BD-068; lane 2 (fork)] Q-068-1: the freeze's clock; default the CI-supplied UTC evaluation date (BD-021) against each receipt's merge date, 14 consecutive days (.02). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#79 (L343) | claude-only | [BD-068; lane 2 (fork)] Q-068-2: how "no new public items" is enforced on a frozen crate; default a std-only scan of `pub` declarations at base and candidate (.02). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#80 (L345) | claude-only | [BD-068; lane 2 (fork)] Q-068-3: how a gate is classed as a proxy; default a `proxy` flag on the gate registry entry for the three named families, an unflagged gate neve… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#81 (L347) | claude-only | [BD-068; lane 2 (fork)] Q-068-4: how KILL-WEDGE-14 and KILL-PORT-02 "fire" at M0; default a kill-register record plus a JSON-lines event; KILL-PORT-02's record makes `ch… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#82 (L349) | claude-only | [BD-068; lane 2 (fork)] Q-068-5: where invalidation events are registered; default a content-addressed event register under the receipts' ledger root, attributed and rev… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#83 (L351) | claude-only | [BD-068; lane 2 (fork)] Q-068-6: the broken-journey fixture for the merge-block arm; default a test-only directory never in `data/journeys/INDEX.toml` (.10). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#84 (L353) | claude-only | [BD-069; lane 2 (fork)] Q-069-1: the measurement script's form; default a std-only `cargo xtask build-time` subcommand writing through .01's record (.02). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#85 (L355) | claude-only | [BD-069; lane 2 (fork)] Q-069-2: where the row-5 record lives before the M1 registry; default beside the G-WEDGE-00 gate record under `docs/delivery/gate_evidence/` (.03… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#86 (L357) | claude-only | [BD-069; lane 2 (fork)] Q-069-3: the 60 s and 90 s boundaries; default 60 s is met ("≤ 60 s") and 90 s is a miss ("above 90 s" fires), as the parent's own 59/60/61/90/91… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#87 (L359) | claude-only | [BD-069; lane 2 (fork)] Q-069-4: build-speed optimization bead on a miss; default none created now, the miss record names the need (.01). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#88 (L360) | claude-only | [BD-070; lane 2 (fork)] Q-070-1: which deadline permits "default governs" (parent's own [U]); default month-2 latest date, at that phase review; the bead stays open befo… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#89 (L362) | claude-only | [BD-070; lane 2 (fork)] Q-070-2: the typed `Campaign` lane if chains are allowed (parent's [U]); default the record names the need, no M0 bead created (.02). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#90 (L364) | claude-only | [BD-070; lane 2 (fork)] Q-070-3: where the OPEN register lives; default the register BD-001 wrote (.01). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#91 (L365) | claude-only | [BD-071; lane 2 (fork)] Q-071-1: ADR numbering for the six records; default the next free ADR number each. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#92 (L366) | claude-only | [BD-072; lane 2 (fork)] Q-072-1: OPEN-WEDGE-08's record must say whether OPEN-OWN-09 is answered, but BD-071 is not an ancestor; default the record reads OPEN-OWN-09's r… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#93 (L369) | claude-only | [BD-192; lane 3 (fork)] Question: the parent carries `crate:xtask`, but `xtask` is BD-017's and BD-017 is not in BD-192's ancestry (BD-192 depends only on BD-016). Defau… | **Default confirmed** | Fail-closed standalone script confirmed (`BD-017` is not in `BD-192`'s ancestry); remove stale `crate:xtask` label from `BD-192` container (`D1P-035`). |
| cc_e1 Q#94 (L372) | claude-only | [BD-192; lane 3 (fork)] Question: BD-018 (log field names) is not an ancestor; default kept from the parent: §56.0 field list verbatim, re-validated when BD-018 lands. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#95 (L374) | claude-only | [BD-601; lane 3 (fork)] Question: where the declared `HostCapacity`/`ResourceContract` schema lives before BD-602 exists. Default used: the resource units of BD-600's `p… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#96 (L376) | claude-only | [BD-601; lane 3 (fork)] Question: whether edge kinds are stored in the BD-600 specification or in `capacity.toml`. Default used: in the specification's edge records; an… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#97 (L378) | claude-only | [BD-075; lane 3 (fork)] Question: §37.5 row 4's fallback names only "target miss recorded"; a determinism or panic failure has no fallback. Default used (BD-075.03): it… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#98 (L380) | claude-only | [BD-075; lane 3 (fork)] Question: §37.5 row 5 names no outcome between the 60 s TARGET and the 90 s kill. Default used: recorded as a TARGET miss, never PASS; KILL-WEDGE… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#99 (L382) | claude-only | [BD-075; lane 3 (fork)] Question: the G-WEDGE-00 record's file name is not fixed. Default used: docs/delivery/G-WEDGE-00.md, registered through BD-600's status records. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#100 (L384) | claude-only | [BD-075; lane 3 (fork)] Question: which bead's record each continuous kill (KILL-SUB-01, KILL-ID-01, KILL-CLM-01, KILL-WEDGE-04/-05, KILL-DATA-05) cites. Default used: t… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#101 (L386) | claude-only | [BD-075; lane 3 (fork)] Question: how the three live interop checks are run (command). Default used: the owners' own check commands against the live artefacts at the can… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#102 (L388) | claude-only | [BD-077; lane 3 (fork)] Question: the plan names FCHEM-WK-VERSION-MISMATCH at Hello only; a later frame with wire_version != 1 has no named code. Default used (BD-077.03… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#103 (L390) | claude-only | [BD-077; lane 3 (fork)] Question: whether the 5 reserved kinds are refused as unknown in v1. Default used: refused FCHEM-WK-FRAME-MALFORMED. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#104 (L391) | claude-only | [BD-077; lane 3 (fork)] Question: the scientific digest's domain tag (plan gives none). Default used: a tag naming FCHEMWK v1 and the result type, recorded in CONTRACT.m… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#105 (L393) | claude-only | [BD-077; lane 3 (fork)] Question (kept from the parent): which bead refuses re-imported computed packs at ingest (CGX-07's NL-08 clause; fchem-packs or BD-081). Default:… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#106 (L395) | claude-only | [BD-078; lane 3 (fork)] Question: whether BD-006's G-SUB-02 check already walks every workspace. Default used (BD-078.04): point it at workers/fsim-worker/ through its c… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#107 (L397) | claude-only | [BD-078; lane 3 (fork)] Question: salt string. Default used: a new FrankenChemistry worker name, distinct from the probe's "franken-chemistry-r002-probe-v1". | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#108 (L399) | claude-only | [BD-078; lane 3 (fork)] Questions kept from the parent with their defaults: member skeleton (empty bin), worker config thread caps (both stated), source/build admission… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#109 (L402) | claude-only | [BD-079; lane 3 (fork)] Question: where the worker's own caps come from. Default used: its RULE 1.1 envelope and the worker config's thread cap (BD-078), never looser th… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#110 (L404) | claude-only | [BD-079; lane 3 (fork)] Question: whether the attestation verifier the client calls (FCHEM-WK-ATTESTATION, BD-081) lives in xtask or the client. Default used (BD-079.14)… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e1 Q#111 (L406) | claude-only | [BD-079; lane 3 (fork)] Questions with defaults kept from the parent: unnamed law paths (fs-porous, thermovisco, visco_hyper, crystallization, coating) not built here; P… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |

### 2.4 `cc_e2` — `ROUND_D1b_cc_e2.md` (Lane 2 (plan beads); 103 questions)

| Ref | Family | Question & Default in Force | Verdict | Verification / Fix |
|---|---|---|---|---|
| cc_e2 Q#1 (L499) | claude-only | BD-607: the stalled-sync G-GYM-100 arm needs a "registered bound" for the typed pending response; the plan says it is registered but not where. Default used (BD-607.09):… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#2 (L502) | claude-only | BD-116: §15's outputs table lists a "dangling fraction" (and M_c), but BD-116's Done-when names neither, and no other bead names the dangling fraction. Default used: BD-… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#3 (L505) | claude-only | BD-129: the plan names no `e2e` stage tags (or owner crates) for J-B-01 stages 4–6. Default used (BD-129.01): the §39.11 stage name in kebab case, recorded in `journey.t… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#4 (L507) | claude-only | BD-129: stage 3 can evaluate the gel point and sol fraction while the bracket refuses `FCHEM-RUNG-PLATEAU-PREMISE`; the plan does not say how one `StageOutcome` encodes… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#5 (L510) | claude-only | BD-129: whether BD-129 updates BD-065's checked-in `transcript.jsonl` for the M1 stages is not stated. Default used (BD-129.08): update it in the same merge, so CI's tra… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#6 (L512) | claude-only | BD-129: §39.7 names TASK-J-B-01-01's foil ("ideal zero-sol network") but not its expected outcome. Default used (BD-129.04): the foil is evaluated and logged on every ru… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#7 (L514) | claude-only | BD-131: §9.2 lists DUR0 at M0, but J-B-02's DUR0 structure screen has no owner crate before `fchem-durability` (M2, BD-146), and §39.11 gives the stage no first phase. D… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#8 (L517) | claude-only | BD-131: J-B-02's CLI alias is not stated (`fchem journey run J-B-02 --json` in the parent is marked [U]). Default used (BD-131.01): the `INDEX.toml` id or alias (BD-018)… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#9 (L519) | claude-only | BD-117: the parent's evidence names "the e2e JSON-lines log digest and its journey receipt hash (§56.7 rule 4)", but the e2e is a fixture-provider integration test, and… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#10 (L523) | claude-only | BD-117: G-RUNG-06 arms (a) and (c), and the no-validity-record row, name no planted defect. Default used: BD-117.08 plants a cost-in-validity evaluator, BD-117.10 a tie-… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#11 (L527) | claude-only | BD-118: the parent leaves the check location [U] ("an `xtask` lint, a runtime check, or both"). Default used (BD-118.02): a runtime check through the single constructor… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#12 (L530) | claude-only | BD-118: the parent has no `crate:` label and the plan names "rung crates + worker" as the owner, so the children carry no crate label and the module holding `WorkerCost`… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#13 (L533) | claude-only | BD-132: the Done-when puts the out-of-band refusal before evaluation, but the band check the plan names is the worker's `LoweredModel::modulus_checked` (BD-079), and no… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#14 (L538) | claude-only | BD-132: G-WEDGE-01 row 3 pairs the DMA through-Tg refusal with "a virtual PROT-TACK-01" refusal; no owner of the tack half is named in BD-132's text. Default used (BD-13… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#15 (L541) | claude-only | BD-119: the parent's gate table leaves PD-23 "[U whether run here]". Default used: BD-119.08 runs PD-23 as the integrator-order row's planted fixture (not as the CG1-05… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#16 (L544) | claude-only | BD-133: the plan does not say which method-keyed measured Tg the holdout rows carry, and a GC Tg meets measured Tg only through a registered transfer model (INV-RUNG-10)… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#17 (L547) | claude-only | BD-133: the plan does not name Spearman's tie rule. Default used (BD-133.02): average ranks, frozen in the pre-analysis before draws (DR-X3-11) and recorded. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#18 (L549) | claude-only | BD-133: where the attempt-policy guard lives is not given. Default used (BD-133.03): `fchem-gym`'s study path, since `FCHEM-GYM-CLUSTER-REUSE` [844] is a gym code. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#19 (L551) | claude-only | BD-402: OPEN-RUNG-17's default lets "probe engine code and unit and liveness tests (BD-119, BD-402)" land but withholds "production NVT/NPT density runs (BD-120)"; the m… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#20 (L555) | claude-only | BD-402: the plan names `FCHEM-RUNG-ENSEMBLE-UNVERIFIED` but not the record a consumer reads to know a sampler passed. Default used: BD-402.09 writes a per-sampler status… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#21 (L558) | claude-only | BD-134: BD-125's PolyMetriX split is scaffold-grouped; the plan does not say it is also source-grouped, while §14.3 requires a source- and scaffold-grouped split. Defaul… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#22 (L561) | claude-only | BD-134: the shuffle property's "declared tolerance" is [U]. Default used (BD-134.01): canonical row order before the solve gives a bit-identical fit (tolerance 0); any n… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#23 (L563) | claude-only | BD-351: the order of the strain check and the worker-admission refusal is [U] in the body. Default used (BD-351.02): the strain check runs first, as in BD-132, so `FCHEM… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#24 (L566) | claude-only | BD-351: the location of the bead-owned J-A-04 fixture is not given. Default used (BD-351.08): `fchem-protocol`'s test fixtures, in `data/journeys/j-a-04/`'s schema, neve… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#25 (L568) | claude-only | BD-120: the plan does not say whether BD-120 may close while the harness selects `withheld` (OPEN-RUNG-17 unconfirmed before the month-6 end). Default used: it may not;… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#26 (L571) | claude-only | BD-120: "Exactly one RULE 1.1 run" plus "retries charged" leaves open whether a retry after an infrastructure failure is the same run. Default used: retries are attempts… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#27 (L574) | claude-only | BD-186: the plan does not state the order of the strain check and the admission check for J-A-04. Default used (BD-186.02): key, axis and strain checks first, then admis… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#28 (L576) | claude-only | BD-186: the OPEN-OWN-11 effect on TASK-J-A-04-01 is marked [U for this stage]. Default used (BD-186.07): with X unset the task is `Indeterminate` with `FCHEM-GYM-THRESHO… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#29 (L578) | claude-only | BD-103: the hostile set's path and seal format are [U]. Default used (BD-103.03): `data/hostile/v1/` with a BLAKE3 manifest recorded before any discovery read. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#30 (L580) | claude-only | BD-103: G-GYM-11's "reference campaign" is not defined. Default used (BD-103.07): the M1 gap-ladder campaign on the same task under RULE 1.1. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#31 (L582) | claude-only | BD-451: the plan does not fix the seeded optimizer fixture's API or whether it ships behind a feature. Default used: BD-451.04 makes it a `#[cfg(any(test, feature = "fix… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#32 (L584) | claude-only | BD-135: the census's home is given as "`xtask`/the gym harness". Default used (BD-135.01): `xtask`, beside BD-068's `check-journey-coverage`, recorded. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#33 (L586) | claude-only | BD-135: KILL-WEDGE-06's action in §51.1 freezes "new crates and all [M] lanes", while the §39 month-6 calendar row says "all [F]/[M] lanes". Default used (BD-135.11): §5… | **Plan defect** | Plan defect → `D1P-033` (§40.2 L9364 `[F]/[M]` fixed to `[M]` matching §51.1 & §54.10; `BD-135.11` default stands). |
| cc_e2 Q#34 (L589) | claude-only | BD-135: the census record's location is not given. Default used (BD-135.11): `docs/delivery/` in BD-063's `gate_evidence` form, cited by BD-142; an unreadable admission… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#35 (L591) | claude-only | BD-104: the plan names no refusal code for statistical promotion of a deterministic sensitivity receipt [U]. Default used (BD-104.04): the request fails and names the re… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#36 (L593) | claude-only | BD-136: the Done-when's branch rule lists the worker arms of CG1-01/03, CG2-01/02 and CG4-03/04, but CG3-05's owner row also names a worker arm over `TemperatureShift` (… | **Plan defect** | Plan defect → `D1P-034` (`BD-136` L13995 & §54.3 L12990 updated to include `CG3-05` worker arm and `BD-089`; `BD-136.07` default stands). |
| cc_e2 Q#37 (L596) | claude-only | BD-136: BD-118's G-RUNG-10 record has no stated role in this Done-when [U]. Default used (BD-136.16): the activation report cites it but does not count it, and no arm is… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#38 (L598) | claude-only | BD-136: the plan names no M2 bead for the M2 arms of already-live rows (CG1-01, CG1-03, CG3-05; CG0-11's kinetic-MC CI clause). Default used (BD-136.03, .04, .07): each… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#39 (L601) | claude-only | BD-106: the red-team agent, objective, budget, task subset and report location are all [U]. Defaults used: declared in the study body before the first study (BD-106.01);… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#40 (L604) | claude-only | BD-121: G-DATA-14's fixture-set size is not fixed [U]. Default used: BD-121.06 uses at least three pairs per planted class and three honest pairs, all synthetic or T-OPE… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#41 (L606) | claude-only | BD-137: no owner bead is named for redesigning planted sets after a KILL-VV-04 fire [U]. Default used (BD-137.03): the record hands the redesign to the owners in the aff… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#42 (L608) | claude-only | BD-137: the plan does not fix where the audit and review records live [U]. Default used (BD-137.01/.03/.04/.05/.10): `docs/delivery/`, beside BD-063's CGR-08 records. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#43 (L610) | claude-only | BD-138: RISK-16's signal "rows `ungated` for two phases" has no defined window [U]. Default used (BD-138.03): `ungated` at both the M0 record (BD-063) and the M1 activat… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#44 (L612) | claude-only | BD-138: the plan names no source for the CI accounting and no location for the report [U]. Default used (BD-138.04/.10): the CI system's job records by digest; `docs/del… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#45 (L614) | claude-only | BD-108: the child-exec entry point's selector, and its refusal when it is invoked outside the launcher, are [U]. Default used (BD-108.09): a hidden subcommand checked ag… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#46 (L617) | claude-only | BD-108: the plan does not say what the session capability is before BD-608 lands. Default used (BD-108.04): a static session record, fail-closed, with no `qual:admin` on… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#47 (L619) | claude-only | BD-139: does the planted late-roster arm run only when OPEN-OWN-08 sets 36? The parent's Evidence makes it conditional; acceptance items 8 and 10 do not. Default used (B… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#48 (L622) | claude-only | BD-139: the plan names no home for the enrollment-deadline check at M1 [U] (`fchem-durability` opens at M2). Default used (BD-139.03): a standalone check with no crate c… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#49 (L624) | claude-only | BD-139: the plan names no ADR directory or register location [U]. Default used: beside the existing ADR records, cited by digest. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#50 (L626) | claude-only | BD-555: the plan names neither the identities' domain tags nor the split builder's crate. Defaults used: `fchem.data.source-work.v1` and `fchem.data.measurement-event.v1… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#51 (L629) | claude-only | BD-555: BD-555.07's committed fixture contents. Default used: locators, digests and synthetic Tg rows over parsed structure ids, with no restricted byte in git [U]. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#52 (L631) | claude-only | BD-608: the parent lists the conditional strong-separation slice as part of BD-608. Default used (BD-608.07): a branch child that records the OPEN-OWN-100 state. Under t… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#53 (L634) | claude-only | BD-122: the plan names no refusal code for a sample drawn or edited after the audit starts, nor for a corpus used for ER-E1 before its audit. Default used (BD-122.01 and… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#54 (L637) | claude-only | BD-122: regimes, sample size and the Bicerano and van Krevelen root lists are [U]. Defaults used: the manifest's declared families (§14.3's classifier for PolyMetriX), 5… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#55 (L641) | claude-only | BD-140: the plan names no location for the status and KILL-SUB-05 records [U]. Default used: `docs/delivery/`, beside BD-012's ask records (BD-012.01's default). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#56 (L643) | claude-only | BD-141: the generator's input form is unstated (the plan says only "generated from the §29.6 tables") [U]. Default used (BD-141.01): parse the tables read-only from the… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#57 (L645) | claude-only | BD-141: Appendix K "is regenerated from the same tables". Default used (BD-141.02): the catalogue reports any difference from App. K, with the tables governing; regenera… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#58 (L648) | claude-only | BD-141: the plan does not say which component renders `robot-docs`, where the alias parser lives, the scan scope for "emitters", or the paths of the generated files [U].… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#59 (L652) | claude-only | BD-141: the status-document update at M1 (§0.2 item 7 is now met by `fchem --json`, no longer by `xtask journey`) is an inference [U]. Default used: stated in BD-141.14… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#60 (L654) | claude-only | BD-610: the scope tuple's encodings, the `--consequences` event syntax, the one-law fixture's law and the rule-7 recompute tolerance are [U]. Defaults used: plain string… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#61 (L658) | claude-only | BD-123: the plan gives no `schedule.toml` change, and no per-row computation, under the "series found" and "lab funded" branches. Default used (BD-123.02 and .04): neith… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#62 (L661) | claude-only | BD-185: the lag and broadening term forms are not fixed by the plan [U]. Default used (BD-185.01): each term vanishes at zero scan rate, and its uncertainty is a named i… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#63 (L663) | claude-only | BD-185: the locations of the card, the pre-run registration, the rate-refusal count and the KILL-GYM-04 record, and the run harness path, are [U]. Defaults used: the car… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#64 (L666) | claude-only | BD-185: no journey directory is named for BET-20 [U]. Default used (BD-185.04): `journey` = null with the fixture in `stage`. The plan names no PD id for KILL-GYM-04's a… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#65 (L668) | claude-only | BD-124: RISK-07 says to confirm the Estimated ceiling is stated "in every output", but no check over other beads' outputs is named. Default used (BD-124.05): this bead's… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#66 (L671) | claude-only | BD-126: the plan does not say where an ER-V consumer reads the lint's verdict before refusing `FCHEM-CLM-UNSTATED-UNCERTAINTY`. Default used (BD-126.03): the lint record… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#67 (L675) | claude-only | BD-193: the parent says only R∅/NULL-0 and NULL-1 exist at M1 (ADR-016.4). Default used (BD-193.03): the sealed record names the arms BD-155 will run, with NULL-2 and NU… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#68 (L677) | claude-only | BD-193: the plan names no PD id for the overlap-collapse and late-delivery arms, and no location for the design and disposition records or module for the unit builder [U… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#69 (L681) | claude-only | BD-300: the plan does not list which links are worker-evaluated [U]. Default used (BD-300.03): a link is worker-evaluated if and only if its producing stage calls the wo… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#70 (L684) | claude-only | BD-300: the boundary record's home is not named [U]. Default used (BD-300.02): a view in the trace's integration-test code, building each answer from the owning contract… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#71 (L688) | claude-only | BD-453: no OPEN item fixes the `SigmaSource`, `TransferCondition` and `CalibrationRegime` encodings, or how the model is made mandatory on an anchor or reference `Observ… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#72 (L691) | claude-only | BD-453: the bracket's form is not fixed (OPEN-ID-04) [U]. Default used (BD-453.03): the declared interval with the source of its bounds. The plan gives no rule for a σ_R… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#73 (L694) | claude-only | BD-559: the plan names no refusal code for pooling without a registered model [U]. Default used (BD-559.03): a typed `refused` outcome naming the missing registration, w… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#74 (L698) | claude-only | BD-559: the plan names no PD id or fixture for arm (c) [U]; the fixture name is local (BD-559.06). B5's anchor values in the fixture manifest stay [U] until curated (§34… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#75 (L700) | claude-only | BD-401: which second-order method the isomer fixture uses is open [U]. Default used (BD-401.06): a second-order test card the repository may hold under OPEN-OWN-13's def… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#76 (L702) | claude-only | BD-114: the size of the NS-05 polyol fixture is unstated [U]. Default used (BD-114.08): a few hundred candidates, matching the scenario's "hundreds of SMILES strings"; t… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#77 (L704) | claude-only | BD-560: the Palle 2023 per-ratio values are "available upon request" and are not in the plan [U]. Default used (BD-560.06): the `palle-2023` fixture encodes the series'… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#78 (L707) | claude-only | BD-560: no OPEN item fixes the census's `stage` value [U]. Default used (BD-560.08): the J0-network stage that lists the target in `journey.toml`, and where none does, t… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#79 (L710) | claude-only | BD-142: the gate-arm fixture names, the live-check commands and the manifest-generation invocation are [U]. Defaults used: named fixtures (BD-142.10, .14, .15); the owne… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#80 (L713) | claude-only | BD-143: the manifest and phase-review file names are [U]. Defaults used: a deterministic, versioned name citing BD-143 and the active branches, parsed by BD-003's checke… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#81 (L716) | claude-only | BD-143: the plan does not say what BD-143 does on the ordinary graph with no freeze. Default used (BD-143.04, BD-143.05): record that no freeze projection and no branch… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#82 (L719) | claude-only | BD-125: the plan names no PD id for the G-DATA-09 arms and no log of holdout reads [U]. Defaults used: fixture names `untyped-root`, `spread-as-uncertainty`, `unaudited-… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#83 (L723) | claude-only | BD-125: B5's anchor values, the seal record's consumer list (`J0-touch`, `J0-network`, BD-133's coupon) and the manifest, split and record paths are [U]. Defaults used:… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#84 (L727) | claude-only | BD-557: the raw-DMA trace's fixtures and path, and the Prony and DSC receipts it uses, are [U] (WP-36's workflows are BD-128's, a dependent). Default used (BD-557.07): a… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#85 (L731) | claude-only | BD-144: the parent lists CG0-06 (d) ("Prony/open-system labelling") but names no test for it; §48.3 L11519 puts Prony E_i ≥ 0, τ_i > 0 with the Prony fit (§36.2 L8038) a… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#86 (L734) | claude-only | BD-144: names the plan does not give are [U] with fail-closed defaults: the FH entry point (BD-144.08); the refusal for an unmeasured partition coefficient (a typed refu… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#87 (L738) | claude-only | BD-127: the plan names no `FCHEM-*` code for a family-limit or grammar `EmitRefusal`, and no `J0-touch` stage for the cards [U]. Defaults used: a typed `EmitRefusal` var… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#88 (L742) | claude-only | BD-556: the extension schema contents and the first supported schema pairs are [U]. Defaults used: each extension is an opaque, versioned payload with a schema id, diges… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#89 (L746) | claude-only | BD-149: `FCHEM-IO-*-UNSUPPORTED` is a §51.1 pattern with no minted §29.6 code [U]. Default (the parent's): refuse with the nearest registered format code, and record the… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#90 (L748) | claude-only | BD-128: the KK check's entry point, the TTS collapse metric and fixture (iv)'s `CompatibilityTolerance` are [U]. Defaults used: the fitter runs the §48.3 KK check on eve… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#91 (L752) | claude-only | BD-128: the J0-touch DSC stage name, the owners of the later §36 workflows and the module and test paths are [U]. Default used (BD-128.09): the `journey.toml` stage that… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#92 (L755) | claude-only | BD-454: the encodings of `PopulationScale`, `InterventionSpec` and `TargetCondition` are [U]. Default used (BD-454.01): each is a closed enum or record over the plan's l… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#93 (L758) | claude-only | BD-454: the card-selection entry point for FCHEM-ID-SOURCE-AMBIGUOUS and the meaning of "joint support" for FCHEM-ID-JOINT-SUPPORT are [U]. Defaults used: the `fchem-reg… | **Plan defect** | Plan defect → `D1P-004` (§29.6 L6414 now defines raising rules for `FCHEM-ID-SOURCE-AMBIGUOUS` and `FCHEM-ID-JOINT-SUPPORT`; `BD-454` defaults confirmed). |
| cc_e2 Q#94 (L762) | claude-only | BD-558: no PD ids exist for G-DATA-96 in App. K, and the vendor formats and the rescaling tolerance are [U]. Defaults (the parent's): one documented, licence-clean nativ… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#95 (L765) | claude-only | BD-145: G-RUNG-04's plants have no PD ID ([U] in the parent). Default used (BD-145.10): fixtures `enthalpy-imbalance` and `me-outside-hs` [U names]. Also [U]: the source… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#96 (L770) | claude-only | BD-146: INV-DUR-01's enforcement is "Type; xtask renderer grep" (§9.8 L2029), but no bead owns the grep. Default used (BD-146.03, crates fchem-durability and xtask): thi… | **Default confirmed** | Fail-closed default confirmed (`BD-146.03` adds `INV-DUR-01` renderer grep in `xtask`); add `crate:xtask` to `BD-146` container (`D1P-035`). |
| cc_e2 Q#97 (L775) | claude-only | BD-151: INV-DATA-11 names no refusal code for a lab observation missing its seal-bound `SpecimenRef`, `ProtocolId` or calibration reference. Default used (BD-151.05): th… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#98 (L779) | claude-only | BD-151: the plan names no code for an unsealed `ObservationRef` (one of the gate table's planted defects). Default used (BD-151.04): it refuses before K-OBS with the cod… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#99 (L782) | claude-only | BD-151: the e2e stage has no journey, and the mechanism that keeps the test-only fixture policy out of production builds, the module paths and the gate-record kind are [… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#100 (L786) | claude-only | BD-455: the inner enum variant names of the three fields are [U], as the parent records. Default used (BD-455.01, applied in BD-455.02 and BD-455.03): every §7.2 A3/A6/A… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#101 (L790) | claude-only | BD-455: the J-B-02 stage name for the observation ingest, the module and test paths, and the gate-record kind are [U]. Defaults used: the `journey.toml` stage that lists… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#102 (L793) | claude-only | BD-147: CG4-02's plant is "`PD-35` analog for durability [U]" in the parent. Default used (BD-147.14): the same omitted-state defect on the durability checkpoint, fixtur… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e2 Q#103 (L797) | claude-only | BD-504: no bead owns detection of KILL-WEDGE-05. Default used (BD-504.03 step 4): the emission guard writes a typed Sev-0 event naming KILL-WEDGE-05 to the log and fails… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |

### 2.5 `cc_e3` — `ROUND_D1b_cc_e3.md` (Lane 3 (plan beads); 12 questions)

| Ref | Family | Question & Default in Force | Verdict | Verification / Fix |
|---|---|---|---|---|
| cc_e3 Q#1 (L130) | claude-only | **Q-A-01 (BD-153.06; Low).** CG0-02's honest control is "Robertson at rtol 1e-8" (§48.3), but `fchem-rung-network` has no ODE integrator; its kMC conserves A·c exactly i… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e3 Q#2 (L134) | claude-only | **Q-A-02 (BD-152.10, BD-153; Low).** The J-A-02 and J-B-05 journey directory names are not given by the plan (it gives `data/journeys/j-a-*` and `j-b-*`). Default used:… | **Plan defect** | Plan defect → `D1P-031` (§37.2 tree now names `j-a-02/`, `j-a-03/`, `j-a-05/`, `j-b-04/`, `j-b-05/`; `BD-152.10`/`BD-153` defaults match). |
| cc_e3 Q#3 (L138) | claude-only | **Q-A-03 (BD-459.01; Low).** BD-459's Scope names two `EndpointValidation` fields `risk_contract: RiskContractRef` and `policy_version: PermissionPolicyFingerprint`, whi… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e3 Q#4 (L142) | claude-only | **Q-A-04 (BD-501.07, BD-156.02–.04; Low).** `lab.sheet` and the `predict.*` verbs are CLI verbs, but the parents carry no `crate:fchem-cli` label. Default used: BD-501.0… | **Default confirmed** | Fail-closed default confirmed; add `crate:fchem-cli` to `BD-501` and `BD-156` containers (`D1P-035`). |
| cc_e3 Q#5 (L146) | claude-only | **Q-A-05 (BD-500.02, BD-500.03; Low).** BD-500 names its selection types `FdrControlledSelection` / `FwerControlledSelection` in Scope and Tests but `FdrSelection` / `Fw… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e3 Q#6 (L151) | claude-only | **Q-A-06 (BD-159.03; Low).** INV-CLM-16 says an open AN freezes promotion in its family, but the plan names no refusal code for a promotion attempted while an AN is open… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e3 Q#7 (L154) | claude-only | **Q-A-07 (BD-160.07; Low).** BD-160 registers G-GYM-07 as `GateId::GGym07` in `fchem-vv` but carries only the `crate:fchem-gym` label. Default used: BD-160.07 carries `c… | **Default confirmed** | Fail-closed default confirmed; add `crate:fchem-vv` to `BD-160` container (`D1P-035`). |
| cc_e3 Q#8 (L157) | claude-only | **Q-A-08 (BD-503.06; Low).** BD-503 registers G-GYM-81 as `GateId::GGym81` in `fchem-vv` but carries only the `crate:fchem-gym` label. Default used, as Q-A-07: BD-503.06… | **Default confirmed** | Fail-closed default confirmed; add `crate:fchem-vv` to `BD-503` container (`D1P-035`). |
| cc_e3 Q#9 (L160) | claude-only | **Q-B-01 (BD-168.10; Low).** OPEN-GYM-07 is resolved by "Benchmark" at M2 (§53.1 L12661) with no metric or threshold. Default used: the benchmark records latency, bytes… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e3 Q#10 (L163) | claude-only | **Q-C-01 (BD-174.03, .04, .08; Low).** The plan gives PD ids for none of G-RUNG-15's planted rows except PD-550 (eligibility). The missing-receipt, band-gating and OPEN-… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e3 Q#11 (L166) | claude-only | **Q-C-02 (BD-175.02–.05; Low).** §54.9 and §18 give no dated continuation decision per SRM lane, though the Done-when requires "a dated continuation decision". Default u… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_e3 Q#12 (L170) | claude-only | **Q-C-03 (BD-187.06; Medium).** NS-08's chemical-part code vs BD-187's Done-when (see P-C-01). Default used: the Done-when governs; the NS-08 arm expects `FCHEM-DUR-CHEM… | **Plan defect** | Plan defect → `D1P-032` (§5 L799 & L913 updated to `FCHEM-DUR-CHEMICAL-SET`; `BD-187.06` expects `FCHEM-DUR-CHEMICAL-SET`). |

### 2.6 `cc_f1` — `ROUND_D1f_cc_f1.md` (Forward epics `FW-01`–`FW-23`; 47 questions)

| Ref | Family | Question & Default in Force | Verdict | Verification / Fix |
|---|---|---|---|---|
| cc_f1 Q#1 (L609) | claude-only | `Cross-cutting` **Do the three skipped §56.6 rows (37, 48, 49) get forward epics, and under which ids?** Default used: none exist in this round; no FW-01 to FW-23 child depends on them,… | **Overturned** | Overturned (`D1_LEAD_RULINGS.md` L84–L86; `D1P-037`): the three skipped §56.6 rows are now minted and decomposed as `FW-47` (row 37), `FW-48` (row 48), and `FW-49` (row 49). Fix: update `FW-07.03` (`fc-fw-07-qc1z.3`) and any `FW-01..23` children referencing them as unminted to cite `FW-47`/`FW-48`/`FW-49` by ID. |
| cc_f1 Q#2 (L611) | claude-only | `Cross-cutting` **Should a citing close-out get an edge to a later epic's close-out once that epic is decomposed?** Default used: no edge; the close-out lists the item "cited when FW-MM… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#3 (L616) | claude-only | `FW-01` **`ForceFieldRef` type versus its identity gate.** §17.1 sketches `ForceFieldRef` with `variant_id`, and FW-01's parity arm runs "at one `ForceFieldRef.variant_id`", whi… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#4 (L619) | claude-only | `FW-01` **NVT/NPT verification runs before FW-36's ensemble records.** Default used: CG2-04 and CG2-05 (FW-01.08) run as code-path checks and are never PASS until FW-36's CG2-61… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#5 (L624) | claude-only | `FW-02` **Which record closes G-RUNG-05 for FW-02's opening?** FW-01.14 closes on the pre-S17 G-RUNG-05 members while FW-36 owns the new ones (notes_FW-01.md). Default used: FW-… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#6 (L627) | claude-only | `FW-02` **The W1 narrow single-run exception is a DERIVATION (§17.4).** "One 5 ns W1 CED replica might fit one run at the 8-core target" is unmeasured. Default used: FW-02.01 re… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#7 (L633) | claude-only | `FW-03` **G-ID-07's SD-tag arm when `fchem-io` is unopened.** BD-149 may close on a D-009 deferral, which leaves no SDF reader, while G-ID-07 is due at M3 and names `fchem-io`.… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#8 (L636) | claude-only | `FW-03` **PROT-PERM-01's journey stage.** No journey names PROT-PERM-01 (PROT-COMF-60, FW-38, is the only named `diffusion_cell` consumer). Default used: FW-03's end-to-end test… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#9 (L642) | claude-only | `FW-04` **J-A-04's mechanism cards.** The plan never says that J-A-04's discrimination needs new mechanism cards. J-B's cards come through BD-147 and BD-506, but no bead writes… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#10 (L649) | claude-only | `FW-05` **"As a regression" cadence.** The plan does not say whether the regression runs on every merge or only as the envelope run. Default used: one seeded draw per arm runs o… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#11 (L656) | claude-only | `FW-06` **Is KILL-WEDGE-07 scoped per library?** The trigger reads "frankentorch or frankenjax fails". §54.0 rule 7 scopes consequences to what was tested. Default used: FW-06.0… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#12 (L659) | claude-only | `FW-06` **What makes a G-GYM-09 positive-arm receipt "current"?** The plan gives no validity window. Default used: FW-06.07 counts a receipt as current only if it ran under the… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#13 (L662) | claude-only | `FW-06` **Which unmeasured status fits KILL-CLM-02 with no approved witness?** Default used: FW-06.08 records `UNMEASURED-KILLED` with `OperationallyBlocked` when no witness was… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#14 (L665) | claude-only | `FW-06` **Which property families does G-CLM-01 score, and from which measured series?** Default used: FW-06.01 lists the eligible families and their pair sources; a family with… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#15 (L671) | claude-only | `FW-07` **May SRM-MLIP enter after KILL-WEDGE-07 fires?** The fallback is "ML surrogates and MLIPs stay off the critical path"; the lanes are already off it. Default used: FW-07… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#16 (L674) | claude-only | `FW-07` **Is GF-72 owed when SRM-PF's consumer is claimed but SRM-PF does not graduate?** G-RUNG-51 says "due when a phase claims that provider"; the Closes-on cell says "if SRM… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#17 (L677) | claude-only | `FW-07` **Who owns the SR3 and ADR-063 module halves of G-WEDGE-04 row 5?** Default used: FW-07 records the SRM lanes only; the SR3 lane (FW-01/FW-02) and the modules (FW-37 and… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#18 (L682) | claude-only | `FW-08` **Does an OPEN-OWN-06 ruling that names a qualified `BlindedArchive` partner and no lab start MVC-2?** §34.5 asks "Prospective lab batch or qualified `BlindedArchive` pa… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#19 (L686) | claude-only | `FW-08` **Do MVC-2's sealed predictions count toward BET-23?** BET-23 asks for ≥ 10 sealed-then-scored predictions in one family by month 24. Default used: FW-08.08 counts MVC-2… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#20 (L691) | claude-only | `FW-09` **Does FW-09.05 wait for KILL-CLM-02 at month 18?** FW-09 is "M3, before acquisition or archive access", and KILL-CLM-02's fallback makes ER-V unreachable in-plan. Defau… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#21 (L694) | claude-only | `FW-09` **Which unmeasured status fits a regime with no cohort source?** Default used: `UNMEASURED-KILLED` with `Unavailable` (no source), or with `Underpowered` (too few indepe… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#22 (L699) | claude-only | `FW-10` **Does FW-10.01 wait for FW-09's close-out or only FW-09.05?** Default used: FW-09.06 (FW-09's exit), which also carries KILL-CLM-02 (FW-06.08) to row 4. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#23 (L701) | claude-only | `FW-10` **Is G-CLM-71's M4 arm FW-10's or FW-41's?** G-CLM-05's §6.9 row includes the `OptimizerSelected` refusal ("G-CLM-71's M4 arm"), while FW-41 closes on "G-CLM-71 and G-CL… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#24 (L707) | claude-only | `FW-11` **Should the unmeasured arms carry a hard edge to FW-08's close-out?** `UNMEASURED-KILLED` at month 24 needs MVC-2's status, but a measured decision should fire "when da… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#25 (L710) | claude-only | `FW-11` **What portfolio action does a fired KILL-WEDGE-13 or KILL-RUNG-08 record?** No decision policy is registered. Default used: `Stop` on a fired kill and `Continue` otherw… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#26 (L712) | claude-only | `FW-11` **Is a mix of measured failures and no-evidence families a measured kill?** Default used: `UNMEASURED-KILLED` (FW-11.06), so a missing measurement is never a measured mi… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#27 (L717) | claude-only | `FW-12` **Is OPEN-WEDGE-09 FW-12's to rule on, given its deadline is the M4 review (month 24)?** Default used: FW-12.07 is an owner-ruling child that records the ADR from the M4… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#28 (L720) | claude-only | `FW-12` **Should FW-12.01 depend on FW-08.08 (MVC-2 sealed) instead of FW-08.01?** The series run on MVC-2's coupons, but a checkpoint forecast must be sealed while the series r… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#29 (L726) | claude-only | `FW-13` **Should FW-13.05 (the final archive) wait for FW-12's close-out?** The archive covers "final journey receipts" at month 36, including J-A-05's, but the plan states no e… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#30 (L729) | claude-only | `FW-13` **Is a second look ever allowed?** §9.6 says a sequential path "needs its own approved CR-07 test and receipt", and none is registered. Default used: FW-13.03 runs the f… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#31 (L734) | claude-only | `FW-14` **FW-14.01 depends on the FW-12 epic, not its close-out child.** G-WEDGE-05 is FW-12's Closes-on, and FW-12 had no children when FW-14 was applied. Default used: the epi… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#32 (L737) | claude-only | `FW-14` **Can FW-14 close on the default before any package work?** Default used: yes, when no pair opens. The children quantify over open pairs and record "not opened" otherwis… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#33 (L743) | claude-only | `FW-15` **Who chooses physical actions before calibration?** §26.5 says the agent chooses among the proposals and that the gap ladder is the default policy. Default used: the de… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#34 (L746) | claude-only | `FW-15` **No edge to FW-08 (MVC-2).** Either MVC-1 or MVC-2 suffices. Default used: FW-15.04 checks for an available campaign as an opening precondition instead of depending on… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#35 (L751) | claude-only | `FW-16` **Does OPEN-RUNG-50's default ruling permit the local fallback?** The default reads "no coupled-transport claim"; the row reads "else a 1-D local fallback". Default used… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#36 (L754) | claude-only | `FW-16` **Is the kernel built when the upstream route is taken?** Default used: yes. FW-16.03's kernel is the fixture reference for G-RUNG-51's arm on either route. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#37 (L759) | claude-only | `FW-17` **Do both routes run when both open?** Default used: yes. The worker route and the surrogate route are independent providers, FW-17.05 admits each one that passes, and B… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#38 (L765) | claude-only | `FW-18` **Is G-DUR-50's arm (c) (sealed reversible repartition) a measured arm?** §56.6 names only the exposure-and-dry and oil-wipe arms, while §9.8 says "measured-card arms M3… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#39 (L768) | claude-only | `FW-18` **Which refusal fires for a measured residual?** INV-DUR-61 gives `FCHEM-DUR-SURFACE-MASS-UNCLOSED` for an unbooked surface removal, and arm (d) gives `FCHEM-DUR-TRANSIT… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#40 (L775) | claude-only | `FW-19` **Does GF-76 on the profiled path declare the fixed-domain form?** GF-76 is defined at a fixed thickness, while §20A.5 requires each drying run to declare §16.4's kinema… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#41 (L779) | claude-only | `FW-19` **Which MMS orders and levels apply to the coupled-source rows?** CG1-01 states its gate as \|p_obs − p_th\| ≤ 0.2 on ≥ 4 levels, with PD-03's values for its own fixture… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#42 (L785) | claude-only | `FW-20` **Is KILL-RUNG-41 recorded if the row never opens?** The epic's rule is that nothing starts before the Opens-on condition holds, while §51.0 fires a deadline kill that h… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#43 (L792) | claude-only | `FW-21` **When does a capped lane free its slot?** It could be when its acceptance record exists mid-tranche, or only at its tranche-end continuation decision. Default used: onl… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#44 (L794) | claude-only | `FW-21` **Can FW-21 close while G-IO-40 (A07 `CAP-QUEUED`) or G-GYM-511 (X05 not opened) is pending?** Default used: no. The close-out lists each item as pending with its owner… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#45 (L796) | claude-only | `FW-21` **Where does lane state live?** It could go in BD-310's `docs/delivery/lanes-28a.md` or in a separate FW-21 record. Default used: a separate append-only FW-21 record tha… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#46 (L801) | claude-only | `FW-22` **Is the eligible-cluster floor per endpoint set by the joint allocation?** Under §20A.6's rule the floor is 6 at k = 3 and 7 at k = 6, not G-RUNG-140's "≥ 5". Default u… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f1 Q#47 (L807) | claude-only | `FW-23` **Does arm (r) depend on FW-22.02 when its family is J-B on clusters that are not shared?** Default used: the edge stays. The FW-22.02 run (the sealed chain) is an input… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |

### 2.7 `cc_f2` — `ROUND_D1f_cc_f2.md` (Forward epics `FW-24`, `FW-26`–`FW-32`, `FW-35`; 24 questions)

| Ref | Family | Question & Default in Force | Verdict | Verification / Fix |
|---|---|---|---|---|
| cc_f2 Q#1 (L76) | claude-only | `FW-24` FW-24-Q1: Does A10's entry gate "G-GYM-40 recorded" mean arm (r)'s M3 record? Default used: yes (FW-23), since arm (p) closes only at the M4 exit together with A10's syn… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#2 (L78) | claude-only | `FW-24` FW-24-Q2: BET-47 and BET-44 under the OPEN-OWN-43 and OPEN-OWN-42 defaults: no declared prices means no loss comparison, and no authorized request means no confirmed pro… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#3 (L100) | claude-only | `FW-26` FW-26-Q1: Which external oracle stack runs G-CLM-90 (OpenFF Evaluator alone, or through AiiDA)? Default used: OpenFF Evaluator recorded through AiiDA if both licences an… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#4 (L103) | claude-only | `FW-26` FW-26-Q2: What is the "decision output" of a density / enthalpy-of-vaporization workflow? Default used: per observable and state, inside or outside a band frozen in the… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#5 (L120) | claude-only | `FW-27` FW-27-Q1: May the card-only held-out prediction decide KILL-DUR-60 when the worker is unadmitted (the coupled live arm `Unavailable`)? Default used: yes; the kill's crit… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#6 (L123) | claude-only | `FW-27` FW-27-Q2: Where does the structural-relaxation card fitter live? Default used: the `fchem-protocol` analysis workflows (WP-36's card generation), `fchem-laws` only consu… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#7 (L145) | claude-only | `FW-28` FW-28-Q1: Is a `first-order-in-window` refusal (§36.1: a PCM melt or soft-segment crystallization band in the shift window) also routed to the multiphase fit? Default us… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#8 (L148) | claude-only | `FW-28` FW-28-Q2: How is "the best in-family single-temperature card" (KILL-RUNG-62's R∅) chosen? Default used in FW-28.08: the in-family card with the lowest error on the non-h… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#9 (L151) | claude-only | `FW-28` FW-28-Q3: How is the stage-1 hull taken when the measured isotherms span fewer than three axes (one RH, one composition)? Default used in FW-28.04: the hull lives in the… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#10 (L179) | claude-only | `FW-29` FW-29-Q1: PROT-DSC-60 needs "at least two size fractions", but a held-out fraction then leaves one to fit, which cannot fit a size law that "is a fitted, testable proper… | **Plan defect** | Plan defect → `D1P-059` (`PROT-DSC-60` §23.3 L4883 updated from `≥ 2` to `≥ 3` capsule size fractions so ≥ 2 remain to fit after holding one out; `FW-29.01/.04` default stands). |
| cc_f2 Q#11 (L182) | claude-only | `FW-29` FW-29-Q2: Does the S17 extension need both the synthetic M3 arm and the two-mass measured demonstration to survive KILL-RUNG-61? Default used in FW-29.11: both; a missin… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#12 (L184) | claude-only | `FW-29` FW-29-Q3: What statistic decides OPEN-RUNG-60? Default used in FW-29.08: the cycle-to-cycle rank correlation of per-capsule induction times, with threshold, sample size… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#13 (L186) | claude-only | `FW-29` FW-29-Q4: Does FW-29 run G-RUNG-06's admission of `as_made_intact_fraction` against the new observation? Default used in FW-29.09: no; it supplies and records the observ… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#14 (L213) | claude-only | `FW-30` FW-30-Q1: First fracture law (Gent–Schultz or cohesive zone). Default used: Gent–Schultz, cohesive zone behind a declared variant id (FW-30.01). | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#15 (L215) | claude-only | `FW-30` FW-30-Q2: Source of the PROT-TACK-60 panel. Default used: §35 lab kit on MVC-2 coupons if OPEN-OWN-06 funds it, else an owner-approved partner panel; absent data → KILL-… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#16 (L217) | claude-only | `FW-30` FW-30-Q3: Does a failed synthetic arm at the M3 cut shelve the lane early? Default used: yes, as `UNMEASURED-KILLED`, status `OperationallyBlocked`, with KILL-RUNG-60 ke… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#17 (L238) | claude-only | `FW-31` FW-31-Q1: When the dry lane is shelved by KILL-RUNG-60, may the wet branch still run its solid contribution? Default used: no; the branch is not entered and KILL-RUNG-49… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#18 (L241) | claude-only | `FW-31` FW-31-Q2: The metric for BET-491's "edge over the dry lane". Default used: the sealed tolerance-hit-rate difference on identical held-out rows, with its interval (FW-31.… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#19 (L243) | claude-only | `FW-31` FW-31-Q3: Source of the wet panel. Default used: §35 lab kit on MVC-2 coupons if OPEN-OWN-06 funds it, else an owner-approved partner; absent data → `UNMEASURED-KILLED`… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#20 (L269) | claude-only | `FW-32` FW-32-Q1: Which reactive-transport solves are worker-backed (host-dependent)? Default used: any solve using the fs-thermal diffusion operator or fs-material moisture law… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#21 (L272) | claude-only | `FW-32` FW-32-Q2: The evidence rule for enabling a `Crosslinking` channel. Default used: a measured sol-fraction fall, or a modulus or gel-content rise, beyond the declared meas… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#22 (L275) | claude-only | `FW-32` FW-32-Q3: The held-out service-like condition. Default used: 23 °C in air at the thicker film, at the longest control timepoint, sealed before any holdout opens (FW-32.0… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#23 (L302) | claude-only | `FW-35` FW-35-Q1: May the surface module re-open for arm (c) at M3 if BD-403 closed on its shelved form? Default used: no card is calibrated while any of BD-403's arms (a), (b),… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f2 Q#24 (L305) | claude-only | `FW-35` FW-35-Q2: Source of the rub and wipe series. Default used: §35 lab kit on MVC-2 coupons if OPEN-OWN-06 funds MVC-2 (FW-08), else an owner-approved partner series; with n… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |

### 2.8 `cc_f3` — `ROUND_D1f_cc_f3.md` (Forward epics `FW-25`, `FW-33`–`FW-34`, `FW-36`–`FW-49`; 41 questions)

| Ref | Family | Question & Default in Force | Verdict | Verification / Fix |
|---|---|---|---|---|
| cc_f3 Q#1 (L217) | claude-only | `FW-25` FW-25-Q1: G-CLM-40's preregistered effect and power, G-GYM-44's false-transfer bound and the longitudinal arm's effect are not given. Default: each frozen in its pre-ana… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#2 (L219) | claude-only | `FW-25` FW-25-Q2: the qualification criteria for franken_threed's renderer path (FD-35 says "a qualified renderer path for the named view" only). Default: franken_threed stays n… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#3 (L221) | claude-only | `FW-25` FW-25-Q3: the longitudinal sequence's length and order and the §54.16 slot date. Default: one episode of each of the ten kinds, order fixed and sealed by the custodian;… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#4 (L225) | claude-only | `FW-33` FW-33-Q1: G-GYM-494's sealed margin, fraction of worlds and false-discovery bound are not given. Default in FW-33.06: frozen in the pre-analysis plan before release; uns… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#5 (L227) | claude-only | `FW-33` FW-33-Q2: the declared number of candidates per signature and the signature's fields. Default in FW-33.02: frozen in the workbench's sealed configuration; the AN record'… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#6 (L231) | claude-only | `FW-34` FW-34-Q1: G-RUNG-495's powered effect, its power and the field-observable tolerances are not given. Default: frozen in the sealed analysis before outcomes open; unset =… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#7 (L233) | claude-only | `FW-34` FW-34-Q2: the controller's state-update form (the filter). Default in FW-34.05: a declared sequential Bayesian update named in the controller's identity. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#8 (L235) | claude-only | `FW-34` FW-34-Q3: fs-bo's admission through the worker (FD-12, R002 probe) by M5. Default in FW-34.06: if not admitted, the BO baseline is `Unavailable` and the comparison is un… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#9 (L239) | claude-only | `FW-36` FW-36-Q1: The reserve fraction and bracketing ratio of G-RUNG-64's SR3 arm are not stated. Default used in FW-36.08: both declared in the run identity before the runs; a… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#10 (L241) | claude-only | `FW-36` FW-36-Q2: CG3-61's distribution arm ("loop-order and strand-length distributions and residual stress over ≥ 3 build histories") gives no pass band. Default used in FW-36… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#11 (L246) | claude-only | `FW-37` FW-37-Q1: G-RUNG-66's free-energy "declared tolerance" and the committor pass criterion are not given. Default used in FW-37.06 and FW-37.08: frozen in the fixture recor… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#12 (L248) | claude-only | `FW-37` FW-37-Q2: the cheaper null for a computed `activation_free_energy` provider at G-RUNG-06. Default used in FW-37.09: measured rates only (the shelved form), which the pro… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#13 (L252) | claude-only | `FW-38` FW-38-Q1: `R_et_max` and TASK-J-A-60-01's declared T, RH and compression are not given. Default used in FW-38.02: declared in the task file before any scoring, never fit… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#14 (L254) | claude-only | `FW-38` FW-38-Q2: G-GYM-60's virtual tolerance ("beyond the declared tolerance", KILL-GYM-150) is not given. Default used in FW-38.10: frozen before the held-out data open; unse… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#15 (L256) | claude-only | `FW-38` FW-38-Q3: G-GYM-62 (a)'s nominal level and replicate count are not given. Default used in FW-38.08: registered before the run as a CGR-80 operating-characteristic envelo… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#16 (L258) | claude-only | `FW-38` FW-38-Q4: what admits "the fs-porous vapour path"? Default used in FW-38.10: an admitted fs-porous worker request for vapour flux on `diffusion_cell` (building on FW-03.… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#17 (L262) | claude-only | `FW-39` FW-39-Q1: Does registering a bound family need an owner-approved ADR (INV-CLM-71's policy-amendment rule), or is OPEN-CLM-70's evidence decider enough? Default used: evi… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#18 (L267) | claude-only | `FW-40` FW-40-Q1: Which J-A and J-B journeys emit decision-facing recommendations at M3? Default used (FW-40.01): every journey whose receipt carries one (for example J-B-04's w… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#19 (L269) | claude-only | `FW-40` FW-40-Q2: Who declares each set? Default used: the journey owner, every parameter labelled `AssumedAmbiguity`. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#20 (L272) | claude-only | `FW-41` FW-41-Q1: Which pipelines need a policy-v1 amendment at M4? Default used (FW-41.04): none is assumed; the list comes from the intended uses the M4 attempts declare, and… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#21 (L277) | claude-only | `FW-42` FW-42-Q1: What does "the M3 row of `fchem-gym` open" mean? Default used (FW-42.01): §56.6's M3 rows are open once BD-180 closed and `xtask check-schedule` accepts `fchem… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#22 (L279) | claude-only | `FW-42` FW-42-Q2: Which crate owns the package schema? Default used: `fchem-gym`, G-GYM-102's first owner. | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#23 (L282) | claude-only | `FW-43` FW-43-Q1: What is "the smooth reduced-process → thermal/contact operator" for SRP (which stages)? Default used (FW-43.07): the SRP stages with green primal records, irre… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#24 (L284) | claude-only | `FW-43` FW-43-Q2: Which decision does SRP's fixed-budget arm choose? Default used (FW-43.08): one decision declared in the sealed pre-analysis record; without one the arm is `Pe… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#25 (L288) | claude-only | `FW-44` FW-44-Q1: When does incremental requalification recompute rather than withdraw a dependent claim? Default used (FW-44.06): withdraw unless a recompute path is registered… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#26 (L291) | claude-only | `FW-44` FW-44-Q2: Which bead owns `RightsRecord` and its purpose checks (§33.7)? FW-44.07 names §33.7 and ADR-093 only; default: the Stockroom rights bead, to be cited by id in… | **Default confirmed** | Default confirmed with exact ID resolved: `BD-550` (`fc-bd-550-i6r`) owns `RightsRecord` and §33.7 purpose checks; cite `BD-550` by ID in `FW-44.07` (`D1P-063`). |
| cc_f3 Q#27 (L295) | claude-only | `FW-45` FW-45-Q1: Which G-DUR-50 record opens G-GYM-530's entry: BD-354's M2 record, or FW-18's measured-card arms (M3)? Default used (FW-45.01, .06): BD-354's record opens the… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#28 (L298) | claude-only | `FW-45` FW-45-Q2: Do the M4 flagship arms need physical J-B and J-A data, and from which source? Default used (FW-45.06, .10): yes, from J-B's measured extraction records (FW-18… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#29 (L301) | claude-only | `FW-45` FW-45-Q3: With a passing synthetic arm and an unrun flagship arm at the M4 exit, is the kill's cost-per-bit or net-gain criterion "unmeasured"? Default used (FW-45.11):… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#30 (L306) | claude-only | `FW-46` FW-46-Q1: Does G-GYM-102's sensitivity arm (FW-43.09) gate FW-46, or only its level-2 arm (FW-42.05)? Default used (FW-46.01): the level-2 arm, since §37.6 links the con… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#31 (L309) | claude-only | `FW-46` FW-46-Q2: What makes a contributor "independent"? Default used (FW-46.07): a §47.7 principal with no read access to internal lab stores, restricted `evidence/` payloads… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#32 (L311) | claude-only | `FW-46` FW-46-Q3: Does G-GYM-532's M4 "measured recovery-cost reduction" need the recovery executed? Default used (FW-46.06): yes; without execution by month 24 the arm is `Awai… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#33 (L314) | claude-only | `FW-46` FW-46-Q4: Which flagship decisions serve G-GYM-532's and G-GYM-533's M4 arms? Default used (FW-46.06, FW-46.12): the first decision set of the required shape on the M4 r… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#34 (L319) | claude-only | `FW-47` FW-47-Q1: Into which exit record do the SRM-QM arms feed, since the row is dated "At SRM-QM entry" rather than by phase? Default used (FW-47.05): the first exit after FW… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#35 (L322) | claude-only | `FW-47` FW-47-Q2: Which refusal covers a `ReferenceFragmentBarrierDescriptor` missing one of its declared fields (§18.1)? Default used (FW-47.02): `FCHEM-RUNG-BARRIER-STATE-MISM… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#36 (L324) | claude-only | `FW-47` FW-47-Q3: Do the timing receipts for G-RUNG-64's SRM-QM arm need a BD-606-qualified host? The plan says "Test; timing receipts" only. Default used (FW-47.03): each recei… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#37 (L328) | claude-only | `FW-48` FW-48-Q1: Is an expired campaign approval refused `FCHEM-SUB-CAMPAIGN-UNAPPROVED` or `FCHEM-SUB-CAMPAIGN-BUDGET`? Default used (FW-48.05): `-UNAPPROVED`, since an expire… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#38 (L330) | claude-only | `FW-48` FW-48-Q2: Does G-SUB-102's scaled-down battery campaign need its own owner approval and ADR? Default used (FW-48.06): a test-scoped approval record marked as a battery f… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#39 (L332) | claude-only | `FW-48` FW-48-Q3: How is a campaign attempt started outside the DSR and rch runners (§46.8 "never a second compute path") detected? Default used (FW-48.05): each attempt record… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#40 (L337) | claude-only | `FW-49` FW-49-Q1: Does the "Every phase" row continue past M6 ("beyond the plan" appears only in FW-14's row)? Default used (FW-49.06): the epic closes after the last exit the p… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |
| cc_f3 Q#41 (L340) | claude-only | `FW-49` FW-49-Q2: Is "owner reviews" the §54.0 rule 5 phase review, or a separate owner meeting? Default used (FW-49.05): the phase review at each exit, which carries the OPEN-O… | **Default confirmed** | Fail-closed default verified against plan; no epistemic loosening or contradiction. |

---

## 3. Combined Projection (Verified Before Integration)

All **97** exact-string plan edits above (90 entry edits + 7 §56.1 / Appendix K bookkeeping edits) were applied together to a scratch copy of the live `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (over `ad30c71` + `R2_PROPOSALS_FIX_cod_f1.md`, 17,221 → 17,249 lines) with every `Current` string matching **exactly once**, and all three plan checkers ran cleanly on the projected copy:

1. `python3 -I planning/tools/check_beads_dag.py <projected>`: **exit 0 — `ALL OK`**
   - `beads 258 edges 693 badcols []` (`689 + 4 = 693`)
   - `duplicate ids [] | duplicate deps in a row [] | unknown or not-earlier deps []`
   - `kahn visited 258 of 258 (cycle-free)`
   - Longest chains unchanged: **`7, 27, 42 and 52`** (`BD-016`: 7, `BD-075`: 27, `BD-142`: 42, `BD-180`: 52)
   - `§55.1 WPs 41 | draws-on mismatches: none` | `largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']`
   - All 75 branch projections and all R2/R3/R5/R7 negative controls pass.
2. `python3 -I planning/tools/check_plan_ids.py <projected>`: **exit 0**
   - `defined=1868` (`1853 + 15` minted IDs) | `dup_in_K=0` | `undefined=21` (exact baseline provenance false positives)
   - `beads=258 edges=693 unknown_deps=[] | cycles=0 [] | topo_order_violations=0 []`
3. `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md <projected> planning/reviews`: **exit 0**
   - `entries=99 | owner logs not yet written: [] | no disposition in owner log (0): [] | no R3X citation in plan (0): []`

### Four `br dep add` Commands (Phase B)

```bash
br dep add fc-bd-064-qy5 fc-bd-059-14t   # D1P-020: BD-064 -> BD-059 (WP-31 -> WP-28)
br dep add fc-bd-074-sfc fc-bd-064-qy5   # D1P-021: BD-074 -> BD-064 (WP-39 -> WP-31)
br dep add fc-bd-071-05q fc-bd-017-npz   # D1P-022: BD-071 -> BD-017 (WP-37 -> WP-27)
br dep add fc-bd-106-st4 fc-bd-102-x36   # D1P-024: BD-106 -> BD-102 (WP-22 -> WP-22)
```

### Newly Minted IDs (15 total; provenance `beads D1`)

- **Planted defects (`PD-620`…`PD-633`, 14 IDs; App. K PD `205 → 219`):** `PD-620` (`G-CLM-01`), `PD-621` (`G-RUNG-08`), `PD-622` (`G-RUNG-50` coupled transport), `PD-623` (`G-RUNG-42`), `PD-624` (`GF-57` / `G-PROT-50`), `PD-625` (`G-DUR-50` arm (b)), `PD-626` (`G-RUNG-62`), `PD-627` (`G-RUNG-492`), `PD-628` (`G-DUR-493`), `PD-629` (`G-DUR-61` arm (c)), `PD-630` (`G-GYM-494`), `PD-631` (`G-GYM-102` level 2), `PD-632` (`G-GYM-102` sensitivity), `PD-633` (`G-GYM-103`).
- **Canonical refusal code (1 ID; §29.6 register `163 → 164`, total canonical `243 → 244`; App. K FCHEM `281 → 282`):** `FCHEM-SUB-CHECKPOINT-MISMATCH` (§29.6 SUB row, §46.8 `ResumableStudy`, `FW-48`).
- **Appendix K Total IDs:** `1,556 → 1,571`.

---

## 4. Merges, Source Accounting Audit, and Summary Tables

### 4.1 Source Accounting Verification (100% Coverage)

| Source File | Proposal Bullets | Question Bullets | Proposal Mapping |
|---|---:|---:|---|
| `ROUND_D1_cc_d1.md` (`cc_d1`) | 6 | 11 | D1P-008, D1P-011, D1P-012 |
| `ROUND_D1_cc_d2.md` (`cc_d2`) | 7 | 12 | D1P-013, D1P-014, D1P-015, D1P-016, D1P-017, D1P-018, D1P-019 |
| `ROUND_D1b_cc_e1.md` (`cc_e1`) | 42 | 111 | D1P-008, D1P-009, D1P-010, D1P-012, D1P-020, D1P-021, D1P-022, D1P-023, D1P-035, D1P-036, D1P-065 |
| `ROUND_D1b_cc_e2.md` (`cc_e2`) | 39 | 103 | D1P-008, D1P-024, D1P-025, D1P-026, D1P-027, D1P-028, D1P-029, D1P-030, D1P-031 |
| `ROUND_D1b_cc_e3.md` (`cc_e3`) | 7 | 12 | D1P-030, D1P-032, D1P-035, D1P-036 |
| `ROUND_D1f_cc_f1.md` (`cc_f1`) | 111 | 47 | D1P-006, D1P-007, D1P-037, D1P-038, D1P-039, D1P-040, D1P-041, D1P-042, D1P-043, D1P-044, D1P-045, D1P-046, D1P-047, D1P-048, D1P-049, D1P-050, D1P-051, D1P-052, D1P-053, D1P-054, D1P-055, D1P-056, D1P-057 |
| `ROUND_D1f_cc_f2.md` (`cc_f2`) | 24 | 24 | D1P-007, D1P-039, D1P-058, D1P-059, D1P-060 |
| `ROUND_D1f_cc_f3.md` (`cc_f3`) | 36 | 41 | D1P-039, D1P-061, D1P-062, D1P-063, D1P-064, D1P-065 |
| `D1_LEAD_RULINGS.md` + `COVERAGE_CLOSURE.md` | 6 | 0 | D1P-001, D1P-002, D1P-003, D1P-004, D1P-005, D1P-006 |
| **Total** | **278** (272 log + 6 lead) | **361** | **All 65 entries (`D1P-001`…`D1P-065`), 0 unmapped** |

*Note:* Two entries (`D1P-033`, `D1P-034`) originate solely from upgraded Questions (`cc_e2` Q#33, Q#36), and four entries (`D1P-004`, `D1P-012`, `D1P-031`, `D1P-032`, `D1P-035`, `D1P-059`) also absorb upgraded/linked Questions (`cc_d1` Q-1, `cc_e1` Q#93, `cc_e2` Q#93/Q#96, `cc_e3` Q-A-02/04/07/08/Q-C-03, `cc_f2` FW-29-Q1). Uncopied top-section `cc_e2` notes (`BD-401`, `BD-114`, `BD-350`, `BD-125` item 8) are additionally absorbed into `D1P-025` and `D1P-008`.

### 4.2 Proposal Register Summary (`D1P-001`…`D1P-065`)

| ID | Cat | Family | Disposition | Plan Edits | Title |
|---|---:|---|---|---:|---|
| D1P-001 | 4 | claude-only (Gemini-verified) | Accept | 1 | §33.1 L7486 cites `RISK-17` where content is `RISK-12` |
| D1P-002 | 3 | claude-only (Gemini-verified) | Accept | 3 | Define "atlas freeze" (`BD-017` `schedule.toml` commit) and `OPEN-VV-01` decider |
| D1P-003 | 2 | claude-only (Gemini-verified) | Accept | 2 | Add `PROT-DSC-03` to `BD-088` (§56.4) and §54.3 Artifacts |
| D1P-004 | 3 | claude-only (Gemini-verified) | Accept | 1 | Add raising rules and `fchem-formulation` owner for three catalogued `FCHEM-ID-*` codes |
| D1P-005 | 3 | claude-only (Gemini-verified) | Accept | 1 | Name M2 refusal owners (`BD-152`, `BD-144`) and M3 workflow owner for §36.5 sorption fitting |
| D1P-006 | 2 | claude-only (Gemini-verified) | Accept | 1 | Assign `J-A-05`, `TASK-J-A-05-01` (M3 DUR1) and `KILL-DUR-02` (24-month cap) on §56.6 row 12 (`FW-12`) |
| D1P-007 | 3 | claude-only (Gemini-verified) | Accept | 1 | General 24-month-cap M4-exit rule in §54.10 for M5/M6 kills, `OPEN-DUR-80` and shorter-H `DUR4` |
| D1P-008 | 5 | claude-only (Gemini-verified) | Reject | 0 | Pre-containment parent body & stale acceptance-item errors (superseded by containment) |
| D1P-009 | 5 | claude-only (Gemini-verified) | Accept | 0 | `BD-601` container Purpose cites stale longest chains "7, 27, 41 and 51" |
| D1P-010 | 1 | claude-only (Gemini-verified) | Accept with correction | 0 | Eliminate descendant-wait deadlocks in `BD-005.04`, `BD-081.18` and proposed `BD-675.09` |
| D1P-011 | 3 | claude-only (Gemini-verified) | Accept | 1 | Add out-of-git `cache/raw/<source>/` namespace to §32.4 for raw third-party downloads |
| D1P-012 | 1 | claude-only (Gemini-verified) | Accept with correction | 1 | Clarify `check-substrate` (`BD-019`) scope in §56.0 rule 2; remove non-ancestor waits (overturns `cc_d1` Q-1) |
| D1P-013 | 3 | claude-only (Gemini-verified) | Accept | 1 | Define `.deps/` clone hash field `deps_clone_blake3` in §41.5 (`D2P-01`) |
| D1P-014 | 3 | claude-only (Gemini-verified) | Accept | 0 | Specify canonical serialization for `normal_build_inputs_blake3` in §41.5 (`D2P-02`) |
| D1P-015 | 4 | claude-only (Gemini-verified) | Accept | 1 | Reconcile §41.3 V0+ admission gate cell with `X-R1-8`'s actual scope (`D2P-03`) |
| D1P-016 | 2 | claude-only (Gemini-verified) | Accept | 1 | Clarify `BD-004` rev-less `Cargo.lock` clause hand-off to descendant `BD-020` (`D2P-04`) |
| D1P-017 | 3 | claude-only (Gemini-verified) | Accept with correction | 1 | Clarify §41.7 source-admission failures as gate `FAIL` outcomes, not §29.6 runtime refusal codes (`D2P-05`) |
| D1P-018 | 3 | claude-only (Gemini-verified) | Accept | 1 | Scope §41.5 `Cargo.lock` source-row check to git and path sources (`D2P-06`) |
| D1P-019 | 3 | claude-only (Gemini-verified) | Accept | 1 | Assign `BD-088` to register the CGR-05 §38.1 ledger-closure tolerance in `fchem-gate-tolerances.toml` (`D2P-07`) |
| D1P-020 | 1 | claude-only (Gemini-verified) | Accept | 1 | Add plan edge `BD-064 → BD-059` (`fchem-claims.json` for journey runner and `BD-065`) |
| D1P-021 | 1 | claude-only (Gemini-verified) | Accept with correction | 1 | Add plan edge `BD-074 → BD-064` (executed `xtask journey` example receipt); reject `BD-048`/`BD-054` edges |
| D1P-022 | 1 | claude-only (Gemini-verified) | Accept with correction | 1 | Add plan edge `BD-071 → BD-017` (`check-schedule` for `OPEN-OWN-09`); reject `BD-071 → BD-054` |
| D1P-023 | 2 | claude-only (Gemini-verified) | Accept with correction | 1 | Reword `BD-450` e2e fixture from `SlotClaim` to `ChemClaim` (reject `BD-450 → BD-048` edge) |
| D1P-024 | 1 | claude-only (Gemini-verified) | Accept | 1 | Add plan edge `BD-106 → BD-102` (`INV-GYM-18` cumulative lineage charging) |
| D1P-025 | 3 | claude-only (Gemini-verified) | Accept with correction | 1 | Amend §50.0 L12112 for 26 M1 gate beads outside `BD-084`'s descendants (`gate_evidence` ingested at `BD-142`) |
| D1P-026 | 2 | claude-only (Gemini-verified) | Accept | 1 | Clarify minimal UA chain bonded terms in `BD-119` vs general all-atom bonded terms in `BD-188` |
| D1P-027 | 2 | claude-only (Gemini-verified) | Accept | 3 | Designate `BD-135` as single F-E2 scorer / `KILL-WEDGE-11` decider and record `BD-142` M1 hand-offs |
| D1P-028 | 2 | claude-only (Gemini-verified) | Accept | 1 | Add explicit unadmitted-worker form to `BD-351` (`G-PROT-50` small-strain honest control) |
| D1P-029 | 1 | claude-only (Gemini-verified) | Reject | 0 | Reject remaining Lane 2 cross-WP / unrelated-bead edge proposals (`BD-505`, `BD-134`, `BD-104`, `BD-124`) |
| D1P-030 | 3 | claude-only (Gemini-verified) | Accept | 1 | Codify shared L1 `fchem-claim`/`fchem-registry` registration rule in §56.0 rule 3 (`BD-147/148/187/303/304/504`) |
| D1P-031 | 3 | claude-only (Gemini-verified) | Accept | 1 | Add missing M2/M3 journey directory names (`j-a-02/03/05`, `j-b-04/05`) to §37.2 |
| D1P-032 | 4 | claude-only (Gemini-verified) | Accept | 2 | Fix `NS-08` chemical compression-set refusal code in §5 (L799, L913) to `FCHEM-DUR-CHEMICAL-SET` |
| D1P-033 | 4 | claude-only (Gemini-verified) | Accept | 1 | Fix `KILL-WEDGE-06` §40.2 L9364 freeze scope from `[F]/[M]` to `[M]` (matching §51.1 & §54.10) |
| D1P-034 | 2 | claude-only (Gemini-verified) | Accept | 3 | Include `CG3-05` worker arm (`BD-089`) in `BD-136` L13995 & §54.3 L12990 KILL-WK-03 / No-runner deferrals |
| D1P-035 | 5 | claude-only (Gemini-verified) | Accept | 0 | Container `crate:*` label additions/fixes and `BD-606.13` live e2e hand-off across Lanes 1–3 |
| D1P-036 | 3 | claude-only (Gemini-verified) | Accept with correction | 0 | Lane 1 & 3 scoping/parity notes (`BD-086` ratchet order, `BD-088` trace parity, `BD-091` refusals, `BD-310` §1.7) |
| D1P-037 | 5 | claude-only (Gemini-verified) | Reject | 0 | Skipped §56.6 condition-phased rows (37, 48, 49) and ID-vs-row offset after row 36 |
| D1P-038 | 2 | claude-only (Gemini-verified) | Accept | 2 | Resolve `FW-01` vs `FW-36` overlap, `FW-02` W2 network precondition, `PD-169` parity defect & `FD-19` |
| D1P-039 | 2 | claude-only (Gemini-verified) | Accept | 2 | Clarify §54.9 M3/M4 module recorder rule & unify M4 exit assembler (`FW-10`, `FW-11`, `FW-41`) |
| D1P-040 | 3 | claude-only (Gemini-verified) | Accept | 1 | Add `c_p` and `k` MD analyses to §17.1 L3652 for `CG2-08` |
| D1P-041 | 3 | claude-only (Gemini-verified) | Accept with correction | 1 | Seal `OPEN-RUNG-02` pass criteria; confirm `KILL-RUNG-07`, W1 refusal reuse & W3/W1 cohort defaults (`FW-02`) |
| D1P-042 | 3 | claude-only (Gemini-verified) | Accept | 2 | Add `PROT-PERM-01` §30.5 keys & `DiffusionKind::FickMutual`; clarify `G-ID-07` identity-partition parity (`FW-03`) |
| D1P-043 | 2 | claude-only (Gemini-verified) | Accept | 1 | Assign ordinal hydrolysis claims & `FCHEM-DUR-CHEMICAL-SET` refusal to §56.6 row 4 (`FW-04`) |
| D1P-044 | 3 | claude-only (Gemini-verified) | Accept | 1 | Add exact `CGR-80` ≤ 5% FPR binomial acceptance counts (`≤ 18/200`, `≤ 38/500`) to §48.2 (`FW-05`) |
| D1P-045 | 4 | claude-only (Gemini-verified) | Accept | 3 | Fix `KILL-WEDGE-07` `frankenjax` `FD-23` conflict; mint `PD-620` (`G-CLM-01`) and `PD-621` (`G-RUNG-08`) (`FW-06`, `FW-07`) |
| D1P-046 | 2 | claude-only (Gemini-verified) | Accept | 1 | Add unfunded Closes-on form & L4 assimilation owner to §56.6 row 8 (`FW-08`); confirm `FW-09` defaults |
| D1P-047 | 3 | claude-only (Gemini-verified) | Accept with correction | 0 | Confirm `FW-10` (`G-WEDGE-04` rows 1/2/4, L4 maturity) and `FW-11` (`BET-10`, `KILL-RUNG-08`) fail-closed defaults |
| D1P-048 | 3 | claude-only (Gemini-verified) | Accept with correction | 0 | Confirm `FW-12` & `FW-13` remaining operational defaults (non-vacuous row 1, CR-07 pre-seal, replay mismatch) |
| D1P-049 | 2 | claude-only (Gemini-verified) | Accept | 1 | Break circular Opens-on `G-WEDGE-05` in §56.6 row 14 (`FW-14`) & clarify DUR3/amendment reach |
| D1P-050 | 3 | claude-only (Gemini-verified) | Accept with correction | 0 | Confirm `FW-15` sequential-design calibration defaults (`FCHEM-GYM-VOI-GATED`, MVC-1 release) |
| D1P-051 | 3 | claude-only (Gemini-verified) | Accept | 2 | Mint `PD-622` for `G-RUNG-50` coupled transport, add `1e-12` closure tolerances & row-16 host clause (`FW-16`) |
| D1P-052 | 4 | claude-only (Gemini-verified) | Accept | 2 | Fix `GF-57` §23.5 L4941 surrogate contradiction & mint `PD-624` (`FW-17`) |
| D1P-053 | 3 | claude-only (Gemini-verified) | Accept | 1 | Mint `PD-625` for `G-DUR-50` arm (b) & add measured closure tolerance (`FW-18`) |
| D1P-054 | 4 | claude-only (Gemini-verified) | Accept | 4 | Reconcile §20A.5 / `OPEN-RUNG-40` / §56.6 row 19 with §43.6 (`Describe` capability operation, not new frame kind) (`FW-19`) |
| D1P-055 | 3 | claude-only (Gemini-verified) | Accept | 1 | Mint `PD-623` & require sealed decision rule for `G-RUNG-42` (`FW-20`) |
| D1P-056 | 4 | claude-only (Gemini-verified) | Accept with correction | 1 | Fix §26.6 L5651 dense-τ-grid LP mathematical defect (outer interval relaxation for `Sound` `G-GYM-511`) (`FW-21`) |
| D1P-057 | 3 | claude-only (Gemini-verified) | Accept with correction | 0 | Confirm `FW-22` & `FW-23` endpoint-validation, refusal-reuse and shared-analysis defaults |
| D1P-058 | 2 | claude-only (Gemini-verified) | Accept | 2 | Clarify `FW-24` transfer-arm M5 closing date & MVC Opens-on, and `FW-26` MD engine naming |
| D1P-059 | 3 | claude-only (Gemini-verified) | Accept | 4 | Define §9.3.1 / §16.8 admission & §20.4 refusals; fix `PROT-DSC-60` §23.3 `≥ 2` → `≥ 3` size fractions (`FW-27..29`) |
| D1P-060 | 4 | claude-only (Gemini-verified) | Accept | 9 | Replace `Indeterminate` with `Underpowered` in `G-RUNG-62`; add §39.3 Thiele/bulk rules & `PD-626..PD-629` (`FW-30..32`, `FW-35`) |
| D1P-061 | 2 | claude-only (Gemini-verified) | Accept | 3 | Add A05 workbench row to §54.9, `PD-630` to `G-GYM-494`, `G-GYM-510` multi-task arm to `FW-25` (`FW-25, 33, 34, 36, 37`) |
| D1P-062 | 4 | claude-only (Gemini-verified) | Accept | 1 | Fix `FW-38` Opens-on `BD-152` → `§56.6 row 3` (`diffusion_cell`); confirm `FW-39`/`FW-40` defaults |
| D1P-063 | 3 | claude-only (Gemini-verified) | Accept | 2 | Mint `PD-631`, `PD-632` (`G-GYM-102`) and `PD-633` (`G-GYM-103`) + non-smooth sensitivity refusal (`FW-42..44`) |
| D1P-064 | 3 | claude-only (Gemini-verified) | Accept | 6 | Mint `FCHEM-SUB-CHECKPOINT-MISMATCH`; add §18.5 `G-RUNG-64` ratio, §24.3/§8.4 refusals & `G-SUB-102` reference (`FW-45..48`) |
| D1P-065 | 5 | claude-only (Gemini-verified) | Reject | 0 | Non-proposal status notes, inline `Q:` items and `- None.` placeholder inside `## Proposals` sections |

### 4.3 Proposal Counts by Category × Disposition

| Category | Accept | Accept with correction | Reject | OPEN | Total |
|---|---:|---:|---:|---:|---:|
| 1 — Dependency edge / deadlock | 2 | 4 | 1 | 0 | **7** |
| 2 — Done-when / forward-row scope | 14 | 1 | 0 | 0 | **15** |
| 3 — Spec, refusal, tolerance, or PD | 20 | 8 | 0 | 0 | **28** |
| 4 — Contradiction / factual / math defect | 9 | 1 | 0 | 0 | **10** |
| 5 — `br`-only / superseded / informational | 2 | 0 | 3 | 0 | **5** |
| **Total** | **47** | **14** | **4** | **0** | **65** |

### 4.4 Questions Register Summary by Log × Verdict

| Log | Default confirmed | Overturned | Plan defect | Total |
|---|---:|---:|---:|---:|
| `ROUND_D1_cc_d1.md` (`cc_d1`) | 9 | 2 | 0 | **11** |
| `ROUND_D1_cc_d2.md` (`cc_d2`) | 12 | 0 | 0 | **12** |
| `ROUND_D1b_cc_e1.md` (`cc_e1`) | 111 | 0 | 0 | **111** |
| `ROUND_D1b_cc_e2.md` (`cc_e2`) | 100 | 0 | 3 | **103** |
| `ROUND_D1b_cc_e3.md` (`cc_e3`) | 10 | 0 | 2 | **12** |
| `ROUND_D1f_cc_f1.md` (`cc_f1`) | 46 | 1 | 0 | **47** |
| `ROUND_D1f_cc_f2.md` (`cc_f2`) | 23 | 0 | 1 | **24** |
| `ROUND_D1f_cc_f3.md` (`cc_f3`) | 41 | 0 | 0 | **41** |
| **Total** | **352** | **3** | **6** | **361** |

### 4.5 Family Breakdown

| Provenance Family | Proposal Entries | Questions | Cross-Family Verification |
|---|---:|---:|---|
| `claude-only` (all 8 `cc_*` logs + `D1_LEAD_RULINGS.md` / `COVERAGE_CLOSURE.md`) | 65 | 361 | 100% independently verified against plan, DAG, `issues.jsonl`, and math by `agy_r1` (Gemini) |
| `codex-only` / `gemini-only` / `multi-family` (source logs) | 0 | 0 | No non-Claude D1 decomposition logs exist |

PASS D1P REGISTER DONE
