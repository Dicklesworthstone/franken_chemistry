# Changelog Research

Research memo behind the root `CHANGELOG.md`, kept under the `changelog-md-workmanship` research template. It is
the compaction-resistant record: what was read, what was counted, which commands produced the numbers, and what is
still unresolved. Paths are repo-relative.

## Scope

- Repo: `franken_chemistry`, plan-only. Public target `https://github.com/Dicklesworthstone/franken_chemistry`,
  default branch `main`.
- Requested window: project inception (2026-11-27, first artifact 13:53 local) through plan revision R3
  (2026-11-28 12:35 local), plus the work in progress at the time of research (2026-11-28, last checked 14:06
  local).
- Output target: `CHANGELOG.md` at the repository root.
- Research date: 2026-11-28.

## Version Spine

- Tags gathered: none. There is no git history; `git log` at the root reports "your current branch 'main' does not
  have any commits yet". The root `.git` was created at 13:52 on 2026-11-28 while this research ran.
- Releases gathered: none. No GitHub Release exists, and none is implied anywhere in the changelog.
- Draft releases: none.
- Version spine used instead: the four frozen plan snapshots in `planning/reviews/snapshots/`, each tied to a
  review round, plus the plan's own version line and §0.6.1 "Review rounds".
- Commit links: none yet. They begin with the initial commit.

### Snapshot facts

| Snapshot | File mtime (local) | Lines | Bytes | SHA-256 prefix | Version line | Matches |
|---|---|---|---|---|---|---|
| `PLAN_R0.md` | 2026-11-27 21:35:51 | 8,799 | 905,046 | `8cf1bf4d9d9da801` | 0.1 draft, dated 2026-11-27 | the hash quoted in `R1_cod_1.md` (the plan R1 reviewed) |
| `PLAN_R1.md` | 2026-11-27 22:23:49 | 10,083 | 1,152,522 | `ab616c5d1de438fd` | 0.1 draft (not bumped), dated 2026-11-27 | base quoted in `R2_cod_1_INTEGRATION.md` |
| `PLAN_R2.md` | 2026-11-27 23:56:22 | 10,456 | 1,227,590 | `c3a40944b50cdc26` | 0.3 (R1 and R2 integrated), dated 2026-11-27 | result of `R2_agy_1_cc_2_INTEGRATION.md`, base of `R3_agy_1_INTEGRATION.md` |
| `PLAN_R3.md` | 2026-11-28 12:35:10 | 14,476 | 1,901,436 | `2e27485c7e9f2504` | 0.4 (R1, R2, R3, R3X, consolidation), dated 2026-11-28 | `cmp` with the live plan: identical |

Commands: `wc -l -c`, `shasum -a 256`, `cmp`, `stat -f '%Sm %N'`.

### Churn (diff between consecutive snapshots)

`diff A B | grep -c '^>'` (added or changed) and `grep -c '^<'` (removed); hunks are `diff` change commands.
`git diff --no-index --numstat` agrees within 2–5 lines.

| Step | Added or changed | Removed | Hunks | Net |
|---|---|---|---|---|
| R0 → R1 | 1,791 | 507 | 394 | +1,284 |
| R1 → R2 | 772 | 399 | 219 | +373 |
| R2 → R3 | 4,928 | 908 | 818 | +4,020 |
| R0 → R3 | 6,934 | 1,257 | 911 | +5,677 |

Arithmetic check: 8,799 + 1,284 = 10,083; 10,083 + 373 = 10,456; 10,456 + 4,020 = 14,476.

Intermediate line counts quoted by the logs: R1_cc_1 integration 10,009 → 10,083; R2_cod_1 10,083 → 10,170;
R2 I6 10,170 → 10,456; R3_agy_1 (I7) 10,456 → 10,511; R3X seven integrations → 14,392; consolidation → 14,476.

### Register counts (Appendix K group headers, per snapshot)

| Group | R0 | R1 | R2 | R3 |
|---|---|---|---|---|
| GOAL | 17 | 17 | 17 | 27 |
| BET | 23 | 23 | 23 | 33 |
| INV | 120 | 120 | 120 | 160 |
| NL | 11 | 11 | 11 | 13 |
| G (gates) | 164 | 162 + 2 aliases | 162 + 2 aliases | 251 + 2 aliases |
| KILL | 56 | 56 | 56 | 67 |
| ADR | 29 | 30 | 32 | 85 |
| OPEN | 109 | 110 | 110 | 132 |
| UA | 22 | 22 | 28 | 36 |
| PROT | 27 | 32 | 32 | 37 |
| SR | 9 | 9 | 9 | 10 |
| GF | 11 | 12 | 12 | 28 |
| PD | 63 | 66 | 66 | 108 |
| FCHEM refusal codes | 33 | 43 | 188 | 255 |

Notes: the R0 → R1 gate change (164 → 162 + 2) is a recount, not a removal (R1-cc_1-23: the 164 counted the aliases
G-FC-0/1). The R1 → R2 FCHEM jump (43 → 188) is R2-cc_2-03: §29.6 was made the complete catalogue and K's FCHEM
group became an index generated from it. ADR numbers present: ADR-001…019 in R0–R2; R3 adds ADR-040…043, -050…055,
-060…064, -070…074, -080…082, -090…099 and -100…119 (the R3X number blocks).

Other structural counts: §44.2 numbered crate rows 27 (R0, R1, R2) → 28 (R3, `fchem-process`). Unique `NL-` rules:
NL-70 and NL-71 appear only in R3.

### Bead graph (plan §56 tables, not `br` issues)

`python3 -I -B planning/tools/check_beads_dag.py <snapshot>` (read-only):

| Snapshot | Beads | Edges | Cycles | Sinks | Per section (56.2 / 56.3 / 56.4 / 56.5) |
|---|---|---|---|---|---|
| R0 | — (Part IX is a placeholder) | — | — | — | — |
| R1 | 191 | 435 | 0 | BD-180 | 17 / 59 / 71 / 44 |
| R2 | 193 | 453 | 0 | BD-180 | 17 / 60 / 72 / 44 |
| R3 | 257 | 657 | 0 | BD-180 | 17 / 72 / 94 / 74 |

Part IX as drafted (DRAFTER_NOTES, D9a): 180 beads, 401 edges, 39 WPs, acyclic, single sink BD-180. Edges at
intermediate points: 459 after R3_agy_1 (I7), 630 after the R3X integrations, 657 after C-GRAPH's 27 added edges
(CONSOLIDATION_C-GRAPH_LOG.md).

### Review findings and dispositions (reconciled)

| Round | Findings | Dispositions | Reconciliation |
|---|---|---|---|
| R1 | 69: agy_1 11, cc_1 28, cc_3 17, cod_1 13 | 52 wholehearted, 17 adapted, 0 rejected | 5+24+14+9 = 52; 6+4+3+4 = 17 (integration logs) |
| R2 | 30: cod_1 8, agy_1 9, cc_2 13 | 27 wholehearted, 3 adapted; two proposal parts rejected | 8+7+12 = 27; 0+2+1 = 3 |
| R3 | 7 (5 High, 2 Medium), verdict NOT STEADY | 6 wholehearted, 1 adapted; two parts rejected | R3_agy_1_INTEGRATION.md |
| R3X | 99 entries: S 23, EP 27, D 14, AR 25, A 10 | 49 applied, 10 applied with correction, 40 adopted | per log, below |
| R4 | 156: agy_1 8 (7 High, 1 Medium); cc_4 10 (2 High, 4 Medium, 4 Low); audit V1–V7 138; 21 High, 77 Medium, 58 Low; both reviews NOT STEADY | 155 by ten integrators: 72 applied, 81 applied with correction or extension, 2 merged, 0 rejected; R4-cc_4-10 at consolidation | §0.6.1 R4 row; `R4_FIX_I-*_LOG.md` |

R3X per integrator (applied / with correction / adopted): I-A 0/1/11 (12 entries); I-S1 6/1/1 (8); I-S2 7/1/4 (12);
I-EP1 10/1/2 (13); I-EP2 9/2/4 (15); I-D 1/1/12 (14); I-AR 16/3/6 (25). Totals 49/10/40 = 99. I-AR's own "Counts"
table (19/4/6/1 = 30) also includes its five "additional consistency corrections" (CC1 with correction, CC2–CC4
applied, CC5 OPEN), which are not among the 99 entries; that is where its one OPEN comes from.
`python3 -I -B planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md
COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` → `entries=99`, 0 without a disposition, 0 without a
plan citation.

### Timezone

File mtimes are local time, UTC−5. Evidence: the MOR run id `20261127T185330Z` (18:53:30Z) and its `RUN_ID` file
mtime 13:53:34; the Brenner scope decision "Created at 2026-11-27T18:56:48Z" and the question of record at 13:57.
Bead `created_at` values in `planning/brenner/.beads/issues.jsonl` are UTC. The changelog uses local file dates, as
§0.6.1 does ("Dates are file dates").

## Coverage Ledger

| Chunk | Range (local) | Status | Major Themes | Open Questions |
|---|---|---|---|---|
| 01 | 2026-11-27 13:53 – 17:24: MOR run, Brenner session, idea wizard, spine | validated | neutral case file; 152 audited claims; B1–B7, X1–X5, adjudications; D-001–D-015; ADR-001–019; 30 → 5 → 15 ideas | `planning/research/` exists but is empty |
| 02 | 17:24 – 22:23: R0 assembly, review round R1, Part IX insertion | validated | v0.1 draft; claim-bound admission; physical-chemistry corrections; buildability; Part IX (180 beads) | version line not bumped at R1; no `R1_cc_2.md` though the R1 orders assign a cc_2 pane |
| 03 | 21:36 – 23:56: review round R2 | validated | executable fallback branches; fail-closed unadmitted worker; complete refusal catalogue | none |
| 04 | 2026-11-27 23:07 – 2026-11-28 12:35: R3, R3X, consolidation | validated | §6.0 contract; grants; EndpointValidation; SRP; data identity and roles; OS execution boundary; ten lanes, three scorecards; bead graph 257/657 | R3 orders assign cc_4 and cod_1, but only `R3_agy_1.md` exists |
| 05 | 2026-11-28 12:34 – evening: R4, the R3X second-pass audit, the R4 fix integration, consolidation, PLAN_R4 | distilled (CHANGELOG §14) | R4 NOT STEADY from both reviewers; audit V1–V7 complete with 138 findings; ten fix integrators dispatched over 156 findings | R4 cod_1 absent; no `R4_FIX_*_LOG.md` yet; no PLAN_R4 snapshot |
| 06 | 2026-11-28 13:50 – 14:06: repository bootstrap by another agent | observed | root `.git`, `.gitignore`, `LICENSE`, `AGENTS.md`, `CLAUDE.md`, `planning/tools/` | see "Open questions" |

## Notes

### Chunk 01 — research record before the plan (2026-11-27, 13:53–17:24)

- Representative evidence: `.mor/run-20261127T185330Z/STATE.md`, `MOR_CASE.md`, `MOR_CLAIMS.jsonl`,
  `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`, `planning/brenner/.brenner_workspace/PHASE_LOG.md`,
  `planning/brenner/intake/question_of_record.md`, `planning/brenner/distillations/meta_synthesis.md`,
  `planning/brenner/distillations/disagreement_register.md`, `planning/brenner/analyses/R1_unified_crate_map_and_schema.md`,
  `planning/idea_wizard/IDEA_WIZARD_30_5_15.md`, `planning/PLAN_SPINE.md`.
- Tracker items: `planning/brenner/.beads/issues.jsonl`, 32 records: Q-001 (`bb-uqo`), H-000 (`bb-cdm`) and 30 pass
  hypotheses H-B1-A … H-B6-E. Verdict state in the bead bodies: 9 survived (H-000, H-B1-D, H-B1-E, H-B2-E, H-B3-C,
  H-B3-D, H-B4-D, H-B5-E, H-B6-E), 10 killed, 12 downgraded; this matches PHASE_LOG. Every record's tracker `status`
  is still `open`; the verdict lives in the description's `state:` line.
- MOR: five isolated operator passes (P00–P04, dispatched 19:03Z), 149 normalised claims audited in AUD01–AUD03 plus
  C150–C152 from AUD04. Status counts recomputed from `MOR_CLAIMS.jsonl`: VERIFIED 91, PARTIALLY_SUPPORTED 50,
  HYPOTHESIS 9, REJECTED 1, DUPLICATE 1 (152). Case-file evidence index E001–E147 (147 rows).
- Brenner: session `RS-20261127-how-should-frankenchemistry-be`, roster cc:3, cod:1, agy:1; Agent Mail health timed
  out, so coordination ran over ntm-inbox with hand-written marching orders (`intake/MO-*.md`); no pipeline run id.
- Timeline (local): question of record 13:57; B4/B5/B3/B1/B2 passes 14:13–14:29; cross-exam orders 15:01; X1–X5
  15:08–15:10; adjudications 16:28–16:32; B7 16:32; B6 16:43; idea wizard last written 16:39; distillations
  16:59–17:02; R1 crate map 17:12; disagreement register 17:20; meta-synthesis 17:23; spine 17:24.
- Candidate section title: "Research record that produced R0".
- Distilled summary: R0 was not written from scratch; it was drafted in parallel parts against a binding spine that
  fixed structure, codenames, IDs and ADR-015–019, from a reconciled Brenner record and an independently audited MOR
  claim set.

### Chunk 02 — R0 and review round R1 (2026-11-27, 17:24–22:23)

- Representative evidence: `planning/reviews/snapshots/PLAN_R0.md`, `PLAN_R1.md`, `planning/reviews/DRAFTER_NOTES.md`,
  `planning/brenner/intake/MO-07-plan-review-R1.md`, `R1_cod_1.md`, `R1_agy_1.md`, `R1_cc_3.md`, `R1_cc_1.md` and
  their four `_INTEGRATION.md` logs.
- R0 facts: 8,799 lines, version 0.1, Part IX a placeholder ("being drafted and replaces this block before review
  round R1 closes"). cod_1, agy_1 and cc_3 reviewed exactly this file (8,799 lines; cod_1 quotes its SHA-256). cc_1
  reviewed Part 0, Part I and the newly inserted Part IX "between about 18:00 and 21:30 while three integrators were
  editing Parts II–VIII". So Part IX entered the plan during R1, between the R0 freeze and the last R1 integration.
- Heading diff R0 → R1: Part IX gains §54 (M0–M6, 15 subsections), §55 (work packages), §56 (first beads); App. K
  headers change as tabled above.
- Integration highlights: claim-bound admission and acquisition witness (cod_1-01/-02), ER-V threshold from the actual
  design (cod_1-03), DUR4 bound on the enrolled cohort (cod_1-04); group-fraction weighting, strand density,
  melt-front flux, foam compression-set keys, light exposure, `CoatingState` surface (cc_3-01…06); worker duplicate
  `fs-*` ids, `xtask` in `.deps/`, crate reachability, stateless `ThermalLaw` (agy_1-01…05), ADR-016.13 thin M0
  slices; SR3 dropped by mechanics, KILL-WK-03 fallback, CI and version control undefined (cc_1-01, -04, -07). New
  beads BD-181…BD-191.
- Candidate section titles: evidence contract; scale ladder; delivery plan.
- Open question: the version row stayed "0.1 draft" in PLAN_R1; R2-cc_2-10 recorded R1 and R2 in it, and the next
  value is 0.3. No snapshot carries 0.2.

### Chunk 03 — review round R2 (2026-11-27, 21:36–23:56)

- Representative evidence: `MO-07-plan-review-R2.md`, `R2_cod_1.md`, `R2_agy_1.md`, `R2_cc_2.md`,
  `R2_cod_1_INTEGRATION.md`, `R2_agy_1_cc_2_INTEGRATION.md`, `PLAN_R2.md`.
- Highlights: executable fallback branches (cod_1-01), ER-V infeasible on MVC-2's 6–10 coupons (cod_1-02), K1
  independent units (cod_1-03, new BD-193), DUR4 ascertainment (cod_1-05), receipts that survive publication
  (cod_1-07), a fresh protected holdout per repair attempt (cod_1-08); row-bead and journey-bead DAG edges
  (agy_1-02), FD-05/-15/-20 pinned in week 1 (agy_1-04), fs-voi in `fchem-gym` (agy_1-06); Appendix K gaps, the
  §29.6 complete catalogue (cc_2-01…13). The lead's ruling: while the worker is unadmitted every continuum-backed
  claim or verdict refuses `FCHEM-WK-NOT-ADMITTED`; batch runs are labelled diagnostics; `FCHEM-WK-UNAVAILABLE`
  became its alias.
- Rejected: agy_1-05's exact-URL `[patch]` claim (Cargo canonicalises the key); cc_2-03's K re-scoping.

### Chunk 04 — R3, R3X and consolidation (2026-11-27 23:07 – 2026-11-28 12:35)

- Representative evidence: `MO-07-plan-review-R3.md`, `R3_agy_1.md`, `R3_agy_1_INTEGRATION.md`,
  `R3X_deep_review_external.md`, `DEEP_REVIEW_INTEGRATION_BRIEF.md`, the seven `R3X_I-*_INTEGRATION.md` logs,
  `CONSOLIDATION_BRIEF.md`, `CONSOLIDATION_C-GRAPH_LOG.md`, `CONSOLIDATION_C-REG_LOG.md`, `PLAN_R3.md`.
- R3: NOT STEADY; five High defects a fresh agent would hit in week 1 to M1 (`confined_to` semantics, BD-003/005/006
  bootstrap, `fs-material` APIs in BD-079/BD-088, KILL-WK-03 wiring, missing M0/M1 edges). Plan 10,456 → 10,511.
- R3X: external review commissioned by the owner, written against PLAN_R2 (1,580 lines, 99 entries). Owner's binding
  instruction: reflect all entries; "rejected and dropped" was not an available disposition. Seven integrators with
  disjoint number blocks (I-A 40s, I-S1 50s, I-S2 60s, I-EP1 70s, I-EP2 80s, I-D 90s, I-AR 100–119; beads BD-300…649).
- Heading diff R2 → R3: new §1.7, §6.0, §9.3.1, §16.7–16.9, §18.5, §20.4, §20A (SRP), §26.6, §28A, §29.7,
  §30.8–30.9, §31.8, §32.11, §33.7, §34.7–34.8, §35.5, §36.8, §38.10, §41.7, §42.8, §43.6, §45.5–45.6, §46.6–46.8,
  §47.6–47.7, §54.15–54.16; §6.7 retitled; §12.5 retitled.
- Foundations the user named, and where they landed:
  - operation-specific grants: EP-02 (I-EP1), `OperationGrant` with `PriorUse`/`RankGrant`/`ContrastGrant`/
    `ThresholdGrant`, private `GrantSet`, `UsePermission` without `Ord`, `permitted_uses`; ADR-070; "Rank-capped"
    renamed "Rank-only". Selection scope: EP-01, `SelectionPolicy`, NL-71, OPEN-CLM-70.
  - EndpointValidation: EP-03 with S22 (I-EP1), NL-70, INV-CLM-71 (permission policy v1), ADR-071,
    `FCHEM-CLM-ENDPOINT-SCOPE`; joint uncertainty graph EP-04 / ADR-073.
  - ProcessModel / SRP: S01 applied with correction (I-A), §20A, `fchem-process`, ADR-040, G-RUNG-40/41,
    KILL-RUNG-40, OPEN-OWN-40, UA-40/41; correction: fs-thermochem kinetics binds to a gas-phase NASA-9 bank, so the
    kinetics path is staged from measured `CureTrajectory` cards.
  - data transformation roles: D11 (I-D), §36.8, §32.7 item 4, NL-05 row, INV-DATA-94, G-DATA-97, ADR-094,
    `FCHEM-DATA-ROLE-DESTINATION`; correction: the Prony fit is a "Calibrated model", not "Measured-derived".
  - OS execution boundary: AR01 applied with correction (I-AR), §46.6, ADR-100, G-SUB-100, OPEN-SUB-100,
    `FCHEM-SUB-HOST-UNQUALIFIED`, BD-606; hard on `linux-cgroup2` (delegated subtree), cooperative on `macos-dev`.
    Siblings AR02 §46.7 ResourceContract (ADR-101), AR03 §46.8 campaigns (ADR-102).
  - ten research lanes ("ten ambition programs" in the R4 orders) and three scorecards: A01–A10 (I-A), §28A, ADR-041,
    GOAL-40…49, BET-40…49, at most three active, none before G-WEDGE-02; §1.7 and §54.15 scorecards (engineering
    integrity, scientific capability, research and product value), BD-311 generator.
- Consolidation: C-GRAPH added 27 edges (630 → 657), no beads; 33 beads had reached no phase exit, not 6. C-REG
  recounted App. K, sorted App. J, added six glossary terms, wrote §0.6.1, bumped the version row 0.3 → 0.4, and closed
  the R3X traceability gap (A04, A05, A09, A10 lacked plan citations). Six substantive conflicts were left for the
  lead (custody vocabulary, NL-05 stated twice, G-CLM-01 margin vs GR-3, `adapters/viz`, K FCHEM order, §18 table).

### Chunk 05 — in progress (2026-11-28, from 12:34)

- R4: orders `MO-07-plan-review-R4.md` (12:34). `R4_agy_1.md` (12:55): NOT STEADY, 7 High, 1 Medium.
  `R4_cc_4.md` (13:00): NOT STEADY, 2 High, 4 Medium, 4 Low. cod_1 was optional and has not written. No R4
  integration log exists. §0.6.1 lists R4 as "Pending".
- R3X second-pass audit: `R3X_AUDIT_BRIEF.md` (13:24); read-only auditors V1…V7 with proposal ID blocks 120–189 and
  PD-220…269. Scopes from the file headers: V1 (central contract, EP-01–04, -11–14, -24–27, S22), V2 (EP-05–10,
  -15–23), V3 (S01–S12, Part VIII), V4 (S13–S21, S23, minor scientific defects), V5 (D01–D14, Part VII), V6
  (AR01–AR25, consistency corrections), V7 (A01–A10, Part VI and the summary sections). Last writes: V7 13:46, V5
  13:49, V6 13:53, V2 13:54, V1 13:54, V3 13:56, V4 13:58. At 13:55 only V1, V2, V5, V6 and V7 existed; V3 and V4
  appeared afterwards. The R4 fix brief counts 138 audit findings (`R3XA-Vn-NN`).
- R4 fix integration: `R4_FIX_INTEGRATION_BRIEF.md` (14:01). Ten integrators (I-EV, I-TST, I-SCI1, I-SCI2, I-PROC,
  I-DATA, I-RT, I-SUB, I-DEL, I-AMB) over 156 findings (138 audit + 18 R4; 21 High, 77 Medium, 58 Low). A machine
  pass located all 511 "old" text blocks exactly once. Logs will be `R4_FIX_<integrator>_LOG.md`; none existed at
  14:06. A consolidation pass follows and owns R4-cc_4-10. Goal stated: R5 finds no Critical or High defect.
- The live plan diverged from PLAN_R3 at 14:06:11 (14,481 lines, 27 changed diff lines at that moment). The version
  row still read 0.4.
- Also new at 14:06: a root `README.md` (status badge "plan only"), from the repository bootstrap.

- **Closed (evening update).** All ten `R4_FIX_I-*_LOG.md` written. They were committed as `3f060fa` (pushed).
  Consolidation followed: C-REG (Claude, cc_1 pane) and C-GRAPH (Codex, cod_1 pane). It ran in NTM panes because the
  lead session's subagents hit a weekly usage limit. Logs: `R4_CONSOLIDATION_C-REG_LOG.md` and
  `R4_CONSOLIDATION_C-GRAPH_LOG.md`.
  - The lead fixed two leftover §56 items: BD-134's utility-kill wording and a BD-026 typo.
  - §0.6.1 R4 row: the auditor and integrator model family was corrected to Claude.
  - `PLAN_R4.md` was frozen at 15,054 lines (sha256 prefix 147cb27f8dfdc77c). Churn from R3: +1,503 / −925, 631 hunks.
  - Version row 0.5.
  - Registers: G 252 + 2, KILL 72, OPEN 133, INV 162, PD 133, FCHEM 256, BET 35; beads 257 / edges 667.
- **Chunk 07 (distilled, CHANGELOG §15): R5.** `MO-07-plan-review-R5.md`, with one reviewer per family:
  - agy_1: NOT STEADY, 2 High, 4 Medium, 1 Low;
  - cod_1: NOT STEADY, 4 High, 6 Medium;
  - cc_5: STEADY, 2 Medium, 13 Low; its R3X sample was 10 REFLECTED, 5 PARTIAL, 0 MISSING.

  The reviews and brief were committed as `11e549e`. Four integrators followed (J-DEL Codex, J-STAT1 and J-STAT2
  Claude, J-EPI Gemini): 8 applied, 23 with correction, 1 merged, 0 rejected, committed as `7524191`. That commit's
  message says 22; the logs say 23. One concurrent-write loss was found and reapplied; re-verification covered 234
  sites with none missing. C-R5 (Claude) consolidated, and the lead fixed one term it introduced ("Rank-capped" →
  "Rank-only"). `PLAN_R5.md` is 15,206 lines (sha256 prefix e77a9130a7443aee); churn from R4 is +487 / −335 (194
  hunks); version 0.6.
- **Chunk 08 (distilled, CHANGELOG §16): R6.** `MO-07-plan-review-R6.md`, with one reviewer per family:
  - agy_1: NOT STEADY, 3 High, 3 Medium, 1 Low;
  - cod_1: NOT STEADY, 3 High, 6 Medium;
  - cc_6: STEADY, 3 Medium, 5 Low; R5's five PARTIAL R3X entries all REFLECTED; fresh seed-6 sample 10 / 5 / 0.

  The reviews were committed as `24d0ea2` (its message says 25 findings; there are 24) and the brief as `8b8321b`.
  The brief added the smallest-sufficient-fix rule and a decidability statement per test. Four integrators followed
  (J-DEL Codex, J-STAT1 and J-STAT2 Claude, J-EPI Gemini): 8 applied, 16 with correction, 0 merged, 0 rejected; one
  ID minted (PD-395); committed as `e397f7e`. Its "158 plan regions" counts 140 plan regions plus 18 tool edits.
  C-R6 (Claude) recomputed all 24 decidability statements (all hold), reran the 18 mutated-plan controls (all bite)
  and made six corrections; `758b9b1`. `PLAN_R6.md` is 15,288 lines (sha256 prefix 044d25920a07628e); churn from R5
  is +259 / −177 (114 hunks); version 0.7.
  - Registers: G 252 + 2, KILL 72, OPEN 133, INV 162, PD 134, FCHEM 256, BET 35; App. K 1,413; beads 257 / edges 671.
- **Chunk 09 (distilled, CHANGELOG §17): R6X.** The owner's second external deep review
  (`R6X_deep_review_external.md`, against PLAN_R5; 71 items, 8 extensions and an integration order) and its summary
  were committed with the brief as `6b65c21`.
  - Six integrators, in two waves: K-ENG (Codex), K-GOV, K-SCI1 and K-SCI2 (Claude), K-STAT and K-DATA (Gemini).
  - K-SCI2's first agent hit a usage limit before writing a log; a second reconstructed its 22 edits from the
    transcript and finished the partition.
  - Dispositions: 74 applied, 6 with a correction (R07, S02, S03, S14, S18, ED-04).
  - Re-verification: K-SCI2 by its own agent (120 edits); the other five by proxy agents from their logs (67 regions,
    116, 113, 142 + 76 and 56 checks). None was reapplied.
  - Integration commit `d81362f`.
  - C-R6X (Claude; it too took over from an agent stopped by a usage limit) reviewed 512 hunks, recomputed every
    decidability statement and applied 29 verified reviewer corrections plus two residue fixes; it minted no ID.
    Commit `daa9f03`.
  - `PLAN_R6X.md` is 16,904 lines (sha256 prefix 4ad4f9f26c0df6ab); churn from R6 is +2,594 / −978 (536 hunks); the
    version is 0.8.
  - Registers: G 264 + 2, KILL 82, OPEN 133, INV 166, PD 184, GF 36, FCHEM 267, BET 46; App. K 1,519; beads 258 /
    edges 673.
- **Chunk 10 (open): R7 and the `br` conversion.** `MO-07-plan-review-R7.md` combines a fresh review with the R6X
  entry-by-entry audit (cc_7, cc_8, cc_9, agy_1, agy_2; no Codex until 2026-12-05). Then the owner-requested import
  (`docs/delivery/import_beads.py`, `planning/beads/BEADS_BRIEF.md`) and the polishing rounds.

### Chunk 06 — repository bootstrap (2026-11-28, 13:50–13:52)

- Observed, not authored here: root `.git` (no commits), `.gitignore`, `LICENSE`, `README.md` (14:06), project
  `AGENTS.md`, `CLAUDE.md`, `planning/tools/` (`check_beads_dag.py`, `check_plan_ids.py`, `plan_beads_parse.py`, `r3x_coverage.py`). The
  Brenner workspace's empty standalone repo was moved to `planning/brenner/.git-standalone-empty/` (gitignored).
- `.gitignore` excludes `.ee/`, `.ntm/`, the plan PDF ("a render of an earlier plan revision"), and the beads
  database files; it keeps `.mor/`, `planning/brenner/` and `.beads/issues.jsonl`. Every changelog link was checked
  against `git check-ignore`.

## Open questions and conflicts

1. No snapshot carries plan version 0.2; R1's row still read 0.1 until R2 fixed it.
2. Resolved in R4: §0.6.1's snapshot list named PLAN_R0–R2 only and gave "about 14,480" lines for R3X; the file is
   14,476 (R4-cc_4-10, closed at consolidation).
3. `MO-07-plan-review-R4.md` cites `CONSOLIDATION_LOG.md`; the real files are `CONSOLIDATION_C-GRAPH_LOG.md` and
   `CONSOLIDATION_C-REG_LOG.md`.
4. The R1 orders assign a cc_2 pane and the R3 orders assign cc_4 and cod_1; no `R1_cc_2.md`, `R3_cc_4.md` or
   `R3_cod_1.md` exists. §0.6.1 lists only the reviews that were written.
5. `planning/research/` was created at 13:53 on 2026-11-27 and is empty.
6. `planning/tools/check_plan_ids.py` imports `inventory`, which is not in `planning/tools/` at 13:56; the script
   fails with `ModuleNotFoundError`. AGENTS.md tells agents to run it. Not fixed here (out of scope).
7. File mtimes are last-write times: the idea wizard file (16:39) postdates the adjudications (16:28–16:32), while
   §0.6 says the wizard ran before them. Not a contradiction; it limits what mtimes prove about order.
8. GitHub may not render markdown files near or above 1 MB; the plan and snapshots are 0.9–1.9 MB. Links still
   resolve to the blob page.

## Validator

`python3 ~/.claude/skills/changelog-md-workmanship/scripts/validate-changelog-md.py CHANGELOG.md`, run on
2026-11-28 against the finished draft. Exit status 1:

| Result | Message | Cause |
|---|---|---|
| Error | Missing `Representative commits` section | No commits exist. Sections use "Representative evidence" with file links instead. |
| Error | No live GitHub commit URLs found | No commits exist. Commit links begin with the initial commit. |
| Warning | No GitHub release/tag URLs found in the version timeline | No tags or releases exist. The timeline rows are snapshots. |

All three stem from the absence of git history. None was silenced by inventing a commit, tag or release URL, or by
adding the phrase the check searches for. After the initial commit, adding real commit links to each section's
evidence list clears both errors; the warning stays until a tag or release exists. The structural checks (scope
line, timeline heading, `Delivered capability`, `Closed workstreams`, no bare hashes, no low-signal phrases) pass.

Link check (read-only script, rerun after the 14:06 update): 137 repo-relative links in `CHANGELOG.md`, all present
on disk, none matched by `git check-ignore`; one absolute link, the repository home page. No email address and no
absolute local path appears in the changelog. The validator result is unchanged after the update.
