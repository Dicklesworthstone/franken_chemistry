# R7 Part 2 Fix Log — F-P2 (Gemini)

- **Integrator:** F-P2 (Gemini)
- **Date:** 2026-11-28
- **Source findings:** `planning/reviews/R7_VERIFY_cc.md`, Part 2 (§2.4 `V-R7-P2-01`…`V-R7-P2-06` and §2.7 R7-row update)
- **Target file edited:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (targeted `edit_file` replacements only; no scripts, `sed`, or whole-file rewrites)
- **IDs minted:** 0
- **Files deleted:** 0
- **Final plan state:** `17,114` lines, SHA-256 `5ac8f47dd3a9e82232cb54754ff7671132850e9e477a6e481071cf10078003ba` (unchanged line count from C-R7's `17,114`, up from `PLAN_R6X` `16,904` and five-integrator `9f6da02` `17,109`; `258` beads, `674` edges)

---

## 1. Findings and R7-Row Update

| Finding | Disposition | Plan location | Verification and evidence |
|---|---|---|---|
| **V-R7-P2-01** (Low) | Applied as proposed | §9.7, L1966 | Verified against §9.7 L1986–1994: coherent absorbing `ContinuousTimeBridge` cases between checkpoints yield intervals (`[p_K, p_{K+1}]`, `[p_K, 1]`, `[0, p_1]`, `[p_j, p_{j+1}]`), not points. Replaced `the coherent absorbing cases, each equal to one checkpoint marginal or \`0\`; R7 review)` with `the coherent absorbing cases below that equal one checkpoint marginal or \`0\`; R7 review)`. |
| **V-R7-P2-02** (Low) | Applied as proposed | §9.7, L1993 | Verified against §9.7 L1971–1972 and L1988–1994: `t_K` denotes the last checkpoint `≤ t_h`, and a later checkpoint `t_{K+1}` may exist. Without the qualifier, `t_K < t_h − dwell < t_{K+1}` matched both `[p_j, p_{j+1}]` and `[p_K, 1]`. Replaced `` `[p_K, 1]` if `t_h − dwell > t_K`, `` with `` `[p_K, 1]` if `t_h − dwell > t_K` with no later checkpoint `t_{K+1}`, ``, matching L1989's phrasing. |
| **V-R7-P2-03** (Low) | Applied as proposed (2 edits) | §43.4 G-WK-01 (L10203); §54.3 M1 acceptance (L12924) | Verified against the owning definition in §42.6 (L9871–9872: "BD-607 runs the ledger-finalizer, commit and terminal-intent handoff legs") and BD-607 (L13825). Updated both summaries to name all three legs (`ledger-finalizer, commit and terminal-intent handoff legs`). Left §50.1 untouched (preserved F-GEM anchor). |
| **V-R7-P2-04** (Low) | Applied as proposed (2 edits) | §0.6.1 R7 row, L346 | Verified against `git show 9f6da02:planning/tools/check_beads_dag.py` L551–557 (2 R7 negative controls: F-GEM's BD-003 and BD-016 build-path clauses) and live `planning/tools/check_beads_dag.py` L551–566 (4 R7 negative controls: the other 2 added by C-R7 under V-R7-08 for the §56.1 facts). Updated the integrator clause to `2 in-memory R7 negative controls in \`check_beads_dag.py\` (F-GEM's build-path clauses)` and the C-R7 clause to `and applied V-R7 part 1 (\`V-R7-01…08\`; V-R7-08 added the other 2 in-memory controls, for the §56.1 facts)`. |
| **V-R7-P2-05** (Low, pre-existing) | Applied as proposed | App. K FCHEM group, L16841 | Verified against §29.6 (L6386–6387: `80 + 149 = 229` canonical, `6` named aliases, `32` numeric aliases) and directly recounted App. K's FCHEM table rows: `267` total = `229` canonical + `6` named aliases (`Alias of `) + `32` B3 numeric aliases (`FCHEM-REF-*`, `Numeric alias (B3 catalogue) of `), matching the L16839 header `(267)`. Replaced `one row per canonical code (218,` with `one row per canonical code (229,`. |
| **V-R7-P2-06** (Low) | Applied as proposed | §56.1, L13515 | Verified against §56.1 L13517–13519, which already reports `674 dependency edges` and states `R7 added BD-607 → BD-675 (R7 review)`, while `check_beads_dag.py` L73–74 matches `finds ...` and `There are ...`, not the FACT label. Replaced `after the R3X review and after the R6X review, 2026-11-28)` with `after the R3X review, after the R6X review and after R7, 2026-11-28)`. |
| **§2.7 R7-row update & churn recount** | Applied (with F-P2 recorded in Reviewers, Dispositions and Churn) | §0.6.1 R7 row, L346 | Applied both exact §2.7 strings (`verifier V-R7 (Claude, part 1 on F-GEM's hunks: no High, 3 Medium, 5 Low, applied in C-R7; part 2 on C-R7's hunks: no High, no Medium, 6 Low)` and `plus V-R7 addenda: part 1, 8 (0/3/5); part 2, 6 (0/0/6)`), recorded `and integrator F-P2 (Gemini)` and `; F-P2 applied V-R7 part 2 (\`V-R7-P2-01…06\`)`, recounted lines directly (`PLAN_R6X.md`: `16,904`; `9f6da02`: `17,109`; live file: `17,114`), and updated the churn cell to `PLAN_R6X 16,904 → 17,109 after the five integrations → 17,114 after C-R7 consolidation and F-P2; 258 beads (unchanged), edges 673 → 674`. |

---

## 2. Checker Outputs

### 2.1 MO-CONSOL-R7 Plan Checkers & Code Fences

| Check | Exit | Result |
|---|---|---|
| `wc -l` / `shasum -a 256` | 0 | `17,114` lines; SHA-256 `5ac8f47dd3a9e82232cb54754ff7671132850e9e477a6e481071cf10078003ba` (`PLAN_R6X.md` `16,904`, `9f6da02` `17,109`) |
| `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | `defined=1826 referenced=1753 undefined=21 dup_in_K=0`; `beads=258 edges=674 unknown_deps=[]`; `cycles=0 []`; `sinks_not_named_elsewhere=0 []`; `topo_order_violations=0 []`. All 21 `UNDEF` entries are the known provenance aliases (`AN-001`, `BET-1/2/7`, `G-FC-4`, `GF-1`, `NL-1/4/8`, `OPEN-GYM-1`, `OPEN-OWN-LAB`, `OPEN-OWN-RIDER`, `UA-1…9`). |
| `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | `ALL OK`. `beads 258 edges 674 badcols []`; `duplicate ids [] \| duplicate deps in a row [] \| unknown or not-earlier deps []`; `kahn visited 258 of 258 (cycle-free)`; `sources ['BD-001', 'BD-013'] \| sinks ['BD-180']`; `per section {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74}`; chains `7 / 27 / 41 / 51`; `§55.1 WPs 41`, 0 draws-on mismatches, `largest WP SCC 35`; all 4 R7 negative controls `-> refused` (`BD-003`, `BD-016`, emptied Depends-on cell `['sources/sinks', 'totals']`, dropped edge `['totals']`), 0 `CONTROL FAILED`. |
| `python3 -I planning/tools/plan_beads_parse.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | Clean parse of all `258` beads and `674` edges (`badcols []`). |
| `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` | 0 | `entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']`; `owner logs not yet written: []`; `no disposition in owner log (0): []`; `no R3X citation in plan (0): []`. |
| `python3 -I planning/tools/r6x_coverage.py planning/reviews/R6X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` | 0 | `items=80 logs=['K-DATA', 'K-ENG', 'K-GOV', 'K-SCI1', 'K-SCI2', 'K-STAT']`; `owner logs not yet written: []`; `no disposition in owner log (0): []`; `no R6X citation in plan (0): []`. |
| Code fences balance | 0 | `total_fences=116 (even=True)`, `col0_fences=114 (even=True)`. |

### 2.2 Five Content-Check Scripts

| Script | Exit | Result |
|---|---|---|
| `python3 -I planning/reviews/r7_verify/F-GEM_reverify.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 1 (expected) | `PLAN_NEW: 65 checked \| PLAN_OLD: 47 checked \| TOOL_NEW: 7 checked \| TOOL_OLD: 1 checked \| errors: 4`. Misses **only** the four strings V-R7-01 replaced: `PLAN_NEW §9.7 opening`, `PLAN_NEW §10.2 caveat`, `PLAN_NEW §29.6 DUR -PATH-LAW-UNDECLARED`, and `PLAN_NEW App. K FCHEM-DUR-PATH-LAW-UNDECLARED`. Zero additional regressions. |
| `python3 -I planning/reviews/r7_verify/F-GOV_reverify.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | `new strings: 64 (each must occur exactly once); replaced strings: 36 (each must be absent)`; `ALL OK`. |
| `python3 -I planning/reviews/r7_verify/F-SCI-A_verify_edits.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | `checked 34 present and 13 absent; problems: 0`. |
| `python3 -I planning/reviews/r7_verify/F-SCI-B_verify_edits.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | `PROBLEMS 0` (all 31 present strings x1, all 11 residue strings x0). |
| `python3 -I planning/reviews/R7_FIX_F-STAT_reverify.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | `groups=47 new_strings=91 old_strings=71 failing_groups=0`; `RESULT PASS`. |

PASS R7-FIX P2 DONE
