# R2 review: cc_2

- **Reviewer:** cc_2 (Claude family), round R2, fresh reviewer.
- **Marching order:** `planning/brenner/intake/MO-07-plan-review-R2.md`, row cc_2.
- **Focus:** whole-plan cross-part coherence after the four R1 integrations, three of which ran concurrently. The checks cover:
  - IDs used but never defined, and IDs with two meanings;
  - months and thresholds that contradict each other;
  - crate names;
  - register counts;
  - § references;
  - concurrent-edit damage;
  - the §56 bead graph.
- **Plan read:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, 10,083 lines.
  - When I read it, it was byte-identical to `planning/reviews/snapshots/PLAN_R1.md` (command C1).
  - `plan:N` means line N of `PLAN_R1.md`. `R0:N` means line N of `planning/reviews/snapshots/PLAN_R0.md`.
- **The live plan changed during this review.** At 22:55 someone else edited the file, and it now has 10,131 lines; `diff` against `PLAN_R1.md` shows 240 changed lines (C36).
  - This review is against `PLAN_R1.md`.
  - 57 of the 58 plan lines quoted in §3's diffs still occur verbatim in the live file, at shifted line numbers (C37).
  - The one that changed is the §54.12 Month 6 row (R2-cc_2-13). Its live version, at live line 7669, still omits BD-106, so that finding stands.
  - I did not re-run the §4 checks against the live file **[U]**.
- **Method:** scripted wherever possible.
  - Every script lives in `$TMPDIR/cc2_r2/` (`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/cc2_r2/`) and runs on a copy, `plan.md`.
  - §5 lists every command, numbered C1…C37. Findings cite them as (C*n*).
- **Origin of each defect:**
  - "R1-introduced" means the text is absent from `PLAN_R0.md`.
  - "Inherited" means the same text is already in `PLAN_R0.md`.
- **[U]** marks claims I could not verify.

## 1. Verdict

**Is the plan sound in this focus?** Yes, structurally. Every load-bearing cross-part fact I could compute agrees across parts (§4):
- the Appendix K group counts, against their rows;
- the §50–§53 register counts, against the register rows and against Appendix K;
- the 12 / 22 / 26 / 27 crate rows, and LOC across §44.2, §44.3 and §54.11;
- `fchem-*` and `fs-*` crate names, and the existence of every `fs-*` crate;
- gate and kill months across §50, §51, the owning parts and the §54.12 calendar;
- the deadlines for owner rulings;
- the §48.14 staging counts (29 / 46 / 61 / 67);
- 342 tables, 82 code fences and 2,878 § references;
- the §56 graph: 191 beads, 435 edges, acyclic and in topological order;
- the §55.1 "Draws on" column, re-derived from the bead edges.

The three concurrent integrations left no duplicated paragraphs, broken tables, unbalanced fences or orphaned fragments.

**The defects sit in the index and catalogue layer, plus a few half-applied edits.** They fall into four groups:
- Appendix K is incomplete. It omits 8 IDs that the plan defines, gives one alias two meanings, and has garbled cells.
- §29.6 is called canonical but lacks 24 codes in its own areas.
- §51.2 omits most bet→kill links.
- Two R1 edits disagree with their registers:
  - planted defects PD-14 and PD-15 are tied to the wrong gates, and the M0 exit list cites an M2 defect;
  - §54.2 drops OPEN-OWN-13 (d).

None of these is critical or high. None changes an architectural decision, a gate threshold or a month.

**Single most important change:** regenerate Appendix K from the whole plan, including Appendices F and J, and make §29.6 the complete refusal catalogue. Then run an ID and register consistency check as part of every integration. The scripts in §5 already do most of it: `k_counts.py`, `registers.py`, `refusals.py`, `beads.py` and `wpcheck2.py`.

**Converging or unstable?** Converging. Today's defects are bookkeeping. The integrations of the last round introduced only two new inconsistencies (R2-cc_2-05 and -07). Most findings below are inherited from R0 and were never caught.

## 2. Findings

| id | severity | section | problem | fix |
|---|---|---|---|---|
| R2-cc_2-01 | medium | App. K (UA, ADR, total) | K claims "Every ID defined in the plan" (plan:9115), yet it omits 8 defined IDs: UA-01, UA-09, UA-10, UA-13, UA-18 and UA-25 (App. F, plan:8719–8742), and ADR-002 and ADR-013 (App. J, plan:9091, 9103). As a result the UA header reads 22 where 28 is correct, the ADR header 30 where 32 is correct, and the total 838 where 846 is correct. The UA and ADR "Defined in" cells also say "referenced, not restated", though Appendices F and J restate them. | Add the 8 rows. Set the counts to 28, 32 and 846. Point the cells at App. F and App. J. |
| R2-cc_2-02 | medium | App. K FCHEM; §5; §29.6; §38.7 | `FCHEM-REF-301` has two meanings in K. Two rows (plan:10075, 10077) equate it with `FCHEM-PROT-THROUGH-TG`; another (plan:10081) equates it with `FCHEM-RUNG-OUT-OF-DOMAIN`. The body says THROUGH-TG has no numeric alias and that [301] means RUNG-OUT-OF-DOMAIN (plan:646, 3534, 4912). | Rewrite the three K rows. |
| R2-cc_2-03 | medium | §29.6; §36; §38.7; §39.10; App. K | §5 and §38.7 call §29 the canonical catalogue (plan:572, 4907), yet 24 PROT, DUR and CLM codes defined in the §36, §38.7 and §39.10 tables are in neither §29.6 nor §7.6. K's FCHEM group lists 43 of the 133 distinct full codes and does not say how it selected them. | Add three rows to §29.6. State that K's FCHEM group is an index and that §29.6 is the catalogue. |
| R2-cc_2-04 | medium | §51.2 | "Bets whose falsifier fires a kill" lists 10 bets. The kill rows in §51.1 and §2 tie 9 more to kills, on their triggers: BET-06, -07, -08, -09, -10, -11, -15 and -20, plus BET-12's KILL-CLM-01 link. | Replace the paragraph with the full map. |
| R2-cc_2-05 | medium | §56 BD-034, BD-038; §54.2; §48.3 | Planted defects disagree with their gate rows. BD-034 has CG0-01 failing PD-15, which is CG0-02's defect (ODE right-hand side; M2). BD-038 has CG0-12 failing PD-14, which is CG0-01's. The M0 acceptance cell lists PD-15 as an M0 liveness check, though CG0-02 is not live at M0. All three edits are R1-introduced. | Align BD-034, BD-038 and §54.2 with §48.3. |
| R2-cc_2-06 | medium | §0.3; §12.7; §18.3; §19; §31.3; §45 | Refusal codes use areas outside §0.3's list: NUM, MLIP, THERMO and FORM. Two refusals carry two codes each: the FORM code duplicates `FCHEM-GYM-ACHIEVED-STATE-EDIT`, and `FCHEM-RUNG-STATE-REQUIRED` duplicates `FCHEM-ID-STATE-REQUIRED`. | Add NUM to §0.3. Rename MLIP and THERMO into existing areas. Use one code per refusal. |
| R2-cc_2-07 | low | §54.2 | The M0 "Owner rulings due" cell reads "OPEN-OWN-13 (c) and (e) (month 1…". §53.2, §54.12, §54.13 and BD-071 all have (c), (d) and (e). R1-cc_1-22's alignment missed this cell. | Add (d) and its default. |
| R2-cc_2-08 | low | App. K | Meaning cells are garbled in 21 rows: 11 FCHEM rows copy the code cell instead of the meaning, 4 PD rows, 3 FD rows render "from )", and 3 rows have unbalanced parentheses. | Rewrite the cells. |
| R2-cc_2-09 | low | §51.1 KILL-RUNG-04 | The Local label "K2 (§17.7)" contradicts §0.3, which maps K2 to KILL-RUNG-02. It also contradicts §54.14: "rung-md keyed to BET-09, not to K2". | Relabel the kill. |
| R2-cc_2-10 | low | front-matter Version row; §0.6.1 | After R1 the Version row still reads "0.1 draft", and §0.6.1 is still a placeholder. | Record R1. |
| R2-cc_2-11 | low | App. B.2 | "UA-20 (§32)" points at a section that never mentions UA-20 or graduation. | Change to §20.2, §44.5. |
| R2-cc_2-12 | low | §0.3; §7.5 and passim; §44.2 | The attack-test IDs A-1…A-10 are used 67 times and never defined. One table row uses A1–A3 (admission clauses) beside A-1 (an attack test), and §44.2 labels a crate row "A1". | Map A-n in §0.3 and say it is distinct from A1–A11. |
| R2-cc_2-13 | low | §54.12; §56 | The Month 6 calendar row names KILL-WEDGE-08 but not BD-106, the bead that measures it. No bead plants KILL-WEDGE-14's proxy-only claim. | Add BD-106; add the planted case to BD-068. |

Counts: 0 critical, 0 high, 6 medium, 7 low.

## 3. Revisions

### R2-cc_2-01 (medium): Appendix K omits eight defined IDs

**Rationale.** K's contract is "Every ID defined in the plan after reconciliation" (plan:9115), and an implementer uses K to check an ID. Eight IDs are missing:

| ID | Defined at | Uses before App. K (C30) |
|---|---|---|
| UA-01 | App. F, plan:8719 | 12. It is the P0 ask behind NL-01, NL-05 and NL-08, and it stops laundering attack L1 (plan:980). |
| UA-09 / UA-10 | App. F, plan:8727 | 3 / 4 |
| UA-13 | App. F, plan:8730 | 1 |
| UA-18 | App. F, plan:8735 | 3 |
| UA-25 | App. F, plan:8742 | 1 |
| ADR-002 | App. J, plan:9091 | 1 |
| ADR-013 | App. J, plan:9103 | 5. It sets the toolchain. |

How the counts break down:
- UA: 28 distinct IDs, UA-01…UA-28, occur in the plan (C31), against K's 22.
- ADR: K's group holds 17 ADRs plus the 13 moves ADR-016.1–.13, which is 30 (C30). Adding 2 gives 32.
- Total: 838 + 8 = 846.

The 22-row UA group is already in R0 (R0:8524), so this is inherited. R1-cc_1-23 recounted K's total but not these groups (`R1_cc_1_INTEGRATION.md:243–250`).

There is a second defect. The UA rows say "R1 §4.7 (referenced, not restated)" (plan:9793, 9807), and the ADR rows say "R1 §0 (referenced, not restated)" (plan:9575). Yet Appendix F restates every UA (e.g. plan:8737) and Appendix J restates every ADR (plan:9090ff.). The K generator seems to have skipped Appendices F and J; this is an inference **[U]**.

**Change.**
```diff
@@ plan:9119 (App. K preamble) @@
-Total: 838 IDs (counting the two gate aliases G-FC-0 and G-FC-1), plus WP-01…WP-39 (defined in §55.1) and
+Total: 846 IDs (counting the two gate aliases G-FC-0 and G-FC-1), plus WP-01…WP-39 (defined in §55.1) and
@@ plan:9571 @@
-### ADR — Decision records (30)
+### ADR — Decision records (32)
@@ plan:9575 @@
-| ADR-001 | Rung crates are fchem-rung-{gc,network,meso,md} | R1 §0 (referenced, not restated) |
+| ADR-001 | Rung crates are fchem-rung-{gc,network,meso,md} | App. J (R1 §0) |
+| ADR-002 | The graph crate is fchem-molgraph; fchem-graph, fchem-structure, fchem-mol are aliases | App. J (R1 §0) |
@@ plan:9585–9586 @@
 | ADR-012 | Tier A is consumed by exact git rev (or a FrankenChemistry-owned pinned … | R1 §0 (referenced, not restated) |
+| ADR-013 | Main toolchain nightly-2026-08-31; the worker uses it if R002 passes, else X-R1-4 | App. J (R1 §0) |
 | ADR-014 | R1-RULING: IDs that collided are renamed | R1 §0 (referenced, not restated) |
@@ plan:9789 @@
-### UA — Upstream asks (22)
+### UA — Upstream asks (28)
@@ plan:9793 (insert above; then the remaining rows in ID order) @@
+| UA-01 | fs-matdb: observation method class; only Measured is Validated-eligible | App. F (R1 §4.7) |
 | UA-02 | fs-matdb: Typed ProtocolId on ObservationDataset.method | R1 §4.7 (referenced, not restated) |
+| UA-09 | xtask, fs-matdb, store: `formulation-v1` pack family | App. F (R1 §4.7) |
+| UA-10 | xtask, fs-matdb, store: `polymer-v1` pack family | App. F (R1 §4.7) |
+| UA-13 | fs-matdb-store: feature-gate the fs-material edge | App. F (R1 §4.7) |
+| UA-18 | fs-qty: the stable macro fallback | App. F (R1 §4.7) |
+| UA-25 | frankensim: a resolvable committed Cargo.lock | App. F (R1 §4.7) |
```
In every remaining UA row, replace "R1 §4.7 (referenced, not restated)" with "App. F (R1 §4.7)". In every remaining ADR row, replace "R1 §0 (referenced, not restated)" with "App. J (R1 §0)".

### R2-cc_2-02 (medium): `FCHEM-REF-301` has two meanings

**Rationale.** The body is consistent on this alias; K is not.

The body:
- §5, NS-05 (plan:646): "`FCHEM-RUNG-OUT-OF-DOMAIN` (alias `FCHEM-REF-301`)".
- §29.6 (plan:3533–3534): "FCHEM-RUNG-* (applicability domain [301], …".
- §38.7 (plan:4912): "`FCHEM-PROT-THROUGH-TG` (no numeric alias; B3's [301] is `FCHEM-RUNG-OUT-OF-DOMAIN`)".

K:
- plan:10075 gives THROUGH-TG the meaning "≡ B3 FCHEM-REF-301".
- plan:10077 defines REF-301 as THROUGH-TG, with an unclosed parenthesis.
- plan:10081 gives REF-301 to RUNG-OUT-OF-DOMAIN.

So the same numeric alias resolves to a protocol refusal or a rung refusal, depending on the K row a reader lands on. The two stale rows are inherited (R0:8794–8795). R1 corrected §38.7 but K was not regenerated.

The "Defined in" cells also break K's own "first definition" rule:
- THROUGH-TG first appears at plan:2450 (§20.3), not in §38.7.
- RUNG-OUT-OF-DOMAIN first appears at plan:646 (§5), not in §29.6.

**Change.**
```diff
@@ plan:10075 @@
-| FCHEM-PROT-THROUGH-TG | ≡ B3 FCHEM-REF-301 | §38.7 |
+| FCHEM-PROT-THROUGH-TG | DMA temperature sweep through Tg (no plateau; UA-22); no numeric alias | §20.3 (also §29.6, §38.7) |
@@ plan:10077 @@
-| FCHEM-REF-301 | FCHEM-PROT-THROUGH-TG (≡ B3 FCHEM-REF-301 | §38.7 |
+| FCHEM-REF-301 | Numeric alias (B3 catalogue) of FCHEM-RUNG-OUT-OF-DOMAIN | §5 (NS-05; also §29.6, §38.7) |
@@ plan:10081 @@
-| FCHEM-RUNG-OUT-OF-DOMAIN | Candidate outside the rung's applicability domain; alias FCHEM-REF-301 | §29.6 |
+| FCHEM-RUNG-OUT-OF-DOMAIN | Candidate outside the rung's applicability domain; alias FCHEM-REF-301 | §5 (NS-05; also §29.6) |
```

### R2-cc_2-03 (medium): §29.6 is not the complete catalogue it is called

**Rationale.** Two places name §29 as the canonical catalogue:
- §5 (plan:572): "§29 holds the canonical catalogue and B3's numeric aliases".
- The §38.7 table header (plan:4907): "Code (DESIGN; catalogue in §29)".

§29.6 hands RUNG-, IO- and WK-codes to their owning parts (plan:3533–3535), so those are not counted here. Its own areas are PROT, GYM, DUR and CLM. In those areas, 24 codes appear in neither §29.6 nor the §7.6 families (C13, C27):

| Source table | Codes absent from §29.6 and §7.6 |
|---|---|
| §36 workflow table (plan:4398–4408) | `FCHEM-PROT-TTS-INVALID` and the suffixes `-TWO-TG`, `-WLF-POLE`, `-PRONY-NEGATIVE`, `-KK-FAIL`, `-BASELINE-UNSTATED`, `-OVERLAP`, `-MASS-MISSING`, `-METHOD-POOL`, `-NOT-EQUILIBRATED`, `-FH-NO-BRIDGE`, `-AXES-MISSING`, `-TOO-FEW-T`, `-EXTRAPOLATION` (14) |
| §38.7 (plan:4910–4917) | `FCHEM-PROT-SUPERCOOL-UNMODELLED`, `-SCALE-SEPARATION`, `-OUT-OF-BAND`, `-MOISTURE-SHIFT`, `-CAPSULE-INTEGRITY`, `-CELLGAS`; `FCHEM-DUR-CHEMICAL-SET` (7) |
| §39.10 (plan:5198–5210) | `FCHEM-DUR-KINETICS-OWNER`, `FCHEM-DUR-MECHANISM-UNRANKED`, `FCHEM-CLM-PROXY-TRANSFER` (3) |

**This is new evidence beyond R1-cc_1-17**, which raised only the NS refusal codes. Several of these codes are load-bearing:
- `-TTS-INVALID` is used in §36.1 (plan:4414), by BD-165 (plan:8111) and in Appendix E (plan:8620).
- `-PROXY-TRANSFER` is the typed form of KILL-WEDGE-14 (plan:5209, 7664).

One area is ambiguous. `-TOO-FEW-T` and `-EXTRAPOLATION` sit in the §36 row "Mechanism discrimination", which is durability work, but by the cell convention they read as `FCHEM-PROT-*`. Which area is intended is **[U]**.

Appendix K has the same gap:
- Its preamble promises every ID (plan:9115), and refusal codes are IDs under §0.3 (plan:125).
- Its FCHEM group lists 43 codes (plan:10037).
- Across §29.6, §7.6 and the prose there are 133 distinct full codes (C27). 90 are not in K: 28 are catalogued in §29.6, 32 in §7.6, and 30 in neither (C27).
- The 43 were not chosen by any stated rule. For example, `-CHAOTIC-TARGET` is in K but `-C4-CITED`, from the same §29.6 row, is not.

When R1 rejected WP and BD rows for K, it gave a reason that applies here too: "About 230 duplicated rows would create a second source of truth that drifts" (`R1_cc_1_INTEGRATION.md:249–250`). So the fix makes §29.6 complete and turns K's FCHEM group into a declared index.

**Change.**
```diff
@@ plan:3532–3533 (§29.6: insert the rows above the blank line that ends the table) @@
+| FCHEM-PROT-TTS-INVALID (reason `first-order-in-window`) · -TWO-TG · -WLF-POLE · -PRONY-NEGATIVE · -KK-FAIL · -OUT-OF-BAND · -BASELINE-UNSTATED · -OVERLAP · -MASS-MISSING · -METHOD-POOL · -NOT-EQUILIBRATED · -FH-NO-BRIDGE · -AXES-MISSING | Analysis-workflow failures (§36): master curve, Prony fit, DSC extraction, compression set, sorption, card generation | The §36 workflow's named measurement |
+| FCHEM-PROT-SUPERCOOL-UNMODELLED · -SCALE-SEPARATION · -MOISTURE-SHIFT · -CAPSULE-INTEGRITY · -CELLGAS | J-A physics the card does not model (§38.7) | The §38.7 deciding measurement |
+| FCHEM-DUR-CHEMICAL-SET · -KINETICS-OWNER · -MECHANISM-UNRANKED · -TOO-FEW-T · -EXTRAPOLATION · FCHEM-CLM-PROXY-TRANSFER | Durability requests without the evidence they need; a formulation claim citing only proxy gates (§36, §38.7, §39.10; KILL-WEDGE-14) | The §38.7 or §39.10 deciding measurement |
 
 Codes owned by other areas surface unchanged: FCHEM-ID-* (composition closure, element balance [203]), FCHEM-RUNG-*
@@ plan:9115–9117 (App. K preamble) @@
-Every ID defined in the plan after reconciliation, plus canonical IDs the parts cite from R1
-or the spine without restating them. *Defined in* is the first definition in plan order; *also* lists later
-restatements (same meaning). Meanings are at most twelve words. Generated at integration from the plan text.
+Every ID defined in the plan after reconciliation, plus canonical IDs the parts cite from R1
+or the spine without restating them; refusal codes are catalogued in §29.6 (with the §7.6 families and the owner
+lists §29.6 names), and the FCHEM group below indexes only codes defined outside those tables and B3's numeric
+aliases. *Defined in* is the first definition in plan order; *also* lists later restatements (same meaning).
+Meanings are at most twelve words. Generated at integration from the plan text.
@@ plan:10037 @@
-### FCHEM — Refusal codes (FCHEM-*) (43)
+### FCHEM — Refusal codes (FCHEM-*): an index; the catalogue is §29.6 (n = rows after regeneration)
```
If §36's `-TOO-FEW-T` and `-EXTRAPOLATION` are meant to be PROT codes, move them into the first new row instead. Either way, §36's "Mechanism discrimination" cell should spell out the full prefix.

### R2-cc_2-04 (medium): §51.2 omits most bet→kill links

**Rationale.** §51.2 is titled "Bets whose falsifier fires a kill" and reads as complete: it even says BET-14 "has no kill" (plan:7088–7091). But `betkill.py` (C15) cross-tabulates the §2 bet rows against the §51.1 kill triggers, and it finds these links missing from §51.2:

| Bet | Kill | Where the link is stated |
|---|---|---|
| BET-06 | KILL-WEDGE-11 | trigger "(… ±25 %; BET-06)", plan:7081 |
| BET-07 | KILL-RUNG-03 | trigger "BET-07 fails", plan:7072 |
| BET-08 | KILL-WEDGE-12 | plan:7082 |
| BET-09 | KILL-RUNG-04 | trigger "BET-09 fails", plan:7073 |
| BET-09 | KILL-RUNG-02 | §2, plan:458 |
| BET-10 | KILL-WEDGE-13 | §2, plan:459; §51.1, plan:7083 |
| BET-11 | KILL-RUNG-05 | plan:7074 |
| BET-12 | KILL-CLM-01 | trigger "(BET-12; §7.3)", plan:7063 |
| BET-15 | KILL-WEDGE-08 and KILL-VV-02 | §2, plan:464 |
| BET-20 | KILL-GYM-04 | §2, plan:469; §51.1, plan:7057 |
| BET-04 | KILL-VV-02 | §2, plan:453 |

Rows excluded from the table:
- KILL-WK-03 (plan:7062) cites BET-06 only in its fallback text.
- KILL-WEDGE-10 (plan:7080) cites BET-03 only in its fallback text.
- BET-21 is "Reserved", and the test is "carried by G-CLM-01 and KILL-GYM-03" (plan:470).

The paragraph is unchanged since R0 (R0:6671), while the kill register grew around it. A phase review that uses §51.2 to decide which kills a failed bet fires would miss nine of them.

**Change.**
```diff
@@ plan:7088–7091 (§51.2) @@
-BET-01 → KILL-RUNG-01; BET-02 → KILL-WK-01; BET-03 → KILL-PORT-02; BET-04 and BET-16 → KILL-VV-05 (+ KILL-VV-01);
-BET-12 → KILL-WEDGE-05 and Sev-0; BET-13 → KILL-GYM-02; BET-17 → KILL-VV-04; BET-19 → KILL-VV-03. BET-14 (an SR3 or
-SRM slot passes G-RUNG-06 by M4) has no kill: if it fails, the lanes stay gated campaign lanes and OPEN-OWN-04 is
-asked again with the measured results.
+BET-01 → KILL-RUNG-01; BET-02 → KILL-WK-01; BET-03 → KILL-PORT-02; BET-04 and BET-16 → KILL-VV-05 (+ KILL-VV-01;
+BET-04 also KILL-VV-02); BET-06 → KILL-WEDGE-11; BET-07 → KILL-RUNG-03; BET-08 → KILL-WEDGE-12; BET-09 →
+KILL-RUNG-04 (with KILL-RUNG-02, §2); BET-10 → KILL-WEDGE-13; BET-11 → KILL-RUNG-05; BET-12 → KILL-WEDGE-05,
+KILL-CLM-01 and Sev-0; BET-13 → KILL-GYM-02; BET-15 → KILL-WEDGE-08 (+ KILL-VV-02); BET-17 → KILL-VV-04; BET-19 →
+KILL-VV-03; BET-20 → KILL-GYM-04; BET-21 is reserved and its test is carried by KILL-GYM-03 (§2). BET-05, -18, -22
+and -23 have no kill in §2 or §51.1. BET-14 (an SR3 or SRM slot passes G-RUNG-06 by M4) has no kill: if it fails,
+the lanes stay gated campaign lanes and OPEN-OWN-04 is asked again with the measured results.
```

### R2-cc_2-05 (medium): PD-14 and PD-15 are tied to the wrong gates, and M0 cites an M2 defect

**Rationale.** §48.3 is the planted-defect register.

| Gate | Planted defects | Live from |
|---|---|---|
| CG0-01, element and charge balance (plan:6424) | "PD-13 urethane step missing one H …; PD-14 Mn as an integer, refused by type" | M0 |
| CG0-02, linear-invariant mass audit (plan:6425) | "PD-15 a product dropped from the RHS", where the RHS is the kinetic ODE's right-hand side | M2: "no M1 crate integrates kinetics" |
| CG0-12 (plan:6435) | "PD-21 Đ < 1 refused" | — |

BD-153 implements CG0-02 with PD-15 at M2 (plan:8099), which is consistent. A scan of every "CGx-nn fails PD-n" claim in §56 against the §48 rows (C28) finds exactly two conflicts:
- **BD-034** (plan:7890): "G-VV-CG0-01 fails PD-13 and PD-15". BD-034 is the formula-grammar bead and has no kinetic ODE. So PD-15 here can only mean a reaction equation missing a product, which gives one ID two meanings.
- **BD-038** (plan:7894): "G-VV-CG0-12 fails PD-14 and PD-21". PD-14 is CG0-01's defect.

The M0 Acceptance cell (plan:7444) lists "PD-09, PD-13, PD-14, PD-15, …" as M0 liveness checks. Yet the same cell's list of the 29 live G-VV gates omits CG0-02, as §48.14 requires. So the G-WEDGE-00 exit record would demand a defect whose gate is not live until M2.

All three texts are R1-introduced: `grep` finds none of them in R0 (C34). If an M0 reaction-equation defect is wanted for CG0-01, mint a new PD for it rather than reuse PD-15.

**Change.**
```diff
@@ plan:7890 (BD-034) @@
-| BD-034 | Formula grammar, `ElementalMatrix`, charge, hydrates, `SpeciesId` | WP-01 | BD-033, BD-032 | Fuzz and round-trip property tests; G-VV-CG0-01 fails PD-13 and PD-15 and passes the balanced urethane step; CG3-01 permutation test; e2e: `J0-network`/stoichiometry balance logged |
+| BD-034 | Formula grammar, `ElementalMatrix`, charge, hydrates, `SpeciesId` | WP-01 | BD-033, BD-032 | Fuzz and round-trip property tests; G-VV-CG0-01 fails PD-13 and passes the balanced urethane step; CG3-01 permutation test; e2e: `J0-network`/stoichiometry balance logged |
@@ plan:7894 (BD-038) @@
-| BD-038 | `PolymerSpec`, MWD with basis, architecture, network records, BigSMILES subset | WP-02 | BD-037, BD-036 | G-VV-CG0-12 fails PD-14 and PD-21; BigSMILES grammar suite (D-009); LOC inside the 2–4k month-2 slice; e2e: `J0-network`/identity polyol records |
+| BD-038 | `PolymerSpec`, MWD with basis, architecture, network records, BigSMILES subset | WP-02 | BD-037, BD-036 | G-VV-CG0-01 fails PD-14 (Mn as an integer, refused by type) and G-VV-CG0-12 fails PD-21; BigSMILES grammar suite (D-009); LOC inside the 2–4k month-2 slice; e2e: `J0-network`/identity polyol records |
@@ plan:7444 (§54.2 Acceptance) @@
-| **Acceptance** | G-WEDGE-00 rows 1–9 (§37.5). Substrate: G-SUB-01, -02, -03, -04, -05, -06, -07, -10, -11; the G-WK-00 receipt. Data and identity: G-DATA-01, -02, -06 (planted NC-ND, quarantine-tier and unlicensed packs rejected 100 %), -15, -17; G-ID-01 (from commit 1), -02, -05, -06. Claims and rungs: G-CLM-02, -03, -04 (K-VER and refusal arms); G-RUNG-01 (bundle record, BD-063), -09. Envelopes: G-SUB-08's in-process half nightly (its watchdog half and G-SUB-09 go live at M1 with BD-183; ADR-016.13). The 29 live G-VV gates: CG0-01, -03, -04, -09 (lint), -12; CG1-02; CG3-01, -02, -04, -07, -11; CG4-01, -05; CG5-01…03; CGX-04; CGR-01…08; CGO-01…04. **Liveness:** each of these fails its planted defect and passes its honest control, among them PD-09, PD-13, PD-14, PD-15, PD-21, PD-34, PD-38, PD-41, PD-47 and PD-52…PD-63. PolyMetriX parse deterministic over two runs with zero panics (TARGET 100 %). An fs-matdb pack round trip replays bit-identically. Incremental test build ≤ 60 s (TARGET) |
+| **Acceptance** | G-WEDGE-00 rows 1–9 (§37.5). Substrate: G-SUB-01, -02, -03, -04, -05, -06, -07, -10, -11; the G-WK-00 receipt. Data and identity: G-DATA-01, -02, -06 (planted NC-ND, quarantine-tier and unlicensed packs rejected 100 %), -15, -17; G-ID-01 (from commit 1), -02, -05, -06. Claims and rungs: G-CLM-02, -03, -04 (K-VER and refusal arms); G-RUNG-01 (bundle record, BD-063), -09. Envelopes: G-SUB-08's in-process half nightly (its watchdog half and G-SUB-09 go live at M1 with BD-183; ADR-016.13). The 29 live G-VV gates: CG0-01, -03, -04, -09 (lint), -12; CG1-02; CG3-01, -02, -04, -07, -11; CG4-01, -05; CG5-01…03; CGX-04; CGR-01…08; CGO-01…04. **Liveness:** each of these fails its planted defect and passes its honest control, among them PD-09, PD-13, PD-14, PD-21, PD-34, PD-38, PD-41, PD-47 and PD-52…PD-63 (PD-15 belongs to CG0-02, live at M2 with BD-153). PolyMetriX parse deterministic over two runs with zero panics (TARGET 100 %). An fs-matdb pack round trip replays bit-identically. Incremental test build ≤ 60 s (TARGET) |
```

### R2-cc_2-06 (medium): refusal areas outside §0.3, and two refusals with two codes each

**Rationale.** §0.3 fixes the refusal areas: SUB, DATA, ID, CLM, RUNG, DUR, PROT, GYM, VV, WK, WEDGE, PORT and OWN, "This plan adds IO" (plan:112–114). Four areas in use are not on that list (C13, C27):

| Area | Code | Where |
|---|---|---|
| NUM | `FCHEM-NUM-OVERFLOW` | §45, plan:6090, 6120; OPEN-SUB-06, plan:7256 |
| NUM | `FCHEM-NUM-NONFINITE` | plan:6101 |
| MLIP | `FCHEM-MLIP-OOD` | §18.3, plan:2320 |
| THERMO | `FCHEM-THERMO-UNSUPPORTED` | §19, plan:2360 |
| FORM | `FCHEM-FORM-ACHIEVED-STATE-AS-ACTION` | §31.3, plan:3817 |

Two refusals each carry two codes:

1. **The achieved-state edit.**
   - §31.3 (plan:3815–3817): "An optimizer edit that names an output is refused with `FCHEM-FORM-ACHIEVED-STATE-AS-ACTION`".
   - INV-GYM-14 (plan:3140) gives the same rule as "Never an action: Crosslink density, M_c, …; FCHEM-GYM-ACHIEVED-STATE-EDIT".
   - §29.6 catalogues only the GYM code (plan:3523).
2. **A state-sensitive slot with no checkpoint.**
   - INV-RUNG-02 (plan:1704; K plan:9275) refuses it with `FCHEM-RUNG-STATE-REQUIRED`.
   - §8.6 (plan:1128) and the §7.6 ID family (plan:1001) refuse the same condition with `FCHEM-ID-STATE-REQUIRED`.

A third pair is likely but **[U]**. §36's `-METHOD-POOL` for compression set (plan:4404) looks like INV-ID-04's "No pooling across method keys without a registered transfer model … (FCHEM-ID-POOLED-METHOD)" (plan:1137).

Two codes for one condition break code-keyed tests and the ranked-repair routing that §29.6 attaches to each code (plan:3511–3512). All of this is inherited (R0:1617, 3588, 5704).

The fix adds NUM, since numeric safety cuts across crates. It folds MLIP into RUNG, because the MLIP lane is `fchem-rung-mlip`. It folds THERMO into IO, because the code guards Cantera YAML import and export. Adding MLIP and THERMO to §0.3 instead is the alternative.

**Change.**
```diff
@@ plan:114 (§0.3) @@
-decisions. This plan adds IO (interop formats), which R1's own example and B7's format refusals already use.
+decisions. This plan adds IO (interop formats), which R1's own example and B7's format refusals already use, and NUM
+(numeric safety: integer overflow and non-finite values, §45).
@@ plan:1704 (§12.7) @@
-| **INV-RUNG-02** | A state-sensitive slot refuses a subject without a `StateCheckpointRef` (`FCHEM-RUNG-STATE-REQUIRED`). |
+| **INV-RUNG-02** | A state-sensitive slot refuses a subject without a `StateCheckpointRef` (`FCHEM-ID-STATE-REQUIRED`, §7.6). |
@@ plan:9275 (App. K) @@
-| INV-RUNG-02 | A state-sensitive slot refuses a subject without a StateCheckpointRef (FCHEM-RUNG-STATE-REQUIRED) | §12.7 |
+| INV-RUNG-02 | A state-sensitive slot refuses a subject without a StateCheckpointRef (FCHEM-ID-STATE-REQUIRED) | §12.7 |
@@ plan:3817 (§31.3) @@
-`FCHEM-FORM-ACHIEVED-STATE-AS-ACTION`.
+`FCHEM-GYM-ACHIEVED-STATE-EDIT` (INV-GYM-14).
@@ plan:2320 (§18.3) @@
-  `DiscrepancyModel` (`FCHEM-MLIP-OOD`). That model learns an observed box and residual statistics, not out-of-sample
+  `DiscrepancyModel` (`FCHEM-RUNG-MLIP-OOD`). That model learns an observed box and residual statistics, not out-of-sample
@@ plan:2360 (§19) @@
-| Bridge duties | Map `SpeciesId` to NASA-9 entries, EOS and activity models; Cantera YAML import/export failing closed (`FCHEM-THERMO-UNSUPPORTED`; B7 G-B7-THERMO) | B7 §2.6 |
+| Bridge duties | Map `SpeciesId` to NASA-9 entries, EOS and activity models; Cantera YAML import/export failing closed (`FCHEM-IO-CANTERA-UNSUPPORTED`; B7 G-B7-THERMO) | B7 §2.6 |
```

### R2-cc_2-07 (low): §54.2 drops OPEN-OWN-13 (d)

**Rationale.** §53.2 asks OPEN-OWN-13 (d): "PI1070's data licence (data under a code licence)?" (plan:7321). Every place that dates it gives (c), (d) and (e) together at month 1:
- the §54.12 Month 1 row (plan:7617);
- §54.13 (plan:7651);
- BD-071 (plan:7947), which also gives the (d) default: "PI1070 for ρ, c_p and k only".

The §54.2 M0 cell instead reads "OPEN-OWN-13 (c) and (e) (month 1; …" (plan:7448).

**New evidence against R1's integration:** R1-cc_1-22's log says "The §53.2 deadline column and the §54.12 month-1 row were aligned" (`R1_cc_1_INTEGRATION.md:236–241`). The §54.2 cell was missed, and its wording is absent from R0, so this is a half-applied R1 edit.

**Change.**
```diff
@@ plan:7448 (§54.2) @@
-| **Owner rulings due** | OPEN-OWN-01 (week 1; default: nothing builds). OPEN-OWN-02 (week 1, latest month 2; default: binding, a hard cap in `fchem-runtime`, retries and resumes charged cumulatively, no chained campaigns). OPEN-OWN-13 (c) and (e) (month 1; default: T-FACTS tables quarantined; PolyMetriX at dataset-level T-OPEN with the lineage audit). OPEN-OWN-03, -07, -09 (month 2; defaults: a local sealed `data/chemdb` with a destination-agnostic emitter; the MOR loss ordering; ADR-016's separate, dependency-closed crates). OPEN-OWN-04 is requested in week 1 |
+| **Owner rulings due** | OPEN-OWN-01 (week 1; default: nothing builds). OPEN-OWN-02 (week 1, latest month 2; default: binding, a hard cap in `fchem-runtime`, retries and resumes charged cumulatively, no chained campaigns). OPEN-OWN-13 (c), (d) and (e) (month 1; default: T-FACTS tables quarantined; PI1070 for ρ, c_p and k only; PolyMetriX at dataset-level T-OPEN with the lineage audit). OPEN-OWN-03, -07, -09 (month 2; defaults: a local sealed `data/chemdb` with a destination-agnostic emitter; the MOR loss ordering; ADR-016's separate, dependency-closed crates). OPEN-OWN-04 is requested in week 1 |
```

### R2-cc_2-08 (low): garbled meaning cells in Appendix K

**Rationale.** K's meanings are meant to be "at most twelve words" (plan:9117). 21 rows break this:

| Rows | What went wrong |
|---|---|
| 11 FCHEM rows: plan:10050, 10051, 10053, 10058–10061, 10065, 10066, 10071, 10072 | Each copies the rest of the §29.6 *code* cell instead of its "Refused" cell. Row 10061 thereby implies a `FCHEM-GYM-SERVICE-LIFE` and a `-MECHANISM-CHANGE`, both of which are DUR codes (plan:3524). |
| 4 PD rows: plan:9961, 9963, 9975, 9977 | Fragments, e.g. "PD-09 \| PD-11". |
| 3 FD rows: plan:9731, 9737, 9738 | Render "(tier …, from )" for FDs whose §41.4 Row is "—". |
| 3 rows: plan:10042, 10045, 9689 | Unbalanced "(". |

The source text for each rewrite:
- PD-09: §48.1 (plan:6367) and CG0-04 (plan:6427).
- PD-23: plan:6448.
- PD-25: plan:6462.
- FD-07, FD-13 and FD-14: §41.4 (plan:5454, 5460, 5461).
- 9689: R2-cc_2-11 and §4 note 9 explain why "§47.5" is left alone; only the parenthesis is closed.

**Change.**
```diff
@@ plan:10050 @@
-| FCHEM-GYM-CHAOTIC-TARGET | [304] · -C4-CITED [405] · -STUDY-MIXED [501] · -NO-PREA | §29.6 |
+| FCHEM-GYM-CHAOTIC-TARGET | Exact chaotic trajectory as a claim target; alias FCHEM-REF-304 | §29.6 |
@@ plan:10051 @@
-| FCHEM-GYM-ESTIMATE-REQUIRED | · -OPCODE-UNKNOWN · -VOI-GATED · -EXCEEDS-MACHINE-LA | §29.6 |
+| FCHEM-GYM-ESTIMATE-REQUIRED | Run requested without a dry-run estimate | §29.6 |
@@ plan:10053 @@
-| FCHEM-GYM-MIN-FRACTION | [204] · -INTERACTION-PARAMS [205] · -ACHIEVED-STATE-EDIT | §29.6 |
+| FCHEM-GYM-MIN-FRACTION | Mixture artefact below the minimum fraction; alias FCHEM-REF-204 | §29.6 |
@@ plan:10058 @@
-| FCHEM-GYM-TASK-MUTATED | · -ATOM-UNSCALED [505] · -GRID-INFINITE [506] · -GRID-SCO | §29.6 |
+| FCHEM-GYM-TASK-MUTATED | Task edited in place instead of a new TaskId | §29.6 |
@@ plan:10059 @@
-| FCHEM-GYM-THRESHOLD-UNSET | · -UNAUDITED-TASK · -FOIL-AS-CANDIDATE · -NULL-MISSING | §29.6 |
+| FCHEM-GYM-THRESHOLD-UNSET | Binary use of a bounds-only task | §29.6 |
@@ plan:10060 @@
-| FCHEM-GYM-UNANCHORED | [403] · -MODEL-CONDITIONAL [406] · -TACK-BY-MODULUS | §29.6 |
+| FCHEM-GYM-UNANCHORED | Unstated anchor; alias FCHEM-REF-403 | §29.6 |
@@ plan:10061 @@
-| FCHEM-GYM-VIRTUAL-AS-VALIDATED | [401] · -SERVICE-LIFE [402] · -MECHANISM-CHANGE [ | §29.6 |
+| FCHEM-GYM-VIRTUAL-AS-VALIDATED | Virtual record offered as Validated; alias FCHEM-REF-401 | §29.6 |
@@ plan:10065 @@
-| FCHEM-PROT-CONFORMANCE-UNPINNED | [104] · -MUTATED [105] · -SPECIMEN-FIELD [201] · | §29.6 |
+| FCHEM-PROT-CONFORMANCE-UNPINNED | "Conformant" without a pinned licensed edition; alias FCHEM-REF-104 | §29.6 |
@@ plan:10066 @@
-| FCHEM-PROT-FIT-SCOPE | · -NO-ADHESION-LAW · -KERNEL-CLOSED · -UNBOUND-READOUT | §29.6 |
+| FCHEM-PROT-FIT-SCOPE | Fit replayed outside its source mode | §23.3 (also §29.6) |
@@ plan:10071 @@
-| FCHEM-PROT-OUT-OF-BOX | [102] · -EXTRACT-UNDEFINED [103] | §29.6 |
+| FCHEM-PROT-OUT-OF-BOX | Condition outside the card's box; alias FCHEM-REF-102 | §29.6 |
@@ plan:10072 @@
-| FCHEM-PROT-RATE-EXTRAPOLATION | [303] · -THROUGH-TG | §29.6 |
+| FCHEM-PROT-RATE-EXTRAPOLATION | Rate beyond the shift law; alias FCHEM-REF-303 | §29.6 |
@@ plan:10042 @@
-| FCHEM-CLM-PROXY-TRANSFER | A formulation claim citing only proxy gates (RISK-06 | §39.10 |
+| FCHEM-CLM-PROXY-TRANSFER | A formulation claim citing only proxy gates (RISK-06; KILL-WEDGE-14) | §39.10 |
@@ plan:10045 @@
-| FCHEM-DUR-KINETICS-OWNER | Hydrolysis rate requested with no owner (UA-07 | §39.10 |
+| FCHEM-DUR-KINETICS-OWNER | Hydrolysis rate requested with no owner (UA-07; D-007) | §39.10 |
@@ plan:9961 @@
-| PD-09 | PD-11 | §48.1 (also §48.3) |
+| PD-09 | f64 mass fractions [0.7, 0.2, 0.1], unsorted sum; refused | §48.1 (also §48.3) |
@@ plan:9963 @@
-| PD-11 | is the same sums sorted by species id (honest control) | §48.1 |
+| PD-11 | the same sums sorted by species id (honest control) | §48.1 |
@@ plan:9975 @@
-| PD-23 | half-kick omitted (first order) / PD-10 | §48.4 |
+| PD-23 | half-kick omitted (first order) | §48.4 |
@@ plan:9977 @@
-| PD-25 | an fsci-fft-backed oracle is refused) | §48.5 |
+| PD-25 | an fsci-fft-backed oracle is refused | §48.5 |
@@ plan:9731 @@
-| FD-07 | Consume fs-surrogate (tier A, from ) | §41.4 |
+| FD-07 | fs-surrogate, tier A with default features; no consumer named | §41.4 |
@@ plan:9737 @@
-| FD-13 | Consume fs-matdb-store, fs-ledger (tier B, from ) | §41.4 |
+| FD-13 | fs-matdb-store, fs-ledger (tier B): not consumed; pattern only | §41.4 |
@@ plan:9738 @@
-| FD-14 | Consume fs-ir, fs-session (tier B, from ) | §41.4 |
+| FD-14 | fs-ir, fs-session (tier B): not consumed; pattern only | §41.4 |
@@ plan:9689 @@
-| OPEN-SUB-04 | RECONV thresholds (D-011 | §47.5 (also §53.1) |
+| OPEN-SUB-04 | RECONV thresholds (D-011 union; 50 commits per 30 days) | §47.5 (also §53.1) |
```
The FIT-SCOPE source: the code first appears in §23.3 (plan:2771). If R2-cc_2-03's re-scoping is adopted, the 11 FCHEM rows above, which are §29.6-only codes, are dropped instead of rewritten.

### R2-cc_2-09 (low): KILL-RUNG-04's local label claims K2

**Rationale.** Three places disagree with the label:
- §0.3 (plan:123): "B2 K1/K2 → KILL-RUNG-01/-02".
- KILL-RUNG-02's own Local cell (plan:7035): "B2 K2".
- §54.14 (plan:7662) records the R1 decision: "rung-md keyed to BET-09, not to K2 (R1 review)".

KILL-RUNG-04's Local cell (plan:7073) nonetheless reads "K2 (§17.7)". Its trigger is "BET-09 fails (W7 pilot)". So two kills share one local name, which defeats the crosswalk. The label is inherited (R0:6655).

**Change.**
```diff
@@ plan:7073 (§51.1) @@
-| KILL-RUNG-04† | K2 (§17.7) | BET-09 fails (W7 pilot) | G-RUNG-07 | Months 2–6 | SR3 stays a gated campaign lane with no slot admitted (ADR-015); no SR3 build beyond pilot scope at M3 |
+| KILL-RUNG-04† | — (§17.7; BET-09 W7 pilot) | BET-09 fails (W7 pilot) | G-RUNG-07 | Months 2–6 | SR3 stays a gated campaign lane with no slot admitted (ADR-015); no SR3 build beyond pilot scope at M3 |
```

### R2-cc_2-10 (low): R1 is not recorded in the Version row or §0.6.1

**Rationale.** After four R1 integrations:
- §0.6.1 (plan:255) still reads "Placeholder, filled at integration: each round's model, prompt, date, changed sections and IDs, and corrections".
- The Version row (plan:16) still reads "0.1 draft".

Both are unchanged from R0 (C34). A reader cannot tell from the plan that a review round happened or where its changes are logged. The R1 review date comes from the `R1_cc_1.md` header ("read 2026-11-27"); the dates of the other R1 reviews are **[U]**.

**Change.**
```diff
@@ plan:16 (front-matter table) @@
-| Version | 0.1 draft. First comprehensive pass, assembled from parallel part drafts against `planning/PLAN_SPINE.md`. Review rounds follow (§0.6.1). |
+| Version | 0.2 (R1 integrated). First comprehensive pass, assembled from parallel part drafts against `planning/PLAN_SPINE.md`, then revised by review round R1 (§0.6.1). |
@@ plan:255 (§0.6.1) @@
-Placeholder, filled at integration: each round's model, prompt, date, changed sections and IDs, and corrections.
+| Round | Reviewers | Prompt | Date | Plan in → out | Changes and corrections |
+|---|---|---|---|---|---|
+| R1 | agy_1, cc_1, cc_3, cod_1 | `planning/brenner/intake/MO-07-plan-review-R1.md` | 2026-11-27 (other dates [U]) | `planning/reviews/snapshots/PLAN_R0.md` → `PLAN_R1.md` | `planning/reviews/R1_<reviewer>_INTEGRATION.md` (sections, IDs, rejections) |
```

### R2-cc_2-11 (low): a § pointer to a section that never mentions its ID

**Rationale.** Appendix B.2 (plan:8366) says "Graduation path only, UA-20 (§32)". UA-20 is the graduation ask ("Graduation: cellular scaling, network statistics, …", App. F plan:8737). In the body it occurs at plan:2443 (§20.2), plan:5085 and plan:6026 (§44.5), and never in §32 "Extending FrankenSim's matdb" (C25, C26). The pointer is inherited from R0.

I checked 48 ID→§ pairs (C24) and read the context of the 13 that were flagged (C25). Eleven are topical pointers, not definitions, and are fine. A twelfth, OPEN-SUB-04 → §47.5, is also correct: the ID is defined in the un-numbered "Part VII ID index" that follows §47.5 (plan:6301, 6308).

**Change.**
```diff
@@ plan:8366 (App. B.2) @@
-| H-B1-C `bb-iyg` | Upstream-first: rungs as new fs-* crates | KILL (Q1) | UPHOLD | killed · low | Graduation path only, UA-20 (§32) |
+| H-B1-C `bb-iyg` | Upstream-first: rungs as new fs-* crates | KILL (Q1) | UPHOLD | killed · low | Graduation path only, UA-20 (§20.2, §44.5) |
```

### R2-cc_2-12 (low): the attack-test IDs A-1…A-10 are never defined and collide with A1–A11

**Rationale.** The plan uses `A-1`…`A-10` 67 times on 59 lines, starting at plan:972, as the IDs of attack tests attached to gates: "G-GYM-09 (A-1)", "G-SUB-02 … (A-10)" and so on (C32). It never defines them. They are not among the §0.3 prefixes or the "Local → canonical" crosswalk (plan:122–124), and K has no A group. Their source is ADJ_cc2, as R1's crosswalk records: "ADJ_cc2 A-1…A-10 | G-GYM-09 (A-1), G-CLM-02 (A-2), G-PROT-01 (A-3, A-8), …" (`planning/brenner/analyses/R1_unified_crate_map_and_schema.md:300`).

The bare form collides with two other "A" series:
- **P-FCHEM-ADMIT-1's clauses A1–A11** (§7.2, plan:923–933). Laundering row L3 (plan:982) holds both series in one row: "A1–A3: post-seal nonces …" and "G-GYM-09 (A-1)". A1 and A-1 are different things.
- **The §44.2 row label "A1"** for `fchem-mcp` (plan:5957).

**Change.**
```diff
@@ plan:124 (§0.3, Local → canonical) @@
-  KILL-WEDGE-01…08; K-B6-1…3 → KILL-VV-01…03; GATE-VOI-01 → G-GYM-08; CG*-nn → G-VV-CG*-nn; PM-1…6 → RISK-01…06.
+  KILL-WEDGE-01…08; K-B6-1…3 → KILL-VV-01…03; GATE-VOI-01 → G-GYM-08; CG*-nn → G-VV-CG*-nn; PM-1…6 → RISK-01…06;
+  ADJ_cc2's attack tests A-1…A-10 stay as test labels on their gates: G-GYM-09 (A-1), G-CLM-02 (A-2), G-PROT-01
+  (A-3, A-8), G-ID-01 (A-4), G-DUR-01 (A-5), G-WK-03 (A-6), G-GYM-10 (A-7), G-DATA-02 (A-9), G-SUB-02 (A-10). They
+  are not P-FCHEM-ADMIT-1's clauses A1–A11 (§7.2).
```
Optionally, relabel the §44.2 MCP row from "A1" to "MCP-1" (plan:5957), so that "A1" names only an admission clause.

### R2-cc_2-13 (low): §54.12 omits the bead for KILL-WEDGE-08, and no bead plants KILL-WEDGE-14

**Rationale.** The §54.12 Month 6 row (plan:7622) names KILL-WEDGE-08 but cites only BD-123 and later beads. The bead that measures that kill is BD-106, "Month-6 red-team campaign … fires KILL-WEDGE-08" (plan:8000; C29).

KILL-WEDGE-14 is an every-merge kill (plan:5306; §54.12 plan:7632), and its typed form is `FCHEM-CLM-PROXY-TRANSFER` (plan:5209). No bead mentions either one (C29). KILL-WEDGE-14 therefore has no planted arm, against §54.0 rule 2's live planted and honest arms. BD-068 already carries the other every-merge journey kills, KILL-WEDGE-10 and KILL-PORT-02, so it is the natural home.

**Change.**
```diff
@@ plan:7622 (§54.12) @@
-| Month 6 | G-WEDGE-01; MVC-0 sealed; KILL-WEDGE-02, -06, -08; KILL-VV-01, -03, -04, -05; KILL-GYM-04; KILL-SUB-05; KILL-DATA-04 and KILL-RUNG-01 (no-data arm); the month-6 owner rulings; G-WK-02 starts quarterly | BD-123, BD-125, BD-133, BD-135…BD-142, BD-173, BD-185 |
+| Month 6 | G-WEDGE-01; MVC-0 sealed; KILL-WEDGE-02, -06, -08; KILL-VV-01, -03, -04, -05; KILL-GYM-04; KILL-SUB-05; KILL-DATA-04 and KILL-RUNG-01 (no-data arm); the month-6 owner rulings; G-WK-02 starts quarterly | BD-106, BD-123, BD-125, BD-133, BD-135…BD-142, BD-173, BD-185 |
@@ plan:7944 (BD-068) @@
-| BD-068 | Journeys on every merge; the 14-day freeze; the crate census | WP-31 | BD-065, BD-066, BD-067, BD-027 | `check-journey-coverage` freezes a planted crate absent 14 days (G-SUB-06; KILL-WEDGE-10), and a planted crate that is linked but never called (present in `crates_linked`, absent from `crates_exercised`) is frozen too; receipts carry both sets; the census fires KILL-PORT-02 on a planted early crate; a red journey blocks the merge |
+| BD-068 | Journeys on every merge; the 14-day freeze; the crate census | WP-31 | BD-065, BD-066, BD-067, BD-027 | `check-journey-coverage` freezes a planted crate absent 14 days (G-SUB-06; KILL-WEDGE-10), and a planted crate that is linked but never called (present in `crates_linked`, absent from `crates_exercised`) is frozen too; receipts carry both sets; the census fires KILL-PORT-02 on a planted early crate; a planted formulation-level claim whose evidence cites only proxy gates returns `FCHEM-CLM-PROXY-TRANSFER` and fires KILL-WEDGE-14, while the same claim with one formulation-level measured pair passes; a red journey blocks the merge |
```

## 4. Checked and sound

Each item gives the check, the command that ran it and the result.

1. **Appendix K counts (C9).**
   - Every group header equals its row count.
   - The only exception is G: 162 rows plus the 2 aliases G-FC-0 and G-FC-1. The header says so, and it was settled in R1-cc_1-23.
   - The rows sum to 838, the stated total.
   - The defect is in coverage, not arithmetic (R2-cc_2-01).
2. **Registers against their summaries and K (C11).** Every register row is in K and every K row is in its register.

   | Register | Rows | Split |
   |---|---|---|
   | §50 gates | 95 | G-SUB 11, G-WK 8, G-DATA 17, G-ID 8, G-CLM 7, G-RUNG 15, G-DUR 4, G-PROT 3, G-GYM 15, G-WEDGE 7 |
   | §51 kills | 56 | — |
   | §52 risks | 23 | — |
   | §53 OPEN items | 110 | — |

   The 67 G-VV gates are defined in §48 and are in K. 95 + 67 = 162.
3. **§48.14 staging (C11).** 29 / 46 / 61 / 67 live G-VV gates. The Live column of each §48 row agrees.
4. **Tables and fences (C12, C5).**
   - 342 pipe tables, with every row's cell count equal to its header's.
   - 82 code-fence lines, all paired.
5. **§ references (C14).** All 2,878 resolve to an existing heading or a bold pseudo-section such as **36.1**. None dangles.
6. **Crates (C17, C18, C6, C7).**
   - §44.2 against §54.11: the same crate set, the same rows and the same LOC bands. The first-receipt cells agree, apart from "same" against spelled-out text and "exempt" against "exempt (CGR-06)" (C23).
   - Per-row LOC sums recompute.
   - The 12 / 22 / 26 (25 without io) / 27 main-workspace counts at months 2 / 6 / 12 / 18 agree everywhere they are stated (plan:7443, 7459, 7607, 7951, 8064, 8132). So does the merge alternative, 11 / 18 / 22 / 23 (plan:7562).
   - Every `fchem-*` and `fs-*` name is spelled one way.
   - Every `fs-*` crate the plan names exists in `frankensim/crates` (`comm -23` is empty).
   - §44.2's FD column agrees with §41.4's "Confined to" column, with one ambiguity: FD-02 is confined to "rungs", but §44.2's `fchem-rung-md` lists only FD-18 and FD-19 (C33). Whether rung-md uses fs-evidence directly is **[U]**, so this is not raised.
7. **Months and thresholds (C16, C19, C20).**
   - Every gate and kill month agrees across §50, §51, the owning part and the §54.12 calendar.
   - The OPEN-OWN deadlines in §53.2 equal those in §54.13.
   - Every "month *n* (M*k*)" pairing fits ADR-017's phase ranges: 72 checked. The 3 the script flagged are phase spans such as "M0–M1 (months 0–6)".
   - No gate threshold is stated two ways.
8. **The §56 bead graph (C15, C21).**
   - 191 beads, BD-001…BD-191, none missing; 435 edges.
   - A Kahn sort visits all 191, so the graph is acyclic.
   - The table order is topological.
   - The sources are BD-001 and BD-013; the only sink is BD-180.
   - The longest chains to the phase records are 7 to BD-016, 26 to BD-075, 38 to BD-142 and 45 to BD-180.
   - Each of BD-181…BD-191 sits above its first dependent.
   - No dependency is unknown.
   - Every code bead's "Done when" names a test.
9. **WP ownership and §55.1 "Draws on" (C22).**
   - All 39 WPs own at least one bead, and no bead names an unknown WP.
   - Re-deriving "Draws on" from the §56 edges, while ignoring the phase-control records as §55.0 rule 3 says, reproduces all 39 cells exactly.
   - Pointers into un-numbered ID-index sections are fine. For example, OPEN-SUB-04's "§47.5" points at the Part VII ID index that follows §47.5 (plan:6301, 6308).
10. **Concurrent-edit damage (C10).** I scanned for:
    - duplicated long lines and sentences;
    - doubled words;
    - lower-case paragraph starts;
    - unterminated paragraphs;
    - unbalanced brackets;
    - doubled provenance tags.

    The only duplicates are deliberate restatements: §0.4 against §1.3, and the Tg key tables in §8.2 and §30.5, which agree key for key (C26). No orphaned fragments, half-merged rows or broken tables turned up. The R1 integrations' two inconsistencies are logical, not textual (R2-cc_2-05, -07).
11. **IDs defined twice with different meanings (C10, C27).** Only `FCHEM-REF-301` (R2-cc_2-02), plus PD-15's two senses in BD-034 (R2-cc_2-05). The K "also" restatements otherwise keep their meaning.
12. **§0.3 prefixes (C10).** Every ID token outside labelled provenance citations uses a §0.3 prefix. The exceptions are the refusal areas in R2-cc_2-06 and the A-n labels in R2-cc_2-12.
13. **Appendices A and G.**
    - The glossary has 130 terms, of which 5 are marked † and 68 are marked ⁺. That matches its generated header (plan:8204–8205).
    - The evidence index has 147 rows, E001…E147, none missing or repeated. That matches its header.
14. **Not raised, as house style rather than coherence.** 24 prose lines outside tables exceed 120 characters (C10).

## 5. Commands and scripts

The working directory is `$TMPDIR/cc2_r2/` = `/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/cc2_r2/`. Every script is `python3 <script>`, run on the copy `plan.md`. Nothing was written outside that directory except this file.

| # | Command | Purpose |
|---|---|---|
| C1 | `cmp COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews/snapshots/PLAN_R1.md` | Plan = R1 snapshot (no output) |
| C2 | `cp COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md $TMPDIR/cc2_r2/plan.md` | Working copy |
| C3 | `diff -u planning/reviews/snapshots/PLAN_R0.md plan.md > r0r1.diff` | The R1 changes |
| C4 | `grep -n '^#' plan.md` | Headings map |
| C5 | ``grep -n '^\s*```' plan.md`` | 82 fence lines, paired |
| C6 | `grep -on 'fchem-[a-z0-9{},-]*' plan.md \| cut -d: -f2 \| sort \| uniq -c`; the same for `fs-[a-z0-9-]*` → `fs_used.txt` | Crate-name spellings |
| C7 | `command ls -1 /Users/jemanuel/projects/frankensim/crates > fs_crates.txt; comm -23 fs_used.txt fs_crates.txt` | Every `fs-*` named exists (empty) |
| C8 | `k_ids.py` → `K.json` | Parse App. K rows |
| C9 | `k_counts.py` | K group headers against rows; the 838 total |
| C10 | `scan_ids.py` → `occ.json`; `dupdefs.py`; `damage.py`; `kdef.py`; `kdef2.py` | ID tokens by prefix, undefined IDs, two-meaning IDs, edit-damage scan, K "Defined in" against first occurrence |
| C11 | `registers.py` → `reg_{G,KILL,RISK,OPEN}.json` | §50–§53 rows against summaries and K; G-VV and §48.14 |
| C12 | `tables.py` | 342 tables, cell counts |
| C13 | `refusals.py` → `refusals.json` | Expands the §29.6 and §7.6 catalogues; refusal codes in prose; K FCHEM |
| C14 | `secrefs.py` | 2,878 § references against headings and pseudo-sections |
| C15 | `betkill.py`; `beads.py` → `beads.json` | Bet→kill links (§2, §51.1, §51.2); bead graph |
| C16 | `months.py` → `timing.json`, `calendar.json`; `killsched.py` | Gate and kill months, OPEN-OWN deadlines; kills' measuring beads |
| C17 | `crates.py` | §44.2, §44.3 and §54.11 crate sets, rows and counts |
| C18 | `locsum.py` | LOC sums per row |
| C19 | `calbeads.py` | §54.12 bead pointers against beads |
| C20 | inline `python3 -` (month↔phase regexes) | 72 "month *n* (M*k*)" pairs against ADR-017 |
| C21 | `pg.py '<regex>' [width]` (context grep, used throughout because ugrep refused long regexes) | Targeted lookups |
| C22 | `wpcheck.py`; `wpcheck2.py` | §55.1 Draws-on re-derived from §56 (39 WPs, 0 mismatches) |
| C23 | inline `python3 -` (first-receipt columns of §44.2 and §54.11) | 4 wording-only differences |
| C24 | `idsec.py` | 48 ID→§ pointer pairs; 16 flagged |
| C25 | `idsec_ctx.py`; `grep -n '^### 17.6\|…'` with an inline section-topic scan | Context of the flagged pointers |
| C26 | `keys.py`; `grep -n 'UA-20' plan.md`; `awk 'NR>=3927 && NR<=4137' plan.md \| grep -n 'UA-'` | Property-key tables; UA-20 locations |
| C27 | inline `python3 -` over `refusals.json` and `K.json`; the §38.7, §39.10 and §36 code scans | 133 codes, 43 in K; the 24 uncatalogued PROT, DUR and CLM codes |
| C28 | inline `python3 -` ("CGx-nn fails PD-n" claims in `beads.json` against §48.3–§48.13 rows) | 2 conflicts: BD-034, BD-038 |
| C29 | inline `python3 -` (kill IDs in `beads.json`); `awk … /MR47\|SERVICE-LIFE\|PROXY/` over §56 | Beads measuring KILL-WEDGE-05, -08, -10, -14 |
| C30 | inline `python3 -` (UA and ADR sets: App. F/J against K; uses before K) | The 8 missing IDs |
| C31 | `grep -o '\bUA-[0-9][0-9]\b' plan.md \| sort -u`; `grep -o 'ADR-0[0-9][0-9]' plan.md \| sort -u \| wc -l` | 28 UA IDs; 19 ADR IDs |
| C32 | inline `python3 -` (`A-(10\|[1-9])` tokens; `\| A\d+ ` rows) | 67 A-n tokens on 59 lines; the A1–A11 rows |
| C33 | `fdconf.py` | §44.2 FD column against §41.4 confinement |
| C34 | `grep -n '<text>' planning/reviews/snapshots/PLAN_R0.md` for each finding's quoted text | Inherited or R1-introduced |
| C35 | `grep -n '…' planning/reviews/R1_*_INTEGRATION.md`; `sed -n 236,262p R1_cc_1_INTEGRATION.md` | Prior R1 dispositions (R1-cc_1-17, -22, -23) |
| C36 | `cmp` and `diff planning/reviews/snapshots/PLAN_R1.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md \| grep -c '^[<>]'`; `wc -l`; `ls -l` | The live plan edited mid-review (22:55; 10,131 lines; 240 changed lines) |
| C37 | `verify_diffs.py` (against `plan.md`); `verify_live.py` (the same, against the live plan); `grep -n '^\| Month 6 \|'` | Every `-` and context line in §3 occurs in R1 at the cited line (58/58); 57/58 occur in the live plan |

Also used: `sed -n`/`awk 'NR>=a && NR<=b'` reads of the cited plan lines, to quote the exact current text in §3.

PASS R2 DONE planning/reviews/R2_cc_2.md
