# D1 Proposals Phase B Integration Log — `agy_i1`

- **Integrator:** `agy_i1`
- **Date:** 2026-11-29
- **Source register:** `planning/beads/D1_PROPOSALS.md` (65 entries `D1P-001`…`D1P-065`: 47 `Accept`, 14 `Accept with correction`, 4 `Reject`, 0 `OPEN`; 361 questions: 352 `Default confirmed`, 3 `Overturned`, 6 `Plan defect`)
- **Plan edited:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` — **97** targeted exact-string replacements via `edit_file` (90 from `D1P-001`…`D1P-064` + 7 register-wide bookkeeping edits; zero `sed -i`, zero redirects, zero whole-file rewrites, zero ID renumberings, zero rules loosened)
- **`br` operations applied:** **191** logged operations (4 `br dep add` plan edges, 8 verbatim container Done-when syncs, 16 container label updates, and 163 child/forward-epic alignments; zero `--force`, zero closed/deleted issues, zero commits, zero deleted files)
- **Concurrency discipline observed:**
  1. **Plan wait:** waited until `planning/beads/R2_PROPOSALS_FIX_cod_f1.md` ended with `PASS R2P FIX cod_f1 DONE`, then re-read and verified uniqueness of all 97 hunks against the live post-`cod_f1` plan before applying any plan edit.
  2. **Polisher wait:** edited every bead family only after its active polisher partition (`R3_cc_p3` already free; `R4_cc_p5`, `R3_cc_p1`, `R3_cc_p4`) had cleared that family, using `--lock-timeout 60000 --if-unchanged <updated_at>` on every content rewrite.
- **Integrators' compliance note (`R2_PROPOSALS_BRIEF.md` L28):** On two Done-when replacements (`D1P-028` on `BD-351` and `D1P-023` on `BD-450`), the Phase A register draft mentioned a non-ancestor/non-descendant bead (`BD-082` in `BD-351`, `BD-048` in `BD-450`). During Phase B integration those two parentheticals were tightened (`until the worker passes G-WK-01` in `BD-351`, `the live M1 SlotClaim is rerun on the live plateau bracket at BD-136` in `BD-450`) so **every** bead cited in all 8 changed Done-whens is strictly `SELF`, an `ANCESTOR`, or a `DESCENDANT` (0 unrelated citations).

---

## 1. Register Entry-by-Entry Integration Table (`D1P-001`…`D1P-065` + Bookkeeping)

| Entry | Disposition | Plan Edits | `br` Ops | Summary of Action / Verification |
|---|---|---:|---:|---|
| D1P-001 | Accept | 1 | 0 | Plan updated (L7488); `br` verified aligned (None (`BD-052` children do not repeat the mis-citation; `BD-137.10` legitimately cites `RISK-17`).) |
| D1P-002 | Accept | 3 | 0 | Plan updated (L12653, L12663, L12676); `br` verified aligned (None beyond `BD-017.07` (`fc-bd-017-npz.7`), which already implements the confirmed definition.) |
| D1P-003 | Accept | 2 | 2 | Plan updated (L13908, L13001); `br` updated (BD-088, BD-088.01) |
| D1P-004 | Accept | 1 | 0 | Plan updated (L6414); `br` verified aligned (Confirm `BD-041.03` (`fc-bd-041-dxy.3`) tests `FCHEM-ID-UNKNOWN-COMPOSITION` on `IngredientRef::OpaqueGrade` and `BD-454` (`fc-bd-…) |
| D1P-005 | Accept | 1 | 0 | Plan updated (L8083); `br` verified aligned (Confirm `BD-152` (`fc-bd-152-ukt7`) children test `FCHEM-PROT-NOT-EQUILIBRATED` and `BD-144` (`fc-bd-144-h1oh`) children test `FCH…) |
| D1P-006 | Accept | 1 | 3 | Plan updated (L14184); `br` updated (FW-12, FW-12.01, FW-12.03) |
| D1P-007 | Accept | 1 | 8 | Plan updated (L13141); `br` updated (FW-10.10, FW-12.01, FW-12.03, FW-13.06, FW-14.01, FW-14.10, FW-31.06, FW-32.10) |
| D1P-008 | Reject | 0 | 0 | Skipped (Reject): Pre-containment parent body & stale acceptance-item errors (superseded by containment). |
| D1P-009 | Accept | 0 | 1 | `br` updated (BD-601) |
| D1P-010 | Accept with correction | 0 | 2 | `br` updated (BD-005.04, BD-081.18) |
| D1P-011 | Accept | 1 | 3 | Plan updated (L7238); `br` updated (BD-003.03, BD-003.04, BD-039.01) |
| D1P-012 | Accept with correction | 1 | 8 | Plan updated (L13569); `br` updated (BD-031.04, BD-031.05, BD-035.03, BD-044.03, BD-046.03, BD-049.03, BD-051.03, BD-056.02) |
| D1P-013 | Accept | 1 | 4 | Plan updated (L9585); `br` updated (BD-004.02, BD-004.05, BD-020.03, BD-605.01) |
| D1P-014 | Accept | 0 | 2 | `br` updated (BD-004.04, BD-605.01) |
| D1P-015 | Accept | 1 | 0 | Plan updated (L9490); `br` verified aligned (Confirm `BD-004.05` (`fc-bd-004-vhh.5`) aligns with the clarified §41.3 cell.) |
| D1P-016 | Accept | 1 | 1 | Plan updated (L13758); `br` updated (BD-004) |
| D1P-017 | Accept with correction | 1 | 0 | Plan updated (L9784); `br` verified aligned (None (`BD-004.07` already implements gate outcomes `Unavailable` and `FAIL` with no invented code).) |
| D1P-018 | Accept | 1 | 1 | Plan updated (L9616); `br` updated (BD-020.03) |
| D1P-019 | Accept | 1 | 2 | Plan updated (L13908); `br` updated (BD-088, BD-088.06) |
| D1P-020 | Accept | 1 | 3 | Plan updated (L13867); `br` updated (BD-064, BD-064.06, BD-065.06) |
| D1P-021 | Accept with correction | 1 | 2 | Plan updated (L13877); `br` updated (BD-074, BD-074.05) |
| D1P-022 | Accept with correction | 1 | 2 | Plan updated (L13874); `br` updated (BD-071, BD-071.04) |
| D1P-023 | Accept with correction | 1 | 2 | Plan updated (L13856); `br` updated (BD-450, BD-450.10) |
| D1P-024 | Accept | 1 | 2 | Plan updated (L13937); `br` updated (BD-106, BD-106.06) |
| D1P-025 | Accept with correction | 1 | 51 | Plan updated (L12124); `br` updated (BD-114.09, BD-116.12, BD-116.13, BD-117.14, BD-117.15, BD-118.07, … (51 issues)) |
| D1P-026 | Accept | 1 | 1 | Plan updated (L13962); `br` updated (BD-119) |
| D1P-027 | Accept | 3 | 5 | Plan updated (L8410, L14002, L14017); `br` updated (BD-135, BD-135.11, BD-142, BD-142.02, BD-142.07) |
| D1P-028 | Accept | 1 | 1 | Plan updated (L14000); `br` updated (BD-351) |
| D1P-029 | Reject | 0 | 2 | Skipped (Reject): Reject remaining Lane 2 cross-WP / unrelated-bead edge proposals (`BD-505`, `BD-134`, `BD-104`, `BD-124`). Child cleanup applied: BD-124.05, BD-142.07. |
| D1P-030 | Accept | 1 | 3 | Plan updated (L13575); `br` updated (BD-148.03, BD-187, BD-304) |
| D1P-031 | Accept | 1 | 0 | Plan updated (L8270); `br` verified aligned (Confirm `BD-145`, `BD-152.10`, `BD-153`, `BD-170`, `BD-171`, `BD-172`, and `FW-12.02` use these exact directory paths.) |
| D1P-032 | Accept | 2 | 1 | Plan updated (L799, L913); `br` updated (BD-187.06) |
| D1P-033 | Accept | 1 | 0 | Plan updated (L9373); `br` verified aligned (None (`BD-135.11` already implemented §51.1's wording).) |
| D1P-034 | Accept | 3 | 1 | Plan updated (L14008, L13002, L13002); `br` updated (BD-136) |
| D1P-035 | Accept | 0 | 16 | `br` updated (BD-079, BD-082, BD-087, BD-088, BD-089, BD-146, … (16 issues)) |
| D1P-036 | Accept with correction | 0 | 0 | `br` verified aligned (Confirm `BD-086`, `BD-088`, `BD-091`, and `BD-310` child defaults stand; note `FW-08` owns physical-trace parity and `FW-21/24/25`…) |
| D1P-037 | Reject | 0 | 1 | Skipped (Reject): Skipped §56.6 condition-phased rows (37, 48, 49) and ID-vs-row offset after row 36. Child cleanup applied: FW-07.03. |
| D1P-038 | Accept | 2 | 4 | Plan updated (L14173, L14174); `br` updated (FW-01.10, FW-01.14, FW-02.06, FW-36.10) |
| D1P-039 | Accept | 2 | 11 | Plan updated (L13100, L14182); `br` updated (FW-10.10, FW-11.08, FW-24.13, FW-29.11, FW-30.10, FW-35.06, … (11 issues)) |
| D1P-040 | Accept | 1 | 1 | Plan updated (L3652); `br` updated (FW-01.07) |
| D1P-041 | Accept with correction | 1 | 1 | Plan updated (L12655); `br` updated (FW-02.02) |
| D1P-042 | Accept | 2 | 2 | Plan updated (L6715, L12150); `br` updated (FW-03.02, FW-03.05) |
| D1P-043 | Accept | 1 | 0 | Plan updated (L14176); `br` verified aligned (Confirm `FW-04` children carry ordinal hydrolysis claims, expect `FCHEM-DUR-CHEMICAL-SET`, and seal cohort/hypothesis signatures p…) |
| D1P-044 | Accept | 1 | 1 | Plan updated (L11490); `br` updated (FW-05.04) |
| D1P-045 | Accept | 3 | 4 | Plan updated (L12439, L12210, L12251); `br` updated (FW-06.02, FW-06.03, FW-06.09, FW-07.02) |
| D1P-046 | Accept | 1 | 3 | Plan updated (L14180); `br` updated (FW-08.05, FW-08.08, FW-09.03) |
| D1P-047 | Accept with correction | 0 | 0 | `br` verified aligned (Confirm `FW-10` and `FW-11` children carry these defaults; add polishing cross-reference `FW-10.07 → FW-44.07` (`D1P-063`).) |
| D1P-048 | Accept with correction | 0 | 0 | `br` verified aligned (Confirm `FW-12` and `FW-13` children enforce non-vacuous row-1 `Unavailable` and strict replay-mismatch blocking.) |
| D1P-049 | Accept | 1 | 1 | Plan updated (L14186); `br` updated (FW-14.01) |
| D1P-050 | Accept with correction | 0 | 0 | `br` verified aligned (Confirm `FW-15` children reuse `FCHEM-GYM-VOI-GATED` and enforce pre-sealed calibration criteria.) |
| D1P-051 | Accept | 2 | 2 | Plan updated (L12273, L14188); `br` updated (FW-16.04, FW-16.06) |
| D1P-052 | Accept | 2 | 1 | Plan updated (L4941, L12278); `br` updated (FW-17.03) |
| D1P-053 | Accept | 1 | 1 | Plan updated (L12277); `br` updated (FW-18.05) |
| D1P-054 | Accept | 4 | 2 | Plan updated (L4325, L12742, L14191, L16426); `br` updated (FW-19.01, FW-19.02) |
| D1P-055 | Accept | 1 | 1 | Plan updated (L12283); `br` updated (FW-20.05) |
| D1P-056 | Accept with correction | 1 | 1 | Plan updated (L5650); `br` updated (FW-21.16) |
| D1P-057 | Accept with correction | 0 | 1 | `br` updated (FW-22.03) |
| D1P-058 | Accept | 2 | 2 | Plan updated (L14196, L14198); `br` updated (FW-24.13, FW-26.04) |
| D1P-059 | Accept | 4 | 8 | Plan updated (L1808, L4130, L3529, L4883); `br` updated (FW-27.05, FW-27.07, FW-27.08, FW-28.05, FW-28.09, FW-29.01, FW-29.04, FW-29.09) |
| D1P-060 | Accept | 9 | 10 | Plan updated (L3603, L12298, L12298, L12313, L9088, L9092, L12314, L2051, L12295); `br` updated (FW-30.02, FW-30.03, FW-30.09, FW-30.10, FW-30.11, FW-31.03, … (10 issues)) |
| D1P-061 | Accept | 3 | 9 | Plan updated (L13116, L12315, L14197); `br` updated (FW-25, FW-25.15, FW-33.03, FW-33.05, FW-33.08, FW-33.09, … (9 issues)) |
| D1P-062 | Accept | 1 | 2 | Plan updated (L14211); `br` updated (FW-38.01, FW-38.12) |
| D1P-063 | Accept | 2 | 6 | Plan updated (L12269, L12270); `br` updated (FW-42.05, FW-43.02, FW-43.04, FW-43.05, FW-43.07, FW-44.08) |
| D1P-064 | Accept | 6 | 5 | Plan updated (L3943, L11077, L6407, L6422, L5053, L1675); `br` updated (FW-45.02, FW-45.08, FW-47.04, FW-48.04, FW-48.07) |
| D1P-065 | Reject | 0 | 0 | Skipped (Reject): Non-proposal status notes, inline `Q:` items and `- None.` placeholder inside `## Proposals` sections. |
| BOOKKEEPING | Accept | 7 | 0 | §56.1 edge total `689→693` & D1 edge list; App. K total `1,556→1,571`, PD `205→219` (`PD-620`…`PD-633`), FCHEM `281→282` (`FCHEM-SUB-CHECKPOINT-MISMATCH`) (L13601, L13607, L15544, L16718, L16926, L16959, L17236) |

---

## 2. Overturned & Plan-Defect Questions Integrated (3 Overturned, 6 Plan Defects)

Every Overturned (3) and Plan-defect (6) question from Section 2 of `planning/beads/D1_PROPOSALS.md` has been integrated into both the plan and `br`:

| Ref | Verdict | Linked Entry | Integration Applied |
|---|---|---|---|
| cc_d1 Q#1 (L88) | **Overturned** | D1P-012 | Plan §56.0 rule 2 clarified (`L13559`); blocking `BD-019` wait removed in `BD-031.04/.05`, `BD-035.03`, `BD-044.03`, `BD-046.03`, `BD-049.03`, `BD-051.03`, `BD-056.02` (all 7 families). |
| cc_d1 Q#11 (L129) | **Overturned** | Lead ruling | Verified live in `br` (applied by R3 polisher `cc_p1`): `BD-035.03`, `BD-036.17`, `BD-039.06` carry `kind:receipt` and child's own ref in `bead` log field. |
| cc_f1 Q#1 (L609) | **Overturned** | D1P-037 | Updated `FW-07.03` (`fc-fw-07-qc1z.3`) to cite minted `FW-47`/`FW-48`/`FW-49` by ID; verified no other `FW-01..23` child cites skipped rows 37/48/49 as unminted. |
| cc_e2 Q#33 (L586) | **Plan defect** | D1P-033 | Plan §40.2 (`L9372`) fixed `[F]/[M]` → `[M]` matching §51.1 & §54.10; `BD-135.11` default verified aligned. |
| cc_e2 Q#36 (L593) | **Plan defect** | D1P-034 | Plan §56.4 `BD-136` (`L14004`) and §54.3 (`L12999`) updated to include `CG3-05` worker arm (`BD-089`) in `KILL-WK-03` & No-runner lists; `BD-136` container Done-when synced verbatim. |
| cc_e2 Q#93 (L758) | **Plan defect** | D1P-004 | Plan §29.6 ID row (`L6414`) defines raising rules for `FCHEM-ID-SOURCE-AMBIGUOUS` and `FCHEM-ID-JOINT-SUPPORT` (`BD-454`) and `FCHEM-ID-UNKNOWN-COMPOSITION` (`BD-041`); verified live in `BD-041.03`, `BD-454.04/.05`. |
| cc_e3 Q#2 (L134) | **Plan defect** | D1P-031 | Plan §37.2 tree (`L8269`) adds canonical `j-a-02/`, `j-a-03/`, `j-a-05/`, `j-b-04/`, `j-b-05/` directory names matching `BD-145`, `BD-152.10`, `BD-153`, `BD-170`, `BD-171`, `BD-172`, `FW-12.02`. |
| cc_e3 Q#12 (L170) | **Plan defect** | D1P-032 | Plan §5 (`L799`, `L913`) aligned NS-08 chemical-part refusal to `FCHEM-DUR-CHEMICAL-SET`; `BD-187.06` (`fc-bd-187-ca5r.6`) updated to remove dual-code mismatch note. |
| cc_f2 Q#10 (L179) | **Plan defect** | D1P-059 | Plan §23.3 (`L4883`) `PROT-DSC-60` updated from `≥ 2` to `≥ 3` capsule size fractions (`≥ 2` fitted after holding one out); `FW-29.01` and `FW-29.04` updated to cite §23.3 directly. |

---

## Clause-by-Clause Survival Tables for Every Changed Done-When

Per `R2_PROPOSALS_BRIEF.md` ("Lesson for integrators"), every changed plan/container Done-when (`BD-004`, `BD-088`, `BD-119`, `BD-135`, `BD-136`, `BD-142`, `BD-351`, `BD-450`) is audited clause by clause below, followed by the graph-verified ancestor/descendant proof confirming that **every** bead ID cited in every changed Done-when is strictly `SELF`, an `ANCESTOR`, or a `DESCENDANT` of that bead. No clause was dropped, weakened, or narrowed.

### 1. `BD-004` (`fc-bd-004-vhh`; `D1P-016`)

| Old clause | Result |
|---|---|
| Every §41.4 row under its id with posture, gate and fallback (§41.4 DESIGN) | Verbatim |
| FrankenSim rows FD-01…15 and FD-18 carry the one FrankenSim 40-hex week-1 rev (§41.5), FD-16 and FD-20 their own, and every consumed row among them (all but FD-07, FD-13 and FD-14) its `normal_build_inputs_blake3`, pinning every source used by M0 crates, BD-005, BD-007 and BD-008 before `check-stack-lock` (BD-020) runs | Verbatim |
| Other suite rows (FD-17, FD-19, FD-21…35) stay rev-less until the bump PR that opens their first consumer (§41.6), and a `Cargo.lock` source on a rev-less row fails the check (R3 review) | Clarified split without dropping enforcement: rev-less state verified at `BD-004` by lock-shape validation and enforced against `Cargo.lock` by `check-stack-lock` (`BD-020`'s planted arm, where a `Cargo.lock` source on a rev-less row fails the check; R3 review; beads D1) |
| Root `[patch.crates-io] asupersync` (§42.7) at FD-16's rev, and same patch in `tests/admission-smoke/` with BD-005 (R3 review) | Verbatim |
| Pinning is not admission (FD-04, FD-08/-09/-10/-18, FD-11/-12, FD-06, FD-13/-14) | Verbatim |
| `.deps/frankensim` and `.deps/asupersync` full non-sparse checkouts with matching hashes (OPEN-SUB-01 fallback ready) and the five §32.5 sibling clones | Verbatim |
| G-SUB-01 exact-source restoration and refusal controls (§41.7) | Verbatim |
| Authorized `git bundle` of every FACT-cited FrankenSim revision lacking origin refs, with its digest in the §41.7 source record (R7 review) | Verbatim |

### 2. `BD-088` (`fc-bd-088-m67`; `D1P-003`, `D1P-019`)

| Old clause | Result |
|---|---|
| PROT-TOUCH-01/02, -DSC-01/02, -DMA-01/02, -CS-04 (with both §30.5 keys and GF-03 × ε on original-thickness basis), -CS-01/02 (foils) and -TACK-01 pass `protocol.check` | Strictly extended: `-DSC-01/02` → `-DSC-01/02/03 (PROT-DSC-03 \`thermal_scan\` binding, §23.3; beads D1)`; every other card verbatim |
| G-GYM-01 (GF-01 tan δ 9/11, GF-02a, GF-02b to 0.1 K absolute, GF-03, GF-11 with separate driven-surface/moving-front targets, swapped point failing, and G-VV-CG2-02) | Verbatim |
| GF-54 two-phase subcooled case with its four ledgers closing (10 mm accounting-plane arm included, PD-222 failing) and PD-154 refusing `FCHEM-PROT-SCENARIO-AS-ENVELOPE` | Strictly extended: specifies that the four ledgers close within the CGR-05 ledger-closure tolerance registered by `BD-088` in `fchem-gate-tolerances.toml` before GF-54 runs and reused by `BD-130` (10 mm accounting-plane arm and PD-222 verbatim; PD-154 verbatim) |
| G-VV-CG2-01; G-GYM-02 on synthetic raw traces (PO-GYM-05) | Verbatim |
| G-PROT-01 A-3 (`FCHEM-PROT-FIT-SCOPE`), A-8 (`FCHEM-PROT-OUT-OF-BAND` via `LoweredModel::modulus_checked`), Hongda parity in band; e2e `J0-touch`/initial touch on GF-02b | Verbatim |
| Worker execution through `BD-081`'s client (INV-PROT-01) and qualification-receipt rule until G-WK-01 passes (§43.4) | Verbatim |
| **KILL-WK-03 form** (`BD-016`) and **No-runner form** (`BD-183`), `FCHEM-WK-NOT-ADMITTED` fallback, and measured G-WK-01 miss receipt-only rule | Verbatim |

### 3. `BD-119` (`fc-bd-119-cnj`; `D1P-026`)

| Old clause | Result |
|---|---|
| United atom, no Coulomb, NVT then NPT | Clarified additive scope detail: `United atom (minimal harmonic bonds/angles and Ryckaert–Bellemans torsions for the UA chain; general all-atom bonded terms and electrostatics stay in BD-188; beads D1), no Coulomb, NVT then NPT` |
| velocity-Verlet honest control (PD-10) and planted Newton's-third-law violation (PD-28) | Verbatim |
| TraPPE only as dev-only fixtures (INV-RUNG-15) | Verbatim |
| `check-schedule` shows ≤ 2 probes and no dependents | Verbatim |

### 4. `BD-135` (`fc-bd-135-qdmm`; `D1P-027`)

| Old clause | Result |
|---|---|
| Receipt census shows ≥ 3 distinct `PROT-*` protocol cards green at HEAD with INV-WEDGE-04 fresh receipts (`BD-133`'s GC Tg coupon not counted); otherwise KILL-WEDGE-06 fires | Verbatim |
| *(New additive clause)* | Added: on the admitted-worker path with ≥ 5 benchmarks (`BD-124`), `BD-135` scores F-E2 through `BD-130`'s J-A-01 chain and records `KILL-WEDGE-11`'s final M1 disposition (beads D1) |
| Stage returning `Refused(FCHEM-WK-NOT-ADMITTED)` is not a protocol run in the census | Verbatim |
| **KILL-WK-03 form** (including no-runner, §56.7 item 5): ≥ 3 distinct protocol cards on analytic/synthetic-oracle traces (`BD-088` KILL-WK-03 form), fresh tooling receipts labelled tooling-only, never continuum PASS; < 3 fires KILL-WEDGE-06 | Verbatim |

### 5. `BD-136` (`fc-bd-136-cez7`; `D1P-034`)

| Old clause | Result |
|---|---|
| 17 gates §48.14 adds at M1 (CG0-02 moved to M2), plus CGR-80 (`BD-505`), both arms at HEAD, stochastic envelopes, G-CLM-06 (`BD-502`), candidate-bound `gate_evidence` (`BD-059`), G-RUNG-02 bundle record (M1), `BD-450` live plateau-bracket `GrantSet` rerun (`BD-117`), `G-RUNG-06` rerun on `BD-116` | Verbatim |
| **KILL-WK-03 form:** after G-WK-00 failure, worker arms of CG1-01/03, CG2-01/02 and CG4-03/04 published deferred with blocked owners (`BD-079`, `BD-081`) and live count stated | Strictly extended to cover the omitted CG3-05 worker arm with blocked owner `BD-089` (all existing gates, owners and rules verbatim) |
| **No-runner form** (`BD-183`): close on worker-free arms, list process-backed arms of CG1-01/03, CG2-01/02 and CG4-03/04 as `Unavailable` and deferred, retain bounded `BD-079` tooling receipts, state live count | Strictly extended to include `CG3-05` in the `Unavailable` and deferred process-backed list (all existing arms and rules verbatim) |
| Measured G-WK-01 miss receipt-only rule (§43.4 fail-closed) | Verbatim |

### 6. `BD-142` (`fc-bd-142-vjyv`; `D1P-025`, `D1P-027`)

| Old clause | Result |
|---|---|
| Rows 1–9 of §37.5 PASS or exit on named fallbacks with fresh receipts; 22 crates + worker, or KILL-WK-03 / no-runner record (`BD-016`/`BD-082`/`BD-183`), tooling-proven label, separate built/admitted counts, `BD-078`/`BD-079` open as gated | Verbatim |
| Gate record publishes manifest's expected, executed and deferred gate IDs (§56.7); §54.3 kill checks recorded by name (`KILL-WEDGE-02`, `KILL-GYM-04`, `KILL-DATA-04`, `KILL-RUNG-01`); OPEN-SUB-100/-170 defaults (`KILL-WK-03`, `BD-081` live arms, `KILL-SUB-03` for `macos-dev`, `linux-cgroup2` deferred) | Verbatim |
| M1 gates outside wedge rows recorded from owning beads without becoming wedge rows (`G-CLM-71`, `BD-100` passport rerun on `BD-129`, `G-CLM-73`, `G-ID-04`, `G-ID-70`, `G-DATA-90`, `G-DATA-92`, `G-GYM-100`, `G-GYM-101`, `G-CLM-100`, `G-SUB-104` M1 arms on `BD-084`/`BD-675`/`BD-607`/`BD-608`, `BD-300` worked trace, `G-ID-90 (b)` `Split`/`Merge` arm) | Verbatim |
| *(New additive clauses)* | Added: all M1 `docs/delivery/` `gate_evidence` records written outside `BD-084`'s descendants are ingested into `fchem-ledger` (§50.0), and `BD-135`'s F-E2/`KILL-WEDGE-11` disposition and ancestor M1 hand-offs are recorded at exit |
| Phase review lists the defaults in force (R2 review) | Verbatim |

### 7. `BD-351` (`fc-bd-351-g315`; `D1P-028`)

| Old clause | Result |
|---|---|
| Every compression-set provider declares `admitted_max_strain` with deformation mode; PROT-CS-04 request above it routes to admitted finite-strain/protocol-surrogate provider else refuses `FCHEM-PROT-STRAIN-DOMAIN` (INV-PROT-50) | Verbatim |
| Unit tests at, just below and just above boundary; property test (no linear-Prony above declared strain); metamorphic (`CS_orig = CS_defl × ε`) | Verbatim |
| G-PROT-50 with PD-157 refusing; GF-57 and PD-223 registered as pending fixtures of M3 high-strain arm | Verbatim |
| e2e integration test over fixture J-A-04 PROT-CS-04 requests logs 50% and 90% `FCHEM-PROT-STRAIN-DOMAIN` refusals and small-strain pass in JSON-lines (adopted and rerun inside `data/journeys/j-a-04/` by `BD-186`; beads R1) | Strictly extended with fail-closed unadmitted-worker branch: analytic closed-form GF-03 passes while the worker is unadmitted, with the worker-backed continuum arm recorded `Unavailable` under §43.4 until the worker passes `G-WK-01`; `BD-186` rerun verbatim *(Note: replaced unrelated `BD-082` mention from the register draft with gate `G-WK-01` per `R2_PROPOSALS_BRIEF.md` L28)* |

### 8. `BD-450` (`fc-bd-450-bes`; `D1P-023`)

| Old clause | Result |
|---|---|
| `OperationGrant` (`PriorUse`, `RankGrant`, `ContrastGrant`, `ThresholdGrant`) private constructors, private `GrantSet`, IR-1…IR-4, `registries/permission_policy.toml` (v1) read by `grant()` | Verbatim |
| Unit tests per constructor and IR rule (IR-2 disjoint intervals / `Verified` enclosures with crate-internal fixture checked against live K-VER at `BD-075`; GR-3); compile-fail rejecting `Ord`/`PartialOrd` on `UsePermission` (INV-CLM-70); property over random interval pairs (`FCHEM-CLM-NO-IMPLICATION`); +100 K metamorphic; G-CLM-70 both arms (PD-171); G-CLM-03 grant arms over ≥ 10⁵ DAGs + NL-07 metamorphic; `check-chem-claims` rule 8 | Verbatim |
| e2e integration test over a fixture `J0-network`/network `SlotClaim` with test-only policy fingerprint and fixture rank-agreement record writes `GrantSet` (one `RankGrant`, no contrast or threshold grant) and policy fingerprint in JSON-lines (rerun on the live M1 plateau bracket at `BD-136`, the first bead with `BD-116`, `BD-117` and `BD-450` as ancestors; beads R1, Phase C) | Fixture input type shifted to ancestor `BD-047`'s `ChemClaim` at M0 (avoiding an illegal WP-05 → WP-10 edge) while preserving the exact `GrantSet` assertions, JSON-lines output, and the live M1 `SlotClaim` plateau-bracket rerun at `BD-136` verbatim *(Note: omitted unrelated `BD-048` mention from the register draft per `R2_PROPOSALS_BRIEF.md` L28)* |

### Ancestor / Descendant Verification for Every Bead Cited in Changed Done-Whens

Verified mechanically over the post-D1 §56 bead graph (258 beads, 693 edges) via `scratch/verify_dw_ancestry.py`:

| Changed bead | Every bead cited in final Done-when and its graph relation | Unrelated count |
|---|---|---:|
| `BD-004` | `BD-005` (DESC), `BD-007` (DESC), `BD-008` (DESC), `BD-020` (DESC) | 0 |
| `BD-088` | `BD-016` (ANC), `BD-079` (ANC), `BD-081` (ANC), `BD-088` (SELF), `BD-130` (DESC), `BD-183` (ANC) | 0 |
| `BD-119` | `BD-188` (DESC) | 0 |
| `BD-135` | `BD-088` (ANC), `BD-124` (ANC), `BD-130` (ANC), `BD-133` (ANC), `BD-135` (SELF) | 0 |
| `BD-136` | `BD-059` (ANC), `BD-079` (ANC), `BD-081` (ANC), `BD-089` (ANC), `BD-116` (ANC), `BD-117` (ANC), `BD-183` (ANC), `BD-450` (ANC), `BD-502` (ANC), `BD-505` (ANC) | 0 |
| `BD-142` | `BD-016`, `BD-078`, `BD-079`, `BD-081`, `BD-082`, `BD-084`, `BD-100`, `BD-123`, `BD-129`, `BD-133`, `BD-135`, `BD-183`, `BD-185`, `BD-193`, `BD-300`, `BD-451..454`, `BD-552`, `BD-554..556`, `BD-607..609`, `BD-675` (ALL 27 ANC) | 0 |
| `BD-351` | `BD-186` (DESC) | 0 |
| `BD-450` | `BD-047` (ANC), `BD-075` (DESC), `BD-116` (DESC), `BD-117` (DESC), `BD-136` (DESC), `BD-450` (SELF) | 0 |

---

## 4. Exact Old and New Plan Text (All 97 Targeted Exact-String Replacements)

### Plan Edit 01 — `D1P-001` — §33.1 L7486 RISK-17 -> RISK-12 (live L7488)

**Old:**
```text
(X2 A-06). FrankenSim's LICENSE is MIT with an OpenAI/Anthropic rider (B5; RISK-17 precedent). Whether the rider
```

**New:**
```text
(X2 A-06). FrankenSim's LICENSE is MIT with an OpenAI/Anthropic rider (B5; RISK-12 precedent). Whether the rider
```

### Plan Edit 02 — `D1P-002` — §53.1 OPEN-ID-06 atlas freeze definition (live L12653)

**Old:**
```text
| OPEN-ID-06† | Specimen and durability placement (X-R1-3) | operator | Separate crates (ADR-006) | Confirm at atlas freeze | M0 |
```

**New:**
```text
| OPEN-ID-06† | Specimen and durability placement (X-R1-3) | operator | Separate crates (ADR-006) | Confirm at atlas freeze (BD-017's `registries/schedule.toml` commit; beads D1) | M0 |
```

### Plan Edit 03 — `D1P-002` — §53.1 OPEN-RUNG-17 atlas freeze definition (live L12663)

**Old:**
```text
| Operator ruling at atlas freeze | Month 2 |
```

**New:**
```text
| Operator ruling at atlas freeze (BD-017's `registries/schedule.toml` commit; beads D1) | Month 2 |
```

### Plan Edit 04 — `D1P-002` — §53.1 OPEN-VV-01 decider & atlas freeze definition (live L12676)

**Old:**
```text
| OPEN-VV-01 | One crate map (O-B6-1) | — | **Closed in substance by R1** (ADR-001…014); formally closes at atlas freeze | Atlas freeze | M0 |
```

**New:**
```text
| OPEN-VV-01 | One crate map (O-B6-1) | operator | **Closed in substance by R1** (ADR-001…014); formally closes at atlas freeze (BD-017's `registries/schedule.toml` commit; beads D1) | BD-017's committed `registries/schedule.toml` | M0 |
```

### Plan Edit 05 — `D1P-003` — §56.4 BD-088 add PROT-DSC-03 (live L13908)

**Old:**
```text
| BD-088 | M1 instrument cards and known answers | WP-18 | BD-087, BD-081 | PROT-TOUCH-01/02, -DSC-01/02, -DMA-01/02,
```

**New:**
```text
| BD-088 | M1 instrument cards and known answers | WP-18 | BD-087, BD-081 | PROT-TOUCH-01/02, -DSC-01/02/03 (PROT-DSC-03 `thermal_scan` binding, §23.3; beads D1), -DMA-01/02,
```

### Plan Edit 06 — `D1P-003` — §54.3 L12989 Artifacts add PROT-DSC-03 (live L13001)

**Old:**
```text
with the M1 cards PROT-TOUCH-01/02, PROT-DSC-01/02, PROT-DMA-01/02,
```

**New:**
```text
with the M1 cards PROT-TOUCH-01/02, PROT-DSC-01/02/03, PROT-DMA-01/02,
```

### Plan Edit 07 — `D1P-004` — §29.6 ID row owners & raising rules (live L6414)

**Old:**
```text
| ID | `fchem-formula`, `fchem-registry`, `fchem-specimen`; `fchem-elements` (-UNKNOWN-ELEMENT; with `fchem-admit` for -ISOTOPE-CONVENTION) | §7.6, §8, §13.1, §13.2, §30.8 | FCHEM-ID-MISSING-AXIS · -HISTORY-MISMATCH · -STATE-REQUIRED · -POOLED-METHOD · -UNKNOWN-COMPOSITION · -SOURCE-AMBIGUOUS · -JOINT-SUPPORT ·
```

**New:**
```text
| ID | `fchem-formula`, `fchem-registry`, `fchem-specimen`; `fchem-formulation` (-UNKNOWN-COMPOSITION; beads D1); `fchem-elements` (-UNKNOWN-ELEMENT; with `fchem-admit` for -ISOTOPE-CONVENTION) | §7.6, §8, §13.1, §13.2, §30.8, §31.1 | FCHEM-ID-MISSING-AXIS · -HISTORY-MISMATCH · -STATE-REQUIRED · -POOLED-METHOD · -UNKNOWN-COMPOSITION (`fchem-formulation`: an `IngredientRef::OpaqueGrade` or unverified composition offered where resolved composition is required, §31.1; BD-041; beads D1) · -SOURCE-AMBIGUOUS (`fchem-registry`: multiple eligible cards match a query with no registered disambiguating selector, §8.1; BD-454; beads D1) · -JOINT-SUPPORT (`fchem-registry`: a comparison or model call requiring joint axis support where only disjoint marginal supports exist, §8.1; BD-454; beads D1) ·
```

### Plan Edit 08 — `D1P-005` — §36.5 sorption fitting refusal owners (live L8083)

**Old:**
```text
**36.5 Sorption isotherm fitting (DESIGN).** Equilibrium is declared by a mass-change-rate criterion; points that fail
it are refused. GAB fits reuse the kitchen law-id precedent `gab-sorption-isotherm` (parameters x_m, c0, delta_h_c,
k0, delta_h_k; validity T). A Flory–Huggins fit with chain length runs only through `fchem-thermo-bridge` into
fs-thermochem (UA-08). Without it, the fit is refused.
```

**New:**
```text
**36.5 Sorption isotherm fitting (DESIGN).** Equilibrium is declared by a mass-change-rate criterion; points that fail
it are refused (`FCHEM-PROT-NOT-EQUILIBRATED`; owned at M2 by BD-152 on `Equilibrate` and `PROT-SORP-01/02`, beads D1).
GAB fits reuse the kitchen law-id precedent `gab-sorption-isotherm` (parameters x_m, c0, delta_h_c,
k0, delta_h_k; validity T). A Flory–Huggins fit with chain length runs only through `fchem-thermo-bridge` into
fs-thermochem (UA-08). Without it, the fit is refused (`FCHEM-PROT-FH-NO-BRIDGE`; owned at M2 by BD-144, beads D1; the
`PROT-PERM-01` sorption-and-diffusion workflow lands at M3 in §56.6 row 3).
```

### Plan Edit 09 — `D1P-006` — §56.6 row 12 (FW-12) J-A-05 / TASK-J-A-05-01 & 24-month-cap disposition (live L14184)

**Old:**
```text
| M5 | Registered DUR2/DUR3 checkpoint forecasts, sealed before each checkpoint | WP-07, WP-17, WP-32, WP-33 | OPEN-OWN-08 sets 36 months | G-WEDGE-05 (OPEN-WEDGE-09 default) |
```

**New:**
```text
| M5 (J-A-05 DUR1 measured at M3; KILL-DUR-02 by M4 exit under 24-month cap) | J-A-05 cycling retention (`TASK-J-A-05-01`, measured DUR1 on fixed original composite mass at M3); registered DUR2/DUR3 checkpoint forecasts sealed before each checkpoint (M5); KILL-DUR-02 qualification attempt (beads D1) | WP-07, WP-17, WP-32, WP-33 | M3 measured J-A-05 opens on BD-147 and cycling data; M5 forecasts open when OPEN-OWN-08 sets 36 months (under the 24-month cap, KILL-DUR-02 is recorded `UNMEASURED-KILLED` at the M4 exit, §54.10) | G-WEDGE-05 (OPEN-WEDGE-09 default), or M4-exit cap disposition |
```

### Plan Edit 10 — `D1P-007` — §54.10 L13128 24-month-cap M4-exit rule for M5/M6 kills, OPEN-DUR-80, shorter-H DUR4 (live L13141)

**Old:**
```text
| OPEN-OWN-08 caps at 24 months | Month 6 | The plan ends at G-WEDGE-04; no 36-month DUR4 (a shorter fully ascertained H may qualify, §9.6); M5 and M6 are removed |
```

**New:**
```text
| OPEN-OWN-08 caps at 24 months | Month 6 | The plan ends at G-WEDGE-04; no 36-month DUR4 (a shorter fully ascertained H may qualify and is assembled in the M4 exit record, §9.6); M5 and M6 are removed, and every M5/M6 kill whose forward row does not open (`KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`) is recorded at the M4 exit as `UNMEASURED-KILLED` with status `Unavailable`, with `OPEN-DUR-80`'s governing default recorded beside them (beads D1) |
```

### Plan Edit 11 — `D1P-011` — §32.4 add cache/raw/<source>/ row (live L7238)

**Old:**
```text
| `cache/upstream/<rev>/` | FrankenSim packs compiled by the pinned xtask, by `UpstreamPackRef` | `fchem-pack import-upstream` | Derived; reproducible; not committed | — (already upstream) |
```

**New:**
```text
| `cache/upstream/<rev>/` | FrankenSim packs compiled by the pinned xtask, by `UpstreamPackRef` | `fchem-pack import-upstream` | Derived; reproducible; not committed | — (already upstream) |
| `cache/raw/<source>/` | Raw third-party dataset downloads (e.g., PolyMetriX Zenodo archive, operator-retrieved PubChem subset) before licence-tier admission (§32.4; beads D1) | Operator retrieval / fixture fetchers | Out of git (gitignored); hash-pinned by sidecar; never committed until tier-cleared | `RightsRecord` sidecar + hash pin |
```

### Plan Edit 12 — `D1P-012` — §56.0 rule 2 clarify check-substrate scope (live L13569)

**Old:**
```text
planted defects. Row beads carry no logic, so no code bead is untested.
```

**New:**
```text
planted defects. Row beads carry no logic, so no code bead is untested. `check-substrate` (BD-019) is enforced at BD-019 and CI/phase exits, never as an ancestor wait on non-descendant M0 row or code beads (beads D1).
```

### Plan Edit 13 — `D1P-013` — §41.5 deps_clone_blake3 & normal_build_inputs_blake3 canonical form (live L9585)

**Old:**
```text
normal_build_inputs_blake3 = "<hex>"        # src/, build.rs, [dependencies], [features] (DR-X5-6)
```

**New:**
```text
deps_clone_blake3 = "<hex>"                 # BLAKE3 over sorted `git ls-files` relative paths + raw bytes of the `.deps/` clone (beads D1)
normal_build_inputs_blake3 = "<hex>"        # BLAKE3 over crates sorted by name: sorted `src/**` + `build.rs` paths/bytes and canonical TOML of `[dependencies]`/`[features]` (DR-X5-6; beads D1)
```

### Plan Edit 14 — `D1P-015` — §41.3 V0+ admission gate scope (live L9490)

**Old:**
```text
| frankensim V0+ (FD-05–10, FD-18) | Consume, Tier A\* | fs-vvreg, fs-voi (behind G-GYM-08), fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern, fs-surrogate, fs-rand | same rev | X-R1-8 `cargo metadata`, week 1 | The consuming feature stays off (ADR-016.11) |
```

**New:**
```text
| frankensim V0+ (FD-05–10, FD-18) | Consume, Tier A\* | fs-vvreg, fs-voi (behind G-GYM-08), fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern, fs-surrogate, fs-rand | same rev | X-R1-8 `cargo metadata` (week 1: FD-08/09/10/18); G-SUB-01 smoke (FD-05); G-GYM-08 (FD-06); consumer-gated (FD-07; beads D1) | The consuming feature stays off (ADR-016.11) |
```

### Plan Edit 15 — `D1P-016` — §56.3 BD-004 rev-less row hand-off to BD-020 (live L13758)

**Old:**
```text
the other suite rows (FD-17, FD-19, FD-21…35) stay rev-less until the bump PR that opens their first consumer (§41.6), and a `Cargo.lock` source on a rev-less row fails the check (R3 review).
```

**New:**
```text
the other suite rows (FD-17, FD-19, FD-21…35) stay rev-less until the bump PR that opens their first consumer (§41.6), verified here by lock-shape validation and enforced against `Cargo.lock` by `check-stack-lock` (BD-020's planted arm, where a `Cargo.lock` source on a rev-less row fails the check; R3 review; beads D1).
```

### Plan Edit 16 — `D1P-017` — §41.7 clarify gate FAIL outcomes vs runtime refusal (live L9784)

**Old:**
```text
revision with a usable branch HEAD returns `Unavailable` before compiling; a wrong blob is refused; the authorized
bundle and matching API control pass. A changed relevant input rejects the old receipt, even when the new API compiles.
```

**New:**
```text
revision with a usable branch HEAD returns `Unavailable` before compiling; a wrong blob fails admission (gate outcome `FAIL`, no §29.6 runtime code minted; beads D1); the authorized
bundle and matching API control pass. A changed relevant input fails old-receipt reuse (`FAIL`), even when the new API compiles.
```

### Plan Edit 17 — `D1P-018` — §41.5 Cargo.lock source check scoped to git/path sources (live L9616)

**Old:**
```text
probe's lock through its recorded retirement (R6 review). It checks that every source
matches a row that carries a rev (a suite row gets its rev in the bump PR that opens its first consumer, §41.6), that
```

**New:**
```text
probe's lock through its recorded retirement (R6 review). It checks that every git and path source
matches a row that carries a rev (transitive crates.io registry packages are checked by the lock-change rule §41.6 and the forbidden-package list; a suite row gets its rev in the bump PR that opens its first consumer, §41.6; beads D1), that
```

### Plan Edit 18 — `D1P-019` — §56.4 BD-088 register §38.1 CGR-05 ledger-closure tolerance (live L13908)

**Old:**
```text
GF-54, the two-phase subcooled case, with its four ledgers closing (the 10 mm accounting-plane arm included, PD-222 failing)
```

**New:**
```text
GF-54, the two-phase subcooled case, with its four ledgers closing within the CGR-05 ledger-closure tolerance registered by BD-088 in `fchem-gate-tolerances.toml` before GF-54 runs and reused by BD-130 (the 10 mm accounting-plane arm included, PD-222 failing; beads D1)
```

### Plan Edit 19 — `D1P-020` — §56.3 BD-064 add dep BD-059 (live L13867)

**Old:**
```text
| BD-064 | `xtask journey` runner and the `fchem-vv` journey target | WP-31 | BD-018, BD-058, BD-029, BD-049 |
```

**New:**
```text
| BD-064 | `xtask journey` runner and the `fchem-vv` journey target | WP-31 | BD-018, BD-058, BD-029, BD-049, BD-059 |
```

### Plan Edit 20 — `D1P-021` — §56.3 BD-074 add dep BD-064 (live L13877)

**Old:**
```text
| BD-074 | Delivery records and developer docs, M0 | WP-39 | BD-027, BD-016 |
```

**New:**
```text
| BD-074 | Delivery records and developer docs, M0 | WP-39 | BD-027, BD-016, BD-064 |
```

### Plan Edit 21 — `D1P-022` — §56.3 BD-071 add dep BD-017 (live L13874)

**Old:**
```text
| BD-071 | OPEN-OWN-03, -07, -09 and -13 (c), (d), (e) | WP-37 | BD-001, BD-013 |
```

**New:**
```text
| BD-071 | OPEN-OWN-03, -07, -09 and -13 (c), (d), (e) | WP-37 | BD-001, BD-013, BD-017 |
```

### Plan Edit 22 — `D1P-023` — §56.3 BD-450 SlotClaim -> ChemClaim (live L13856)

**Old:**
```text
e2e: an integration test over a fixture `J0-network`/network `SlotClaim` with a test-only policy fingerprint
```

**New:**
```text
e2e: an integration test over a fixture `J0-network`/network `ChemClaim` (BD-047; the live M1 `SlotClaim` is rerun on the live plateau bracket at BD-136; beads D1) with a test-only policy fingerprint
```

### Plan Edit 23 — `D1P-024` — §56.4 BD-106 add dep BD-102 (live L13937)

**Old:**
```text
| BD-106 | Month-6 red-team campaign | WP-22 | BD-103, BD-105 |
```

**New:**
```text
| BD-106 | Month-6 red-team campaign | WP-22 | BD-103, BD-105, BD-102 |
```

### Plan Edit 24 — `D1P-025` — §50.0 M1 gate-record rule for beads outside BD-084's descendants (live L12124)

**Old:**
```text
- Gate records are `fchem-ledger` entries from M1 and registry `gate_evidence` before; phases follow ADR-017.
```

**New:**
```text
- Gate records are `fchem-ledger` entries from M1 and registry `gate_evidence` before; phases follow ADR-017. M1 gate beads outside `BD-084`'s descendants close on candidate-bound `docs/delivery/` `gate_evidence` records (`BD-063` form) that `BD-142` ingests into `fchem-ledger` at the M1 exit (beads D1).
```

### Plan Edit 25 — `D1P-026` — §56.4 BD-119 UA chain bonded terms (live L13962)

**Old:**
```text
| BD-119 | W7 pilot engine in `probes/w7-md-pilot/` | WP-15 | BD-072, BD-030, BD-009 | United atom, no Coulomb, NVT then NPT;
```

**New:**
```text
| BD-119 | W7 pilot engine in `probes/w7-md-pilot/` | WP-15 | BD-072, BD-030, BD-009 | United atom (minimal harmonic bonds/angles and Ryckaert–Bellemans torsions for the UA chain; general all-atom bonded terms and electrostatics stay in BD-188; beads D1), no Coulomb, NVT then NPT;
```

### Plan Edit 26 — `D1P-027` — §37.5 row 6 name BD-135 as F-E2 scorer (live L8410)

**Old:**
```text
| | 6 | F-E2 (±25% on held-out PCM-composite benchmarks) is scored, given an admitted worker and ≥ 5 rights-cleared benchmarks admitted by month 4 |
```

**New:**
```text
| | 6 | F-E2 (±25% on held-out PCM-composite benchmarks) is scored by BD-135 (the first bead with BD-124, BD-125, BD-130 and BD-082 as ancestors; beads D1), given an admitted worker and ≥ 5 rights-cleared benchmarks admitted by month 4 |
```

### Plan Edit 27 — `D1P-027` — §56.4 BD-135 add F-E2 scoring & KILL-WEDGE-11 disposition (live L14002)

**Old:**
```text
The receipt census shows ≥ 3 distinct `PROT-*` protocol cards green at HEAD with INV-WEDGE-04 fresh receipts (BD-133's GC Tg coupon carries no `PROT-*` card and is not counted toward the 3 protocols; beads R1); otherwise KILL-WEDGE-06 fires.
```

**New:**
```text
The receipt census shows ≥ 3 distinct `PROT-*` protocol cards green at HEAD with INV-WEDGE-04 fresh receipts (BD-133's GC Tg coupon carries no `PROT-*` card and is not counted toward the 3 protocols; beads R1); otherwise KILL-WEDGE-06 fires. On the admitted-worker path with ≥ 5 benchmarks (BD-124), BD-135 scores F-E2 through BD-130's J-A-01 chain and records KILL-WEDGE-11's final M1 disposition (beads D1).
```

### Plan Edit 28 — `D1P-027` — §56.4 BD-142 add ledger ingestion & ancestor hand-offs (live L14017)

**Old:**
```text
the phase review lists the defaults in force (R2 review) |
```

**New:**
```text
all M1 `docs/delivery/` `gate_evidence` records written outside BD-084's descendants are ingested into `fchem-ledger` (§50.0), BD-135's F-E2/KILL-WEDGE-11 disposition and ancestor M1 hand-offs recorded at exit, and the phase review lists the defaults in force (R2 review; beads D1) |
```

### Plan Edit 29 — `D1P-028` — §56.4 BD-351 unadmitted-worker form (live L14000)

**Old:**
```text
logs the 50% and 90% `FCHEM-PROT-STRAIN-DOMAIN` refusals and the small-strain pass in JSON-lines (adopted and rerun inside `data/journeys/j-a-04/` by BD-186; beads R1) |
```

**New:**
```text
logs the 50% and 90% `FCHEM-PROT-STRAIN-DOMAIN` refusals and the small-strain pass in JSON-lines (analytic closed-form GF-03 passes while the worker is unadmitted, with the worker-backed continuum arm recorded `Unavailable` under §43.4 until the worker passes G-WK-01; adopted and rerun inside `data/journeys/j-a-04/` by BD-186; beads R1; beads D1) |
```

### Plan Edit 30 — `D1P-030` — §56.0 rule 3 shared L1 registration convention (live L13575)

**Old:**
```text
the crate must appear in `crates_exercised` within 14 days of crate creation (§44.2;
```

**New:**
```text
the crate must appear in `crates_exercised` within 14 days of crate creation (§44.2; shared L1 `fchem-claim`/`fchem-registry` types, `SlotSpec` entries and refusal codes required by an M2 bead without an upstream owner—such as `ForecastRegistrationRef`/`MechanismBankRef` in BD-147/BD-504, `FCHEM-DUR-CHEMICAL-SET` in BD-187, `initial_water` in BD-304, and cellular input `SlotSpec`s in BD-148/BD-303—are registered by the first consuming bead in topological order under `crate:fchem-claim` and reused by later beads; beads D1;
```

### Plan Edit 31 — `D1P-031` — §37.2 canonical data/journeys/ directory names (live L8270)

**Old:**
```text
├── j-a-04/                        # J-A-04, compression set (BD-186, BD-187; beads R1)
├── j-a-rise/                      # J-A-03 process stage J0-rise (BD-305; beads R1)
```

**New:**
```text
├── j-a-02/                        # J-A-02, PCM thermal recharge (BD-170, BD-400; beads D1)
├── j-a-03/                        # J-A-03, foam mechanical/network stage (BD-145, BD-170; beads D1)
├── j-a-04/                        # J-A-04, compression set (BD-186, BD-187; beads R1)
├── j-a-05/                        # J-A-05, cycling retention (FW-12; beads D1)
├── j-a-rise/                      # J-A-03 process stage J0-rise (BD-305; beads R1)
├── j-b-04/                        # J-B-04, tack / surface-haptics screening (BD-171; beads D1)
├── j-b-05/                        # J-B-05, coating durability & mechanism discrimination (BD-172; beads D1)
```

### Plan Edit 32 — `D1P-032` — §5 L799 NS-08 summary table code (live L799)

**Old:**
```text
| NS-08 | "Give me years of life" for the foam | Product engineer | M2 shell; M5 scored | Forecast object; Estimated (physical set) | FCHEM-DUR-SERVICE-LIFE, FCHEM-PROT-NO-ADMITTED-RUNG, FCHEM-DUR-MECHANISM-CHANGE |
```

**New:**
```text
| NS-08 | "Give me years of life" for the foam | Product engineer | M2 shell; M5 scored | Forecast object; Estimated (physical set) | FCHEM-DUR-SERVICE-LIFE, FCHEM-DUR-CHEMICAL-SET, FCHEM-DUR-MECHANISM-CHANGE |
```

### Plan Edit 33 — `D1P-032` — §5 L913 NS-08 prose code (live L913)

**Old:**
```text
part (network breakdown and re-formation under held strain; C086) refused with `FCHEM-PROT-NO-ADMITTED-RUNG`, naming
the coupon test;
```

**New:**
```text
part (network breakdown and re-formation under held strain; C086) refused with `FCHEM-DUR-CHEMICAL-SET` (beads D1), naming
the coupon test;
```

### Plan Edit 34 — `D1P-033` — §40.2 L9364 KILL-WEDGE-06 [F]/[M] -> [M] (live L9373)

**Old:**
```text
| Month 6 | KILL-WEDGE-06 (< 3 protocols green) and KILL-VV-01 (< half the wedge rows green) | Freeze new crates and all [F]/[M] lanes |
```

**New:**
```text
| Month 6 | KILL-WEDGE-06 (< 3 protocols green) and KILL-VV-01 (< half the wedge rows green) | Freeze new crates, new rows and all [M] lanes (per §54.10; beads D1) |
```

### Plan Edit 35 — `D1P-034` — §56.4 BD-136 include CG3-05 worker arm in KILL-WK-03 / No-runner deferrals (live L14008)

**Old:**
```text
**KILL-WK-03 form:** after a G-WK-00 failure, the worker arms of CG1-01/03, CG2-01/02 and CG4-03/04 are published deferred with their blocked owners (BD-079 for CG1/CG2, BD-081 for CG4's live arms) and the live count is stated for the branch (§54.0 rule 2); under BD-183's **No-runner form**, close on the worker-free arms, list the process-backed arms of CG1-01/03, CG2-01/02 and CG4-03/04 as `Unavailable` and deferred,
```

**New:**
```text
**KILL-WK-03 form:** after a G-WK-00 failure, the worker arms of CG1-01/03, CG2-01/02, CG3-05 and CG4-03/04 are published deferred with their blocked owners (BD-079 for CG1/CG2, BD-089 for CG3-05's worker arm, BD-081 for CG4's live arms; beads D1) and the live count is stated for the branch (§54.0 rule 2); under BD-183's **No-runner form**, close on the worker-free arms, list the process-backed arms of CG1-01/03, CG2-01/02, CG3-05 and CG4-03/04 as `Unavailable` and deferred,
```

### Plan Edit 36 — `D1P-034` — §54.3 L12990 include CG3-05 worker arm & BD-089 in KILL-WK-03 / No-runner list (live L13002)

**Old:**
```text
and, after a G-WK-00 failure, G-DATA-07 and the worker arms of CG1-01/03 and CG2-01/02 as deferred with owner BD-079, along with CG4-03/04's live arms with owner BD-081 (BD-136).
```

**New:**
```text
and, after a G-WK-00 failure, G-DATA-07 and the worker arms of CG1-01/03 and CG2-01/02 as deferred with owner BD-079, CG3-05's worker arm with owner BD-089, and CG4-03/04's live arms with owner BD-081 (BD-136; beads D1).
```

### Plan Edit 37 — `D1P-034` — §54.3 L12990 add BD-089 to no-runner affected-beads list (live L13002)

**Old:**
```text
(§46.1; BD-183, BD-606, BD-081, BD-082, BD-088, BD-097, BD-110, BD-120, BD-130, BD-132, BD-136, BD-186 and BD-607).
```

**New:**
```text
(§46.1; BD-183, BD-606, BD-081, BD-082, BD-088, BD-089, BD-097, BD-110, BD-120, BD-130, BD-132, BD-136, BD-186 and BD-607).
```

### Plan Edit 38 — `D1P-038` — §56.6 row 1 (FW-01) clarify overlap with row 36 (FW-36) & G-RUNG-07 re-run (live L14173)

**Old:**
```text
| M3 | `fchem-rung-md` at united-atom scope (all-atom only if K2 granted entry), the G-RUNG-05 battery, the MD parts of CG3-09, CG4-02, CG5-05 and CGX-03 (CG3-09 and CG5-05 under their CGR-80 operating-characteristic envelopes with dispersed starting states; R3X review, EP-20); the probe folded in or frozen | WP-15, WP-28 | BD-120 (BET-09 passed) opens the row; BD-174 sets its scope; if KILL-RUNG-04 fired, the row stays gated until a passing G-RUNG-07 re-run | G-RUNG-05; all 74 tier gates live |
```

**New:**
```text
| M3 | `fchem-rung-md` at united-atom scope (all-atom only if K2 granted entry; FD-19 `fsci-fft` admitted before SPME builds), the core G-RUNG-05 battery (OpenMM parity planted defect PD-169, §17.1), the MD parts of CG3-09, CG4-02, CG5-05 and CGX-03 (CG3-09 and CG5-05 under their CGR-80 operating-characteristic envelopes with dispersed starting states; R3X review, EP-20); the probe folded in or frozen (row 36 adds CG2-60/61, CG3-60/61 and `SpatialCure`, and the 74-gate census closes jointly with row 36; beads D1) | WP-15, WP-28 | BD-120 (BET-09 passed) opens the row; BD-174 sets its scope; if KILL-RUNG-04 fired, the row stays gated until a passing G-RUNG-07 re-run owned by WP-15 | Core G-RUNG-05; 74 tier gates live jointly with row 36 |
```

### Plan Edit 39 — `D1P-038` — §56.6 row 2 (FW-02) W2 network-build precondition (live L14174)

**Old:**
```text
| M3 | SR3 per-slot admission: W3 first, then W1; W2 a ≤ 2-pair advisory pilot | WP-10, WP-15 | G-RUNG-05 | G-RUNG-06 per slot; G-WEDGE-03 row 1 |
```

**New:**
```text
| M3 | SR3 per-slot admission: W3 first, then W1; W2 a ≤ 2-pair advisory pilot (network-cell W2 opens only after row 36's graph-first builder passes; beads D1) | WP-10, WP-15 | G-RUNG-05 (and row 36's builder for network W2) | G-RUNG-06 per slot; G-WEDGE-03 row 1 |
```

### Plan Edit 40 — `D1P-039` — §54.9 M3/M4 recorder rule & M2-bead rows (live L13100)

**Old:**
```text
and G-WEDGE-04 row 5 checks it at the M4 exit for every module whose
kill is due there; a module whose kill falls later is recorded as a design with its opening condition.
```

**New:**
```text
and G-WEDGE-04 row 5 checks it at the M4 exit for every module whose
kill is due there (where an M2 or M3 bead builds the module, the M4 exit assembler in §56.6 row 10 records its month-24 graduation/shelving entry in BD-175's table, keeping the M3 bead free to close at M3; beads D1); a module whose kill falls later is recorded as a design with its opening condition.
```

### Plan Edit 41 — `D1P-039` — §56.6 row 10 (FW-10) clarify M4 assembler & row 41 K-PROMO link (live L14182)

**Old:**
```text
K-PROMO after G-CLM-05, with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050) and its L12 arm; the verification bundle, completed independently of ER-V | WP-06, WP-07 | The sealed registration and outcome availability for each attempt | G-WEDGE-04 rows 1–4, row 4's no-ER-V fallback where needed |
```

**New:**
```text
K-PROMO admission after G-CLM-05 (coordinated with §56.6 row 41 for live endpoint confirmation), with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050) and its L12 arm; the verification bundle (exported via row 44's replay capsules when available), completed independently of ER-V; assembles the unified M4 exit record from rows 7, 11 and the §54.9 module verdicts (beads D1) | WP-06, WP-07 | The sealed registration and outcome availability for each attempt | G-WEDGE-04 rows 1–4, row 4's no-ER-V fallback where needed; unified M4 exit record |
```

### Plan Edit 42 — `D1P-040` — §17.1 add c_p and k MD analyses (live L3652)

**Old:**
```text
and a Fickian-regime detector (log-log MSD slope near 1, else `FCHEM-RUNG-NON-FICKIAN`; Bujok's slopes were "significantly lower than 1", C104); Tg_MD(q, protocol) by bilinear fit | CG3-09; CG5-05 |
```

**New:**
```text
and a Fickian-regime detector (log-log MSD slope near 1, else `FCHEM-RUNG-NON-FICKIAN`; Bujok's slopes were "significantly lower than 1", C104); Tg_MD(q, protocol) by bilinear fit; isobaric heat capacity c_p (enthalpy fluctuation or finite-difference ⟨H⟩(T)) and thermal conductivity k (Green–Kubo heat-flux autocorrelation or NEMD) for CG2-08 (beads D1) | CG2-08; CG3-09; CG5-05 |
```

### Plan Edit 43 — `D1P-041` — §53.1 OPEN-RUNG-02 sealed pass criterion (live L12655)

**Old:**
```text
| Offline test of library charges, QEq and NAGL-style charges against RESP/AM1-BCC fixtures on 15 urethane/ester/plasticizer molecules | Before W3 (≥ M3) |
```

**New:**
```text
| Offline test of library charges, QEq and NAGL-style charges against RESP/AM1-BCC fixtures on 15 urethane/ester/plasticizer molecules, with MAE/RMSE thresholds on partial charges, molecular dipole and condensed-phase density sealed before evaluation (beads D1) | Before W3 (≥ M3) |
```

### Plan Edit 44 — `D1P-042` — §30.5 add PROT-PERM-01 keys row (live L6715)

**Old:**
```text
| `water_vapour_resistance`, `thermal_resistance`, `air_permeability`, `evaporative_heat_flux` | J-A's heat–moisture–airflow comfort mode (§38.10; R3X review, S23). Consumer: TASK-J-A-60-01 via PROT-COMF-60 | `temperature`, `relative_humidity`, `air_velocity`, `compressive_strain`, `specimen_thickness`, `sweat_rate` |
```

**New:**
```text
| `water_vapour_resistance`, `thermal_resistance`, `air_permeability`, `evaporative_heat_flux` | J-A's heat–moisture–airflow comfort mode (§38.10; R3X review, S23). Consumer: TASK-J-A-60-01 via PROT-COMF-60 | `temperature`, `relative_humidity`, `air_velocity`, `compressive_strain`, `specimen_thickness`, `sweat_rate` |
| `permeability_steady`, `diffusion_fick_mutual`, `solubility_henry` | Permeation-cell steady flux, mutual Fick D (`DiffusionKind::FickMutual`, declared frame/basis) and solubility S (§23.3; beads D1). Consumer: PROT-PERM-01 on `diffusion_cell` | `permeant`, `temperature`, `upstream_pressure`, `downstream_pressure`, `relative_humidity`, `specimen_thickness`, `frame`, `concentration_basis` |
```

### Plan Edit 45 — `D1P-042` — §50.1 G-ID-07 identity-partition parity & fixture source (live L12150)

**Old:**
```text
| G-ID-07† | Chemistry parity (G-B7-CHEM) | `fchem-molgraph`, `fchem-polymer`, `fchem-io` | M3 | 100% pass on ≥ 5,000-molecule offline RDKit fixtures (permutation-invariant canonical SMILES, rings, stereo, the SMARTS subset), the BigSMILES grammar suite, zero SD-tag laundering; fixtures per CGO-02 | Fixture run | Disagreement → bead (CGO-04); affected rows `ungated` |
```

**New:**
```text
| G-ID-07† | Chemistry parity (G-B7-CHEM) | `fchem-molgraph`, `fchem-polymer`, `fchem-io` | M3 | 100% pass on ≥ 5,000-molecule offline RDKit fixtures (T-OPEN pinned PolyMetriX + NIH-origin PubChem subset; parity is exact identity-partition equivalence—two inputs share canonical SMILES in FrankenChemistry iff they do in RDKit—plus identical ring, stereo and SMARTS-subset semantics, not RDKit byte equality; beads D1), the BigSMILES grammar suite, zero SD-tag laundering; fixtures per CGO-02 | Fixture run | Disagreement → bead (CGO-04); affected rows `ungated` |
```

### Plan Edit 46 — `D1P-043` — §56.6 row 4 (FW-04) ordinal hydrolysis claims (live L14176)

**Old:**
```text
| M3 | Compression-set and coating mechanism discrimination journeys (J-A-04, J-B-05): the discrimination step only, since J-A-04's physical stage is M1 (BD-186) and its physical scoring or typed refusal M2 (BD-187) | WP-17, WP-32, WP-33 | Dry and humid aging data; exposure markers | G-WEDGE-03 rows 4–5 |
```

**New:**
```text
| M3 | Compression-set and coating mechanism discrimination journeys (J-A-04, J-B-05; ordinal hydrolysis claims from measured rates, §40.2, §54.5; row-4 refusal code `FCHEM-DUR-CHEMICAL-SET`; beads D1): the discrimination step only, since J-A-04's physical stage is M1 (BD-186) and its physical scoring or typed refusal M2 (BD-187) | WP-17, WP-32, WP-33 | Dry and humid aging data; exposure markers (minimum cohort and hypothesis signatures sealed before opening) | G-WEDGE-03 rows 4–5 |
```

### Plan Edit 47 — `D1P-044` — §48.2 add 0.05 FPR worked CGR-80 count (n=200 -> <=18; n=500 -> <=38) (live L11490)

**Old:**
```text
  0.181; a planted arm with power 0.90 over 200 seeds is accepted at ≥ 170 detections (P[X < 170] = 0.0095), and a
  power-0.8 detector passes with probability 0.043 (G-VV-CGR-80).
```

**New:**
```text
  0.181; a planted arm with power 0.90 over 200 seeds is accepted at ≥ 170 detections (P[X < 170] = 0.0095), and a
  power-0.8 detector passes with probability 0.043; a ≤ 0.05 false-positive arm over 200 seeds is accepted at ≤ 18
  false positives (P[X > 18] = 0.0058 at p = 0.05; a 0.10-FPR detector passes with probability 0.372, or ≤ 38 over
  500 seeds, P[X > 38] = 0.0046, passing a 0.10-FPR detector with probability 0.039; G-VV-CGR-80; beads D1).
```

### Plan Edit 48 — `D1P-045` — §51.1 KILL-WEDGE-07 frankenjax FD-23 out-of-workspace rule & benchmark spec (live L12439)

**Old:**
```text
| KILL-WEDGE-07 | KILL-B5-07 | frankentorch or frankenjax fails gradient check, determinism or API stability on a 1,000-polymer regression benchmark | Benchmark | Months 12–14 | ML surrogates and MLIPs stay off the critical path; native baselines only |
```

**New:**
```text
| KILL-WEDGE-07 | KILL-B5-07 | frankentorch (or frankenjax in a separate off-graph evaluation workspace, since FD-23 keeps frankenjax unadmitted in the main workspace; benchmark dataset, target, split and tolerances sealed before run, reusing the expired W7 probe slot after month-12 K2; beads D1) fails gradient check, determinism or API stability on a 1,000-polymer regression benchmark | Benchmark | Months 12–14 | ML surrogates and MLIPs stay off the critical path; native baselines only |
```

### Plan Edit 49 — `D1P-045` — §50.2 G-CLM-01 add PD-620 (live L12210)

**Old:**
```text
Magnitude arm, for `AnchoredDelta`: §25.8's predeclared δ, p₀ and exact lower bound | Sealed scored pairs and separate arm receipts | KILL-GYM-03 |
```

**New:**
```text
Magnitude arm, for `AnchoredDelta`: §25.8's predeclared δ, p₀ and exact lower bound; PD-620 (planted below-threshold scorer per arm) fails (beads D1) | Sealed scored pairs and separate arm receipts | KILL-GYM-03 |
```

### Plan Edit 50 — `D1P-045` — §50.2 G-RUNG-08 add PD-621 (live L12251)

**Old:**
```text
| G-RUNG-08† | SRM-QM within-family test (§18.4) | SRM-QM lane | After lane entry (G-RUNG-11) | SRM-QM offline within-family test (BET-11) | §18.1 | KILL-RUNG-05 |
```

**New:**
```text
| G-RUNG-08† | SRM-QM within-family test (§18.4) | SRM-QM lane | After lane entry (G-RUNG-11) | SRM-QM offline within-family test (BET-11; reference dataset pinned before run; PD-621 planted inverted/scrambled barrier ordering fails; harness reuses an expired off-graph probe slot under ADR-016.8; beads D1) | §18.1 | KILL-RUNG-05 |
```

### Plan Edit 51 — `D1P-046` — §56.6 row 8 (FW-08) add unfunded Closes-on form (live L14180)

**Old:**
```text
| M3–M4 | MVC-2 if OPEN-OWN-06 funds it; the lab round-trip kit on real coupons (a pilot: its 6–10 coupons cannot pass G-CLM-05, §34.3) | WP-35 | OPEN-OWN-06 ruling | MVC-2 sealed by month 24 |
```

**New:**
```text
| M3–M4 | MVC-2 if OPEN-OWN-06 funds it (and G-WEDGE-03 row 3's L4 assimilation attempt on MVC-2); the lab round-trip kit on real coupons (a pilot: its 6–10 coupons cannot pass G-CLM-05, §34.3; ER-V or rate requests on MVC-2 coupons alone refuse `FCHEM-CLM-INSUFFICIENT-CLUSTERS`) | WP-35 | OPEN-OWN-06 ruling | MVC-2 sealed by month 24, or unfunded `NoClaim`/`Unavailable` disposition recorded when OPEN-OWN-06's default governs (beads D1) |
```

### Plan Edit 52 — `D1P-049` — §56.6 row 14 (FW-14) break circular Opens-on G-WEDGE-05 (live L14186)

**Old:**
```text
| WP-17, WP-07 | G-DUR-80 green (BD-504); G-WEDGE-05; at least one DUR3 `AccelerationMapping` admitted for the endpoint and family | An owner-approved policy amendment with its own admission gate, or OPEN-DUR-80's default recorded at the G-WEDGE-05 exit |
```

**New:**
```text
| WP-17, WP-07 | G-DUR-80 green (BD-504); M5 DUR2/DUR3 checkpoint series under way (OPEN-OWN-08 sets 36 months; DUR3 `AccelerationMapping` admission attempted in §56.6 row 12; under the 24-month cap, OPEN-DUR-80's default is recorded at the M4 exit, §54.10; beads D1) | An owner-approved policy amendment with its own admission gate (explicitly reconciling NONGOAL-01/INV-DUR-01), or OPEN-DUR-80's default recorded at the G-WEDGE-05 exit |
```

### Plan Edit 53 — `D1P-051` — §50.2 G-RUNG-50 add coupled-transport PD-622 (live L12273)

**Old:**
```text
and the constrained virtual-work identity holds (R6X review, S01); mass closes; PD-150 and PD-410 fail | Fixture suite |
```

**New:**
```text
and the constrained virtual-work identity holds (R6X review, S01); mass closes to 1e-12 relative on computed fixtures and dissipation ≥ 0 once transport is coupled (PD-622 negative-dissipation / leaked-mass transport mutant fails; beads D1); PD-150 and PD-410 fail | Fixture suite |
```

### Plan Edit 54 — `D1P-051` — §56.6 row 16 host-dependent clause (live L14188)

**Old:**
```text
| WP-13 | BD-352; OPEN-RUNG-50 ruling | G-RUNG-50 coupled-transport arm; G-RUNG-51 moving-domain arm (PD-417 fails) |
```

**New:**
```text
| WP-13 | BD-352; OPEN-RUNG-50 ruling (upstream UA-50 route also requires an admitted worker on a BD-606-qualified host; 1-D local fallback stays worker-free; beads D1) | G-RUNG-50 coupled-transport arm; G-RUNG-51 moving-domain arm (PD-417 fails; moving-boundary mass balance closes to 1e-12 relative on computed fixtures) |
```

### Plan Edit 55 — `D1P-052` — §23.5 L4941 GF-57 finite-strain owner only (not surrogate) & PD-624 (live L4941)

**Old:**
```text
GF-57 (the finite-strain owner recovers GF-03 as strain → 0) runs when UA-51 or a surrogate exists (§56.6);
```

**New:**
```text
GF-57 (the finite-strain owner recovers GF-03 as strain → 0; PD-624 finite-strain provider failing the small-strain GF-03 limit fails; beads D1) runs when a finite-strain owner (UA-51) exists (a protocol surrogate serves only its own fixed strain and never runs GF-57; §56.6);
```

### Plan Edit 56 — `D1P-052` — §50.2 G-PROT-50 add PD-624 (live L12278)

**Old:**
```text
GF-57 (the finite-strain owner, when it exists, recovers GF-03 as strain → 0);
```

**New:**
```text
GF-57 (the finite-strain owner, when UA-51 exists, recovers GF-03 as strain → 0; PD-624 fails; protocol surrogates never run GF-57; beads D1);
```

### Plan Edit 57 — `D1P-053` — §50.2 G-DUR-50 add PD-625 & measured closure tolerance (live L12277)

**Old:**
```text
GF-53: ethanol/IPA exposure and drying, oil and wipe, sealed reversible repartition; PD-153 fails both ways;
```

**New:**
```text
GF-53: ethanol/IPA exposure and drying, oil and wipe, sealed reversible repartition (measured-card closure within combined measurement uncertainty sealed before scoring; PD-625 unbooked wipe mass on arm (b) fails; beads D1); PD-153 fails both ways;
```

### Plan Edit 58 — `D1P-054` — §20A.5 L4325 worker request kind -> Describe capability operation (live L4325)

**Old:**
```text
reaction-source law node offered upstream as UA-20). It lowers through `worker.call` as one new worker request kind
```

**New:**
```text
reaction-source law node offered upstream as UA-20). It lowers through `worker.call` as one new `Describe`-declared worker capability operation under §43.6's seven control verbs (never a new frame kind; beads D1)
```

### Plan Edit 59 — `D1P-054` — §53.1 OPEN-RUNG-40 worker request kind -> capability operation (live L12742)

**Old:**
```text
| OPEN-RUNG-40† | Does SRP's 1-D through-thickness path take one new worker request kind (fs-thermal scalar diffusion with a `fchem-laws` reaction source)? (§20A.5; R3X review, S01) |
```

**New:**
```text
| OPEN-RUNG-40† | Does SRP's 1-D through-thickness path take one new `Describe`-declared worker capability operation under §43.6 (fs-thermal scalar diffusion with a `fchem-laws` reaction source)? (§20A.5; R3X review, S01; beads D1) |
```

### Plan Edit 60 — `D1P-054` — §56.6 row 19 capability operation & non-moot Opens-on (live L14191)

**Old:**
```text
| M3 | SRP's 1-D through-thickness path: one worker request kind over fs-thermal scalar diffusion with a `fchem-laws` reaction-source adapter, the per-balance reduction refusals narrowed accordingly, MMS rows for the coupled source declared as data (R3X review, S01); `UniformTSpatialSpecies` (0-D temperature with species and conversion profiles on a declared kinematic form) and G-RUNG-491's M3 arm (R6X review, S11) | WP-40, WP-26 | OPEN-RUNG-40 adds the kind (ADR naming consumer and journey step), and an admitted worker is available on a BD-606-qualified runner (§46.1) |
```

**New:**
```text
| M3 | SRP's 1-D through-thickness path: one new `Describe`-declared worker capability operation (§43.6; never a new control verb) over fs-thermal scalar diffusion with a `fchem-laws` reaction-source adapter, the per-balance reduction refusals narrowed accordingly, MMS rows for the coupled source declared as data (R3X review, S01; beads D1); `UniformTSpatialSpecies` (0-D temperature with species and conversion profiles on a declared kinematic form) and G-RUNG-491's M3 arm (R6X review, S11) | WP-40, WP-26 | OPEN-RUNG-40 adds the capability operation (ADR naming consumer and journey step); live worker measurements require an admitted worker on a BD-606-qualified runner (§46.1), else close `Unavailable` |
```

### Plan Edit 61 — `D1P-054` — App K OPEN-RUNG-40 meaning (live L16426)

**Old:**
```text
| OPEN-RUNG-40 | One worker request kind for SRP's 1-D path | §20A.7 (also §53.1) |
```

**New:**
```text
| OPEN-RUNG-40 | One Describe worker capability operation for SRP's 1-D path | §20A.7 (also §53.1) |
```

### Plan Edit 62 — `D1P-055` — §50.2 G-RUNG-42 add PD-623 & sealed decision rule (live L12283)

**Old:**
```text
GF-45 (the early-time contact transient of a layered body equals the semi-infinite top-layer transient) passes | Sealed test record |
```

**New:**
```text
GF-45 (the early-time contact transient of a layered body equals the semi-infinite top-layer transient) passes; PD-623 (over-inventory layered design or interface resistance folded into bulk k) fails; effect size, power and units sealed before scoring (beads D1) | Sealed test record |
```

### Plan Edit 63 — `D1P-056` — §26.6 L5651 interval-relaxed outer LP for Sound enclosure (live L5650)

**Old:**
```text
is compatible too, and a linear
  program over nonnegative spectral weights on a dense τ grid gives set minima of `1.49907` MPa for `E(10 s)` and
  `1.1464` MPa for `E(4,000 s)` (computed, python3; R7 review).
```

**New:**
```text
is compatible too, and a linear
  program over nonnegative spectral weights on a dense τ grid gives grid-restricted values of `1.49907` MPa for `E(10 s)` and
  `1.1464` MPa for `E(4,000 s)` (computed, python3; R7 review); because a finite grid is an inner restriction of the continuous cone, a `Sound` outer enclosure (`G-GYM-511`) relaxes the kernel constraints over each τ-interval `[τ_j, τ_{j+1}]` using monotone/interval bounds on `e^{-t/τ}` and the dynamic kernels plus tail bounds (or a certified dual bound; beads D1).
```

### Plan Edit 64 — `D1P-058` — §56.6 row 24 (FW-24) transfer-arm date & MVC Opens-on (live L14196)

**Old:**
```text
| WP-40, WP-41 | BD-309; the relevant lane entries | G-GYM-40 (p) (KILL-GYM-40); G-GYM-43 (b); G-GYM-510 (KILL-GYM-510); G-GYM-511 (KILL-GYM-511); G-ID-40; G-RUNG-40 transfer arm; G-GYM-46; G-GYM-45 (synthetic; BET-180) |
```

**New:**
```text
| WP-40, WP-41 | BD-309; the relevant lane entries; measured cards from MVC-1 or MVC-2 (§56.6 row 8; else flagship arms `Unavailable`) | G-GYM-40 (p) (KILL-GYM-40); G-GYM-43 (b); G-GYM-510 (KILL-GYM-510); G-GYM-511 (KILL-GYM-511); G-ID-40; G-RUNG-40 transfer arm (scored by the M5 exit; KILL-RUNG-40's transfer arm decided there; beads D1); G-GYM-46; G-GYM-45 (synthetic; BET-180) |
```

### Plan Edit 65 — `D1P-058` — §56.6 row 26 (FW-26) name MD engine (live L14198)

**Old:**
```text
| WP-15, WP-39 | BD-553; the SR3 row open (BD-120) | G-CLM-90 |
```

**New:**
```text
| WP-15, WP-39 | BD-553; `fchem-rung-md` (§56.6 row 1) or the live BD-402-passing probe engine (BD-120; gas-phase leg `Unavailable` if it exceeds RULE 1.1; beads D1) | G-CLM-90 |
```

### Plan Edit 66 — `D1P-059` — §9.3.1 structural-relaxation card admission & refusal (live L1808)

**Old:**
```text
Without an admitted card the structural slot is a recorded state with no response coupling.
```

**New:**
```text
A structural-relaxation card is admitted for its family only when G-DUR-60's held-out check passes on measured family data (never on synthetic data alone); without an admitted card the structural slot is a recorded state with no response coupling, and any readout requiring coupling refuses `FCHEM-PROT-NO-PHYSICS` naming the missing card (beads D1).
```

### Plan Edit 67 — `D1P-059` — §20.4 stage 2 & evolving-state refusals (live L4130)

**Old:**
```text
discrepancy, and never across a Tg band that no measured isotherm brackets.
```

**New:**
```text
discrepancy, and never across a Tg band that no measured isotherm brackets (else `FCHEM-PROT-THROUGH-TG`; an evolving-state evaluation without declared driving force and source/sink refuses `FCHEM-RUNG-OUT-OF-DOMAIN`; beads D1).
```

### Plan Edit 68 — `D1P-059` — §16.8 orthogonal observation model admission (live L3529)

**Old:**
```text
retained core and crystallized fraction as well: integrity is unobservable by DSC there, and only the orthogonal
```

**New:**
```text
retained core and crystallized fraction as well: integrity is unobservable by DSC there, and only an orthogonal observation model admitted by separating GF-75's worlds (i) and (ii) on BD-400's planted fixture with `weighting`, `method` and `sampled_volume` recorded (beads D1)—only that orthogonal
```

### Plan Edit 69 — `D1P-059` — §23.3 L4883 PROT-DSC-60 >= 2 -> >= 3 capsule size fractions (FW-29-Q1) (live L4883)

**Old:**
```text
PROT-DSC-60 recharge panel (R3X review, S12): repeated cool–hold–reheat at ≥ 3 hold temperatures × ≥ 2 capsule size fractions × ≥ 5 cycles at a fixed remelt, one size fraction and one hold protocol held out;
```

**New:**
```text
PROT-DSC-60 recharge panel (R3X review, S12): repeated cool–hold–reheat at ≥ 3 hold temperatures × ≥ 3 capsule size fractions (≥ 2 fitted after holding one out; beads D1) × ≥ 5 cycles at a fixed remelt, one size fraction and one hold protocol held out;
```

### Plan Edit 70 — `D1P-060` — §16.9 G-RUNG-62 Indeterminate -> Underpowered (live L3603)

**Old:**
```text
sealed synthetic pair, and on measured pairs under sealed tolerances, `Indeterminate` when none separates; held-out
```

**New:**
```text
sealed synthetic pair, and on measured pairs under sealed tolerances, `Underpowered` (conclusion `Inconclusive`, per §54.0 rule 7; beads D1) when none separates; held-out
```

### Plan Edit 71 — `D1P-060` — §50.2 G-RUNG-62 Underpowered & PD-626 (live L12298)

**Old:**
```text
| G-RUNG-62† | Normal-adhesion and debonding lane (§16.9; R3X review, S14) | `fchem-rung-meso` | M3 kernel; M4 transfer (§56.6) | Kendall and JKR limits; energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history;
```

**New:**
```text
| G-RUNG-62† | Normal-adhesion and debonding lane (§16.9; R3X review, S14) | `fchem-rung-meso` | M3 kernel; M4 transfer (§56.6) | Kendall and JKR limits and full-history energy balance/nonnegative dissipation (PD-626 geometry-swapped pull-off or omitted-dwell/negative-dissipation mutant fails; beads D1);
```

### Plan Edit 72 — `D1P-060` — §50.2 G-RUNG-62 Indeterminate -> Underpowered (live L12298)

**Old:**
```text
measured equal-G′ discrimination with matching, contrast and combined-error tolerances and the modulus-only bound sealed before the holdout opens (§16.9), `Indeterminate` (never a pass) when no eligible measured pair separates from the tack-by-modulus null
```

**New:**
```text
measured equal-G′ discrimination with matching, contrast and combined-error tolerances and the modulus-only bound sealed before the holdout opens (§16.9), `Underpowered` (conclusion `Inconclusive`, never a pass; §54.0 rule 7; beads D1) when no eligible measured pair separates from the tack-by-modulus null
```

### Plan Edit 73 — `D1P-060` — §50.2 G-RUNG-492 drainage limits & PD-627 (live L12313)

**Old:**
```text
PD-429 (every liquid effect mapped into w: ×2.828 and ×1) fails; drained and undrained limits; debond-mode labels (liquid-bridge rupture, dry separation, solid cavitation, mixed);
```

**New:**
```text
PD-429 (every liquid effect mapped into w: ×2.828 and ×1) fails; drained (solid plus capillary, zero viscous suction) and undrained (Stefan term at conserved layer volume) limits; debond-mode labels (liquid-bridge rupture, dry separation, solid cavitation, mixed); PD-627 (drainage-blind branch or readout suppressing liquid-bridge rupture) fails (beads D1);
```

### Plan Edit 74 — `D1P-060` — §39.3 Thiele k source & bulk-rate refusal (live L9088)

**Old:**
```text
or oxidized products: the Thiele modulus φ = L·√(k/D) for internal control and a Damköhler ratio for boundary supply,
```

**New:**
```text
or oxidized products: the Thiele modulus φ = L·√(k/D) for internal control (k comes only from a fixture or a `ConstitutiveFit` mechanism card calibrated on measured discovery markers, else `FCHEM-DUR-KINETICS-OWNER` under OPEN-DUR-02; beads D1) and a Damköhler ratio for boundary supply,
```

### Plan Edit 75 — `D1P-060` — §39.3 bulk-rate outside boundary refusal (live L9092)

**Old:**
```text
contract, §39.2's ledger), and its marker forecast is a depth profile read through the marker's protocol, never a bulk
```

**New:**
```text
contract, §39.2's ledger), and its marker forecast is a depth profile read through the marker's protocol, never a bulk (a bulk-rate claim outside the regime boundary refuses `FCHEM-DUR-MECHANISM-CHANGE`; beads D1)
```

### Plan Edit 76 — `D1P-060` — §50.2 G-DUR-493 add PD-628 (live L12314)

**Old:**
```text
a cross-regime `AccelerationMapping` refuses; the total-acid autocatalysis law fails the buffered fixture;
```

**New:**
```text
a cross-regime `AccelerationMapping` refuses (PD-628 regime-blind `AccelerationMapping` fails; beads D1); the total-acid autocatalysis law fails the buffered fixture;
```

### Plan Edit 77 — `D1P-060` — §9.8 G-DUR-61 arm (c) sealed tolerance & PD-629 (live L2051)

**Old:**
```text
(c) a transition card predicts held-out rub or wipe counts inside its box and refuses outside it, before any tack transfer is attempted;
```

**New:**
```text
(c) a transition card, with tolerance declared and held-out counts reserved by digest before fitting, predicts held-out rub or wipe counts inside its box and refuses outside it (PD-629 in-sample-scored or out-of-box-extrapolating card fails; beads D1), before any tack transfer is attempted;
```

### Plan Edit 78 — `D1P-060` — §50.2 G-DUR-61 add PD-629 (live L12295)

**Old:**
```text
held-out rub or wipe count inside the card's box; friction never offered as tack;
```

**New:**
```text
held-out rub or wipe count (reserved by digest with declared tolerance before fitting) inside the card's box (PD-629 fails; beads D1); friction never offered as tack;
```

### Plan Edit 79 — `D1P-061` — §54.9 add A05 model-revision workbench module row (live L13116)

**Old:**
```text
| Identifiability design (§26.6; S23) | `fchem-gym` + `fchem-arena` (M3) | G-GYM-62 | KILL-GYM-152 (month 24) | Designs from the gap ladder only (§27.4) | The M3 bead from §56.6 |
```

**New:**
```text
| Identifiability design (§26.6; S23) | `fchem-gym` + `fchem-arena` (M3) | G-GYM-62 | KILL-GYM-152 (month 24) | Designs from the gap ladder only (§27.4) | The M3 bead from §56.6 |
| Model-revision workbench (§28A.1, A05; X03) | `fchem-gym` + `fchem-arena` + `fchem-ir` (M4 synthetic, M5 physical) | G-GYM-494 | KILL-GYM-494 (tranche end) | A05 keeps catch-all response; amendments stay `HYPOTHESIS` | The M4–M5 bead from §56.6 (beads D1) |
```

### Plan Edit 80 — `D1P-061` — §50.2 G-GYM-494 add PD-630 (live L12315)

**Old:**
```text
and a planted selector that picks one by marginal fit fails; prospective improvement on newly held-out challenges
```

**New:**
```text
and a planted selector that picks one by marginal fit or proposes a non-conserving/dimensionally inconsistent amendment fails (PD-630; beads D1); prospective improvement on newly held-out challenges
```

### Plan Edit 81 — `D1P-061` — §56.6 row 25 add G-GYM-510 multi-task arm (live L14197)

**Old:**
```text
G-GYM-42 (M5 physical), G-CLM-40 (M5–M6), G-GYM-44 (M5), G-GYM-45 (M5–M6 physical; longitudinal arm M5 synthetic, M6 physical, BET-550); KILL-PORT-40 |
```

**New:**
```text
G-GYM-42 (M5 physical), G-CLM-40 (M5–M6), G-GYM-44 (M5), G-GYM-510 multi-task arm (X02/A09; beads D1), G-GYM-45 (M5–M6 physical; longitudinal arm M5 synthetic, M6 physical, BET-550); KILL-PORT-40 |
```

### Plan Edit 82 — `D1P-062` — §56.6 row 38 (FW-38) Opens-on BD-152 -> §56.6 row 3 (live L14211)

**Old:**
```text
| WP-18, WP-20, WP-32, WP-41 | The `diffusion_cell` row (BD-152); BD-175's §54.9 module table for the module record | G-GYM-60, G-GYM-61, G-GYM-62 |
```

**New:**
```text
| WP-18, WP-20, WP-32, WP-41 | The `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1); BD-175's §54.9 module table for the module record | G-GYM-60, G-GYM-61, G-GYM-62 |
```

### Plan Edit 83 — `D1P-063` — §50.2 G-GYM-102 add PD-631 & PD-632 (live L12269)

**Old:**
```text
The data-only and generic-extension journey controls pass; each sensitivity scope, A01's compiled constrained-swelling operators (X01) as first consumer and then A03/SRP, passes its analytic, duality, replay and fixed-budget decision arms (§37.6; R6X review, E19) |
```

**New:**
```text
The data-only and generic-extension journey controls pass (PD-631 flagship-named crate or incomplete level-2 package fails; beads D1); each sensitivity scope, A01's compiled constrained-swelling operators (X01) as first consumer and then A03/SRP, passes its analytic, duality, replay and fixed-budget decision arms (§37.6; R6X review, E19; PD-632 wrong unit/checkpoint/law version or smooth sensitivity at a planted kink fails; non-smooth points leave scope `FCHEM-GYM-EXTENSION-GAP`; beads D1) |
```

### Plan Edit 84 — `D1P-063` — §50.2 G-GYM-103 add PD-633 (live L12270)

**Old:**
```text
a T-QUARANTINE member exports only its hash | Capsule battery |
```

**New:**
```text
a T-QUARANTINE member exports only its hash; PD-633 (replay tolerating missing dependency, stale calibration retained, or T-QUARANTINE bytes exported) fails (beads D1) | Capsule battery |
```

### Plan Edit 85 — `D1P-064` — §18.5 G-RUNG-64 default declared bracketing ratio (live L3943)

**Old:**
```text
on ≥ 3 measured pathways the preflight estimate brackets the measured wall time within its declared ratio.
```

**New:**
```text
on ≥ 3 measured pathways the preflight estimate brackets the measured wall time within its declared ratio (sealed per model family before evaluation; default conservative factor [0.5×, 3×] unless tightened by ADR; beads D1).
```

### Plan Edit 86 — `D1P-064` — §46.8 ResumableStudy checkpoint mismatch refusal (live L11077)

**Old:**
```text
numerical restart-equivalence tests (resuming at checkpoint k reproduces the uninterrupted result within the declared criterion) and no free retries |
```

**New:**
```text
numerical restart-equivalence tests (resuming at checkpoint k reproduces the uninterrupted result—a single-run reference for small benchmarks, or a checkpoint-free multi-segment reference at matched tolerances where RULE 1.1 caps a single run—within the declared criterion), refusal `FCHEM-SUB-CHECKPOINT-MISMATCH` on saved-state hash mismatch (beads D1), and no free retries |
```

### Plan Edit 87 — `D1P-064` — §29.6 canonical code count 163->164, 243->244 (live L6407)

**Old:**
```text
The first table holds 80 canonical codes and the
register 163: 243 canonical codes, with 6 named aliases and 32 numeric ones.
```

**New:**
```text
The first table holds 80 canonical codes and the
register 164: 244 canonical codes, with 6 named aliases and 32 numeric ones.
```

### Plan Edit 88 — `D1P-064` — §29.6 SUB row add FCHEM-SUB-CHECKPOINT-MISMATCH (live L6422)

**Old:**
```text
-RUNTIME-PROFILE (ambient-default, inline-fallback or effective-config mismatch on a RuntimeProfile at admission, §42.2; beads R1) |
```

**New:**
```text
-RUNTIME-PROFILE (ambient-default, inline-fallback or effective-config mismatch on a RuntimeProfile at admission, §42.2; beads R1) · -CHECKPOINT-MISMATCH (a `ResumableStudy` resume whose saved-state content hash does not match the recorded checkpoint identity, §46.8; beads D1) |
```

### Plan Edit 89 — `D1P-064` — §24.3 item 4(b) mass-conservation refusal (live L5053)

**Old:**
```text
species conservation closing against parent mass (`parent = Σ descendants + registered UnretainedLoss`),
```

**New:**
```text
species conservation closing against parent mass (`parent = Σ descendants + registered UnretainedLoss`, else `FCHEM-ID-COMPOSITION-UNCLOSED`; beads D1),
```

### Plan Edit 90 — `D1P-064` — §8.4 calibration action offered as product refusal (live L1675)

**Old:**
```text
actions resolve measurement confounds and never enter the terminal product set or relax any requirement (§23.1,
```

**New:**
```text
actions resolve measurement confounds and never enter the terminal product set or relax any requirement (offering a calibration action as a terminal product refuses `FCHEM-GYM-STUDY-MIXED`; beads D1; §23.1,
```

### Plan Edit 91 — `BOOKKEEPING` — §56.1 FACT header & 689 -> 693 edges (live L13601)

**Old:**
```text
after beads R1 proposals, 2026-11-29, and after beads R2 proposals, 2026-11-29).** A graph check over this part's tables (the drafter's script; after import into
`br` the polishing round reruns the same checks on the exported graph [U]) finds 258 beads (week 1: 17; M0: 72; M1: 95;
M2 outline: 74) and 689 dependency edges.
```

**New:**
```text
after beads R1 proposals, 2026-11-29, after beads R2 proposals, 2026-11-29, and after beads D1 proposals, 2026-11-29).** A graph check over this part's tables (the drafter's script; after import into
`br` the polishing round reruns the same checks on the exported graph [U]) finds 258 beads (week 1: 17; M0: 72; M1: 95;
M2 outline: 74) and 693 dependency edges.
```

### Plan Edit 92 — `BOOKKEEPING` — §56.1 record four beads D1 edges (live L13607)

**Old:**
```text
beads R2 added four edges (BD-132 → BD-128, BD-172 → BD-506, BD-185 → BD-089, BD-553 → BD-018; beads R2).
```

**New:**
```text
beads R2 added four edges (BD-132 → BD-128, BD-172 → BD-506, BD-185 → BD-089, BD-553 → BD-018; beads R2); beads D1 added four edges (BD-064 → BD-059, BD-074 → BD-064, BD-071 → BD-017, BD-106 → BD-102; beads D1).
```

### Plan Edit 93 — `BOOKKEEPING` — App K Total IDs 1,556 -> 1,571 (live L15544)

**Old:**
```text
Total: 1,556 IDs (counting the two gate aliases G-FC-0 and G-FC-1, the 6 named refusal aliases and the 32 numeric
```

**New:**
```text
Total: 1,571 IDs (counting the two gate aliases G-FC-0 and G-FC-1, the 6 named refusal aliases and the 32 numeric
```

### Plan Edit 94 — `BOOKKEEPING` — App K PD heading 205 -> 219 (live L16718)

**Old:**
```text
### PD — Planted defects (205)
```

**New:**
```text
### PD — Planted defects (219)
```

### Plan Edit 95 — `BOOKKEEPING` — App K append PD-620..PD-633 (live L16926)

**Old:**
```text
| PD-550 | post-freeze edited `g-rung-15.toml` or W7/micro-benchmark receipt offered as G-RUNG-15's timing receipt | §50.2 (G-RUNG-15; BD-189; beads R1) |
```

**New:**
```text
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

### Plan Edit 96 — `BOOKKEEPING` — App K FCHEM heading 281 -> 282 (live L16959)

**Old:**
```text
### FCHEM — Refusal codes (FCHEM-*) (281)
```

**New:**
```text
### FCHEM — Refusal codes (FCHEM-*) (282)
```

### Plan Edit 97 — `BOOKKEEPING` — App K add FCHEM-SUB-CHECKPOINT-MISMATCH (live L17236)

**Old:**
```text
| FCHEM-SUB-RUNTIME-PROFILE | Ambient-default, inline-fallback or effective-config mismatch on a `RuntimeProfile` at admission | §29.6 (also §42.2; BD-029; beads R1) |
```

**New:**
```text
| FCHEM-SUB-CHECKPOINT-MISMATCH | `ResumableStudy` resume whose saved-state hash mismatches checkpoint identity | §29.6 (also §46.8; FW-48; beads D1) |
| FCHEM-SUB-RUNTIME-PROFILE | Ambient-default, inline-fallback or effective-config mismatch on a `RuntimeProfile` at admission | §29.6 (also §42.2; BD-029; beads R1) |
```

---

## 5. Exact Old and New `br` Issue Changes (All 191 Operations)

### BR Op 001 — `BD-146` (`fc-bd-146-81wy`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-claim, crate:fchem-durability
```
  - **New:**
```text
crate:fchem-claim, crate:fchem-durability, crate:xtask
```

### BR Op 002 — `BD-156` (`fc-bd-156-ygmj`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-gym, crate:fchem-ledger
```
  - **New:**
```text
crate:fchem-gym, crate:fchem-ledger, crate:fchem-cli
```

### BR Op 003 — `BD-160` (`fc-bd-160-hvtp`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-gym
```
  - **New:**
```text
crate:fchem-gym, crate:fchem-vv
```

### BR Op 004 — `BD-191` (`fc-bd-191-it56`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-gym, crate:fchem-packs, crate:fchem-protocol
```
  - **New:**
```text
crate:fchem-gym, crate:fchem-packs, crate:fchem-protocol, crate:fchem-admit, crate:fchem-ledger
```

### BR Op 005 — `BD-501` (`fc-bd-501-s1p3`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-gym
```
  - **New:**
```text
crate:fchem-gym, crate:fchem-cli
```

### BR Op 006 — `BD-503` (`fc-bd-503-hrir`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-gym
```
  - **New:**
```text
crate:fchem-gym, crate:fchem-vv
```

### BR Op 007 — `BD-192` (`fc-bd-192-f65`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:xtask
```
  - **New:**
```text
(removed crate:xtask; standalone week-2 script)
```

### BR Op 008 — `BD-003.04` (`fc-bd-003-1sz.4`) — `D1P-011`

- **Field:** `description`
  - **Old:**
```text
out-of-git stores (§32.4, §33: `evidence/`, `quarantine/`, `cache/upstream/`)
```
  - **New:**
```text
out-of-git stores (§32.4, §33: `evidence/`, `quarantine/`, `cache/upstream/`, `cache/raw/`)
```

### BR Op 009 — `BD-039.01` (`fc-bd-039-mxu.1`) — `D1P-011`

- **Field:** `description`
  - **Old:**
```text
default `cache/upstream/polymetrix-15210035/`
```
  - **New:**
```text
§32.4 `cache/raw/polymetrix-15210035/` (gitignored by BD-003.04)
```

### BR Op 010 — `BD-005.04` (`fc-bd-005-x6b.4`) — `D1P-010`

- **Field:** `description+acceptance`
  - **Old:**
```text
Cited when BD-020 closes (descendant-wait deadlock)
```
  - **New:**
```text
Downstream hand-off to descendant BD-020 (non-blocking; D1P-010)
```

### BR Op 011 — `BD-035.03` (`fc-bd-035-vuc.3`) — `D1P-012`

- **Field:** `description+acceptance`
  - **Old:**
```text
while BD-019 is open the parent stays open (Q-1 default)
```
  - **New:**
```text
check-substrate run if present at HEAD; enforced at BD-019 & CI/M0 exit per §56.0 rule 2 (D1P-012, overturning Q-1)
```

### BR Op 012 — `BD-044.03` (`fc-bd-044-nrw.3`) — `D1P-012`

- **Field:** `description+acceptance`
  - **Old:**
```text
BD-044 waits; check-substrate cited when BD-019 closes
```
  - **New:**
```text
check-substrate run if present at HEAD; non-blocking per §56.0 rule 2 (D1P-012)
```

### BR Op 013 — `BD-148.03` (`fc-bd-148-uzm4.3`) — `D1P-030`

- **Field:** `description`
  - **Old:**
```text
BD-303 is UNRELATED to BD-148: the registered IDs are cited when BD-303 closes
```
  - **New:**
```text
BD-148.03 registers shared L1 fchem-claim cellular SlotSpec IDs directly (D1P-030; BD-303 reuses them)
```

### BR Op 014 — `BD-004.02` (`fc-bd-004-vhh.2`) — `D1P-013`

- **Field:** `description`
  - **Old:**
```text
fixes neither the hash definition nor the lock field that carries it [U]
```
  - **New:**
```text
§41.5 `deps_clone_blake3` = BLAKE3 over sorted `git ls-files` relative paths + raw bytes (D1P-013)
```

### BR Op 015 — `BD-004.04` (`fc-bd-004-vhh.4`) — `D1P-014`

- **Field:** `description`
  - **Old:**
```text
does not fix canonical serialization [U]
```
  - **New:**
```text
§41.5 canonical `normal_build_inputs_blake3` (crates sorted by name, sorted `src/**`+`build.rs` paths/bytes + canonical TOML; D1P-014)
```

### BR Op 016 — `BD-004.05` (`fc-bd-004-vhh.5`) — `D1P-013`

- **Field:** `description`
  - **Old:**
```text
lock field is not fixed by the plan [U]
```
  - **New:**
```text
§41.5 field `deps_clone_blake3` on FD-01 and FD-16 rows (D1P-013)
```

### BR Op 017 — `BD-020.03` (`fc-bd-020-dio.3`) — `D1P-013, D1P-018`

- **Field:** `description`
  - **Old:**
```text
matching hashes use BD-004's recorded hash command
```
  - **New:**
```text
matching `deps_clone_blake3` hashes (§41.5; D1P-013) + git/path source scope (D1P-018)
```

### BR Op 018 — `BD-114.09` (`fc-bd-114-45p.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 019 — `BD-116.12` (`fc-bd-116-g1o.12`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 020 — `BD-116.13` (`fc-bd-116-g1o.13`) — `D1P-025`

- **Field:** `description`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 021 — `BD-117.14` (`fc-bd-117-r78.14`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 022 — `BD-117.15` (`fc-bd-117-r78.15`) — `D1P-025`

- **Field:** `description`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 023 — `BD-118.07` (`fc-bd-118-bam.7`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 024 — `BD-118.08` (`fc-bd-118-bam.8`) — `D1P-025`

- **Field:** `description`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 025 — `BD-120.01` (`fc-bd-120-h2g.1`) — `D1P-025`

- **Field:** `description`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 026 — `BD-120.10` (`fc-bd-120-h2g.10`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 027 — `BD-120.11` (`fc-bd-120-h2g.11`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 028 — `BD-121.07` (`fc-bd-121-j4i.7`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 029 — `BD-121.08` (`fc-bd-121-j4i.8`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 030 — `BD-122.08` (`fc-bd-122-qdp.8`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 031 — `BD-122.09` (`fc-bd-122-qdp.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 032 — `BD-124.05` (`fc-bd-124-5pv.5`) — `D1P-025, D1P-029`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait + BD-123 wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025) + BD-123 non-blocking (D1P-029)
```

### BR Op 033 — `BD-124.07` (`fc-bd-124-5pv.7`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 034 — `BD-125.11` (`fc-bd-125-6fz.11`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 035 — `BD-125.12` (`fc-bd-125-6fz.12`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 036 — `BD-126.08` (`fc-bd-126-7ww.8`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 037 — `BD-126.09` (`fc-bd-126-7ww.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 038 — `BD-127.10` (`fc-bd-127-p62.10`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 039 — `BD-127.11` (`fc-bd-127-p62.11`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 040 — `BD-128.10` (`fc-bd-128-22d.10`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 041 — `BD-128.11` (`fc-bd-128-22d.11`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 042 — `BD-350.09` (`fc-bd-350-uth.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 043 — `BD-401.09` (`fc-bd-401-tly.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 044 — `BD-451.10` (`fc-bd-451-gpa.10`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 045 — `BD-451.11` (`fc-bd-451-gpa.11`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 046 — `BD-452.11` (`fc-bd-452-bqw.11`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 047 — `BD-452.12` (`fc-bd-452-bqw.12`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 048 — `BD-453.07` (`fc-bd-453-piz.7`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 049 — `BD-453.08` (`fc-bd-453-piz.8`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 050 — `BD-454.09` (`fc-bd-454-fmvl.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 051 — `BD-454.10` (`fc-bd-454-fmvl.10`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 052 — `BD-505.07` (`fc-bd-505-2vh.7`) — `D1P-025`

- **Field:** `description`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 053 — `BD-554.10` (`fc-bd-554-afx.10`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 054 — `BD-554.11` (`fc-bd-554-afx.11`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 055 — `BD-555.08` (`fc-bd-555-r02.8`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 056 — `BD-555.09` (`fc-bd-555-r02.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 057 — `BD-556.08` (`fc-bd-556-dha.8`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 058 — `BD-556.09` (`fc-bd-556-dha.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 059 — `BD-557.09` (`fc-bd-557-413.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 060 — `BD-557.10` (`fc-bd-557-413.10`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 061 — `BD-559.08` (`fc-bd-559-r1j.8`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 062 — `BD-559.09` (`fc-bd-559-r1j.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 063 — `BD-560.09` (`fc-bd-560-821.9`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 064 — `BD-560.10` (`fc-bd-560-821.10`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 065 — `BD-610.11` (`fc-bd-610-wug.11`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 066 — `BD-610.12` (`fc-bd-610-wug.12`) — `D1P-025`

- **Field:** `description+acceptance`
  - **Old:**
```text
blocking/pending BD-084 fchem-ledger wait
```
  - **New:**
```text
docs/delivery/ gate_evidence ingested into fchem-ledger at BD-142 (§50.0; D1P-025)
```

### BR Op 067 — `BD-046.03` (`fc-bd-046-h06.3`) — `D1P-012`

- **Field:** `description+acceptance`
  - **Old:**
```text
BD-046 waits; check-substrate cited when BD-019 closes
```
  - **New:**
```text
check-substrate run if present at HEAD; non-blocking per §56.0 rule 2 (D1P-012)
```

### BR Op 068 — `BD-601` (`fc-bd-601-bsd`) — `D1P-009`

- **Field:** `description`
  - **Old:**
```text
longest chains are 7, 27, 41 and 51 vertices (§56.1)
```
  - **New:**
```text
longest chains are 7, 27, 42 and 52 vertices (§56.1; D1P-009)
```

### BR Op 069 — `FW-01.07` (`fc-fw-01-3lx7.7`) — `D1P-040`

- **Field:** `description`
  - **Old:**
```text
Analysis lists density, CED, D_self, Tg_MD only (omits c_p and k for CG2-08)
```
  - **New:**
```text
Added isobaric c_p and thermal conductivity k analyses for CG2-08 per §17.1 (D1P-040)
```

### BR Op 070 — `FW-01.10` (`fc-fw-01-3lx7.10`) — `D1P-038`

- **Field:** `description`
  - **Old:**
```text
The plan names no planted defect for the parity member itself [U]
```
  - **New:**
```text
Named PD-169 (retyped 0.8333, >2.5% 1-4 Coulomb share) as OpenMM parity planted defect (D1P-038)
```

### BR Op 071 — `FW-01.14` (`fc-fw-01-3lx7.14`) — `D1P-038`

- **Field:** `description`
  - **Old:**
```text
Closes-on: G-RUNG-05; all 74 tier gates live
```
  - **New:**
```text
Closes-on: Core G-RUNG-05; 74 tier gates live jointly with row 36 (FW-36) (D1P-038)
```

### BR Op 072 — `FW-02.02` (`fc-fw-02-qhte.2`) — `D1P-041`

- **Field:** `description`
  - **Old:**
```text
The plan gives no numeric pass criterion for OPEN-RUNG-02 [U]
```
  - **New:**
```text
Per §53.1 (D1P-041), seal MAE/RMSE thresholds on partial charges, dipole and condensed-phase density before evaluation
```

### BR Op 073 — `FW-02.06` (`fc-fw-02-qhte.6`) — `D1P-038`

- **Field:** `description`
  - **Old:**
```text
network-cell pilot cited when FW-36 closes (unrecorded in row 2)
```
  - **New:**
```text
Per §56.6 row 2 (D1P-038), network-cell W2 opens only after row 36's (FW-36) graph-first builder passes
```

### BR Op 074 — `FW-03.02` (`fc-fw-03-gicj.2`) — `D1P-042`

- **Field:** `description`
  - **Old:**
```text
§30.5 has no row yet for PROT-PERM-01's permeability, D and S [U]
```
  - **New:**
```text
Registered exact §30.5 keys permeability_steady, diffusion_fick_mutual (FickMutual), solubility_henry + 8 mandatory axes (D1P-042)
```

### BR Op 075 — `FW-03.05` (`fc-fw-03-gicj.5`) — `D1P-042`

- **Field:** `description`
  - **Old:**
```text
compare each under the relation FW-03.04 recorded (ambiguous byte vs partition parity)
```
  - **New:**
```text
§50.1 G-ID-07 (D1P-042): exact identity-partition equivalence on T-OPEN PolyMetriX + NIH-origin PubChem
```

### BR Op 076 — `FW-05.04` (`fc-fw-05-9ok1.4`) — `D1P-044`

- **Field:** `description`
  - **Old:**
```text
compare with registered false-positive acceptance count (unworked)
```
  - **New:**
```text
§48.2 CGR-80 exact ≤ 5% FPR acceptance counts: ≤ 18/200 or ≤ 38/500 (D1P-044)
```

### BR Op 077 — `FW-06.02` (`fc-fw-06-qi2r.2`) — `D1P-045`

- **Field:** `description`
  - **Old:**
```text
The plan names no planted defect for G-CLM-01 [U]
```
  - **New:**
```text
Cite PD-620 (below-threshold scorer per G-CLM-01 arm; D1P-045)
```

### BR Op 078 — `FW-06.03` (`fc-fw-06-qi2r.3`) — `D1P-045`

- **Field:** `description`
  - **Old:**
```text
Planted defect for the arm: not named by the plan [U]
```
  - **New:**
```text
Cite PD-620 for G-CLM-01 magnitude arm (D1P-045)
```

### BR Op 079 — `FW-06.09` (`fc-fw-06-qi2r.9`) — `D1P-045`

- **Field:** `description`
  - **Old:**
```text
[U: the plan names no KILL-WEDGE-07 probe]
```
  - **New:**
```text
§51.1 KILL-WEDGE-07 (D1P-045): reuses expired W7 probe slot after K2; frankenjax strictly off-graph per FD-23
```

### BR Op 080 — `FW-07.02` (`fc-fw-07-qc1z.2`) — `D1P-045`

- **Field:** `description`
  - **Old:**
```text
The plan names no planted defect for G-RUNG-08 [U]
```
  - **New:**
```text
Cite PD-621 (inverted/scrambled barrier ordering) and expired probe-slot reuse (D1P-045)
```

### BR Op 081 — `FW-07.03` (`fc-fw-07-qc1z.3`) — `D1P-037`

- **Field:** `description`
  - **Old:**
```text
cites §56.6 'At SRM-QM entry' row as unminted (cc_f1 Cross-cutting Q1)
```
  - **New:**
```text
Cite FW-47 (row 37), FW-48 (row 48), FW-49 (row 49) by ID (D1P-037, overturning cc_f1 Cross-cutting Q1)
```

### BR Op 082 — `FW-08.05` (`fc-fw-08-av2u.5`) — `D1P-046`

- **Field:** `description`
  - **Old:**
```text
The refusal code is not named for this case [U]
```
  - **New:**
```text
Refuse FCHEM-CLM-INSUFFICIENT-CLUSTERS per §56.6 row 8 (D1P-046)
```

### BR Op 083 — `FW-08.08` (`fc-fw-08-av2u.8`) — `D1P-046`

- **Field:** `description`
  - **Old:**
```text
Closes-on: MVC-2 sealed by month 24 (no unfunded branch)
```
  - **New:**
```text
Closes-on includes unfunded NoClaim/Unavailable disposition under OPEN-OWN-06 default (D1P-046)
```

### BR Op 084 — `FW-09.03` (`fc-fw-09-fyfc.3`) — `D1P-046`

- **Field:** `description`
  - **Old:**
```text
The refusal code is not named [U]; default FCHEM-CLM-INSUFFICIENT-CLUSTERS
```
  - **New:**
```text
Confirmed FCHEM-CLM-INSUFFICIENT-CLUSTERS (D1P-046)
```

### BR Op 085 — `FW-10.10` (`fc-fw-10-2oy7.10`) — `D1P-007, D1P-039`

- **Field:** `description`
  - **Old:**
```text
M4 exit record without general M5/M6 cap-kill rule or unified §54.9/FW-41 assembler role
```
  - **New:**
```text
Unified M4 exit assembler (§54.9/FW-41/FW-07/FW-11) + §54.10 24-month-cap rule for M5/M6 kills, OPEN-DUR-80, shorter-H DUR4 (D1P-007, D1P-039)
```

### BR Op 086 — `FW-12.01` (`fc-fw-12-aloe.1`) — `D1P-006, D1P-007`

- **Field:** `description`
  - **Old:**
```text
Opens-on: OPEN-OWN-08 sets 36 months only
```
  - **New:**
```text
M3 J-A-05 opens on BD-147 + cycling data; M5 opens on 36 months; 24-month cap records KILL-DUR-02 at M4 exit per §54.10 (D1P-006, D1P-007)
```

### BR Op 087 — `FW-12.03` (`fc-fw-12-aloe.3`) — `D1P-006, D1P-007`

- **Field:** `description`
  - **Old:**
```text
Under a 24-month cap FW-12 does not open [U]
```
  - **New:**
```text
Per §54.10 & §56.6 row 12 (D1P-006, D1P-007), 24-month cap records KILL-DUR-02 UNMEASURED-KILLED (Unavailable) at M4 exit
```

### BR Op 088 — `FW-14.01` (`fc-fw-14-lbz3.1`) — `D1P-049, D1P-007`

- **Field:** `description`
  - **Old:**
```text
Circular Opens-on: G-WEDGE-05
```
  - **New:**
```text
Non-circular Opens-on: M5 DUR2/DUR3 series under way (row 12) + 24-month-cap M4 exit default per §54.10 (D1P-049)
```

### BR Op 089 — `FW-16.04` (`fc-fw-16-tetl.4`) — `D1P-051`

- **Field:** `description`
  - **Old:**
```text
moving-boundary slab balance tolerance not stated [U]
```
  - **New:**
```text
§56.6 row 16 (D1P-051): moving-boundary mass balance closes to 1e-12 relative on computed fixtures
```

### BR Op 090 — `FW-16.06` (`fc-fw-16-tetl.6`) — `D1P-051`

- **Field:** `description`
  - **Old:**
```text
[U: the plan names no planted defect for the dissipation sub-arm]
```
  - **New:**
```text
Cite PD-622 (negative-dissipation / leaked-mass coupled-transport mutant) and 1e-12 mass closure (D1P-051)
```

### BR Op 091 — `FW-17.03` (`fc-fw-17-goj2.3`) — `D1P-052`

- **Field:** `description`
  - **Old:**
```text
GF-57 surrogate contradiction + [U: no planted defect for GF-57]
```
  - **New:**
```text
GF-57 finite-strain owner (UA-51) only + named PD-624 (D1P-052)
```

### BR Op 092 — `FW-18.05` (`fc-fw-18-8qe5.5`) — `D1P-053`

- **Field:** `description`
  - **Old:**
```text
G-DUR-50 names no planted defect for arm (b) [U]
```
  - **New:**
```text
Cite PD-625 (unbooked wipe mass on G-DUR-50 arm (b)) + pre-sealed measurement-uncertainty closure (D1P-053)
```

### BR Op 093 — `BD-187` (`fc-bd-187-ca5r`) — `D1P-030, D1P-035`

- **Field:** `labels`
  - **Old:**
```text
(no crate: label)
```
  - **New:**
```text
+crate:fchem-claim
```

### BR Op 094 — `BD-031.04` (`fc-bd-031-jb8.4`) — `D1P-012`

- **Field:** `description+acceptance`
  - **Old:**
```text
check-substrate cited when BD-019 closes
```
  - **New:**
```text
check-substrate run if present at HEAD; non-blocking per §56.0 rule 2 (D1P-012)
```

### BR Op 095 — `BD-031.05` (`fc-bd-031-jb8.5`) — `D1P-012`

- **Field:** `description+acceptance`
  - **Old:**
```text
check-substrate cited when BD-019 closes
```
  - **New:**
```text
check-substrate run if present at HEAD; non-blocking per §56.0 rule 2 (D1P-012)
```

### BR Op 096 — `BD-049.03` (`fc-bd-049-ats.3`) — `D1P-012`

- **Field:** `description+acceptance`
  - **Old:**
```text
BD-049 waits; check-substrate cited when BD-019 closes
```
  - **New:**
```text
check-substrate run if present at HEAD; non-blocking per §56.0 rule 2 (D1P-012)
```

### BR Op 097 — `BD-605.01` (`fc-bd-605-yne.1`) — `D1P-013, D1P-014`

- **Field:** `description`
  - **Old:**
```text
clone hash [U: default git ls-tree -r blob ids]
```
  - **New:**
```text
§41.5 canonical `deps_clone_blake3` and `normal_build_inputs_blake3` matching BD-004.02/.04 (D1P-013, D1P-014)
```

### BR Op 098 — `BD-135.11` (`fc-bd-135-qdmm.11`) — `D1P-027`

- **Field:** `description`
  - **Old:**
```text
Records census and KILL-WEDGE-06 only (F-E2 scorer ambiguous between BD-130/BD-135/BD-142)
```
  - **New:**
```text
Added F-E2 (±25%) scoring on admitted path with ≥5 benchmarks + KILL-WEDGE-11 final M1 disposition (D1P-027)
```

### BR Op 099 — `BD-142.02` (`fc-bd-142-vjyv.2`) — `D1P-027`

- **Field:** `description+acceptance`
  - **Old:**
```text
BD-142.02 scored F-E2 directly on admitted path
```
  - **New:**
```text
BD-142.02 cites BD-135.11's F-E2 and KILL-WEDGE-11 receipt by hash (D1P-027)
```

### BR Op 100 — `BD-142.07` (`fc-bd-142-vjyv.7`) — `D1P-025, D1P-027, D1P-029`

- **Field:** `description`
  - **Old:**
```text
Cite each owner's record by hash only (no explicit M1 gate_evidence -> fchem-ledger ingestion)
```
  - **New:**
```text
Ingest all 26 non-BD-084-descendant M1 docs/delivery/ gate_evidence records into fchem-ledger + record ancestor hand-offs (D1P-025, D1P-027, D1P-029)
```

### BR Op 101 — `FW-19.01` (`fc-fw-19-c89x.1`) — `D1P-054`

- **Field:** `description+acceptance`
  - **Old:**
```text
allowed new FCHEMWK request kind & blocked opening on no-runner (making Unavailable moot)
```
  - **New:**
```text
Strictly Describe capability operation under §43.6 (never new frame kind) + non-moot no-runner Unavailable closure (D1P-054)
```

### BR Op 102 — `FW-19.02` (`fc-fw-19-c89x.2`) — `D1P-054`

- **Field:** `description`
  - **Old:**
```text
permitted raising FCHEMWK request kind ratchet count
```
  - **New:**
```text
Strictly Describe capability operation under §43.6's 7 control verbs; never a new frame kind (D1P-054)
```

### BR Op 103 — `BD-051.03` (`fc-bd-051-84z.3`) — `D1P-012`

- **Field:** `description+acceptance`
  - **Old:**
```text
BD-051 waits; check-substrate cited when BD-019 closes
```
  - **New:**
```text
check-substrate run if present at HEAD; non-blocking per §56.0 rule 2 (D1P-012)
```

### BR Op 104 — `FW-20.05` (`fc-fw-20-d3hr.5`) — `D1P-055`

- **Field:** `description`
  - **Old:**
```text
no plan PD for G-RUNG-42; effect size/power/decision rule [U]
```
  - **New:**
```text
Cite PD-623 (over-inventory layered design or interface resistance folded into bulk k) + pre-sealed effect size/power/units (D1P-055)
```

### BR Op 105 — `BD-079` (`fc-bd-079-qei`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-fsim-worker
```
  - **New:**
```text
crate:fchem-fsim-worker, crate:xtask
```

### BR Op 106 — `FW-21.16` (`fc-fw-21-i07k.16`) — `D1P-056`

- **Field:** `description`
  - **Old:**
```text
[U: soundness off the τ grid]
```
  - **New:**
```text
Per §26.6 (D1P-056), Sound enclosure uses interval-relaxed outer LP over [τ_j, τ_{j+1}] + tail bounds (or certified dual bound)
```

### BR Op 107 — `FW-22.03` (`fc-fw-22-8vyl.3`) — `D1P-057`

- **Field:** `description`
  - **Old:**
```text
use outside the scored axes refuses [U: code]
```
  - **New:**
```text
Confirmed FCHEM-CLM-ENDPOINT-SCOPE per §29.6 (D1P-057)
```

### BR Op 108 — `FW-25` (`fc-fw-25-f4w9`) — `D1P-061`

- **Field:** `title`
  - **Old:**
```text
FW-25 M4–M6: A05 blinded physical challenges
```
  - **New:**
```text
FW-25 M4–M6: A05/A06/A09/A10 physical & longitudinal challenges, franken_threed views, lane closure
```

### BR Op 109 — `FW-25.15` (`fc-fw-25-f4w9.15`) — `D1P-061`

- **Field:** `description`
  - **Old:**
```text
Parent title A05-only; G-GYM-510 multi-task arm omitted from §56.6 row 25 Closes-on
```
  - **New:**
```text
Updated parent title & noted G-GYM-510 multi-task arm (X02/A09) in §56.6 row 25 Closes-on (D1P-061)
```

### BR Op 110 — `BD-177` (`fc-bd-177-metf`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
(no crate: label)
```
  - **New:**
```text
+crate:xtask
```

### BR Op 111 — `BD-081.18` (`fc-bd-081-xgi.18`) — `D1P-010`

- **Field:** `description`
  - **Old:**
```text
PD-200: BD-607, cited when BD-607 closes (descendant-wait deadlock)
```
  - **New:**
```text
PD-200: handed off downstream to descendant BD-607 (non-blocking; D1P-010, R1P-046)
```

### BR Op 112 — `FW-26.04` (`fc-fw-26-la9o.4`) — `D1P-058`

- **Field:** `description`
  - **Old:**
```text
SR3 engine [U: code home] & gas-phase leg unspecified in row 26
```
  - **New:**
```text
Per §56.6 row 26 (D1P-058), uses fchem-rung-md (row 1) or live BD-402 probe engine; gas-phase leg Unavailable if > RULE 1.1
```

### BR Op 113 — `BD-082` (`fc-bd-082-lti`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-fsim-worker
```
  - **New:**
```text
crate:fchem-fsim-worker, crate:xtask
```

### BR Op 114 — `BD-056.02` (`fc-bd-056-6no.2`) — `D1P-012`

- **Field:** `description+acceptance`
  - **Old:**
```text
check-substrate cited when BD-019 closes
```
  - **New:**
```text
check-substrate run if present at HEAD; non-blocking per §56.0 rule 2 (D1P-012)
```

### BR Op 115 — `FW-27.05` (`fc-fw-27-wx2y.5`) — `D1P-059`

- **Field:** `description`
  - **Old:**
```text
4. Card admission for response coupling [U: rule; default: a card couples to response only after FW-27.08's measured
   held-out check on its own family passes; a synthetic-only card never couples measured predictions].
```
  - **New:**
```text
4. Card admission for response coupling (§9.3.1, beads D1 / D1P-059): a card couples to response for its family only
   after FW-27.08's G-DUR-60 held-out check passes on measured family data (never on synthetic data alone).
```

### BR Op 116 — `FW-27.07` (`fc-fw-27-wx2y.7`) — `D1P-059`

- **Field:** `description`
  - **Old:**
```text
For a flagged family with a known slot but no admitted
   card, the slot is "a recorded state with no response coupling" (§9.3.1) [U: the outcome of a readout that needs
   the coupling then; default refuse it as having no admitted provider, `FCHEM-PROT-NO-PHYSICS`, naming the missing
   card].
```
  - **New:**
```text
For a flagged family with a known slot but no admitted
   card, the slot is "a recorded state with no response coupling" (§9.3.1, beads D1 / D1P-059), and any readout
   requiring coupling refuses `FCHEM-PROT-NO-PHYSICS` naming the missing card.
```
- **Field:** `description`
  - **Old:**
```text
| Known slot, no admitted card, coupled readout requested | `FCHEM-PROT-NO-PHYSICS` naming the card ([U] default) |
```
  - **New:**
```text
| Known slot, no admitted card, coupled readout requested | `FCHEM-PROT-NO-PHYSICS` naming the missing card (§9.3.1; beads D1 / D1P-059) |
```

### BR Op 117 — `FW-27.08` (`fc-fw-27-wx2y.8`) — `D1P-059`

- **Field:** `description`
  - **Old:**
```text
4. A `CriterionMet` result admits the card for response coupling in its family only (FW-27.05 step 4 default); it
   grants nothing beyond that scope (§54.0 rule 7 scoping), and every prediction stays `Estimated`.
```
  - **New:**
```text
4. A `CriterionMet` result admits the card for response coupling in its family only (§9.3.1, beads D1 / D1P-059;
   never on synthetic data alone); it grants nothing beyond that scope (§54.0 rule 7 scoping), and every prediction
   stays `Estimated`.
```

### BR Op 118 — `FW-28.05` (`fc-fw-28-t0pc.5`) — `D1P-059`

- **Field:** `description`
  - **Old:**
```text
| An evolving state without a declared driving force and source | The provider refuses to evaluate the history (`FCHEM-RUNG-OUT-OF-DOMAIN`) [U: code; default this one] |
```
  - **New:**
```text
| An evolving state without a declared driving force and source | `FCHEM-RUNG-OUT-OF-DOMAIN` (§20.4; beads D1 / D1P-059) |
```

### BR Op 119 — `FW-28.09` (`fc-fw-28-t0pc.9`) — `D1P-059`

- **Field:** `description`
  - **Old:**
```text
4. Never across a Tg band no measured isotherm brackets: such a query refuses [U: code; default
   `FCHEM-PROT-THROUGH-TG`, the catalogue's through-Tg refusal (INV-RUNG-17)].
```
  - **New:**
```text
4. Never across a Tg band no measured isotherm brackets: such a query refuses `FCHEM-PROT-THROUGH-TG` (§20.4,
   beads D1 / D1P-059; INV-RUNG-17).
```
- **Field:** `description`
  - **Old:**
```text
- A query across an unbracketed Tg band: refused (`FCHEM-PROT-THROUGH-TG`, default).
```
  - **New:**
```text
- A query across an unbracketed Tg band: refused (`FCHEM-PROT-THROUGH-TG`, §20.4; beads D1 / D1P-059).
```
- **Field:** `description`
  - **Old:**
```text
| Query across an unbracketed Tg band | `FCHEM-PROT-THROUGH-TG` ([U] default) |
```
  - **New:**
```text
| Query across an unbracketed Tg band | `FCHEM-PROT-THROUGH-TG` (§20.4; beads D1 / D1P-059) |
```

### BR Op 120 — `BD-450.10` (`fc-bd-450-bes.10`) — `D1P-023`

- **Field:** `title`
  - **Old:**
```text
BD-450.10 E2e fixture `J0-network`/network `SlotClaim`: `GrantSet` and policy fingerprint in JSON-lines
```
  - **New:**
```text
BD-450.10 E2e fixture `J0-network`/network `ChemClaim`: `GrantSet` and policy fingerprint in JSON-lines
```
- **Field:** `description`
  - **Old:**
```text
# BD-450.10 E2e fixture `J0-network`/network `SlotClaim`: `GrantSet` and policy fingerprint in JSON-lines
```
  - **New:**
```text
# BD-450.10 E2e fixture `J0-network`/network `ChemClaim`: `GrantSet` and policy fingerprint in JSON-lines
```
- **Field:** `description`
  - **Old:**
```text
Delivers the Done-when clause "e2e: an integration test over a fixture `J0-network`/network `SlotClaim` with a
test-only policy fingerprint and fixture rank-agreement record writes its `GrantSet` (one `RankGrant`, no contrast or
threshold grant) and policy fingerprint in JSON-lines (rerun on the live M1 plateau bracket at BD-136, the first bead
with BD-116, BD-117 and BD-450 as ancestors; beads R1, Phase C)"
```
  - **New:**
```text
Delivers the Done-when clause "e2e: an integration test over a fixture `J0-network`/network `ChemClaim` (BD-047) with a
test-only policy fingerprint and fixture rank-agreement record writes its `GrantSet` (one `RankGrant`, no contrast or
threshold grant) and policy fingerprint in JSON-lines (rerun on the live M1 `SlotClaim` plateau bracket at BD-136, the first bead
with BD-116, BD-117 and BD-450 as ancestors; beads R1, Phase C; beads D1 / D1P-023)"
```
- **Field:** `description`
  - **Old:**
```text
- The `SlotClaim` type is BD-048.04's; BD-048 is not an ancestor of BD-450 [fail-closed: this child closes only once
  BD-048 has closed; cited when BD-048 closes; P-450-1 in the lane notes proposes the edge].
```
  - **New:**
```text
- **BD-047** (ancestor): owns `ChemClaim` (§56.3, beads D1 / D1P-023; no BD-048 dependency at M0; BD-136 reruns
  on the live M1 `SlotClaim` plateau bracket).
```
- **Field:** `description`
  - **Old:**
```text
1. Build the fixture `J0-network`/network `SlotClaim` with a fixture rank-agreement record and the test-only policy.
```
  - **New:**
```text
1. Build the fixture `J0-network`/network `ChemClaim` (BD-047) with a fixture rank-agreement record and the test-only policy.
```
- **Field:** `description`
  - **Old:**
```text
The test writes the expected `GrantSet` and fingerprint in JSON-lines, through rch under RULE 1.1, and BD-048 has
closed.
```
  - **New:**
```text
The test writes the expected `GrantSet` and fingerprint in JSON-lines over a fixture `ChemClaim` (BD-047), through rch under RULE 1.1.
```
- **Field:** `description`
  - **Old:**
```text
Beads: BD-018, BD-048, BD-067, BD-116, BD-117, BD-136, BD-450.03,
BD-450.06.
```
  - **New:**
```text
Beads: BD-018, BD-047, BD-067, BD-116, BD-117, BD-136, BD-450.03,
BD-450.06.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
An integration test drives grant() over a fixture J0-network/network SlotClaim with a test-only policy fingerprint and a fixture rank-agreement record and writes its GrantSet (one RankGrant, no contrast or threshold grant) and the policy fingerprint in JSON-lines with the §56.0 fields (names fixed by BD-018): bead = BD-450, journey = null, stage = the fixture name, crate = fchem-claim, grants, policy, colour = Estimated, outcome, refusal, budget, elapsed_ms; logged as a fixture, never as a journey receipt; BD-136 reruns it on the live M1 plateau bracket with BD-117's G-RUNG-06 record; crates_exercised lists fchem-claim through a consumed public-operation output within 14 days (G-SUB-06); the SlotClaim type is BD-048.04's, so this child closes only once BD-048 has closed
```
  - **New:**
```text
An integration test drives grant() over a fixture J0-network/network ChemClaim (BD-047; D1P-023) with a test-only policy fingerprint and a fixture rank-agreement record and writes its GrantSet (one RankGrant, no contrast or threshold grant) and the policy fingerprint in JSON-lines with the §56.0 fields (names fixed by BD-018): bead = BD-450, journey = null, stage = the fixture name, crate = fchem-claim, grants, policy, colour = Estimated, outcome, refusal, budget, elapsed_ms; logged as a fixture, never as a journey receipt; BD-136 reruns it on the live M1 SlotClaim plateau bracket with BD-117's G-RUNG-06 record; crates_exercised lists fchem-claim through a consumed public-operation output within 14 days (G-SUB-06); ChemClaim is owned by ancestor BD-047 (no BD-048 wait)
```

### BR Op 121 — `FW-11.08` (`fc-fw-11-cekn.8`) — `D1P-039`

- **Field:** `description`
  - **Old:**
```text
The G-WEDGE-04 exit record is assembled by FW-10's close-out (it carries §54.6),
```
  - **New:**
```text
The G-WEDGE-04 exit record is assembled by FW-10's close-out (§56.6 row 10, the unified M4 exit assembler; beads D1 / D1P-039; it carries §54.6),
```

### BR Op 122 — `FW-13.06` (`fc-fw-13-07ym.6`) — `D1P-007`

- **Field:** `description`
  - **Old:**
```text
§37.5: "If the owner caps the
plan at 24 months,
```
  - **New:**
```text
§37.5 and §54.10 (beads D1 / D1P-007; OPEN-OWN-06 checked at the M4 exit by FW-10): "If the owner caps the
plan at 24 months,
```

### BR Op 123 — `FW-14.10` (`fc-fw-14-lbz3.10`) — `D1P-007`

- **Field:** `description`
  - **Old:**
```text
the records showing which of them did not open.
```
  - **New:**
```text
the records showing which of them did not open (including `NotApplicable` if OPEN-OWN-06 caps the plan at 24 months at the M4 exit per §54.10; beads D1 / D1P-007).
```

### BR Op 124 — `FW-29.01` (`fc-fw-29-02be.1`) — `D1P-059`

- **Field:** `description`
  - **Old:**
```text
discretised into
   size fractions [U: number of fractions; default at least three, so a held-out fraction leaves two to fit the
   volume–surface split; the plan's minimum is two].
```
  - **New:**
```text
discretised into
   ≥ 3 capsule size fractions (§23.3 PROT-DSC-60, beads D1 / D1P-059 / FW-29-Q1: ≥ 2 fitted after holding one
   size fraction out).
```

### BR Op 125 — `FW-29.04` (`fc-fw-29-02be.4`) — `D1P-059`

- **Field:** `description`
  - **Old:**
```text
If FW-29.01 has
   fewer than three size fractions, the size-fraction arm is `Underpowered` [U: default], never a pass.
```
  - **New:**
```text
If FW-29.01 has
   fewer than three size fractions (§23.3 PROT-DSC-60 requires ≥ 3; beads D1 / D1P-059 / FW-29-Q1), the
   size-fraction arm is `Underpowered`, never a pass.
```

### BR Op 126 — `FW-29.09` (`fc-fw-29-02be.9`) — `D1P-059`

- **Field:** `description`
  - **Old:**
```text
it is admitted for use only when it
   separates GF-75's worlds (i) and (ii) on BD-400's planted fixture [U: admission rule; default this one, since the
   plan names no other].
```
  - **New:**
```text
it is admitted for use only when it
   separates GF-75's worlds (i) and (ii) on BD-400's planted fixture with `weighting`, `method` and `sampled_volume`
   recorded (§16.8; beads D1 / D1P-059).
```

### BR Op 127 — `FW-29.11` (`fc-fw-29-02be.11`) — `D1P-039`

- **Field:** `description`
  - **Old:**
```text
naming BD-400 as its recorder [U: default this close-out writes the M4 entry, since BD-400 closed at
   M2];
```
  - **New:**
```text
handing the M4 entry to FW-10 (§56.6 row 10, the unified M4 exit assembler; §54.9 recorder rule, beads D1 /
   D1P-039: M2/M3 beads record their own closure state without pinning open through M4, and the M4 exit assembler
   records the month-24 kill decision);
```
- **Field:** `description`
  - **Old:**
```text
7. Hand off: the M3 and M4 exit-record beads are minted at those exits (§56.6) [U: ids]; this close-out cites the
   records and leaves the exit records to those beads.
```
  - **New:**
```text
7. Hand off: FW-10 (§56.6 row 10; beads D1 / D1P-039) is the unified M4 exit assembler; this close-out writes
   FW-29's M3/measured records and leaves the M4 exit record and month-24 kill assembly to FW-10.
```

### BR Op 128 — `BD-087` (`fc-bd-087-s99`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-protocol, group:bench, kind:code, phase:M1, wp:WP-18
```
  - **New:**
```text
crate:fchem-protocol, crate:xtask, group:bench, kind:code, phase:M1, wp:WP-18
```

### BR Op 129 — `BD-088` (`fc-bd-088-m67`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-protocol, group:bench, kind:gate, phase:M1, wp:WP-18
```
  - **New:**
```text
crate:fchem-protocol, crate:fchem-vv, group:bench, kind:gate, phase:M1, wp:WP-18
```

### BR Op 130 — `BD-089` (`fc-bd-089-ysp`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-protocol, group:bench, kind:gate, phase:M1, wp:WP-18
```
  - **New:**
```text
crate:fchem-protocol, crate:fchem-vv, group:bench, kind:gate, phase:M1, wp:WP-18
```

### BR Op 131 — `BD-088.01` (`fc-bd-088-m67.1`) — `D1P-003`

- **Field:** `description`
  - **Old:**
```text
Delivers the non-compression-set half of the
Done-when clause "PROT-TOUCH-01/02, -DSC-01/02, -DMA-01/02, … and -TACK-01 pass `protocol.check`;", the
COVERAGE_CLOSURE row owned by BD-088 for PROT-DSC-03, and parent acceptance item 2 (these cards).
```
  - **New:**
```text
Delivers the non-compression-set half of the
Done-when clause "PROT-TOUCH-01/02, -DSC-01/02/03 (PROT-DSC-03 `thermal_scan` binding, §23.3; beads D1 / D1P-003), -DMA-01/02, … and -TACK-01 pass `protocol.check`;", the
COVERAGE_CLOSURE row owned by BD-088 for PROT-DSC-03, and parent acceptance item 2 (these cards).
```

### BR Op 132 — `BD-088.06` (`fc-bd-088-m67.6`) — `D1P-019`

- **Field:** `description`
  - **Old:**
```text
Delivers the Done-when clause "GF-54, the
two-phase subcooled case, with its four ledgers closing (the 10 mm accounting-plane arm included, PD-222 failing) and
PD-154, GF-11's band used as an envelope for a subcooled start, refusing `FCHEM-PROT-SCENARIO-AS-ENVELOPE`;", and
parent acceptance item 7.
```
  - **New:**
```text
Delivers the Done-when clause "GF-54, the
two-phase subcooled case, with its four ledgers closing within the CGR-05 ledger-closure tolerance registered by
BD-088 in `fchem-gate-tolerances.toml` before GF-54 runs and reused by BD-130 (the 10 mm accounting-plane arm
included, PD-222 failing; beads D1 / D1P-019) and PD-154, GF-11's band used as an envelope for a subcooled start,
refusing `FCHEM-PROT-SCENARIO-AS-ENVELOPE`;", and parent acceptance item 7.
```
- **Field:** `description`
  - **Old:**
```text
3. The envelope refusal is a card-boundary check in `fchem-protocol` [U: where it is raised; default: the card's
   scenario declaration compared before any bound or falsifier is formed, evaluating no law].
```
  - **New:**
```text
3. Register the §38.1 four-ledger closure tolerance row in `fchem-gate-tolerances.toml` (CGR-05) before GF-54 runs,
   so both GF-54 here and `BD-130.05` downstream read the same registered tolerance (`D1P-019`).
4. The envelope refusal is a card-boundary check in `fchem-protocol` [U: where it is raised; default: the card's
   scenario declaration compared before any bound or falsifier is formed, evaluating no law].
```
- **Field:** `description`
  - **Old:**
```text
## Files
- The envelope refusal in `fchem-protocol` [U: module]; the GF-54 tests in the `fchem-vv` target [U: path].
```
  - **New:**
```text
## Files
- `fchem-gate-tolerances.toml` (the §38.1 ledger-closure tolerance row registered before GF-54 runs; `D1P-019`);
  the envelope refusal in `fchem-protocol` [U: module]; the GF-54 tests in the `fchem-vv` target [U: path].
```
- **Field:** `description`
  - **Old:**
```text
GF-54's four ledgers close with the plane arm, PD-222 fails, PD-154 refuses, and the record is written.
```
  - **New:**
```text
The §38.1 ledger-closure tolerance is registered in `fchem-gate-tolerances.toml` (CGR-05; reused by `BD-130.05`) before GF-54 runs; GF-54's four ledgers close within it with the plane arm, PD-222 fails, PD-154 refuses, and the record is written.
```
- **Field:** `description`
  - **Old:**
```text
Beads: BD-088.05.
```
  - **New:**
```text
Beads: BD-088.05, BD-130.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
GF-54 (foam 8 K below T_m): surface 629.255/√t, latent front 336.734/√t W/m²; at t = 300 s, 21,798.024 = 10,133.214 sensible + 11,664.810 latent J/m², rear 0; 10 mm accounting-plane arm 21,798.024 = 2,913.583 + 3,054.154 sensible + 11,664.810 latent + 4,165.478 through the plane (19.1 %), on the worker solver; the four ledgers close at t = 300 s with the accounting-plane arm
```
  - **New:**
```text
Register the §38.1 CGR-05 ledger-closure tolerance in fchem-gate-tolerances.toml before GF-54 runs (reused by BD-130; D1P-019); GF-54 (foam 8 K below T_m): surface 629.255/√t, latent front 336.734/√t W/m²; at t = 300 s, 21,798.024 = 10,133.214 sensible + 11,664.810 latent J/m², rear 0; 10 mm accounting-plane arm 21,798.024 = 2,913.583 + 3,054.154 sensible + 11,664.810 latent + 4,165.478 through the plane (19.1 %), on the worker solver; the four ledgers close within that registered tolerance at t = 300 s with the accounting-plane arm
```

### BR Op 133 — `BD-302` (`fc-bd-302-yntd`) — `D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-process, group:ladder, kind:code, phase:M2, wp:WP-40
```
  - **New:**
```text
crate:fchem-gym, crate:fchem-process, group:ladder, kind:code, phase:M2, wp:WP-40
```

### BR Op 134 — `BD-003.03` (`fc-bd-003-1sz.3`) — `D1P-011`

- **Field:** `description`
  - **Old:**
```text
the toolchain pin
   `nightly-2026-08-31` (ADR-013) and a pointer to this plan. Keep every existing rule; the text may be refined, never
   weakened (AGENTS.md).
```
  - **New:**
```text
the toolchain pin
   `nightly-2026-08-31` (ADR-013), the out-of-git stores list including `cache/raw/` (§32.4, §33; beads D1 / D1P-011), and a pointer to this plan. Keep every existing rule; the text may be refined, never
   weakened (AGENTS.md).
```

### BR Op 135 — `FW-12` (`fc-fw-12-aloe`) — `D1P-006`

- **Field:** `description`
  - **Old:**
```text
## Opens on
OPEN-OWN-08 sets 36 months
```
  - **New:**
```text
## Opens on
BD-147 and cycling data for M3 DUR1 (`FW-12.02`); OPEN-OWN-08 sets 36 months for M5 forecasts (`FW-12.01/.04–.08`); KILL-DUR-02 recorded at the M4 exit if capped at 24 months (§56.6 row 12; beads D1 / D1P-006)
```

### BR Op 136 — `FW-24.13` (`fc-fw-24-xpuv.13`) — `D1P-058, D1P-039`

- **Field:** `description`
  - **Old:**
```text
- G-RUNG-40's transfer arm from FW-24.10 [U: closing date when the arm has not scored by the M4 exit; default:
     its disposition (`Pending`, `AwaitingAcquisition` or `Unavailable`) is recorded at the M4 exit with owner,
     date and acquisition, never `PASS`, and this close-out stays open until the arm's record exists or KILL-RUNG-40's
     transfer arm is decided at the M5 exit].
```
  - **New:**
```text
- G-RUNG-40's transfer arm from FW-24.10 (§56.6 row 24, beads D1 / D1P-058: scored by the M5 exit and
     KILL-RUNG-40's transfer arm decided there; measured cards come from MVC-1 or MVC-2 per §56.6 row 8, else
     flagship arms record `Unavailable`; at the M4 exit record its interim disposition without `PASS`).
```
- **Field:** `description`
  - **Old:**
```text
The
   M4 exit-record bead is minted at that exit (§56.6) [U: its id]; this close-out cites the gate and kill records and
   leaves the exit record to that bead.
```
  - **New:**
```text
FW-10 (§56.6 row 10; beads D1 / D1P-039) is the unified M4 exit assembler; this close-out cites the gate and
   kill records and leaves the M4 exit record assembly to FW-10.
```

### BR Op 137 — `FW-30.02` (`fc-fw-30-gswg.2`) — `D1P-060`

- **Field:** `description`
  - **Old:**
```text
3. **Planted defect** (CGR-06): [U: the plan names no PD id for this arm; default planted mutants without new ids:
  (i) the flat-punch formula applied to the sphere geometry, (ii) a provider returning the dry limit with the area
  normalization dropped];
```
  - **New:**
```text
3. **Planted defect** (CGR-06; **PD-626**, §50.2 G-RUNG-62, beads D1 / D1P-060): (i) geometry-swapped pull-off
  (the flat-punch formula applied to the sphere geometry), (ii) a provider returning the dry limit with the area
  normalization dropped;
```
- **Field:** `description`
  - **Old:**
```text
§16.9 (limits; G-RUNG-62); §48.10 (CGR-06, PD-57); §50.2; §54.0 rule 7; §56.0 rule 4. Beads: FW-30.01.
```
  - **New:**
```text
§16.9 (limits; G-RUNG-62); §48.10 (CGR-06, PD-57); §50.2 (PD-626; beads D1); §54.0 rule 7; §56.0 rule 4. Beads: FW-30.01.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
- [ ] Planted limits mutants (i) and (ii) fail
```
  - **New:**
```text
- [ ] Planted limits mutants PD-626 (i) and (ii) fail
```

### BR Op 138 — `FW-30.03` (`fc-fw-30-gswg.3`) — `D1P-060`

- **Field:** `description`
  - **Old:**
```text
3. **Planted defects** (CGR-06): [U: the plan names no PD id for the energy arm; default planted mutants without new
  ids: (i) a provider that omits the dwell and unloading terms from the balance, (ii) a dissipation term with a sign
  error that goes negative at some step];
```
  - **New:**
```text
3. **Planted defects** (CGR-06; **PD-626**, §50.2 G-RUNG-62, beads D1 / D1P-060): (i) a provider that omits the
  dwell and unloading terms from the balance, (ii) a dissipation term with a sign error that goes negative at some
  step;
```
- **Field:** `description`
  - **Old:**
```text
§16.9 (energy, not monotonicity; G-RUNG-62); §48.10 (CGR-06); §50.2; §54.0 rule 7. Beads: FW-30.01.
```
  - **New:**
```text
§16.9 (energy, not monotonicity; G-RUNG-62); §48.10 (CGR-06); §50.2 (PD-626; beads D1); §54.0 rule 7. Beads: FW-30.01.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
- [ ] Planted mutants (i) missing dwell/unloading terms and (ii) negative dissipation fail
```
  - **New:**
```text
- [ ] Planted mutants PD-626 (i) missing dwell/unloading terms and (ii) negative dissipation fail
```

### BR Op 139 — `FW-30.09` (`fc-fw-30-gswg.9`) — `D1P-060`

- **Field:** `title`
  - **Old:**
```text
FW-30.09 G-RUNG-62 measured equal-G′ discrimination arm, recorded Indeterminate when no eligible pair separates
```
  - **New:**
```text
FW-30.09 G-RUNG-62 measured equal-G′ discrimination arm, recorded Underpowered (Inconclusive) when no eligible pair separates
```
- **Field:** `description`
  - **Old:**
```text
# FW-30.09 G-RUNG-62 measured equal-G′ discrimination arm, recorded Indeterminate when no eligible pair separates
```
  - **New:**
```text
# FW-30.09 G-RUNG-62 measured equal-G′ discrimination arm, recorded Underpowered (Inconclusive) when no eligible pair separates
```
- **Field:** `description`
  - **Old:**
```text
if no eligible pair separates, the arm is `Indeterminate`, never a pass, and the lane claims no measured
  equal-G′ surface-state discrimination; a step-2 miss is `CriterionNotMet` [U: the record field; default
  `Indeterminate` is written as disposition `Underpowered` with conclusion `Inconclusive` — see the proposal in the
  round log].
```
  - **New:**
```text
if no eligible pair separates, the arm records disposition `Underpowered` with conclusion `Inconclusive` (never a
  pass; §16.9, §50.2, §54.0 rule 7; beads D1 / D1P-060), and the lane claims no measured equal-G′ surface-state
  discrimination; a step-2 miss is `CriterionNotMet`.
```
- **Field:** `description`
  - **Old:**
```text
- No separating pair gives `Indeterminate`, never `CriterionMet`.
```
  - **New:**
```text
- No separating pair gives disposition `Underpowered` (conclusion `Inconclusive`; D1P-060), never `CriterionMet`.
```
- **Field:** `description`
  - **Old:**
```text
| No eligible pair separates | `Indeterminate`; never a pass; no discrimination claimed |
```
  - **New:**
```text
| No eligible pair separates | Disposition `Underpowered`, conclusion `Inconclusive` (§54.0 rule 7; D1P-060); never a pass; no discrimination claimed |
```
- **Field:** `description`
  - **Old:**
```text
`Indeterminate` (never a pass) or `CriterionNotMet`; tests pass through rch under RULE 1.1.
```
  - **New:**
```text
`Underpowered` (conclusion `Inconclusive`, never a pass; D1P-060) or `CriterionNotMet`; tests pass through rch under RULE 1.1.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
criterion met only if a pair separates and all agree, else Indeterminate (never a pass) or CriterionNotMet;
```
  - **New:**
```text
criterion met only if a pair separates and all agree, else Underpowered (conclusion Inconclusive, never a pass; D1P-060) or CriterionNotMet;
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
no separating pair gives Indeterminate
```
  - **New:**
```text
no separating pair gives Underpowered (conclusion Inconclusive; D1P-060)
```

### BR Op 140 — `FW-30.10` (`fc-fw-30-gswg.10`) — `D1P-060, D1P-039`

- **Field:** `description`
  - **Old:**
```text
**FW-30.09:** the discrimination record (`Indeterminate` does not by
  itself fire the kill, whose trigger is the transfer).
```
  - **New:**
```text
**FW-30.09:** the discrimination record (`Underpowered` / `Inconclusive` per §54.0 rule 7, D1P-060 does not by
  itself fire the kill, whose trigger is the transfer).
```
- **Field:** `description`
  - **Old:**
```text
and hand it to the M4 exit record (G-WEDGE-04 row 5)
  [U: exit-record bead minted at the M4 exit].
```
  - **New:**
```text
and hand it to FW-10 (§56.6 row 10, unified M4 exit assembler; G-WEDGE-04 row 5; beads D1 / D1P-039).
```

### BR Op 141 — `FW-30.11` (`fc-fw-30-gswg.11`) — `D1P-060`

- **Field:** `description`
  - **Old:**
```text
the measured equal-G′ discrimination, `Indeterminate` if no pair
```
  - **New:**
```text
the measured equal-G′ discrimination, `Underpowered` (conclusion `Inconclusive`; D1P-060) if no pair
```

### BR Op 142 — `FW-31.03` (`fc-fw-31-5f9l.3`) — `D1P-060`

- **Field:** `description`
  - **Old:**
```text
1. **Drained and undrained limits.** Fixtures in each drainage condition [U: the limit forms; default the drained
  limit is the dry lane's solid contribution plus the capillary term with no viscous suction once the layer has
  drained, and the undrained limit is the Stefan viscous term with the layer volume conserved; both declared in the
  fixture before scoring];
```
  - **New:**
```text
1. **Drained and undrained limits.** Fixtures in each drainage condition (§50.2 G-RUNG-492, beads D1 / D1P-060:
  drained is solid plus capillary with zero viscous suction, and undrained is the Stefan term at conserved layer
  volume; both declared in the fixture before scoring);
```
- **Field:** `description`
  - **Old:**
```text
3. **Planted defects** (CGR-06): [U: the plan names no PD id for these arms; default unnumbered mutants: (i) a branch
  that ignores the drainage condition (same answer drained and undrained), (ii) a readout that never emits
  liquid-bridge rupture];
```
  - **New:**
```text
3. **Planted defects** (CGR-06; **PD-627**, §50.2 G-RUNG-492, beads D1 / D1P-060): (i) a drainage-blind branch
  (same answer drained and undrained), (ii) a readout suppressing liquid-bridge rupture;
```
- **Field:** `description`
  - **Old:**
```text
§16.9; §48.10; §50.2 (G-RUNG-492); §54.0 rule 7. Beads: FW-31.01, FW-31.02.
```
  - **New:**
```text
§16.9; §48.10; §50.2 (G-RUNG-492, PD-627; beads D1); §54.0 rule 7. Beads: FW-31.01, FW-31.02.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
- [ ] Mutant ignoring drainage fails; mutant never emitting liquid-bridge rupture fails
```
  - **New:**
```text
- [ ] PD-627 mutants (drainage-blind branch and readout suppressing liquid-bridge rupture) fail
```

### BR Op 143 — `FW-31.06` (`fc-fw-31-5f9l.6`) — `D1P-007`

- **Field:** `description`
  - **Old:**
```text
(under a
  24-month cap M5 does not exist [U: default the kill is then recorded at the plan's end, the M4 exit, as
  `UNMEASURED-KILLED`, status `Unavailable`]).
```
  - **New:**
```text
(under a
  24-month cap M5 does not exist; §54.10 [beads D1 / D1P-007] records the kill at the M4 exit via FW-10 as
  `UNMEASURED-KILLED`, status `Unavailable`).
```
- **Field:** `description`
  - **Old:**
```text
§2 (BET-491); §16.9; §51.1; §51.2; §54.0 rules 3 and 7; §54.7; §54.9;
```
  - **New:**
```text
§2 (BET-491); §16.9; §51.1; §51.2; §54.0 rules 3 and 7; §54.7; §54.9; §54.10;
```

### BR Op 144 — `FW-33.03` (`fc-fw-33-0vkd.3`) — `D1P-061`

- **Field:** `description`
  - **Old:**
```text
4. Planted fixtures: a non-conserving proposal and a dimensionally inconsistent proposal, each rejected with its
```
  - **New:**
```text
4. Planted fixtures (**PD-630**, §50.2 G-GYM-494, beads D1 / D1P-061): a non-conserving proposal and a dimensionally inconsistent proposal, each rejected with its
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
planted non-conserving and dimensionally inconsistent proposals rejected;
```
  - **New:**
```text
planted non-conserving and dimensionally inconsistent proposals (PD-630; D1P-061) rejected;
```

### BR Op 145 — `FW-33.05` (`fc-fw-33-0vkd.5`) — `D1P-061`

- **Field:** `description`
  - **Old:**
```text
5. A planted selector that picks one member by marginal fit fails (both directions live; CGR-06).
```
  - **New:**
```text
5. A planted selector that picks one member by marginal fit fails (**PD-630**, §50.2 G-GYM-494, beads D1 / D1P-061; both directions live; CGR-06).
```
- **Field:** `description`
  - **Old:**
```text
§28A.1 (A05 workbench, first demonstration); §50.2 (G-GYM-494); §56.6 row 33. Beads: FW-33.04.
```
  - **New:**
```text
§28A.1 (A05 workbench, first demonstration); §50.2 (G-GYM-494, PD-630; beads D1); §56.6 row 33. Beads: FW-33.04.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
planted marginal-fit selector fails;
```
  - **New:**
```text
planted marginal-fit selector (PD-630; D1P-061) fails;
```

### BR Op 146 — `FW-33.08` (`fc-fw-33-0vkd.8`) — `D1P-061`

- **Field:** `description`
  - **Old:**
```text
**BD-175**: the portfolio record and §54.9 states.
```
  - **New:**
```text
**BD-175**: the portfolio record and §54.9 module table (carrying the `Model-revision workbench (§28A.1, A05; X03)` row; beads D1 / D1P-061).
```

### BR Op 147 — `FW-33.09` (`fc-fw-33-0vkd.9`) — `D1P-061`

- **Field:** `description`
  - **Old:**
```text
the compiler-obligation tests (planted non-conserving and dimensionally inconsistent proposals), the
   triple arm with its planted marginal-fit selector,
```
  - **New:**
```text
the compiler-obligation tests (PD-630 planted non-conserving and dimensionally inconsistent proposals; D1P-061), the
   triple arm with its PD-630 planted marginal-fit selector,
```

### BR Op 148 — `BD-304` (`fc-bd-304-f8a3`) — `D1P-030, D1P-035`

- **Field:** `labels`
  - **Old:**
```text
crate:fchem-process, group:ladder, kind:code, phase:M2, wp:WP-40
```
  - **New:**
```text
crate:fchem-claim, crate:fchem-process, group:ladder, kind:code, phase:M2, wp:WP-40
```

### BR Op 149 — `FW-32.01` (`fc-fw-32-8th8.1`) — `D1P-060`

- **Field:** `description`
  - **Old:**
```text
- **Rate constants k** [U: source; default k only from a fixture or a mechanism card calibrated on measured
  discovery markers (`ConstitutiveFit` in `data/chemdb/models/`, §36.8); a k from local rate-law algebra without a
  kinetics owner refuses `FCHEM-DUR-KINETICS-OWNER` (OPEN-DUR-02)].
```
  - **New:**
```text
- **Rate constants k** (§39.3; beads D1 / D1P-060): k comes only from a fixture or a `ConstitutiveFit` mechanism
  card calibrated on measured discovery markers (`data/chemdb/models/`, §36.8), else refuses
  `FCHEM-DUR-KINETICS-OWNER` (OPEN-DUR-02).
```

### BR Op 150 — `FW-32.03` (`fc-fw-32-8th8.3`) — `D1P-060`

- **Field:** `description`
  - **Old:**
```text
never a bulk rate [U: refusal for a bulk-rate request outside the boundary; the
  plan names none; default refuse `FCHEM-DUR-MECHANISM-CHANGE` and see the proposal in notes].
```
  - **New:**
```text
never a bulk rate (a bulk-rate claim outside the regime boundary refuses `FCHEM-DUR-MECHANISM-CHANGE`; §39.3, beads D1 / D1P-060).
```
- **Field:** `description`
  - **Old:**
```text
| Bulk-rate forecast requested outside the boundary | Refused [U: `FCHEM-DUR-MECHANISM-CHANGE`] |
```
  - **New:**
```text
| Bulk-rate forecast requested outside the boundary | `FCHEM-DUR-MECHANISM-CHANGE` (§39.3; beads D1 / D1P-060) |
```

### BR Op 151 — `FW-32.07` (`fc-fw-32-8th8.7`) — `D1P-060`

- **Field:** `description`
  - **Old:**
```text
2. **Planted cross-regime mutant:** a mapping path that ignores the regime map (no refusal at 80 → 23 °C) fails the
  arm [U: the plan names no PD id; default unnumbered].
```
  - **New:**
```text
2. **Planted cross-regime mutant (PD-628, §50.2 G-DUR-493; beads D1 / D1P-060):** a regime-blind
  `AccelerationMapping` that ignores the regime map (no refusal at 80 → 23 °C) fails the arm.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
80 → 23 °C AccelerationMapping refuses FCHEM-DUR-MECHANISM-CHANGE and 70 → 80 °C is not refused by this rule;
```
  - **New:**
```text
80 → 23 °C AccelerationMapping refuses FCHEM-DUR-MECHANISM-CHANGE (PD-628 regime-blind mutant fails; D1P-060) and 70 → 80 °C is not refused by this rule;
```

### BR Op 152 — `FW-32.10` (`fc-fw-32-8th8.10`) — `D1P-007`

- **Field:** `description`
  - **Old:**
```text
[U: under OPEN-OWN-08's 24-month cap M5 does
  not exist; default the kill is recorded at the M4 exit as `UNMEASURED-KILLED`, `Unavailable`; see FW-31-P3].
```
  - **New:**
```text
(§54.10; beads D1 / D1P-007: under OPEN-OWN-08's 24-month cap M5 does not exist and the kill is recorded at the
  M4 exit via FW-10 as `UNMEASURED-KILLED`, status `Unavailable`).
```

### BR Op 153 — `FW-34.04` (`fc-fw-34-fgik.4`) — `D1P-061`

- **Field:** `description`
  - **Old:**
```text
[U: the rejection code; default:
   none in §29.6, so a typed construction error, with a code proposed in FW-34's notes.]
```
  - **New:**
```text
(refuses `FCHEM-GYM-STUDY-MIXED` under NONGOAL-08; beads D1 / D1P-061).
```
- **Field:** `description`
  - **Old:**
```text
| Formulation-edit step as task unit | Rejected (NONGOAL-08) |
```
  - **New:**
```text
| Formulation-edit step as task unit | Refused `FCHEM-GYM-STUDY-MIXED` (NONGOAL-08; beads D1 / D1P-061) |
```

### BR Op 154 — `FW-35.03` (`fc-fw-35-30ib.3`) — `D1P-060`

- **Field:** `description`
  - **Old:**
```text
3. **Planted defects** (both directions live, CGR-06): [U: the plan names no PD id for arm (c); default planted
  arms, without new ids: (i) a card scored on its own fitted counts instead of the reserved ones must be rejected by
  the reservation check; (ii) a card that extrapolates beyond its box instead of refusing must fail the out-of-box
  arm; (iii) a card whose removal is not booked to the extract reservoir must fail with
  `FCHEM-DUR-SURFACE-MASS-UNCLOSED` (arm (a)'s check rerun on the fitted card)]. Each planted arm fails and each
  honest control passes; none is `#[ignore]`d (PD-57). Record the missing PD ids as a proposal, not as new ids.
```
  - **New:**
```text
3. **Planted defects** (both directions live, CGR-06; **PD-629**, §9.8 & §50.2 G-DUR-61, beads D1 / D1P-060):
  (i) a card scored in-sample on its own fitted counts instead of the pre-fit digest-reserved ones must be rejected
  by the reservation check; (ii) a card that extrapolates beyond its box instead of refusing must fail the
  out-of-box arm; (iii) a card whose removal is not booked to the extract reservoir must fail with
  `FCHEM-DUR-SURFACE-MASS-UNCLOSED` (arm (a)'s check rerun on the fitted card). Each planted arm fails and each
  honest control passes; none is `#[ignore]`d (PD-57).
```
- **Field:** `description`
  - **Old:**
```text
§9.8 (G-DUR-61, KILL-DUR-61); §36.8; §39.2; §48.10 (CGR-06, PD-57); §50.2;
```
  - **New:**
```text
§9.8 (G-DUR-61, KILL-DUR-61, PD-629; beads D1); §36.8; §39.2; §48.10 (CGR-06, PD-57); §50.2 (PD-629);
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
- [ ] Planted arms (i) self-scored card, (ii) extrapolating card, (iii) unbooked removal each fail; honest card passes
```
  - **New:**
```text
- [ ] Planted arms PD-629 (i) in-sample-scored card, (ii) extrapolating card, plus (iii) unbooked removal each fail; honest card passes
```

### BR Op 155 — `FW-35.06` (`fc-fw-35-30ib.6`) — `D1P-039`

- **Field:** `description`
  - **Old:**
```text
- **BD-175:** the portfolio record that carries §54.9's module table from M2 [U: the M4 entry's writer; default this
  child writes the module row and BD-175's record is cited].
```
  - **New:**
```text
- **BD-175:** the portfolio record that carries §54.9's module table from M2 (§54.9 recorder rule, beads D1 /
  D1P-039: M3 beads close without pinning open through M4, and FW-10 [§56.6 row 10, unified M4 exit assembler]
  records the month-24 graduation/shelving entry in BD-175's table from this decision record).
```

### BR Op 156 — `FW-36.09` (`fc-fw-36-h434.9`) — `D1P-039, D1P-061`

- **Field:** `description`
  - **Old:**
```text
[U: who
   runs this comparison; default: this child, as the module's recorder.]
```
  - **New:**
```text
(owned here per beads D1 / D1P-061).
```
- **Field:** `description`
  - **Old:**
```text
5. G-WEDGE-04 row 5 reads this entry at the M4 exit; this child writes it, the M4 exit record bead (minted at that
   exit, §56.6 [U: id]) cites it.
```
  - **New:**
```text
5. G-WEDGE-04 row 5 reads this entry at the M4 exit (§54.9 recorder rule, beads D1 / D1P-039: this child records
   FW-36's M3 closure state without pinning open through M4, and FW-10 [§56.6 row 10, unified M4 exit assembler]
   records the month-24 graduation/shelving entry in BD-175's table from this record).
```

### BR Op 157 — `FW-36.10` (`fc-fw-36-h434.10`) — `D1P-038, D1P-039`

- **Field:** `description`
  - **Old:**
```text
4. Record "G-RUNG-05 with the new members": the four member records joined to G-RUNG-05 at the closing revision,
   with FW-01's member records cited where present; any member still pending is listed with its owner and date, never
   `PASS` (§54.0 rule 2; §56.0 rule 4).
```
  - **New:**
```text
4. Record "G-RUNG-05 with the new members": the four member records joined to G-RUNG-05 at the closing revision
   (74 tier gates close jointly with FW-01, and FW-36.05's graph-first builder gates FW-02's network-cell W2 pilot;
   §56.6 rows 1–2, beads D1 / D1P-038), with FW-01's member records cited where present; any member still pending is
   listed with its owner and date, never `PASS` (§54.0 rule 2; §56.0 rule 4).
```
- **Field:** `description`
  - **Old:**
```text
7. Hand-off: the M3 exit record (G-WEDGE-03) and the M4 exit record (G-WEDGE-04 row 5 for KILL-RUNG-150) are minted at
   those exits (§56.6) [U: ids]; this close-out cites the gate records and leaves the exit records to those beads.
```
  - **New:**
```text
7. Hand-off: the M3 exit record (G-WEDGE-03) is minted at M3, and the M4 exit record (G-WEDGE-04 row 5 for
   KILL-RUNG-150) is assembled by FW-10 (§56.6 row 10, unified M4 exit assembler; beads D1 / D1P-039); this
   close-out cites the gate records and leaves exit-record assembly to those beads.
```

### BR Op 158 — `FW-41.07` (`fc-fw-41-c92q.7`) — `D1P-039`

- **Field:** `description`
  - **Old:**
```text
The M4 exit record
(G-WEDGE-04) is FW-10.10's; this close-out cites the gate records and leaves the exit record to that bead.
```
  - **New:**
```text
The M4 exit record
(G-WEDGE-04) is assembled by FW-10.10 (§56.6 row 10, unified M4 exit assembler, coordinating K-PROMO with row 41; beads D1 / D1P-039); this close-out cites the gate records and leaves the exit record to that bead.
```

### BR Op 159 — `FW-42.05` (`fc-fw-42-z5sx.5`) — `D1P-063`

- **Field:** `description`
  - **Old:**
```text
5. Planted defects, both directions live (§56.0 rule 4; CGR-06), none `#[ignore]`d (PD-57): [U: PD ids; none are
   minted for the level-2 arm; default unnumbered planted cases] (a)
```
  - **New:**
```text
5. Planted defects, both directions live (§56.0 rule 4; CGR-06), none `#[ignore]`d (PD-57; **PD-631**, §50.2
   G-GYM-102, beads D1 / D1P-063): (a)
```
- **Field:** `description`
  - **Old:**
```text
§37.6 (G-GYM-102 paragraph); §50.2 (G-GYM-102);
```
  - **New:**
```text
§37.6 (G-GYM-102 paragraph); §50.2 (G-GYM-102, PD-631; beads D1);
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
planted flagship-module and incomplete-package cases fail, the honest extension passes;
```
  - **New:**
```text
PD-631 planted flagship-module and incomplete-package cases fail (D1P-063), the honest extension passes;
```

### BR Op 160 — `FW-37.05` (`fc-fw-37-rwtk.5`) — `D1P-061`

- **Field:** `description`
  - **Old:**
```text
3. Each reduced form runs only "where their validity tests pass": a form whose test has no passing record refuses.
   [U: the refusal code; default: `FCHEM-RUNG-OUT-OF-DOMAIN`, the RUNG code for a provider outside its admitted
   domain.]
```
  - **New:**
```text
3. Each reduced form runs only "where their validity tests pass": a form whose test has no passing record refuses
   `FCHEM-RUNG-OUT-OF-DOMAIN` (beads D1 / D1P-061; reuses the catalogued RUNG code for a provider outside its
   admitted domain).
```
- **Field:** `description`
  - **Old:**
```text
| Reduced form without a passing validity test | Refused (`FCHEM-RUNG-OUT-OF-DOMAIN` by default) |
```
  - **New:**
```text
| Reduced form without a passing validity test | `FCHEM-RUNG-OUT-OF-DOMAIN` (beads D1 / D1P-061) |
```

### BR Op 161 — `FW-43.02` (`fc-fw-43-5jqh.2`) — `D1P-063`

- **Field:** `description`
  - **Old:**
```text
| Unsupported at a non-smooth point | Status unsupported [U: code; default: the scope stays a gap, `FCHEM-GYM-EXTENSION-GAP`; primal execution continues] |
```
  - **New:**
```text
| Unsupported at a non-smooth point | Status unsupported, leaving scope as `FCHEM-GYM-EXTENSION-GAP` (§50.2 G-GYM-102; beads D1 / D1P-063); primal execution continues |
```

### BR Op 162 — `FW-43.04` (`fc-fw-43-5jqh.4`) — `D1P-063`

- **Field:** `description`
  - **Old:**
```text
5. Planted failures, both directions live (§56.0 rule 4; CGR-06), none `#[ignore]`d (PD-57): a wrong unit, a wrong
   checkpoint, a wrong law version, and a smooth result at the planted kink each fail; the honest product passes.
   [U: PD ids; none minted; default unnumbered planted cases.]
```
  - **New:**
```text
5. Planted failures, both directions live (§56.0 rule 4; CGR-06), none `#[ignore]`d (PD-57; **PD-632**, §50.2
   G-GYM-102, beads D1 / D1P-063): a wrong unit, a wrong checkpoint, a wrong law version, and a smooth result at the
   planted kink each fail; the honest product passes.
```

### BR Op 163 — `FW-43.05` (`fc-fw-43-5jqh.5`) — `D1P-063`

- **Field:** `description`
  - **Old:**
```text
4. Planted failures, both directions live (CGR-06): a tangent compiled from a different declaration version, a wrong
   parameter unit, and a smooth result at a planted constraint switch each fail.
```
  - **New:**
```text
4. Planted failures, both directions live (CGR-06; **PD-632**, §50.2 G-GYM-102, beads D1 / D1P-063): a tangent
   compiled from a different declaration version, a wrong parameter unit, and a smooth result at a planted constraint
   switch each fail.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
planted wrong-version, wrong-unit and smooth-at-switch cases fail;
```
  - **New:**
```text
PD-632 planted wrong-version, wrong-unit and smooth-at-switch cases fail (D1P-063);
```

### BR Op 164 — `FW-43.07` (`fc-fw-43-5jqh.7`) — `D1P-063`

- **Field:** `description`
  - **Old:**
```text
4. Planted failures (CGR-06): a wrong law version, a wrong checkpoint, a wrong unit, and a smooth result at a planted
```
  - **New:**
```text
4. Planted failures (CGR-06; **PD-632**, §50.2 G-GYM-102, beads D1 / D1P-063): a wrong law version, a wrong checkpoint, a wrong unit, and a smooth result at a planted
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
planted wrong-version, checkpoint, unit and smooth-at-transition cases failing;
```
  - **New:**
```text
PD-632 planted wrong-version, checkpoint, unit and smooth-at-transition cases failing (D1P-063);
```

### BR Op 165 — `FW-38.01` (`fc-fw-38-qjgm.1`) — `D1P-062`

- **Field:** `description`
  - **Old:**
```text
- **Opening precondition (check first):** "The `diffusion_cell` row (BD-152)": BD-152 reserved `diffusion_cell` and
  FW-03.01 built it as the seventh kernel;
```
  - **New:**
```text
- **Opening precondition (check first):** "The `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1 / D1P-062)": BD-152 reserved `diffusion_cell` and
  FW-03.01 (§56.6 row 3) built it as the seventh kernel;
```

### BR Op 166 — `FW-38.11` (`fc-fw-38-qjgm.11`) — `D1P-039`

- **Field:** `description`
  - **Old:**
```text
4. G-WEDGE-04 row 5 reads these entries at the M4 exit; the M4 exit record bead (minted then, §56.6 [U: id]) cites
   them.
```
  - **New:**
```text
4. G-WEDGE-04 row 5 reads these entries at the M4 exit (§54.9 recorder rule, beads D1 / D1P-039: M3 beads close
   without pinning open through M4, and FW-10 [§56.6 row 10, unified M4 exit assembler] records the month-24
   graduation/shelving entries in BD-175's table from these records).
```

### BR Op 167 — `FW-38.12` (`fc-fw-38-qjgm.12`) — `D1P-062, D1P-039`

- **Field:** `description`
  - **Old:**
```text
- **Opening precondition (check first):** "The `diffusion_cell` row (BD-152); BD-175's §54.9 module table for the
  module record".
```
  - **New:**
```text
- **Opening precondition (check first):** "The `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1 / D1P-062); BD-175's §54.9 module table for the
  module record".
```
- **Field:** `description`
  - **Old:**
```text
6. Hand-off: the M3 exit (G-WEDGE-03) and M4 exit (G-WEDGE-04 row 5) records are minted at those exits (§56.6) [U:
   ids]; this close-out cites the gate and kill records and leaves the exit records to those beads.
```
  - **New:**
```text
6. Hand-off: the M3 exit (G-WEDGE-03) is minted at M3, and the M4 exit (G-WEDGE-04 row 5) is assembled by FW-10
   (§56.6 row 10, unified M4 exit assembler; beads D1 / D1P-039); this close-out cites the gate and kill records and
   leaves exit-record assembly to those beads.
```

### BR Op 168 — `FW-44.08` (`fc-fw-44-5xyf.8`) — `D1P-063`

- **Field:** `description`
  - **Old:**
```text
6. Planted defects, both directions live (§56.0 rule 4; CGR-06), none `#[ignore]`d (PD-57): [U: PD ids; none minted;
   default unnumbered planted cases]
```
  - **New:**
```text
6. Planted defects, both directions live (§56.0 rule 4; CGR-06), none `#[ignore]`d (PD-57; **PD-633**, §50.2
   G-GYM-103, beads D1 / D1P-063):
```
- **Field:** `description`
  - **Old:**
```text
§29.7 (G-GYM-103 paragraph); §50.2 (G-GYM-103);
```
  - **New:**
```text
§29.7 (G-GYM-103 paragraph); §50.2 (G-GYM-103, PD-633; beads D1);
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
planted silent-fetch, stale-dependent and embedded-quarantine cases fail;
```
  - **New:**
```text
PD-633 planted silent-fetch, stale-dependent and embedded-quarantine cases fail (D1P-063);
```

### BR Op 169 — `FW-45.02` (`fc-fw-45-goc5.2`) — `D1P-064`

- **Field:** `description`
  - **Old:**
```text
A flow
   set that does not close refuses. [U: the refusal code for an unclosed descendant balance; §29.6 names none;
   default: the mint returns a typed error and no descendants, and the missing code is a proposal (FW-45-P1).]
```
  - **New:**
```text
A flow
   set that does not close refuses `FCHEM-ID-COMPOSITION-UNCLOSED` and mints no descendants (§24.3 item 4(b); beads D1 / D1P-064).
```
- **Field:** `description`
  - **Old:**
```text
| Mass or species balance does not close | No descendants minted; typed error; code [U], logged as a proposal |
```
  - **New:**
```text
| Mass or species balance does not close | No descendants minted; `FCHEM-ID-COMPOSITION-UNCLOSED` (§24.3 item 4(b); beads D1 / D1P-064) |
```

### BR Op 170 — `FW-45.08` (`fc-fw-45-goc5.8`) — `D1P-064`

- **Field:** `description`
  - **Old:**
```text
[U: the refusal when a calibration action is offered as a
   product; default: the planner rejects it with a typed error and the missing code is a proposal (FW-45-P2).]
```
  - **New:**
```text
(offering a calibration action as a terminal product refuses `FCHEM-GYM-STUDY-MIXED`; §8.4, beads D1 / D1P-064).
```
- **Field:** `description`
  - **Old:**
```text
| Calibration action offered as a product | Rejected by the planner; code [U], a proposal |
```
  - **New:**
```text
| Calibration action offered as a product | `FCHEM-GYM-STUDY-MIXED` (§8.4; beads D1 / D1P-064) |
```

### BR Op 171 — `FW-47.04` (`fc-fw-47-n9b9f.4`) — `D1P-064`

- **Field:** `description`
  - **Old:**
```text
1. Seal the declared bracket ratio before the measured runs. [U: the ratio; §18.5 says "within its declared ratio"
   without a value; default: declared in the arm's plan before any measured pathway runs, never after.]
```
  - **New:**
```text
1. Seal the declared bracket ratio per model family before the measured runs (§18.5, beads D1 / D1P-064: default
   conservative factor `[0.5×, 3×]` unless tightened by ADR).
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
- [ ] The bracket ratio is sealed before any measured pathway runs
```
  - **New:**
```text
- [ ] The bracket ratio (default conservative factor [0.5×, 3×] unless tightened by ADR; §18.5 / D1P-064) is sealed before any measured pathway runs
```

### BR Op 172 — `FW-48.04` (`fc-fw-48-87c4l.4`) — `D1P-064`

- **Field:** `description`
  - **Old:**
```text
A resume names the
   checkpoint hash; a mismatch refuses. [U: the refusal for a checkpoint hash mismatch; default: the resume is refused
   with a typed error, and the missing code is a proposal.]
```
  - **New:**
```text
A resume names the
   checkpoint hash; a mismatch refuses `FCHEM-SUB-CHECKPOINT-MISMATCH` (§29.6 SUB row, §46.8; beads D1 / D1P-064).
```
- **Field:** `description`
  - **Old:**
```text
| Checkpoint hash mismatch | Resume refused [U code] |
```
  - **New:**
```text
| Checkpoint hash mismatch | `FCHEM-SUB-CHECKPOINT-MISMATCH` (§29.6, §46.8; beads D1 / D1P-064) |
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
ResumableStudy checkpoints carry content-hash identity and state only;
```
  - **New:**
```text
ResumableStudy checkpoints carry content-hash identity and state only (hash mismatch refuses FCHEM-SUB-CHECKPOINT-MISMATCH; D1P-064);
```

### BR Op 173 — `FW-48.07` (`fc-fw-48-87c4l.7`) — `D1P-064`

- **Field:** `description`
  - **Old:**
```text
[U: the "uninterrupted" reference for a multiday
   campaign that cannot run uninterrupted under RULE 1.1; default: a scaled-down twin of the same study small enough
   to run in one attempt, declared before the run.]
```
  - **New:**
```text
(§46.8, beads D1 / D1P-064: uninterrupted reference is a single-run reference for small benchmarks, or a
   checkpoint-free multi-segment reference at matched tolerances where RULE 1.1 caps a single run, declared before
   the run).
```

### BR Op 174 — `BD-064` (`fc-bd-064-qy5`) — `D1P-020`

- **Field:** `dependencies`
  - **Old:**
```text
(no edge BD-064 -> BD-059)
```
  - **New:**
```text
blocks: fc-bd-064-qy5 -> fc-bd-059-14t (BD-064 -> BD-059)
```

### BR Op 175 — `BD-074` (`fc-bd-074-sfc`) — `D1P-021`

- **Field:** `dependencies`
  - **Old:**
```text
(no edge BD-074 -> BD-064)
```
  - **New:**
```text
blocks: fc-bd-074-sfc -> fc-bd-064-qy5 (BD-074 -> BD-064)
```

### BR Op 176 — `BD-071` (`fc-bd-071-05q`) — `D1P-022`

- **Field:** `dependencies`
  - **Old:**
```text
(no edge BD-071 -> BD-017)
```
  - **New:**
```text
blocks: fc-bd-071-05q -> fc-bd-017-npz (BD-071 -> BD-017)
```

### BR Op 177 — `BD-106` (`fc-bd-106-st4`) — `D1P-024`

- **Field:** `dependencies`
  - **Old:**
```text
(no edge BD-106 -> BD-102)
```
  - **New:**
```text
blocks: fc-bd-106-st4 -> fc-bd-102-x36 (BD-106 -> BD-102)
```

### BR Op 178 — `BD-004` (`fc-bd-004-vhh`) — `D1P-016`

- **Field:** `description (Done when verbatim)`
  - **Old:**
```text
Every §41.4 row under its id with posture, gate and fallback (§41.4 DESIGN): the FrankenSim rows FD-01…15 and FD-18 carry the one FrankenSim 40-hex week-1 rev (§41.5), FD-16 and FD-20 their own, and every consumed row among them (all but FD-07, FD-13 and FD-14) its `normal_build_inputs_blake3`, so every source the M0 crates, BD-005's harness, BD-007's metadata check and BD-008's probe (FD-11, then fs-bo of FD-12) use is pinned before `check-stack-lock` (BD-020) runs; the other suite rows (FD-17, FD-19, FD-21…35) stay rev-less until the bump PR that opens their first consumer (§41.6), and a `Cargo.lock` source on a rev-less row fails the check (R3 review). The root `[patch.crates-io] asupersync` (§42.7) is added here at FD-16's rev, and the same patch in `tests/admission-smoke/` with BD-005 (R3 review). Pinning is not admission: FD-04 stays confined to `fchem-thermo-bridge` from its M2 row, FD-08/-09/-10/-18 wait for X-R1-8 (BD-007), FD-11/-12 for G-WK-00 and G-WK-01, FD-06 sits behind G-GYM-08, and FD-13/-14 stay not consumed (R2, R3 review). `.deps/frankensim` and `.deps/asupersync` (a full, non-sparse checkout) at the lock revs with matching hashes (OPEN-SUB-01 fallback ready); the sibling clones beside `.deps/frankensim` at the §32.5 revisions (not the FD pins), needed only to load its workspace: frankensqlite at an asupersync-0.7-compatible revision (`2fd94f0f7` or later), frankenscipy at 0.4.0 (`44c93c16bd`), and franken_networkx, franken_numpy and frankentorch at FrankenSim's `constellation.lock` heads (R2 review); G-SUB-01 exact-source restoration and refusal controls (§41.7). First, before any pin is chosen, write an authorized `git bundle` of every FrankenSim revision the plan cites as FACT that the declared origin's refs lack (at R7, `fc82b4ab2e`, `819d36bd96`, `3e579e7e03`, `93cb0d8678`, `6383b27a`, `40fe38f418`, `b21249bd88`, `f3656d0ebd`, `d2a44387` and `08e9195c` were reachable only from the owner's local clone), with its digest in the §41.7 source record (R7 review)
```
  - **New:**
```text
Every §41.4 row under its id with posture, gate and fallback (§41.4 DESIGN): the FrankenSim rows FD-01…15 and FD-18 carry the one FrankenSim 40-hex week-1 rev (§41.5), FD-16 and FD-20 their own, and every consumed row among them (all but FD-07, FD-13 and FD-14) its `normal_build_inputs_blake3`, so every source the M0 crates, BD-005's harness, BD-007's metadata check and BD-008's probe (FD-11, then fs-bo of FD-12) use is pinned before `check-stack-lock` (BD-020) runs; the other suite rows (FD-17, FD-19, FD-21…35) stay rev-less until the bump PR that opens their first consumer (§41.6), verified here by lock-shape validation and enforced against `Cargo.lock` by `check-stack-lock` (BD-020's planted arm, where a `Cargo.lock` source on a rev-less row fails the check; R3 review; beads D1). The root `[patch.crates-io] asupersync` (§42.7) is added here at FD-16's rev, and the same patch in `tests/admission-smoke/` with BD-005 (R3 review). Pinning is not admission: FD-04 stays confined to `fchem-thermo-bridge` from its M2 row, FD-08/-09/-10/-18 wait for X-R1-8 (BD-007), FD-11/-12 for G-WK-00 and G-WK-01, FD-06 sits behind G-GYM-08, and FD-13/-14 stay not consumed (R2, R3 review). `.deps/frankensim` and `.deps/asupersync` (a full, non-sparse checkout) at the lock revs with matching hashes (OPEN-SUB-01 fallback ready); the sibling clones beside `.deps/frankensim` at the §32.5 revisions (not the FD pins), needed only to load its workspace: frankensqlite at an asupersync-0.7-compatible revision (`2fd94f0f7` or later), frankenscipy at 0.4.0 (`44c93c16bd`), and franken_networkx, franken_numpy and frankentorch at FrankenSim's `constellation.lock` heads (R2 review); G-SUB-01 exact-source restoration and refusal controls (§41.7). First, before any pin is chosen, write an authorized `git bundle` of every FrankenSim revision the plan cites as FACT that the declared origin's refs lack (at R7, `fc82b4ab2e`, `819d36bd96`, `3e579e7e03`, `93cb0d8678`, `6383b27a`, `40fe38f418`, `b21249bd88`, `f3656d0ebd`, `d2a44387` and `08e9195c` were reachable only from the owner's local clone), with its digest in the §41.7 source record (R7 review)
```
- **Field:** `acceptance_criteria (item 1 verbatim)`
  - **Old:**
```text
Every §41.4 row under its id with posture, gate and fallback (§41.4 DESIGN): the FrankenSim rows FD-01…15 and FD-18 carry the one FrankenSim 40-hex week-1 rev (§41.5), FD-16 and FD-20 their own, and every consumed row among them (all but FD-07, FD-13 and FD-14) its `normal_build_inputs_blake3`, so every source the M0 crates, BD-005's harness, BD-007's metadata check and BD-008's probe (FD-11, then fs-bo of FD-12) use is pinned before `check-stack-lock` (BD-020) runs; the other suite rows (FD-17, FD-19, FD-21…35) stay rev-less until the bump PR that opens their first consumer (§41.6), and a `Cargo.lock` source on a rev-less row fails the check (R3 review). The root `[patch.crates-io] asupersync` (§42.7) is added here at FD-16's rev, and the same patch in `tests/admission-smoke/` with BD-005 (R3 review). Pinning is not admission: FD-04 stays confined to `fchem-thermo-bridge` from its M2 row, FD-08/-09/-10/-18 wait for X-R1-8 (BD-007), FD-11/-12 for G-WK-00 and G-WK-01, FD-06 sits behind G-GYM-08, and FD-13/-14 stay not consumed (R2, R3 review). `.deps/frankensim` and `.deps/asupersync` (a full, non-sparse checkout) at the lock revs with matching hashes (OPEN-SUB-01 fallback ready); the sibling clones beside `.deps/frankensim` at the §32.5 revisions (not the FD pins), needed only to load its workspace: frankensqlite at an asupersync-0.7-compatible revision (`2fd94f0f7` or later), frankenscipy at 0.4.0 (`44c93c16bd`), and franken_networkx, franken_numpy and frankentorch at FrankenSim's `constellation.lock` heads (R2 review); G-SUB-01 exact-source restoration and refusal controls (§41.7). First, before any pin is chosen, write an authorized `git bundle` of every FrankenSim revision the plan cites as FACT that the declared origin's refs lack (at R7, `fc82b4ab2e`, `819d36bd96`, `3e579e7e03`, `93cb0d8678`, `6383b27a`, `40fe38f418`, `b21249bd88`, `f3656d0ebd`, `d2a44387` and `08e9195c` were reachable only from the owner's local clone), with its digest in the §41.7 source record (R7 review)
```
  - **New:**
```text
Every §41.4 row under its id with posture, gate and fallback (§41.4 DESIGN): the FrankenSim rows FD-01…15 and FD-18 carry the one FrankenSim 40-hex week-1 rev (§41.5), FD-16 and FD-20 their own, and every consumed row among them (all but FD-07, FD-13 and FD-14) its `normal_build_inputs_blake3`, so every source the M0 crates, BD-005's harness, BD-007's metadata check and BD-008's probe (FD-11, then fs-bo of FD-12) use is pinned before `check-stack-lock` (BD-020) runs; the other suite rows (FD-17, FD-19, FD-21…35) stay rev-less until the bump PR that opens their first consumer (§41.6), verified here by lock-shape validation and enforced against `Cargo.lock` by `check-stack-lock` (BD-020's planted arm, where a `Cargo.lock` source on a rev-less row fails the check; R3 review; beads D1). The root `[patch.crates-io] asupersync` (§42.7) is added here at FD-16's rev, and the same patch in `tests/admission-smoke/` with BD-005 (R3 review). Pinning is not admission: FD-04 stays confined to `fchem-thermo-bridge` from its M2 row, FD-08/-09/-10/-18 wait for X-R1-8 (BD-007), FD-11/-12 for G-WK-00 and G-WK-01, FD-06 sits behind G-GYM-08, and FD-13/-14 stay not consumed (R2, R3 review). `.deps/frankensim` and `.deps/asupersync` (a full, non-sparse checkout) at the lock revs with matching hashes (OPEN-SUB-01 fallback ready); the sibling clones beside `.deps/frankensim` at the §32.5 revisions (not the FD pins), needed only to load its workspace: frankensqlite at an asupersync-0.7-compatible revision (`2fd94f0f7` or later), frankenscipy at 0.4.0 (`44c93c16bd`), and franken_networkx, franken_numpy and frankentorch at FrankenSim's `constellation.lock` heads (R2 review); G-SUB-01 exact-source restoration and refusal controls (§41.7). First, before any pin is chosen, write an authorized `git bundle` of every FrankenSim revision the plan cites as FACT that the declared origin's refs lack (at R7, `fc82b4ab2e`, `819d36bd96`, `3e579e7e03`, `93cb0d8678`, `6383b27a`, `40fe38f418`, `b21249bd88`, `f3656d0ebd`, `d2a44387` and `08e9195c` were reachable only from the owner's local clone), with its digest in the §41.7 source record (R7 review)
```

### BR Op 179 — `BD-088` (`fc-bd-088-m67`) — `D1P-003, D1P-019`

- **Field:** `description (Done when verbatim)`
  - **Old:**
```text
PROT-TOUCH-01/02, -DSC-01/02, -DMA-01/02, -CS-04 (J-A-04's card: `compression_set_iso1856` or `_astm_d3574_d`, declared before any data, both keys registered in §30.5 with their mandatory axes; GF-03 × ε on the original-thickness basis), -CS-01/02 (kept as foils) and -TACK-01 pass `protocol.check`; G-GYM-01 (GF-01 with tan δ against the unrounded 9/11, GF-02a, GF-02b, GF-03 and GF-11 on C1, GF-11 with separate driven-surface and moving-front targets and the surface-minus-front energy balance, a swapped extraction point failing; the GF-11 fixture also under G-VV-CG2-02; R2 review; GF-54, the two-phase subcooled case, with its four ledgers closing (the 10 mm accounting-plane arm included, PD-222 failing) and PD-154, GF-11's band used as an envelope for a subcooled start, refusing `FCHEM-PROT-SCENARIO-AS-ENVELOPE`; GF-02b to 0.1 K absolute; R3X review, S06 and minor defects) and G-VV-CG2-01; G-GYM-02 on synthetic raw traces (PO-GYM-05); G-PROT-01, split by assumption (R3 review): A-3, a 32–34 °C shear query on the Hongda fit, which is absolute axial Prony fitted at 1–20 Hz with test temperature unknown (FrankenSim `data/matdb/seed-v1/hongda-pu65-deng2025-prony-reference/properties.tsv`), refuses `FCHEM-PROT-FIT-SCOPE` at the card boundary in `fchem-protocol`, before any law runs; A-8, an ω outside GF-01's or Hongda's declared band refuses `FCHEM-PROT-OUT-OF-BAND` through `LoweredModel::modulus_checked` in the worker; Hongda parity in band; e2e: `J0-touch`/initial touch on GF-02b. The arms that evaluate a constitutive law (GF-01's Prony modulus, GF-02b's, GF-11's and GF-54's finite-slab solver, GF-03's recovery, G-PROT-01's Hongda parity and its A-8 arm through `LoweredModel::modulus_checked`) run in the worker through BD-081's client, since `fchem-protocol` holds no law (INV-PROT-01). Until G-WK-01 passes they are qualification receipts that count toward G-GYM-01 and G-PROT-01 only together with that record (§43.4; R2 review). **KILL-WK-03 form** (G-WK-00 failure branch, BD-016) and **No-runner form** (BD-183's host-availability record): the cards pass `protocol.check`; G-GYM-02 extraction parity passes on synthetic raw traces; the closed-form known answers (GF-01's tan δ = 9/11, GF-02a, GF-03's CS = 0.3894) hold on C1 against analytic trace fixtures, with no law in `fchem-protocol`; G-PROT-01's A-3 arm still runs, since the fit-scope refusal evaluates no law (R3 review); the worker arms (G-PROT-01's parity and A-8 among them) including the GF-02b e2e and the worker arms of CG2-01/02, are deferred with BD-079 on a G-WK-00 failure and recorded `Unavailable` and deferred under no-runner. A continuum request refuses `FCHEM-WK-NOT-ADMITTED` (§37.5 G-WEDGE-01 row 2 fallback; R2 review). After a measured G-WK-01 miss on a qualified runner the built worker's arms stay receipts, never PASS
```
  - **New:**
```text
PROT-TOUCH-01/02, -DSC-01/02/03 (PROT-DSC-03 `thermal_scan` binding, §23.3; beads D1), -DMA-01/02, -CS-04 (J-A-04's card: `compression_set_iso1856` or `_astm_d3574_d`, declared before any data, both keys registered in §30.5 with their mandatory axes; GF-03 × ε on the original-thickness basis), -CS-01/02 (kept as foils) and -TACK-01 pass `protocol.check`; G-GYM-01 (GF-01 with tan δ against the unrounded 9/11, GF-02a, GF-02b, GF-03 and GF-11 on C1, GF-11 with separate driven-surface and moving-front targets and the surface-minus-front energy balance, a swapped extraction point failing; the GF-11 fixture also under G-VV-CG2-02; R2 review; GF-54, the two-phase subcooled case, with its four ledgers closing within the CGR-05 ledger-closure tolerance registered by BD-088 in `fchem-gate-tolerances.toml` before GF-54 runs and reused by BD-130 (the 10 mm accounting-plane arm included, PD-222 failing; beads D1) and PD-154, GF-11's band used as an envelope for a subcooled start, refusing `FCHEM-PROT-SCENARIO-AS-ENVELOPE`; GF-02b to 0.1 K absolute; R3X review, S06 and minor defects) and G-VV-CG2-01; G-GYM-02 on synthetic raw traces (PO-GYM-05); G-PROT-01, split by assumption (R3 review): A-3, a 32–34 °C shear query on the Hongda fit, which is absolute axial Prony fitted at 1–20 Hz with test temperature unknown (FrankenSim `data/matdb/seed-v1/hongda-pu65-deng2025-prony-reference/properties.tsv`), refuses `FCHEM-PROT-FIT-SCOPE` at the card boundary in `fchem-protocol`, before any law runs; A-8, an ω outside GF-01's or Hongda's declared band refuses `FCHEM-PROT-OUT-OF-BAND` through `LoweredModel::modulus_checked` in the worker; Hongda parity in band; e2e: `J0-touch`/initial touch on GF-02b. The arms that evaluate a constitutive law (GF-01's Prony modulus, GF-02b's, GF-11's and GF-54's finite-slab solver, GF-03's recovery, G-PROT-01's Hongda parity and its A-8 arm through `LoweredModel::modulus_checked`) run in the worker through BD-081's client, since `fchem-protocol` holds no law (INV-PROT-01). Until G-WK-01 passes they are qualification receipts that count toward G-GYM-01 and G-PROT-01 only together with that record (§43.4; R2 review). **KILL-WK-03 form** (G-WK-00 failure branch, BD-016) and **No-runner form** (BD-183's host-availability record): the cards pass `protocol.check`; G-GYM-02 extraction parity passes on synthetic raw traces; the closed-form known answers (GF-01's tan δ = 9/11, GF-02a, GF-03's CS = 0.3894) hold on C1 against analytic trace fixtures, with no law in `fchem-protocol`; G-PROT-01's A-3 arm still runs, since the fit-scope refusal evaluates no law (R3 review); the worker arms (G-PROT-01's parity and A-8 among them) including the GF-02b e2e and the worker arms of CG2-01/02, are deferred with BD-079 on a G-WK-00 failure and recorded `Unavailable` and deferred under no-runner. A continuum request refuses `FCHEM-WK-NOT-ADMITTED` (§37.5 G-WEDGE-01 row 2 fallback; R2 review). After a measured G-WK-01 miss on a qualified runner the built worker's arms stay receipts, never PASS
```
- **Field:** `acceptance_criteria (item 1 verbatim)`
  - **Old:**
```text
PROT-TOUCH-01/02, -DSC-01/02, -DMA-01/02, -CS-04 (J-A-04's card: `compression_set_iso1856` or `_astm_d3574_d`, declared before any data, both keys registered in §30.5 with their mandatory axes; GF-03 × ε on the original-thickness basis), -CS-01/02 (kept as foils) and -TACK-01 pass `protocol.check`; G-GYM-01 (GF-01 with tan δ against the unrounded 9/11, GF-02a, GF-02b, GF-03 and GF-11 on C1, GF-11 with separate driven-surface and moving-front targets and the surface-minus-front energy balance, a swapped extraction point failing; the GF-11 fixture also under G-VV-CG2-02; R2 review; GF-54, the two-phase subcooled case, with its four ledgers closing (the 10 mm accounting-plane arm included, PD-222 failing) and PD-154, GF-11's band used as an envelope for a subcooled start, refusing `FCHEM-PROT-SCENARIO-AS-ENVELOPE`; GF-02b to 0.1 K absolute; R3X review, S06 and minor defects) and G-VV-CG2-01; G-GYM-02 on synthetic raw traces (PO-GYM-05); G-PROT-01, split by assumption (R3 review): A-3, a 32–34 °C shear query on the Hongda fit, which is absolute axial Prony fitted at 1–20 Hz with test temperature unknown (FrankenSim `data/matdb/seed-v1/hongda-pu65-deng2025-prony-reference/properties.tsv`), refuses `FCHEM-PROT-FIT-SCOPE` at the card boundary in `fchem-protocol`, before any law runs; A-8, an ω outside GF-01's or Hongda's declared band refuses `FCHEM-PROT-OUT-OF-BAND` through `LoweredModel::modulus_checked` in the worker; Hongda parity in band; e2e: `J0-touch`/initial touch on GF-02b. The arms that evaluate a constitutive law (GF-01's Prony modulus, GF-02b's, GF-11's and GF-54's finite-slab solver, GF-03's recovery, G-PROT-01's Hongda parity and its A-8 arm through `LoweredModel::modulus_checked`) run in the worker through BD-081's client, since `fchem-protocol` holds no law (INV-PROT-01). Until G-WK-01 passes they are qualification receipts that count toward G-GYM-01 and G-PROT-01 only together with that record (§43.4; R2 review). **KILL-WK-03 form** (G-WK-00 failure branch, BD-016) and **No-runner form** (BD-183's host-availability record): the cards pass `protocol.check`; G-GYM-02 extraction parity passes on synthetic raw traces; the closed-form known answers (GF-01's tan δ = 9/11, GF-02a, GF-03's CS = 0.3894) hold on C1 against analytic trace fixtures, with no law in `fchem-protocol`; G-PROT-01's A-3 arm still runs, since the fit-scope refusal evaluates no law (R3 review); the worker arms (G-PROT-01's parity and A-8 among them) including the GF-02b e2e and the worker arms of CG2-01/02, are deferred with BD-079 on a G-WK-00 failure and recorded `Unavailable` and deferred under no-runner. A continuum request refuses `FCHEM-WK-NOT-ADMITTED` (§37.5 G-WEDGE-01 row 2 fallback; R2 review). After a measured G-WK-01 miss on a qualified runner the built worker's arms stay receipts, never PASS
```
  - **New:**
```text
PROT-TOUCH-01/02, -DSC-01/02/03 (PROT-DSC-03 `thermal_scan` binding, §23.3; beads D1), -DMA-01/02, -CS-04 (J-A-04's card: `compression_set_iso1856` or `_astm_d3574_d`, declared before any data, both keys registered in §30.5 with their mandatory axes; GF-03 × ε on the original-thickness basis), -CS-01/02 (kept as foils) and -TACK-01 pass `protocol.check`; G-GYM-01 (GF-01 with tan δ against the unrounded 9/11, GF-02a, GF-02b, GF-03 and GF-11 on C1, GF-11 with separate driven-surface and moving-front targets and the surface-minus-front energy balance, a swapped extraction point failing; the GF-11 fixture also under G-VV-CG2-02; R2 review; GF-54, the two-phase subcooled case, with its four ledgers closing within the CGR-05 ledger-closure tolerance registered by BD-088 in `fchem-gate-tolerances.toml` before GF-54 runs and reused by BD-130 (the 10 mm accounting-plane arm included, PD-222 failing; beads D1) and PD-154, GF-11's band used as an envelope for a subcooled start, refusing `FCHEM-PROT-SCENARIO-AS-ENVELOPE`; GF-02b to 0.1 K absolute; R3X review, S06 and minor defects) and G-VV-CG2-01; G-GYM-02 on synthetic raw traces (PO-GYM-05); G-PROT-01, split by assumption (R3 review): A-3, a 32–34 °C shear query on the Hongda fit, which is absolute axial Prony fitted at 1–20 Hz with test temperature unknown (FrankenSim `data/matdb/seed-v1/hongda-pu65-deng2025-prony-reference/properties.tsv`), refuses `FCHEM-PROT-FIT-SCOPE` at the card boundary in `fchem-protocol`, before any law runs; A-8, an ω outside GF-01's or Hongda's declared band refuses `FCHEM-PROT-OUT-OF-BAND` through `LoweredModel::modulus_checked` in the worker; Hongda parity in band; e2e: `J0-touch`/initial touch on GF-02b. The arms that evaluate a constitutive law (GF-01's Prony modulus, GF-02b's, GF-11's and GF-54's finite-slab solver, GF-03's recovery, G-PROT-01's Hongda parity and its A-8 arm through `LoweredModel::modulus_checked`) run in the worker through BD-081's client, since `fchem-protocol` holds no law (INV-PROT-01). Until G-WK-01 passes they are qualification receipts that count toward G-GYM-01 and G-PROT-01 only together with that record (§43.4; R2 review). **KILL-WK-03 form** (G-WK-00 failure branch, BD-016) and **No-runner form** (BD-183's host-availability record): the cards pass `protocol.check`; G-GYM-02 extraction parity passes on synthetic raw traces; the closed-form known answers (GF-01's tan δ = 9/11, GF-02a, GF-03's CS = 0.3894) hold on C1 against analytic trace fixtures, with no law in `fchem-protocol`; G-PROT-01's A-3 arm still runs, since the fit-scope refusal evaluates no law (R3 review); the worker arms (G-PROT-01's parity and A-8 among them) including the GF-02b e2e and the worker arms of CG2-01/02, are deferred with BD-079 on a G-WK-00 failure and recorded `Unavailable` and deferred under no-runner. A continuum request refuses `FCHEM-WK-NOT-ADMITTED` (§37.5 G-WEDGE-01 row 2 fallback; R2 review). After a measured G-WK-01 miss on a qualified runner the built worker's arms stay receipts, never PASS
```

### BR Op 180 — `BD-119` (`fc-bd-119-cnj`) — `D1P-026`

- **Field:** `description (Done when verbatim)`
  - **Old:**
```text
United atom, no Coulomb, NVT then NPT; velocity-Verlet honest control (PD-10) and a planted Newton's-third-law violation (PD-28); TraPPE only as dev-only fixtures (INV-RUNG-15); `check-schedule` shows ≤ 2 probes and no dependents
```
  - **New:**
```text
United atom (minimal harmonic bonds/angles and Ryckaert–Bellemans torsions for the UA chain; general all-atom bonded terms and electrostatics stay in BD-188; beads D1), no Coulomb, NVT then NPT; velocity-Verlet honest control (PD-10) and a planted Newton's-third-law violation (PD-28); TraPPE only as dev-only fixtures (INV-RUNG-15); `check-schedule` shows ≤ 2 probes and no dependents
```
- **Field:** `acceptance_criteria (item 1 verbatim)`
  - **Old:**
```text
United atom, no Coulomb, NVT then NPT; velocity-Verlet honest control (PD-10) and a planted Newton's-third-law violation (PD-28); TraPPE only as dev-only fixtures (INV-RUNG-15); `check-schedule` shows ≤ 2 probes and no dependents
```
  - **New:**
```text
United atom (minimal harmonic bonds/angles and Ryckaert–Bellemans torsions for the UA chain; general all-atom bonded terms and electrostatics stay in BD-188; beads D1), no Coulomb, NVT then NPT; velocity-Verlet honest control (PD-10) and a planted Newton's-third-law violation (PD-28); TraPPE only as dev-only fixtures (INV-RUNG-15); `check-schedule` shows ≤ 2 probes and no dependents
```

### BR Op 181 — `BD-135` (`fc-bd-135-qdmm`) — `D1P-027`

- **Field:** `description (Done when verbatim)`
  - **Old:**
```text
The receipt census shows ≥ 3 distinct `PROT-*` protocol cards green at HEAD with INV-WEDGE-04 fresh receipts (BD-133's GC Tg coupon carries no `PROT-*` card and is not counted toward the 3 protocols; beads R1); otherwise KILL-WEDGE-06 fires. A stage that returned `Refused(FCHEM-WK-NOT-ADMITTED)` is not a protocol run in the census. **KILL-WK-03 form** (including no-runner, §56.7 item 5): the census counts ≥ 3 distinct protocol cards run end to end through `fchem-protocol` and the gym journey harness on analytic and synthetic-oracle traces (BD-088's KILL-WK-03 form), with fresh tooling receipts, labelled tooling-only and never a continuum PASS; fewer than 3 fires KILL-WEDGE-06 (§37.5 G-WEDGE-01 row 8 fallback; §43.4; R3 review)
```
  - **New:**
```text
The receipt census shows ≥ 3 distinct `PROT-*` protocol cards green at HEAD with INV-WEDGE-04 fresh receipts (BD-133's GC Tg coupon carries no `PROT-*` card and is not counted toward the 3 protocols; beads R1); otherwise KILL-WEDGE-06 fires. On the admitted-worker path with ≥ 5 benchmarks (BD-124), BD-135 scores F-E2 through BD-130's J-A-01 chain and records KILL-WEDGE-11's final M1 disposition (beads D1). A stage that returned `Refused(FCHEM-WK-NOT-ADMITTED)` is not a protocol run in the census. **KILL-WK-03 form** (including no-runner, §56.7 item 5): the census counts ≥ 3 distinct protocol cards run end to end through `fchem-protocol` and the gym journey harness on analytic and synthetic-oracle traces (BD-088's KILL-WK-03 form), with fresh tooling receipts, labelled tooling-only and never a continuum PASS; fewer than 3 fires KILL-WEDGE-06 (§37.5 G-WEDGE-01 row 8 fallback; §43.4; R3 review)
```
- **Field:** `acceptance_criteria (item 1 verbatim)`
  - **Old:**
```text
The receipt census shows ≥ 3 distinct `PROT-*` protocol cards green at HEAD with INV-WEDGE-04 fresh receipts (BD-133's GC Tg coupon carries no `PROT-*` card and is not counted toward the 3 protocols; beads R1); otherwise KILL-WEDGE-06 fires. A stage that returned `Refused(FCHEM-WK-NOT-ADMITTED)` is not a protocol run in the census. **KILL-WK-03 form** (including no-runner, §56.7 item 5): the census counts ≥ 3 distinct protocol cards run end to end through `fchem-protocol` and the gym journey harness on analytic and synthetic-oracle traces (BD-088's KILL-WK-03 form), with fresh tooling receipts, labelled tooling-only and never a continuum PASS; fewer than 3 fires KILL-WEDGE-06 (§37.5 G-WEDGE-01 row 8 fallback; §43.4; R3 review)
```
  - **New:**
```text
The receipt census shows ≥ 3 distinct `PROT-*` protocol cards green at HEAD with INV-WEDGE-04 fresh receipts (BD-133's GC Tg coupon carries no `PROT-*` card and is not counted toward the 3 protocols; beads R1); otherwise KILL-WEDGE-06 fires. On the admitted-worker path with ≥ 5 benchmarks (BD-124), BD-135 scores F-E2 through BD-130's J-A-01 chain and records KILL-WEDGE-11's final M1 disposition (beads D1). A stage that returned `Refused(FCHEM-WK-NOT-ADMITTED)` is not a protocol run in the census. **KILL-WK-03 form** (including no-runner, §56.7 item 5): the census counts ≥ 3 distinct protocol cards run end to end through `fchem-protocol` and the gym journey harness on analytic and synthetic-oracle traces (BD-088's KILL-WK-03 form), with fresh tooling receipts, labelled tooling-only and never a continuum PASS; fewer than 3 fires KILL-WEDGE-06 (§37.5 G-WEDGE-01 row 8 fallback; §43.4; R3 review)
```

### BR Op 182 — `BD-136` (`fc-bd-136-cez7`) — `D1P-034`

- **Field:** `description (Done when verbatim)`
  - **Old:**
```text
The 17 gates §48.14 adds at M1 (CG0-02 moved to M2), plus CGR-80 (BD-505), each recorded with both arms at HEAD, stochastic gates with their envelope receipts, G-CLM-06 on BD-502's plans, each `gate_evidence` receipt candidate-bound (§49.3 rule 2; BD-059); the G-RUNG-02 bundle record (M1) written from its component gates; BD-450's `GrantSet` check rerun on the live M1 plateau bracket with BD-117's G-RUNG-06 rank-agreement record (one `RankGrant`, no contrast or threshold grant; §56.3 BD-450; beads R1, Phase C); G-RUNG-06's validity and utility records rerun on BD-116's `fchem-rung-network` Rank-slot provider (BD-117; beads R1, Phase C). **KILL-WK-03 form:** after a G-WK-00 failure, the worker arms of CG1-01/03, CG2-01/02 and CG4-03/04 are published deferred with their blocked owners (BD-079 for CG1/CG2, BD-081 for CG4's live arms) and the live count is stated for the branch (§54.0 rule 2); under BD-183's **No-runner form**, close on the worker-free arms, list the process-backed arms of CG1-01/03, CG2-01/02 and CG4-03/04 as `Unavailable` and deferred, retain bounded BD-079 tests as tooling receipts when the worker was built, and state the live count for that branch (R5 review). After a measured G-WK-01 miss on a qualified runner, the worker arms keep their receipts from the built worker, counted as receipts and never as PASS while the worker is unadmitted (§43.4 fail-closed; R2 review)
```
  - **New:**
```text
The 17 gates §48.14 adds at M1 (CG0-02 moved to M2), plus CGR-80 (BD-505), each recorded with both arms at HEAD, stochastic gates with their envelope receipts, G-CLM-06 on BD-502's plans, each `gate_evidence` receipt candidate-bound (§49.3 rule 2; BD-059); the G-RUNG-02 bundle record (M1) written from its component gates; BD-450's `GrantSet` check rerun on the live M1 plateau bracket with BD-117's G-RUNG-06 rank-agreement record (one `RankGrant`, no contrast or threshold grant; §56.3 BD-450; beads R1, Phase C); G-RUNG-06's validity and utility records rerun on BD-116's `fchem-rung-network` Rank-slot provider (BD-117; beads R1, Phase C). **KILL-WK-03 form:** after a G-WK-00 failure, the worker arms of CG1-01/03, CG2-01/02, CG3-05 and CG4-03/04 are published deferred with their blocked owners (BD-079 for CG1/CG2, BD-089 for CG3-05's worker arm, BD-081 for CG4's live arms; beads D1) and the live count is stated for the branch (§54.0 rule 2); under BD-183's **No-runner form**, close on the worker-free arms, list the process-backed arms of CG1-01/03, CG2-01/02, CG3-05 and CG4-03/04 as `Unavailable` and deferred, retain bounded BD-079 tests as tooling receipts when the worker was built, and state the live count for that branch (R5 review). After a measured G-WK-01 miss on a qualified runner, the worker arms keep their receipts from the built worker, counted as receipts and never as PASS while the worker is unadmitted (§43.4 fail-closed; R2 review)
```
- **Field:** `acceptance_criteria (item 1 verbatim)`
  - **Old:**
```text
The 17 gates §48.14 adds at M1 (CG0-02 moved to M2), plus CGR-80 (BD-505), each recorded with both arms at HEAD, stochastic gates with their envelope receipts, G-CLM-06 on BD-502's plans, each `gate_evidence` receipt candidate-bound (§49.3 rule 2; BD-059); the G-RUNG-02 bundle record (M1) written from its component gates; BD-450's `GrantSet` check rerun on the live M1 plateau bracket with BD-117's G-RUNG-06 rank-agreement record (one `RankGrant`, no contrast or threshold grant; §56.3 BD-450; beads R1, Phase C); G-RUNG-06's validity and utility records rerun on BD-116's `fchem-rung-network` Rank-slot provider (BD-117; beads R1, Phase C). **KILL-WK-03 form:** after a G-WK-00 failure, the worker arms of CG1-01/03, CG2-01/02 and CG4-03/04 are published deferred with their blocked owners (BD-079 for CG1/CG2, BD-081 for CG4's live arms) and the live count is stated for the branch (§54.0 rule 2); under BD-183's **No-runner form**, close on the worker-free arms, list the process-backed arms of CG1-01/03, CG2-01/02 and CG4-03/04 as `Unavailable` and deferred, retain bounded BD-079 tests as tooling receipts when the worker was built, and state the live count for that branch (R5 review). After a measured G-WK-01 miss on a qualified runner, the worker arms keep their receipts from the built worker, counted as receipts and never as PASS while the worker is unadmitted (§43.4 fail-closed; R2 review)
```
  - **New:**
```text
The 17 gates §48.14 adds at M1 (CG0-02 moved to M2), plus CGR-80 (BD-505), each recorded with both arms at HEAD, stochastic gates with their envelope receipts, G-CLM-06 on BD-502's plans, each `gate_evidence` receipt candidate-bound (§49.3 rule 2; BD-059); the G-RUNG-02 bundle record (M1) written from its component gates; BD-450's `GrantSet` check rerun on the live M1 plateau bracket with BD-117's G-RUNG-06 rank-agreement record (one `RankGrant`, no contrast or threshold grant; §56.3 BD-450; beads R1, Phase C); G-RUNG-06's validity and utility records rerun on BD-116's `fchem-rung-network` Rank-slot provider (BD-117; beads R1, Phase C). **KILL-WK-03 form:** after a G-WK-00 failure, the worker arms of CG1-01/03, CG2-01/02, CG3-05 and CG4-03/04 are published deferred with their blocked owners (BD-079 for CG1/CG2, BD-089 for CG3-05's worker arm, BD-081 for CG4's live arms; beads D1) and the live count is stated for the branch (§54.0 rule 2); under BD-183's **No-runner form**, close on the worker-free arms, list the process-backed arms of CG1-01/03, CG2-01/02, CG3-05 and CG4-03/04 as `Unavailable` and deferred, retain bounded BD-079 tests as tooling receipts when the worker was built, and state the live count for that branch (R5 review). After a measured G-WK-01 miss on a qualified runner, the worker arms keep their receipts from the built worker, counted as receipts and never as PASS while the worker is unadmitted (§43.4 fail-closed; R2 review)
```

### BR Op 183 — `BD-142` (`fc-bd-142-vjyv`) — `D1P-025, D1P-027`

- **Field:** `description (Done when verbatim)`
  - **Old:**
```text
Rows 1–9 of §37.5 PASS or exit on their named fallbacks with fresh receipts; 22 crates plus the worker, or the KILL-WK-03 record citing the applicable BD-016 or BD-082 projection and, under no-runner, BD-183's host-availability record (§56.7 item 5; R5 review): rows 1, 2, 6 and 8 on their fallbacks (row 8: BD-135's KILL-WK-03 form; R3 review), the label reduced to "tooling proven", worker built and admitted counts stated separately, and BD-078 and BD-079 open as gated after a G-WK-00 failure; the gate record publishes the manifest's expected, executed and deferred gate IDs (§56.7); the §54.3 kill checks recorded by name, among them KILL-WEDGE-02 (BD-133), KILL-GYM-04 (BD-185), KILL-DATA-04 (BD-123) and KILL-RUNG-01's month-6 feasibility disposition (BD-193); under OPEN-SUB-100's and OPEN-SUB-170's defaults, confirm KILL-WK-03 `UNMEASURED-KILLED` at its M1 date, BD-081's live arms `Unavailable`, and KILL-SUB-03 for `macos-dev` from BD-183's host-availability record, with the `linux-cgroup2` arm `Unavailable` and deferred; the M1 gates outside the wedge rows recorded from their owning beads, without becoming wedge rows: G-CLM-71's M1 arm (BD-451), with BD-100's passport printing BD-451's populated `PredictiveGuarantee` scope and covered selection policies (§29.4; beads R1, Phase C), rerun on BD-129's live `J0-network` network stage, G-CLM-73 (BD-452, through BD-453 and BD-454), G-ID-04's scope arms (BD-453), G-ID-70 (BD-454, with every M1 `ProtocolCard` carrying its key's canonical estimand digest from BD-454's export; beads R1, Phase C), G-DATA-90 (BD-554), G-DATA-92 (BD-556), G-GYM-100 (BD-607), G-GYM-101 (BD-609), G-CLM-100 (BD-608; its OS arm deferred until OPEN-OWN-100 chooses strong separation), G-SUB-104's M1 arms (BD-084; restore on BD-675, extended by BD-607 and BD-608, or BD-675's recorded deferral; beads R2), the worked trace (BD-300; G-GYM-15, §54.15) and G-ID-90 (b)'s `PhysicalMeasurementEventId` arm, run here over BD-552's `EquivalenceMapping` migrations and BD-555's events with physical event counts unchanged across `Split` and `Merge` (§30.7; beads R1, Phase C); the phase review lists the defaults in force (R2 review)
```
  - **New:**
```text
Rows 1–9 of §37.5 PASS or exit on their named fallbacks with fresh receipts; 22 crates plus the worker, or the KILL-WK-03 record citing the applicable BD-016 or BD-082 projection and, under no-runner, BD-183's host-availability record (§56.7 item 5; R5 review): rows 1, 2, 6 and 8 on their fallbacks (row 8: BD-135's KILL-WK-03 form; R3 review), the label reduced to "tooling proven", worker built and admitted counts stated separately, and BD-078 and BD-079 open as gated after a G-WK-00 failure; the gate record publishes the manifest's expected, executed and deferred gate IDs (§56.7); the §54.3 kill checks recorded by name, among them KILL-WEDGE-02 (BD-133), KILL-GYM-04 (BD-185), KILL-DATA-04 (BD-123) and KILL-RUNG-01's month-6 feasibility disposition (BD-193); under OPEN-SUB-100's and OPEN-SUB-170's defaults, confirm KILL-WK-03 `UNMEASURED-KILLED` at its M1 date, BD-081's live arms `Unavailable`, and KILL-SUB-03 for `macos-dev` from BD-183's host-availability record, with the `linux-cgroup2` arm `Unavailable` and deferred; the M1 gates outside the wedge rows recorded from their owning beads, without becoming wedge rows: G-CLM-71's M1 arm (BD-451), with BD-100's passport printing BD-451's populated `PredictiveGuarantee` scope and covered selection policies (§29.4; beads R1, Phase C), rerun on BD-129's live `J0-network` network stage, G-CLM-73 (BD-452, through BD-453 and BD-454), G-ID-04's scope arms (BD-453), G-ID-70 (BD-454, with every M1 `ProtocolCard` carrying its key's canonical estimand digest from BD-454's export; beads R1, Phase C), G-DATA-90 (BD-554), G-DATA-92 (BD-556), G-GYM-100 (BD-607), G-GYM-101 (BD-609), G-CLM-100 (BD-608; its OS arm deferred until OPEN-OWN-100 chooses strong separation), G-SUB-104's M1 arms (BD-084; restore on BD-675, extended by BD-607 and BD-608, or BD-675's recorded deferral; beads R2), the worked trace (BD-300; G-GYM-15, §54.15) and G-ID-90 (b)'s `PhysicalMeasurementEventId` arm, run here over BD-552's `EquivalenceMapping` migrations and BD-555's events with physical event counts unchanged across `Split` and `Merge` (§30.7; beads R1, Phase C); all M1 `docs/delivery/` `gate_evidence` records written outside BD-084's descendants are ingested into `fchem-ledger` (§50.0), BD-135's F-E2/KILL-WEDGE-11 disposition and ancestor M1 hand-offs recorded at exit, and the phase review lists the defaults in force (R2 review; beads D1)
```
- **Field:** `acceptance_criteria (item 1 verbatim)`
  - **Old:**
```text
Rows 1–9 of §37.5 PASS or exit on their named fallbacks with fresh receipts; 22 crates plus the worker, or the KILL-WK-03 record citing the applicable BD-016 or BD-082 projection and, under no-runner, BD-183's host-availability record (§56.7 item 5; R5 review): rows 1, 2, 6 and 8 on their fallbacks (row 8: BD-135's KILL-WK-03 form; R3 review), the label reduced to "tooling proven", worker built and admitted counts stated separately, and BD-078 and BD-079 open as gated after a G-WK-00 failure; the gate record publishes the manifest's expected, executed and deferred gate IDs (§56.7); the §54.3 kill checks recorded by name, among them KILL-WEDGE-02 (BD-133), KILL-GYM-04 (BD-185), KILL-DATA-04 (BD-123) and KILL-RUNG-01's month-6 feasibility disposition (BD-193); under OPEN-SUB-100's and OPEN-SUB-170's defaults, confirm KILL-WK-03 `UNMEASURED-KILLED` at its M1 date, BD-081's live arms `Unavailable`, and KILL-SUB-03 for `macos-dev` from BD-183's host-availability record, with the `linux-cgroup2` arm `Unavailable` and deferred; the M1 gates outside the wedge rows recorded from their owning beads, without becoming wedge rows: G-CLM-71's M1 arm (BD-451), with BD-100's passport printing BD-451's populated `PredictiveGuarantee` scope and covered selection policies (§29.4; beads R1, Phase C), rerun on BD-129's live `J0-network` network stage, G-CLM-73 (BD-452, through BD-453 and BD-454), G-ID-04's scope arms (BD-453), G-ID-70 (BD-454, with every M1 `ProtocolCard` carrying its key's canonical estimand digest from BD-454's export; beads R1, Phase C), G-DATA-90 (BD-554), G-DATA-92 (BD-556), G-GYM-100 (BD-607), G-GYM-101 (BD-609), G-CLM-100 (BD-608; its OS arm deferred until OPEN-OWN-100 chooses strong separation), G-SUB-104's M1 arms (BD-084; restore on BD-675, extended by BD-607 and BD-608, or BD-675's recorded deferral; beads R2), the worked trace (BD-300; G-GYM-15, §54.15) and G-ID-90 (b)'s `PhysicalMeasurementEventId` arm, run here over BD-552's `EquivalenceMapping` migrations and BD-555's events with physical event counts unchanged across `Split` and `Merge` (§30.7; beads R1, Phase C); the phase review lists the defaults in force (R2 review)
```
  - **New:**
```text
Rows 1–9 of §37.5 PASS or exit on their named fallbacks with fresh receipts; 22 crates plus the worker, or the KILL-WK-03 record citing the applicable BD-016 or BD-082 projection and, under no-runner, BD-183's host-availability record (§56.7 item 5; R5 review): rows 1, 2, 6 and 8 on their fallbacks (row 8: BD-135's KILL-WK-03 form; R3 review), the label reduced to "tooling proven", worker built and admitted counts stated separately, and BD-078 and BD-079 open as gated after a G-WK-00 failure; the gate record publishes the manifest's expected, executed and deferred gate IDs (§56.7); the §54.3 kill checks recorded by name, among them KILL-WEDGE-02 (BD-133), KILL-GYM-04 (BD-185), KILL-DATA-04 (BD-123) and KILL-RUNG-01's month-6 feasibility disposition (BD-193); under OPEN-SUB-100's and OPEN-SUB-170's defaults, confirm KILL-WK-03 `UNMEASURED-KILLED` at its M1 date, BD-081's live arms `Unavailable`, and KILL-SUB-03 for `macos-dev` from BD-183's host-availability record, with the `linux-cgroup2` arm `Unavailable` and deferred; the M1 gates outside the wedge rows recorded from their owning beads, without becoming wedge rows: G-CLM-71's M1 arm (BD-451), with BD-100's passport printing BD-451's populated `PredictiveGuarantee` scope and covered selection policies (§29.4; beads R1, Phase C), rerun on BD-129's live `J0-network` network stage, G-CLM-73 (BD-452, through BD-453 and BD-454), G-ID-04's scope arms (BD-453), G-ID-70 (BD-454, with every M1 `ProtocolCard` carrying its key's canonical estimand digest from BD-454's export; beads R1, Phase C), G-DATA-90 (BD-554), G-DATA-92 (BD-556), G-GYM-100 (BD-607), G-GYM-101 (BD-609), G-CLM-100 (BD-608; its OS arm deferred until OPEN-OWN-100 chooses strong separation), G-SUB-104's M1 arms (BD-084; restore on BD-675, extended by BD-607 and BD-608, or BD-675's recorded deferral; beads R2), the worked trace (BD-300; G-GYM-15, §54.15) and G-ID-90 (b)'s `PhysicalMeasurementEventId` arm, run here over BD-552's `EquivalenceMapping` migrations and BD-555's events with physical event counts unchanged across `Split` and `Merge` (§30.7; beads R1, Phase C); all M1 `docs/delivery/` `gate_evidence` records written outside BD-084's descendants are ingested into `fchem-ledger` (§50.0), BD-135's F-E2/KILL-WEDGE-11 disposition and ancestor M1 hand-offs recorded at exit, and the phase review lists the defaults in force (R2 review; beads D1)
```

### BR Op 184 — `BD-351` (`fc-bd-351-g315`) — `D1P-028`

- **Field:** `description (Done when verbatim)`
  - **Old:**
```text
Every compression-set provider declares `admitted_max_strain` with its deformation mode; a PROT-CS-04 request above it routes to an admitted finite-strain or protocol-surrogate provider, else refuses `FCHEM-PROT-STRAIN-DOMAIN` (INV-PROT-50); unit tests at, just below and just above the boundary; property test: no request above the declared strain ever returns a linear-Prony value; metamorphic: the CS_orig = CS_defl × ε identity holds at every admitted strain; G-PROT-50 with PD-157 refusing; GF-57 and PD-223 (a surrogate served at a compression level held out from its validation) registered as the pending fixtures of G-PROT-50's M3 high-strain arm; e2e: integration test over fixture J-A-04 PROT-CS-04 requests logs the 50% and 90% `FCHEM-PROT-STRAIN-DOMAIN` refusals and the small-strain pass in JSON-lines (adopted and rerun inside `data/journeys/j-a-04/` by BD-186; beads R1)
```
  - **New:**
```text
Every compression-set provider declares `admitted_max_strain` with its deformation mode; a PROT-CS-04 request above it routes to an admitted finite-strain or protocol-surrogate provider, else refuses `FCHEM-PROT-STRAIN-DOMAIN` (INV-PROT-50); unit tests at, just below and just above the boundary; property test: no request above the declared strain ever returns a linear-Prony value; metamorphic: the CS_orig = CS_defl × ε identity holds at every admitted strain; G-PROT-50 with PD-157 refusing; GF-57 and PD-223 (a surrogate served at a compression level held out from its validation) registered as the pending fixtures of G-PROT-50's M3 high-strain arm; e2e: integration test over fixture J-A-04 PROT-CS-04 requests logs the 50% and 90% `FCHEM-PROT-STRAIN-DOMAIN` refusals and the small-strain pass in JSON-lines (analytic closed-form GF-03 passes while the worker is unadmitted, with the worker-backed continuum arm recorded `Unavailable` under §43.4 until the worker passes G-WK-01; adopted and rerun inside `data/journeys/j-a-04/` by BD-186; beads R1; beads D1)
```
- **Field:** `acceptance_criteria (item 1 verbatim)`
  - **Old:**
```text
Every compression-set provider declares `admitted_max_strain` with its deformation mode; a PROT-CS-04 request above it routes to an admitted finite-strain or protocol-surrogate provider, else refuses `FCHEM-PROT-STRAIN-DOMAIN` (INV-PROT-50); unit tests at, just below and just above the boundary; property test: no request above the declared strain ever returns a linear-Prony value; metamorphic: the CS_orig = CS_defl × ε identity holds at every admitted strain; G-PROT-50 with PD-157 refusing; GF-57 and PD-223 (a surrogate served at a compression level held out from its validation) registered as the pending fixtures of G-PROT-50's M3 high-strain arm; e2e: integration test over fixture J-A-04 PROT-CS-04 requests logs the 50% and 90% `FCHEM-PROT-STRAIN-DOMAIN` refusals and the small-strain pass in JSON-lines (adopted and rerun inside `data/journeys/j-a-04/` by BD-186; beads R1)
```
  - **New:**
```text
Every compression-set provider declares `admitted_max_strain` with its deformation mode; a PROT-CS-04 request above it routes to an admitted finite-strain or protocol-surrogate provider, else refuses `FCHEM-PROT-STRAIN-DOMAIN` (INV-PROT-50); unit tests at, just below and just above the boundary; property test: no request above the declared strain ever returns a linear-Prony value; metamorphic: the CS_orig = CS_defl × ε identity holds at every admitted strain; G-PROT-50 with PD-157 refusing; GF-57 and PD-223 (a surrogate served at a compression level held out from its validation) registered as the pending fixtures of G-PROT-50's M3 high-strain arm; e2e: integration test over fixture J-A-04 PROT-CS-04 requests logs the 50% and 90% `FCHEM-PROT-STRAIN-DOMAIN` refusals and the small-strain pass in JSON-lines (analytic closed-form GF-03 passes while the worker is unadmitted, with the worker-backed continuum arm recorded `Unavailable` under §43.4 until the worker passes G-WK-01; adopted and rerun inside `data/journeys/j-a-04/` by BD-186; beads R1; beads D1)
```

### BR Op 185 — `BD-450` (`fc-bd-450-bes`) — `D1P-023`

- **Field:** `description (Done when verbatim)`
  - **Old:**
```text
`OperationGrant` (`PriorUse`, `RankGrant`, `ContrastGrant`, `ThresholdGrant`) with private constructors, the private `GrantSet`, IR-1…IR-4 and `registries/permission_policy.toml` (v1) read by `grant()`; unit tests per constructor and per IR rule (IR-2 orders a pair only when simultaneous intervals at z = 2.2414, or two `Verified` enclosures under one convention — tested with a crate-internal test fixture here since `fchem-admit` depends on `fchem-claim` (§44.2) and checked against live K-VER handles at BD-075 — are disjoint (beads R1); GR-3: a measured anchor with no passed contrast record yields no `ContrastGrant`, and none needs a `RankGrant`); a compile-fail test rejects `Ord` or `PartialOrd` on `UsePermission` (INV-CLM-70); property test over random interval pairs: no ordering is granted from overlapping intervals, and no grant kind is derived without a cited IR rule (`FCHEM-CLM-NO-IMPLICATION`); metamorphic: a +100 K offset on every prediction keeps a passed `RankGrant` and never yields a `ThresholdGrant`; G-CLM-70 both arms (PD-171 fails; the honest disjoint pair passes); G-CLM-03's grant arms (INV-CLM-03, NL-07 intersection) over ≥ 10⁵ random provenance DAGs, with the NL-07 metamorphic test moved from BD-047 (removing a grant from one load-bearing input never adds a grant to the composite; R4 review); `check-chem-claims` rule 8 refuses an ordered `permitted_uses` list and an `AbsoluteThreshold` X-Est row without an endpoint receipt; e2e: an integration test over a fixture `J0-network`/network `SlotClaim` with a test-only policy fingerprint and fixture rank-agreement record writes its `GrantSet` (one `RankGrant`, no contrast or threshold grant) and policy fingerprint in JSON-lines (rerun on the live M1 plateau bracket at BD-136, the first bead with BD-116, BD-117 and BD-450 as ancestors; beads R1, Phase C)
```
  - **New:**
```text
`OperationGrant` (`PriorUse`, `RankGrant`, `ContrastGrant`, `ThresholdGrant`) with private constructors, the private `GrantSet`, IR-1…IR-4 and `registries/permission_policy.toml` (v1) read by `grant()`; unit tests per constructor and per IR rule (IR-2 orders a pair only when simultaneous intervals at z = 2.2414, or two `Verified` enclosures under one convention — tested with a crate-internal test fixture here since `fchem-admit` depends on `fchem-claim` (§44.2) and checked against live K-VER handles at BD-075 — are disjoint (beads R1); GR-3: a measured anchor with no passed contrast record yields no `ContrastGrant`, and none needs a `RankGrant`); a compile-fail test rejects `Ord` or `PartialOrd` on `UsePermission` (INV-CLM-70); property test over random interval pairs: no ordering is granted from overlapping intervals, and no grant kind is derived without a cited IR rule (`FCHEM-CLM-NO-IMPLICATION`); metamorphic: a +100 K offset on every prediction keeps a passed `RankGrant` and never yields a `ThresholdGrant`; G-CLM-70 both arms (PD-171 fails; the honest disjoint pair passes); G-CLM-03's grant arms (INV-CLM-03, NL-07 intersection) over ≥ 10⁵ random provenance DAGs, with the NL-07 metamorphic test moved from BD-047 (removing a grant from one load-bearing input never adds a grant to the composite; R4 review); `check-chem-claims` rule 8 refuses an ordered `permitted_uses` list and an `AbsoluteThreshold` X-Est row without an endpoint receipt; e2e: an integration test over a fixture `J0-network`/network `ChemClaim` (BD-047; the live M1 `SlotClaim` is rerun on the live plateau bracket at BD-136; beads D1) with a test-only policy fingerprint and fixture rank-agreement record writes its `GrantSet` (one `RankGrant`, no contrast or threshold grant) and policy fingerprint in JSON-lines (rerun on the live M1 plateau bracket at BD-136, the first bead with BD-116, BD-117 and BD-450 as ancestors; beads R1, Phase C)
```
- **Field:** `acceptance_criteria (item 1 verbatim)`
  - **Old:**
```text
`OperationGrant` (`PriorUse`, `RankGrant`, `ContrastGrant`, `ThresholdGrant`) with private constructors, the private `GrantSet`, IR-1…IR-4 and `registries/permission_policy.toml` (v1) read by `grant()`; unit tests per constructor and per IR rule (IR-2 orders a pair only when simultaneous intervals at z = 2.2414, or two `Verified` enclosures under one convention — tested with a crate-internal test fixture here since `fchem-admit` depends on `fchem-claim` (§44.2) and checked against live K-VER handles at BD-075 — are disjoint (beads R1); GR-3: a measured anchor with no passed contrast record yields no `ContrastGrant`, and none needs a `RankGrant`); a compile-fail test rejects `Ord` or `PartialOrd` on `UsePermission` (INV-CLM-70); property test over random interval pairs: no ordering is granted from overlapping intervals, and no grant kind is derived without a cited IR rule (`FCHEM-CLM-NO-IMPLICATION`); metamorphic: a +100 K offset on every prediction keeps a passed `RankGrant` and never yields a `ThresholdGrant`; G-CLM-70 both arms (PD-171 fails; the honest disjoint pair passes); G-CLM-03's grant arms (INV-CLM-03, NL-07 intersection) over ≥ 10⁵ random provenance DAGs, with the NL-07 metamorphic test moved from BD-047 (removing a grant from one load-bearing input never adds a grant to the composite; R4 review); `check-chem-claims` rule 8 refuses an ordered `permitted_uses` list and an `AbsoluteThreshold` X-Est row without an endpoint receipt; e2e: an integration test over a fixture `J0-network`/network `SlotClaim` with a test-only policy fingerprint and fixture rank-agreement record writes its `GrantSet` (one `RankGrant`, no contrast or threshold grant) and policy fingerprint in JSON-lines (rerun on the live M1 plateau bracket at BD-136, the first bead with BD-116, BD-117 and BD-450 as ancestors; beads R1, Phase C)
```
  - **New:**
```text
`OperationGrant` (`PriorUse`, `RankGrant`, `ContrastGrant`, `ThresholdGrant`) with private constructors, the private `GrantSet`, IR-1…IR-4 and `registries/permission_policy.toml` (v1) read by `grant()`; unit tests per constructor and per IR rule (IR-2 orders a pair only when simultaneous intervals at z = 2.2414, or two `Verified` enclosures under one convention — tested with a crate-internal test fixture here since `fchem-admit` depends on `fchem-claim` (§44.2) and checked against live K-VER handles at BD-075 — are disjoint (beads R1); GR-3: a measured anchor with no passed contrast record yields no `ContrastGrant`, and none needs a `RankGrant`); a compile-fail test rejects `Ord` or `PartialOrd` on `UsePermission` (INV-CLM-70); property test over random interval pairs: no ordering is granted from overlapping intervals, and no grant kind is derived without a cited IR rule (`FCHEM-CLM-NO-IMPLICATION`); metamorphic: a +100 K offset on every prediction keeps a passed `RankGrant` and never yields a `ThresholdGrant`; G-CLM-70 both arms (PD-171 fails; the honest disjoint pair passes); G-CLM-03's grant arms (INV-CLM-03, NL-07 intersection) over ≥ 10⁵ random provenance DAGs, with the NL-07 metamorphic test moved from BD-047 (removing a grant from one load-bearing input never adds a grant to the composite; R4 review); `check-chem-claims` rule 8 refuses an ordered `permitted_uses` list and an `AbsoluteThreshold` X-Est row without an endpoint receipt; e2e: an integration test over a fixture `J0-network`/network `ChemClaim` (BD-047; the live M1 `SlotClaim` is rerun on the live plateau bracket at BD-136; beads D1) with a test-only policy fingerprint and fixture rank-agreement record writes its `GrantSet` (one `RankGrant`, no contrast or threshold grant) and policy fingerprint in JSON-lines (rerun on the live M1 plateau bracket at BD-136, the first bead with BD-116, BD-117 and BD-450 as ancestors; beads R1, Phase C)
```

### BR Op 186 — `BD-064.06` (`fc-bd-064-qy5.6`) — `D1P-020`

- **Field:** `description`
  - **Old:**
```text
- `fchem-claims.json` is BD-059's, not an ancestor of BD-064 [fail-closed: the row check runs once the file exists and
  this child's close reason cites it when BD-059 closes; P-064-1 proposes the edge].
```
  - **New:**
```text
- **BD-059** (ancestor; added by D1P-020): `fchem-claims.json` for the row check (§37.3).
```
- **Field:** `description`
  - **Old:**
```text
- Test names, passing log and digest; a close reason specific to this child (CGR-08), citing BD-059's file once it has
  closed.
```
  - **New:**
```text
- Test names, passing log and digest; a close reason specific to this child (CGR-08), citing BD-059's `fchem-claims.json`.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
a journey cannot print a number with no fchem-claims.json row (§37.3), enforced once the file exists (BD-059, cited when BD-059 closes);
```
  - **New:**
```text
a journey cannot print a number with no fchem-claims.json row (§37.3; BD-059 is an ancestor via D1P-020);
```

### BR Op 187 — `BD-065.06` (`fc-bd-065-5t6.6`) — `D1P-020`

- **Field:** `description`
  - **Old:**
```text
- `fchem-claims.json` is BD-059's, not an ancestor [fail-closed: the index stays off every user surface until its row
  exists; cited when BD-059 closes; P-065-1].
```
  - **New:**
```text
- **BD-059** (ancestor through BD-064; added by D1P-020): `fchem-claims.json` holding the stoichiometry row.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
the index is kept off every user surface until its fchem-claims.json row exists (default for the parent's [U]; BD-059, cited when BD-059 closes);
```
  - **New:**
```text
the index is checked directly against BD-059's fchem-claims.json row (BD-059 is now an ancestor through BD-064 via D1P-020);
```

### BR Op 188 — `BD-071.04` (`fc-bd-071-05q.4`) — `D1P-022`

- **Field:** `description`
  - **Old:**
```text
- **BD-071.03**: the OPEN-OWN-09 record. `schedule.toml` and `check-schedule` are BD-017's, not an ancestor
  [fail-closed: the re-check waits for them; cited when BD-017 closes; P-071-1].
```
  - **New:**
```text
- **BD-071.03**: the OPEN-OWN-09 record. **BD-017** (ancestor; added by D1P-022): `registries/schedule.toml` and `check-schedule`.
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
by running check-schedule against an amended registries/schedule.toml (cited when BD-017 closes),
```
  - **New:**
```text
by running check-schedule (ancestor BD-017 via D1P-022) against an amended registries/schedule.toml,
```

### BR Op 189 — `BD-074.05` (`fc-bd-074-sfc.5`) — `D1P-021`

- **Field:** `description`
  - **Old:**
```text
2. Add the M0 item-7 note with a link to the receipt schema, and to BD-064's executed example when it exists (cited
   when BD-064 closes; D1b-E1-P05).
```
  - **New:**
```text
2. Add the M0 item-7 note with a link to the receipt schema and to ancestor BD-064's executed example receipt (BD-064 is now an ancestor via D1P-021).
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
linking BD-064's example receipt when it exists,
```
  - **New:**
```text
linking ancestor BD-064's executed example receipt (D1P-021),
```

### BR Op 190 — `BD-106.06` (`fc-bd-106-st4.6`) — `D1P-024`

- **Field:** `description`
  - **Old:**
```text
refusal that bound the campaign's spend (INV-GYM-18, G-GYM-13) are BD-102's; BD-102 is unrelated to BD-106 in the plan
graph, so that reconciliation is cited when BD-102 closes.
```
  - **New:**
```text
refusal that bound the campaign's spend (INV-GYM-18, G-GYM-13) are ancestor BD-102's (edge added by D1P-024), so that reconciliation runs directly here.
```
- **Field:** `description`
  - **Old:**
```text
3. The lineage-charge reconciliation (INV-GYM-18; G-GYM-13): cited when BD-102 closes.
```
  - **New:**
```text
3. The lineage-charge reconciliation (INV-GYM-18; G-GYM-13) against ancestor BD-102 (D1P-024).
```
- **Field:** `description`
  - **Old:**
```text
the lineage-charge reconciliation is cited when BD-102 closes;
```
  - **New:**
```text
the lineage-charge reconciliation against ancestor BD-102 (D1P-024) is recorded;
```
- **Field:** `acceptance_criteria`
  - **Old:**
```text
lineage-charge reconciliation cited when BD-102 closes;
```
  - **New:**
```text
lineage-charge reconciliation against ancestor BD-102 (D1P-024) recorded;
```

### BR Op 191 — `BD-187.06` (`fc-bd-187-ca5r.6`) — `D1P-032`

- **Field:** `description`
  - **Old:**
```text
the chemical part
(network breakdown and re-formation under held strain; C086) refused with `FCHEM-PROT-NO-ADMITTED-RUNG`, naming the
coupon test
```
  - **New:**
```text
the chemical part
(network breakdown and re-formation under held strain; C086) refused with `FCHEM-DUR-CHEMICAL-SET` (beads D1 / D1P-032), naming the
coupon test
```
- **Field:** `description`
  - **Old:**
```text
**Chemical-part code.** NS-08 names `FCHEM-PROT-NO-ADMITTED-RUNG`; BD-187's Done-when names `FCHEM-DUR-CHEMICAL-SET`
on every form except the widest D-003 freeze form. This arm follows the Done-when and records the form; the mismatch
is logged as a question (default: the Done-when governs) and as proposal D1P-032 (accepted in
`planning/beads/D1_PROPOSALS.md`, not yet applied to the plan), which aligns NS-08's text (§5 L799, L913) to
`FCHEM-DUR-CHEMICAL-SET`.
```
  - **New:**
```text
**Chemical-part code.** Both NS-08 (§5 L799, L913; aligned by beads D1 / D1P-032) and BD-187's Done-when name
`FCHEM-DUR-CHEMICAL-SET` on every form except the widest D-003 freeze form.
```

---

## 6. Final Verification Checker Outputs (Verbatim)

### `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (exit 0)

```text
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 693 edges; br: 3052 issues, 693 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
```

### `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (exit 0)

```text
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems
```

### `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --decomposed` (exit 0)

```text
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)
```

### `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (exit 0)

```text
beads 258 edges 693 badcols []
duplicate ids [] | duplicate deps in a row [] | unknown or not-earlier deps []
kahn visited 258 of 258 (cycle-free)
sources ['BD-001', 'BD-013'] | sinks ['BD-180']
per section {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74}
ids > BD-180: 78
beads not reaching their own phase exit: []
beads not reaching BD-180: []
M2 beads upstream of an M0/M1 exit: []
chain BD-016 7: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016
   predecessors of BD-016 at depth 6: ['BD-006', 'BD-010']
chain BD-075 27: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 033 -> 035 -> 037 -> 040 -> 042 -> 044 -> 046 -> 049 -> 057 -> 058 -> 059 -> 064 -> 065 -> 068 -> 069 -> 075
   predecessors of BD-075 at depth 26: ['BD-069']
chain BD-142 42: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 033 -> 035 -> 037 -> 040 -> 042 -> 044 -> 046 -> 049 -> 057 -> 058 -> 059 -> 064 -> 065 -> 068 -> 069 -> 075 -> 076 -> 085 -> 086 -> 087 -> 091 -> 093 -> 095 -> 098 -> 502 -> 100 -> 108 -> 109 -> 112 -> 141 -> 142
   predecessors of BD-142 at depth 41: ['BD-141', 'BD-300']
chain BD-180 52: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 033 -> 035 -> 037 -> 040 -> 042 -> 044 -> 046 -> 049 -> 057 -> 058 -> 059 -> 064 -> 065 -> 068 -> 069 -> 075 -> 076 -> 085 -> 086 -> 087 -> 091 -> 093 -> 095 -> 098 -> 502 -> 100 -> 108 -> 109 -> 112 -> 141 -> 142 -> 143 -> 150 -> 156 -> 158 -> 306 -> 302 -> 303 -> 305 -> 307 -> 180
   predecessors of BD-180 at depth 51: ['BD-307']

D3 seeds (text) ['BD-144', 'BD-145', 'BD-146', 'BD-147', 'BD-148', 'BD-153']
D3 released (text) 17 [('BD-176', 'BD-170'), ('BD-176', 'BD-171'), ('BD-177', 'BD-169'), ('BD-177', 'BD-170'), ('BD-177', 'BD-171'), ('BD-177', 'BD-172'), ('BD-178', 'BD-144'), ('BD-178', 'BD-145'), ('BD-178', 'BD-147'), ('BD-178', 'BD-148'), ('BD-178', 'BD-153'), ('BD-180', 'BD-155'), ('BD-180', 'BD-159'), ('BD-180', 'BD-163'), ('BD-180', 'BD-167'), ('BD-180', 'BD-307'), ('BD-180', 'BD-400')]
D3 added (text) [('BD-180', 'BD-154'), ('BD-180', 'BD-158'), ('BD-180', 'BD-162'), ('BD-180', 'BD-191'), ('BD-180', 'BD-500')]
D3 computed downstream closure 23 ['BD-155', 'BD-159', 'BD-163', 'BD-165', 'BD-167', 'BD-169', 'BD-170', 'BD-171', 'BD-172', 'BD-190', 'BD-302', 'BD-303', 'BD-304', 'BD-305', 'BD-307', 'BD-352', 'BD-353', 'BD-354', 'BD-400', 'BD-403', 'BD-404', 'BD-504', 'BD-506']
   listed in text but not computed [] | computed but not listed []
worker manifest sentences found in §56.5: True
WK0 closure beyond the listed gated set: []
WK1 closure beyond the listed gated set: []

R2 and R3 negative controls:
  D3 without its added edges: {'not-reaching-BD-180': ['BD-162', 'BD-191', 'BD-500', 'BD-503']} -> refused
  D3+WK0 without BD-178 → BD-143: {'M2-ready-in-M1': ['BD-178'], 'recorder-not-ancestor-projected': [('BD-178', 'BD-143')], 'phase-record-lost': [('BD-178', 'BD-142'), ('BD-178', 'BD-143')]} -> refused
  D3+WK1 without BD-178 → BD-143: {'M2-ready-in-M1': ['BD-178'], 'recorder-not-ancestor-projected': [('BD-178', 'BD-143')], 'phase-record-lost': [('BD-178', 'BD-142'), ('BD-178', 'BD-143')]} -> refused
  D3 without BD-180 → BD-500: {'not-reaching-BD-180': ['BD-500']} -> refused
  WK0 without the live routes to BD-400: {'not-reaching-BD-180': ['BD-400']} -> refused
  WK1 without the live routes to BD-400: {'not-reaching-BD-180': ['BD-400']} -> refused
  normal without BD-558 → BD-143: {'M2-ready-in-M1': ['BD-558']} -> refused
  normal without BD-562 → BD-143: {'M2-ready-in-M1': ['BD-562']} -> refused
D3s seeds (text) ['BD-153'] | released 4 [('BD-176', 'BD-171'), ('BD-177', 'BD-171'), ('BD-178', 'BD-153'), ('BD-180', 'BD-155')] | added []
D3s computed downstream closure ['BD-155', 'BD-171'] | listed ['BD-155', 'BD-171']
ADR-063 module beads on an exit path (§56.7 item 5): ['BD-400', 'BD-403', 'BD-404']
  BD-400: record edges from ['BD-180']; science edges from ['BD-169', 'BD-303']; without a shelved-input form: []
  BD-403: record edges from []; science edges from ['BD-172']; without a shelved-input form: []
  BD-404: record edges from []; science edges from ['BD-172']; without a shelved-input form: []

Branch projections:
normal   live=258 gated=0 released=0 added=0 forms=0 kahn=258/258 -> OK
WK0      live=253 gated=5 released=4 added=0 forms=17 kahn=253/253 -> OK
WK1      live=255 gated=3 released=3 added=0 forms=10 kahn=255/255 -> OK
NR       live=255 gated=3 released=3 added=0 forms=21 kahn=255/255 -> OK
NRh+WK0  live=253 gated=5 released=4 added=0 forms=21 kahn=253/253 -> OK
D3       live=229 gated=29 released=17 added=5 forms=5 kahn=229/229 -> OK
D3+WK0   live=226 gated=32 released=19 added=5 forms=19 kahn=226/226 -> OK
D3+WK1   live=228 gated=30 released=18 added=5 forms=12 kahn=228/228 -> OK
D3+NR    live=228 gated=30 released=18 added=5 forms=23 kahn=228/228 -> OK
D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=23 kahn=226/226 -> OK
D3s      live=255 gated=3 released=4 added=0 forms=4 kahn=255/255 -> OK
D3s+WK0  live=250 gated=8 released=8 added=0 forms=19 kahn=250/250 -> OK
D3s+WK1  live=252 gated=6 released=7 added=0 forms=12 kahn=252/252 -> OK
D3s+NR   live=252 gated=6 released=7 added=0 forms=23 kahn=252/252 -> OK
D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=23 kahn=250/250 -> OK
S400     live=258 gated=0 released=0 added=0 forms=3 kahn=258/258 -> OK
S400+WK0 live=253 gated=5 released=4 added=0 forms=20 kahn=253/253 -> OK
S400+WK1 live=255 gated=3 released=3 added=0 forms=13 kahn=255/255 -> OK
S400+NR  live=255 gated=3 released=3 added=0 forms=24 kahn=255/255 -> OK
S400+NRh+WK0 live=253 gated=5 released=4 added=0 forms=24 kahn=253/253 -> OK
S400+D3  live=229 gated=29 released=17 added=5 forms=8 kahn=229/229 -> OK
S400+D3+WK0 live=226 gated=32 released=19 added=5 forms=22 kahn=226/226 -> OK
S400+D3+WK1 live=228 gated=30 released=18 added=5 forms=15 kahn=228/228 -> OK
S400+D3+NR live=228 gated=30 released=18 added=5 forms=26 kahn=228/228 -> OK
S400+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=26 kahn=226/226 -> OK
S400+D3s live=255 gated=3 released=4 added=0 forms=7 kahn=255/255 -> OK
S400+D3s+WK0 live=250 gated=8 released=8 added=0 forms=22 kahn=250/250 -> OK
S400+D3s+WK1 live=252 gated=6 released=7 added=0 forms=15 kahn=252/252 -> OK
S400+D3s+NR live=252 gated=6 released=7 added=0 forms=26 kahn=252/252 -> OK
S400+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=26 kahn=250/250 -> OK
S403     live=258 gated=0 released=0 added=0 forms=2 kahn=258/258 -> OK
S403+WK0 live=253 gated=5 released=4 added=0 forms=19 kahn=253/253 -> OK
S403+WK1 live=255 gated=3 released=3 added=0 forms=12 kahn=255/255 -> OK
S403+NR  live=255 gated=3 released=3 added=0 forms=23 kahn=255/255 -> OK
S403+NRh+WK0 live=253 gated=5 released=4 added=0 forms=23 kahn=253/253 -> OK
S403+D3  live=229 gated=29 released=17 added=5 forms=7 kahn=229/229 -> OK
S403+D3+WK0 live=226 gated=32 released=19 added=5 forms=21 kahn=226/226 -> OK
S403+D3+WK1 live=228 gated=30 released=18 added=5 forms=14 kahn=228/228 -> OK
S403+D3+NR live=228 gated=30 released=18 added=5 forms=25 kahn=228/228 -> OK
S403+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=25 kahn=226/226 -> OK
S403+D3s live=255 gated=3 released=4 added=0 forms=6 kahn=255/255 -> OK
S403+D3s+WK0 live=250 gated=8 released=8 added=0 forms=21 kahn=250/250 -> OK
S403+D3s+WK1 live=252 gated=6 released=7 added=0 forms=14 kahn=252/252 -> OK
S403+D3s+NR live=252 gated=6 released=7 added=0 forms=25 kahn=252/252 -> OK
S403+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=25 kahn=250/250 -> OK
S404     live=258 gated=0 released=0 added=0 forms=2 kahn=258/258 -> OK
S404+WK0 live=253 gated=5 released=4 added=0 forms=19 kahn=253/253 -> OK
S404+WK1 live=255 gated=3 released=3 added=0 forms=12 kahn=255/255 -> OK
S404+NR  live=255 gated=3 released=3 added=0 forms=23 kahn=255/255 -> OK
S404+NRh+WK0 live=253 gated=5 released=4 added=0 forms=23 kahn=253/253 -> OK
S404+D3  live=229 gated=29 released=17 added=5 forms=7 kahn=229/229 -> OK
S404+D3+WK0 live=226 gated=32 released=19 added=5 forms=21 kahn=226/226 -> OK
S404+D3+WK1 live=228 gated=30 released=18 added=5 forms=14 kahn=228/228 -> OK
S404+D3+NR live=228 gated=30 released=18 added=5 forms=25 kahn=228/228 -> OK
S404+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=25 kahn=226/226 -> OK
S404+D3s live=255 gated=3 released=4 added=0 forms=6 kahn=255/255 -> OK
S404+D3s+WK0 live=250 gated=8 released=8 added=0 forms=21 kahn=250/250 -> OK
S404+D3s+WK1 live=252 gated=6 released=7 added=0 forms=14 kahn=252/252 -> OK
S404+D3s+NR live=252 gated=6 released=7 added=0 forms=25 kahn=252/252 -> OK
S404+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=25 kahn=250/250 -> OK
Sall     live=258 gated=0 released=0 added=0 forms=6 kahn=258/258 -> OK
Sall+WK0 live=253 gated=5 released=4 added=0 forms=23 kahn=253/253 -> OK
Sall+WK1 live=255 gated=3 released=3 added=0 forms=16 kahn=255/255 -> OK
Sall+NR  live=255 gated=3 released=3 added=0 forms=27 kahn=255/255 -> OK
Sall+NRh+WK0 live=253 gated=5 released=4 added=0 forms=27 kahn=253/253 -> OK
Sall+D3  live=229 gated=29 released=17 added=5 forms=11 kahn=229/229 -> OK
Sall+D3+WK0 live=226 gated=32 released=19 added=5 forms=25 kahn=226/226 -> OK
Sall+D3+WK1 live=228 gated=30 released=18 added=5 forms=18 kahn=228/228 -> OK
Sall+D3+NR live=228 gated=30 released=18 added=5 forms=29 kahn=228/228 -> OK
Sall+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=29 kahn=226/226 -> OK
Sall+D3s live=255 gated=3 released=4 added=0 forms=10 kahn=255/255 -> OK
Sall+D3s+WK0 live=250 gated=8 released=8 added=0 forms=25 kahn=250/250 -> OK
Sall+D3s+WK1 live=252 gated=6 released=7 added=0 forms=18 kahn=252/252 -> OK
Sall+D3s+NR live=252 gated=6 released=7 added=0 forms=29 kahn=252/252 -> OK
Sall+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=29 kahn=250/250 -> OK
Projections: 75 of 75 OK

R4 negative controls:
  D3s without BD-155 in its listed closure: ['BD-155'] -> refused
  D3s without releasing BD-180 → BD-155: {'exits-gated': ['BD-180']} -> refused
  BD-400 shelved with its ID removed from BD-169's input form: {'exits-gated': ['BD-180']} -> refused
  BD-400 shelved with its ID removed from BD-303's input form: {'exits-gated': ['BD-180']} -> refused
  S400 with record edges read as science edges: {'exits-gated': ['BD-180']} -> refused
  S400+WK0 with record edges read as science edges: {'exits-gated': ['BD-180']} -> refused
  S400+WK1 with record edges read as science edges: {'exits-gated': ['BD-180']} -> refused
  BD-403 shelved with its ID removed from BD-172's input form: {'exits-gated': ['BD-180']} -> refused
  BD-404 shelved with its ID removed from BD-172's input form: {'exits-gated': ['BD-180']} -> refused

R5 negative controls:
  WK1 releases a non-edge: {'released-not-edge': [('BD-162', 'BD-161')]} -> refused
  WK1 releases a live-to-live edge: {'released-not-live-to-gated': [('BD-162', 'BD-143')]} -> refused
  WK1 leaves BD-177 dependent on gated BD-169: {'live->gated': [('BD-177', 'BD-169')]} -> refused
  D3 adds an edge to gated BD-155: {'added-touching-gated': [('BD-180', 'BD-155')]} -> refused
  D3 adds an edge to an unknown bead: {'unknown-bead': ['BD-99999']} -> refused
  D3 adds a cyclic edge: {'cycle': 128} -> refused
  D3 names gated BD-169 as a fallback producer: {'fallback-no-live-producer': [('BD-177', ['BD-169'])]} -> refused
  D3 omits every producer for a fallback: {'fallback-no-live-producer': [('BD-177', [])]} -> refused
  no-runner host forms use the later BD-082 recorder: {'recorder-not-ancestor-ordinary': [('BD-081', 'BD-082'), ('BD-088', 'BD-082'), ('BD-089', 'BD-082'), ('BD-097', 'BD-082'), ('BD-110', 'BD-082'), ('BD-120', 'BD-082'), ('BD-183', 'BD-082'), ('BD-189', 'BD-082'), ('BD-606', 'BD-082'), ('BD-607', 'BD-082')], 'recorder-not-ancestor-projected': [('BD-081', 'BD-082'), ('BD-088', 'BD-082'), ('BD-089', 'BD-082'), ('BD-097', 'BD-082'), ('BD-110', 'BD-082'), ('BD-120', 'BD-082'), ('BD-183', 'BD-082'), ('BD-189', 'BD-082'), ('BD-606', 'BD-082'), ('BD-607', 'BD-082')]} -> refused
  no-runner host forms omit their recorder: {'missing-recorder': ['BD-081', 'BD-082', 'BD-088', 'BD-089', 'BD-097', 'BD-110', 'BD-120', 'BD-130', 'BD-132', 'BD-136', 'BD-183', 'BD-186', 'BD-187', 'BD-189', 'BD-300', 'BD-606', 'BD-607']} -> refused
  BD-110 reaches BD-180 but cannot reach its own exit: {'not-reaching-own-exit': ['BD-110']} -> refused
  BD-400 removed from BD-180's shelving-record clause -> refused

R7 negative controls:
  BD-003 build-path disposition clause removed: ['BD-003'] -> refused
  BD-016 build-path disposition clause removed: ['BD-016'] -> refused
  a Depends-on cell emptied (a new source, one edge fewer): ['sources/sinks', 'totals'] -> refused
  a dropped edge: ['totals'] -> refused

§55.1 WPs 41 | draws-on mismatches (wp, listed-only, derived-only):
WPs without beads [] | bead WPs unknown []
BD ids cited in Part IX but missing []
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']

ALL OK
```

### `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (exit 0)

```text
defined=1868 referenced=1805 undefined=21 dup_in_K=0
  UNDEF AN-001             x1   lines [112]
  UNDEF BET-1              x2   lines [126, 3144]
  UNDEF BET-2              x1   lines [10322]
  UNDEF BET-7              x1   lines [12460]
  UNDEF G-FC-4             x2   lines [8430, 8432]
  UNDEF GF-1               x1   lines [107]
  UNDEF NL-1               x1   lines [90]
  UNDEF NL-4               x1   lines [1238]
  UNDEF NL-8               x1   lines [2078]
  UNDEF OPEN-GYM-1         x1   lines [4768]
  UNDEF OPEN-OWN-LAB       x4   lines [123, 7683, 12607, 12765]
  UNDEF OPEN-OWN-RIDER     x3   lines [124, 12607, 12772]
  UNDEF UA-1               x3   lines [15045, 15059, 15066]
  UNDEF UA-2               x3   lines [15046, 15049, 15057]
  UNDEF UA-3               x3   lines [15050, 15055, 15064]
  UNDEF UA-4               x2   lines [15053, 15057]
  UNDEF UA-5               x1   lines [15065]
  UNDEF UA-6               x1   lines [15054]
  UNDEF UA-7               x1   lines [15056]
  UNDEF UA-8               x1   lines [15058]
  UNDEF UA-9               x1   lines [15061]
beads=258 edges=693 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
```

### `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` (exit 0)

```text
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []
```

### `git diff --check -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (exit 0)

```text
(no output; exit 0)
```

PASS D1P INTEGRATION agy_i1 DONE
