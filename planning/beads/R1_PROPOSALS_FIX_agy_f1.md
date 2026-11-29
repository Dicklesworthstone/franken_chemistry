# Round-1 proposals, Phase C fix log: agy_f1

- **Fixer:** `agy_f1` (Antigravity / Gemini)
- **Brief:** `planning/beads/R1_PROPOSALS_FIX_BRIEF.md`
- **Sources:** `planning/beads/R1_PROPOSALS_VERIFY_cc_v1.md`, `R1_PROPOSALS_VERIFY_cc_v2.md`, `R1_PROPOSALS_VERIFY_cc_v3.md`
- **Baseline:** `185547a` (plan & `br` at `e995d35`)
- **Provenance tag for Phase C changes:** `(beads R1, Phase C)`
- **Note on High count:** 6 original Highs (`cc_v1` H1–H3, `cc_v2` H1, `cc_v3` H1–H2) plus `cc_v2` M4 (R1P-085, §17.1 ensemble-admissibility rule) elevated to High per lead correction (7 Highs total); all 7 applied, followed by the 22 remaining Mediums and 38 Lows (67/67 findings applied).

## Findings log

| Source | Finding | R1P | Severity | Disposition | Plan change | `br` change |
|---|---|---|---|---|---|---|
| `cc_v1` | H1 | R1P-040 | High | Applied | §56.3 BD-075 Done-when adds live interop checks (BD-601/BD-602 runner-slot reconciliation, BD-450/BD-050 live K-VER handles, BD-602/BD-030 `J0-network` receipt charges; beads R1, Phase C); also closes `cc_v1` M2 and M3 | `fc-bd-075-p0b`: Done-when, acc 1, Gate arms bullet, Failure modes row, Evidence updated, notes appended |
| `cc_v1` | H2 | R1P-033 | High | Applied | §56.3 BD-450 reruns live M1 plateau bracket at BD-136 (first common descendant of BD-116, BD-117, BD-450); §56.4 BD-136 Done-when carries the rerun | `fc-bd-450-bes` (Done-when, acc 1, Scope & e2e fixture guard restored, `journey = null`), `fc-bd-136-cez7` (Done-when, acc 1, Gate arms, Inputs, Evidence), `fc-bd-116-g1o` (e2e pointer), `fc-bd-117-r78` (e2e pointer); notes appended |
| `cc_v1` | H3 | R1P-023 | High | Applied | §30.8 L6779–6783 (wrapped ≤118 chars) restores refusal on missing metadata, §47.3 no-signing-keys, §47.7 rule 4 integrity-not-identity, and defers to OPEN-OWN-100 cooperative default | `fc-bd-552-dak`: Design & OPEN items updated restoring both guards and OPEN-OWN-100; notes appended |
| `cc_v2` | H1 | R1P-053 | High | Applied | §56.4 BD-089 e2e corrected from `PROT-DSC-01` (Tg, computed refused §38.7) to `PROT-DSC-02`'s melt-segment extraction (GF-02a, §38.6). *(Note: `R1_PROPOSALS.md` R1P-053 left untouched per brief rule; register text should be read as `PROT-DSC-02`.)* | `fc-bd-089-ysp`: Done-when, acc 1, Scope L29, OPEN L96, e2e L119–120 corrected to `PROT-DSC-02` melt-segment extraction; notes appended |
| `cc_v3` | H1 | R1P-124 | High | Applied | §56.5 BD-504 Done-when restores `sealed through the §10.1 registration before any scoring data` | `fc-bd-504-9l7w`: Done-when, acc 1 synced; notes appended |
| `cc_v3` | H2 | R1P-132 | High | Applied | §56.5 BD-189 Done-when restores both `gives production ns per run` and `gives BET-18's throughput ratio` with per-config RULE 1.1 caps and receipts | `fc-bd-189-ryba`: Done-when, acc 1 synced, Design L87 updated; notes appended |

### Checkpoint 1 — after Highs (6/6 applied)

- `check_plan_ids.py`: `defined=1853 referenced=1789 undefined=21 dup_in_K=0`; `beads=258 edges=684`; `cycles=0`; `topo_order_violations=0`
- `check_beads_dag.py`: `ALL OK` (258 beads, 684 edges, 75/75 projections, 0 draws-on mismatches, largest WP SCC 35)
- `import_beads.py verify`: `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id`
- `import_beads.py lint`: `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`

## Mediums log

| Source | Finding | R1P | Severity | Disposition | Plan change | `br` change |
|---|---|---|---|---|---|---|
| `cc_v1` | M1 | R1P-024 | Medium | Applied | §30.7 G-ID-90 drops unreachable BD-050/BD-065 re-check; §56.4 BD-142 Done-when adds G-ID-90 (b) `PhysicalMeasurementEventId` arm over BD-552 migrations and BD-555 events | `fc-bd-142-vjyv` (Done-when, acc 1, Design, Gate arms table), `fc-bd-552-dak` (Design, OPEN items, Out of scope, e2e fixture note); notes appended |
| `cc_v1` | M2 | R1P-034 | Medium | Applied | Closed by `cc_v1` H1's BD-075 Done-when clause carrying live `fchem-admit` K-VER handle check (BD-050) for BD-450 IR-2/GR-7 | Closed by `cc_v1` H1 (`fc-bd-075-p0b`) |
| `cc_v1` | M3 | R1P-008 | Medium | Applied | §56.3 BD-602 and BD-030 Done-when reruns redirected from BD-065 (not descendant) to BD-075's fresh `J0-network` receipt (covered by `cc_v1` H1) | `fc-bd-602-zfo`, `fc-bd-030-fve`: Done-when, acc 1, e2e updated; notes appended |
| `cc_v1` | M4 | R1P-042 | Medium | Applied | §44.2 (L10428–10431, wrapped ≤118 chars) expands M1 "all" journeys to every §37.4 row whose earliest run is M1 or earlier (`J0-touch`, `J0-network`, J-B-02, J-A-04 physical, J-B-03 protocol, WEDGE-1A) | `fc-bd-107-pzd`: body L105 updated; notes appended |
| `cc_v1` | M5 | R1P-012 | Medium | Applied | None (`br`-only) | `fc-bd-034-00x`: Failure modes table restores `Unknown element symbol` → `FCHEM-ID-UNKNOWN-ELEMENT`; notes appended |
| `cc_v1` | M6 | R1P-038 | Medium | Applied | None (`br`-only) | `fc-bd-066-0dn`: Gate arms row updated from PD-187 at M0 to M0 `Fix resolvable` (full G-CLM-06/PD-187 M1 in BD-502); notes appended |
| `cc_v1` | M7 | R1P-027 | Medium | Applied | None (`br`-only) | `fc-bd-551-h69`: "No batch value" honest control corrected to atomic-weight table version and applicability predicate (G-ID-92); notes appended |
| `cc_v1` | M8 | R1P-013, 015, 018, 021 | Medium | Applied | None (`br`-only) | `fc-bd-063-msb` (CG0-01, CG0-03, CG3-01, CG3-11 rows) and `fc-bd-040-dwm` (CG3-01 row) synced to §48 (`fchem-polymer`, `fchem-formula`, `fchem-molgraph`, PD-540, PD-541, PD-542); notes appended |
| `cc_v2` | M1 | R1P-068 | Medium | Applied | §56.4 BD-142 Done-when adds BD-100 passport printing BD-451's populated `PredictiveGuarantee` scope and covered selection policies (§29.4) | `fc-bd-142-vjyv` (Done-when, acc 1, Design), `fc-bd-100-hqw` (OPEN L80 pointer to BD-142); notes appended |
| `cc_v2` | M2 | R1P-073 | Medium | Applied | Option A: §56.4 BD-108 adds edge `BD-108 → BD-103` and replaces deferred verb clauses with live `task.audit` (BD-103) and `eval.detect` (BD-101); §55.1 WP-29 adds `WP-22`; §56.1 edge count 684 → 685 (chains 7/27/42/52 and WP SCC 35 unchanged) | `br dep add fc-bd-108-lhk fc-bd-103-v2k`; `fc-bd-108-lhk` Done-when, acc 1, Scope L22, Inputs (+BD-103/BD-101, removed from Not ancestors); notes appended |
| `cc_v2` | M3 | R1P-081 | Medium | Applied | §56.4 BD-117 redirects `fchem-rung-network` (BD-116) rerun from BD-129 to BD-136; §56.4 BD-136 Done-when carries live G-RUNG-06 rerun alongside BD-450 rerun (`cc_v1` H2) | `fc-bd-117-r78` (Done-when, acc 1, e2e L141), `fc-bd-136-cez7` (Done-when, acc 1, Gate arms, Evidence); notes appended |
| `cc_v2` | M4 | R1P-085 | High (elevated from Medium per lead correction) | Applied | §17.1 restores universal NVT/NPT sampler-admissibility rule (CG2-61 + CG3-60) and classifies M1 W7 pilot density (BD-120) as a G-RUNG-07 gate receipt, never an admitted result | `fc-bd-402-oqq`: L36 updated; notes appended |
| `cc_v2` | M5 | R1P-087 | Medium | Applied | §56.4 BD-451 redirects live-network rerun from BD-129 to BD-142; §56.4 BD-142 Done-when composes rerun on BD-129's live `J0-network` stage with `cc_v2` M1 | `fc-bd-451-gpa` (Done-when, acc 1, e2e L106), `fc-bd-142-vjyv` (Done-when, acc 1, Design); notes appended |
| `cc_v2` | M6 | R1P-088 | Medium | Applied | §56.4 BD-452 redirects `J0-touch` composition from BD-130 (non-descendant) to BD-142 (already records G-CLM-73) | `fc-bd-452-bqw`: Done-when, acc 1, e2e L100 updated; notes appended |
| `cc_v2` | M7 | R1P-100 | Medium | Applied | §56.4 BD-125 redirects MVC-0 item 4 G-VV-CG2-02 execution from BD-088/BD-130 (non-descendants) to BD-136 at HEAD | `fc-bd-125-6fz`: Done-when, acc 1, Scope L32, Gate arms table L110 updated; notes appended |
| `cc_v2` | M8 | R1P-104 | Medium | Applied | §56.4 BD-128 replaces non-ancestor `J-B-03`/DMA e2e tag with G-DATA-12 Prony fixture recovery (classes i–iv) alongside `J0-touch`/GF-02a | `fc-bd-128-22d`: Done-when, acc 1, e2e L92 updated; notes appended |
| `cc_v3` | M1 | R1P-105 | Medium | Applied | §56.4 BD-142 Done-when adds card-side check under G-ID-70 (`every M1 ProtocolCard carrying its key's canonical estimand digest from BD-454's export`) | `fc-bd-142-vjyv`: Done-when, acc 1, Design updated (Evidence already matched); notes appended |
| `cc_v3` | M2 | R1P-124 | Medium | Applied | §56.5 BD-172 Done-when adds live §10.1 hash-chained seal verification of BD-504's L1 `ForecastRegistrationRef` against BD-156 | `fc-bd-172-ecl2`: Done-when, acc 1 synced (Evidence already matched); notes appended |
| `cc_v3` | M3 | R1P-112 | Medium | Applied | §36.4 replaces contradicting `DeformationMode` closed enum with §12.2 `MechanicalMeasure.mode` (shear, tension, compression, torsion or flexure) | `fc-bd-351-g315`: Design L51 updated; notes appended |
| `cc_v3` | M4 | R1P-130 | Medium | Applied | §42.7 (wrapped ≤118 chars) and §56.5 BD-168 remove unruled `nightly-2026-08-25` override; require ADR-013 amendment (matching worker X-R1-4) and leave BD-168 blocked on failed `nightly-2026-08-31` build | `fc-bd-168-ypcv`: Done-when, acc 1, Design L67 updated; notes appended |
| `cc_v3` | M5 | R1P-139 | Medium | Applied | §56.5 BD-184 restores NS-09 `zero lines of Rust outside data/` in the J-C addition and cites §29.6 owners (`fchem-vv` with `fchem-gym`) for the prior generic 6-part `FCHEM-GYM-EXTENSION-GAP` emitter | `fc-bd-184-4zq5`: Done-when, acc 1, Scope L44, Design L110, Failure modes L181 updated; notes appended |
| `cc_v3` | M6 | R1P-140 | Medium | Applied | §56.5 BD-303 replaces fabricated L1 `fchem-claim` consumer registration with `consumers fchem-laws::fchem-cellular-<model>::*, BD-148`, recording links deferred to gated consumer under worker projections (`INV-RUNG-01` preserved; bold token avoided so form counts unchanged) | `fc-bd-303-akup`: Done-when, acc 1, Design L116 updated; notes appended |
| `cc_v3` | M7 | R1P-151 | Medium | Applied | §56.5 BD-307 restores `the earliest recorded access in` before `each cluster's ClusterAccessLog` | `fc-bd-307-kj58`: Done-when, acc 1 synced (body already stated earliest); notes appended |

### Checkpoint 2 — after Mediums (23/23 applied; +1 edge `BD-108 → BD-103`)

- `check_plan_ids.py`: `defined=1853 referenced=1789 undefined=21 dup_in_K=0`; `beads=258 edges=685`; `cycles=0`; `topo_order_violations=0`
- `check_beads_dag.py`: `ALL OK` (258 beads, 685 edges, chains 7/27/42/52 unchanged, 75/75 projections OK, 0 draws-on mismatches, largest WP SCC 35 unchanged, all R2/R3/R4/R5/R7 negative controls refused)
- `import_beads.py verify`: `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id` (258 beads, 685 edges)
- `import_beads.py lint`: `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`
- `br dep cycles --json`: `count: 0`

## Lows log

| Source | Finding | R1P | Severity | Disposition | Plan change | `br` change |
|---|---|---|---|---|---|---|
| `cc_v1` | L1 | R1P-002 | Low | Applied | App. F UA-26 row: Needed `M1` → `M0` | None |
| `cc_v1` | L2 | R1P-002 | Low | Applied | App. F: deleted promotion-chatter line; §54.1 row 9: removed `the provisional ` before `UA-26, UA-27 and UA-28` | `fc-bd-012-k8t`: removed `provisional` on UA-26..28 (Appendix F table rows); notes appended |
| `cc_v1` | L3 | R1P-048 | Low | Applied | §29.7: moved `(beads R1, Phase C)` after `writer` so it no longer splits `fchem store checkpoint` and `fchem store restore --verify`, and wrapped paragraph | None |
| `cc_v1` | L4 | R1P-022/042 | Low | Applied | §56.0 rule 3 (wrapped ≤118 chars): restored `, and the crate must appear in \`crates_exercised\`` | `fc-bd-076-o20`: restored `, and the crate must appear in \`crates_exercised\``; notes appended |
| `cc_v1` | L5 | R1P-026 | Low | Applied | §50.2 G-CLM-04: `with its canonical §29.6 code (listed in §7.7; beads R1, Phase C)` | `fc-bd-050-96l`: restored L7 split (`FCHEM-CLM-SYNTHETIC-PROVENANCE` (A8) for synthetic traces, `FCHEM-CLM-NO-ADMISSION` for deserialized authority); notes appended |
| `cc_v1` | L6 | R1P-021 | Low | Applied | §48.3 CG0-03 honest control: `non-negative exact rational simplex (a declared zero fraction passes, CG3-07)` | `fc-bd-040-dwm`, `fc-bd-041-dxy`: honest control synced to non-negative exact rational simplex (CG3-07); notes appended |
| `cc_v1` | L7 | R1P-028 | Low | Applied | §34.5 manifest (wrapped ≤118 chars): added plan types `ChainRoot` and `PhysicalMeasurementEventId` | `fc-bd-052-68v`: Design L65 synced with `ChainRoot` and `PhysicalMeasurementEventId`; notes appended |
| `cc_v1` | L8 | R1P-051/052 | Low | Applied | §56.4 BD-086 (`protocol cards` → `initial touch` with `PROT-TOUCH-01/-02`) and BD-087 (`initial-touch` → `initial touch`) | `fc-bd-086-vkw`, `fc-bd-087-s99`: Done-when, acc 1, e2e sections synced; notes appended |
| `cc_v1` | L9 | R1P-011/027 | Low | Applied | §29.6 ID row and App. K `FCHEM-ID-UNKNOWN-ELEMENT`: explicitly cover both atomic-weight pack and pinned nuclide-mass table (§13.1) | `fc-bd-551-h69`: replaced stale `[U]` with pinned sourced nuclide-mass table (§13.1, OPEN-DATA-13); notes appended |
| `cc_v1` | L10 | R1P-046 | Low | Applied | §56.4 BD-081 No-runner form: removed `(including PD-36)` residue | `fc-bd-081-xgi`: Done-when, acc 1, Evidence (removed PD-36 residue), CG4-03 honest-control wording aligned to §48.7 (`Succeeded` before cancellation); notes appended |
| `cc_v1` | L11 | style | Low | Applied | Rewrapped all 10 cited prose lines (plus all remaining long prose lines touched in Phase B/C) to ≤122 chars with zero word changes | None |
| `cc_v1` | L12 | body residue | Low | Applied | None (`br`-only) | `fc-bd-026-aly`, `fc-bd-036-om8` (2 edits), `fc-bd-032-2k9`, `fc-bd-055-74o`, `fc-bd-087-s99` (Failure modes row), `fc-bd-108-lhk` (Design first bullet), `fc-bd-450-bes` (GR-4 clause); notes appended |
| `cc_v2` | L1 | R1P-055 | Low | Applied | §54.16: chains `41 and 51` → `42 and 52`; item 2 classifies the 10 beads-R1 edges plus Phase C's `BD-108 → BD-103` as `science` | None |
| `cc_v2` | L2 | R1P-056 | Low | Applied | §56.3 BD-025: `current 0 at M0/BD-092` → `current 0 at M0 and at BD-092's M1 row` | `fc-bd-025-m34` (Done-when, acc 1, L18, L32), `fc-bd-092-qzy` (L31, L76); notes appended |
| `cc_v2` | L3 | R1P-057 | Low | Applied | §29.3 (wrapped), §29.6 GYM row (owner cell and `-EXPLICIT-MISSING` text), App. K, §56.4 BD-093: all five Explicits including `capabilities` route to `FCHEM-GYM-EXPLICIT-MISSING`; `FCHEM-GYM-CAPABILITY` stays §29.5 session capability | `fc-bd-093-jlb`: Done-when, acc 1, L83, L104, L150 synced; notes appended |
| `cc_v2` | L4 | R1P-058 | Low | Applied | §56.4 BD-093: named example lowering refusal `FCHEM-PROT-NO-PHYSICS` [101] for `exposure.apply` before BD-152's `isothermal_hold` | `fc-bd-093-jlb`: Done-when, acc 1, L70, L72 updated; notes appended |
| `cc_v2` | L5 | R1P-063 | Low | Applied | §56.4 BD-096: closed receipt-field list with `, and no other field may` | `fc-bd-096-hef`: Done-when, acc 1, L76 (`contexts`, `invalidations`, `passport`, §37.2); notes appended |
| `cc_v2` | L6 | R1P-069 | Low | Applied | §28.3 (wrapped ≤118 chars): scoped G-GYM-03 prose to crates existing in phase, later codes deferred with owner/phase, never PASS | None |
| `cc_v2` | L7 | R1P-072 | Low | Applied | §56.4 BD-106: restored fail-closed tail (`a red team needing more than that envelope is recorded as a study.estimate feasibility report, never run`) | `fc-bd-106-st4`: Done-when, acc 1 synced (body already stated it); notes appended |
| `cc_v2` | L8 | R1P-074 | Low | Applied | §56.5 BD-151, BD-156, BD-160, BD-168 Done-whens carry BD-608's live downstream arms (`FCHEM-SUB-PRINCIPAL-DENIED` and `custody: cooperative`) | `fc-bd-151-s309` (Done-when, acc 1, L53/L76), `fc-bd-156-ygmj` (Done-when, acc 1, Gate arms row), `fc-bd-160-hvtp` (Done-when, acc 1), `fc-bd-168-ypcv` (Done-when, acc 1, L68); notes appended |
| `cc_v2` | L9 | R1P-084 | Low | Applied | None (`br`-only) | `fc-bd-118-bam`: L72 clarifies BD-110 not ancestor so bead closes on `Withheld(missing_receipts)` and PD-544, full 4-receipt publish first possible at BD-142; notes appended |
| `cc_v2` | L10 | R1P-089 | Low | Applied | None (`br`-only) | `fc-bd-121-j4i`: L65 fixed garbled `Diff tolerance / record format default: Default:` and restored `[U]`; notes appended |
| `cc_v2` | L11 | R1P-090 | Low | Applied | §56.4 BD-554: `by BD-452/BD-142` → `at BD-142, the first bead downstream of both BD-452 and BD-554` | `fc-bd-554-afx`: Done-when, acc 1, L72 updated; notes appended |
| `cc_v2` | L12 | R1P-093 | Low | Applied | §54.0 rule 7 (wrapped ≤118 chars): qualified `(the §29.7 graph)` with M1 `plan/spec/` `science` edges and dataset→record links (§56.4 BD-610) | None |
| `cc_v2` | L13 | R1P-096 | Low | Applied | §56.4 BD-126, §8.7 G-ID-04, §50.1 G-ID-04: disambiguated slash into `FCHEM-DATA-AXES-MISSING` at lint vs `FCHEM-CLM-UNSTATED-UNCERTAINTY` at ER-V use (BD-453 left untouched) | `fc-bd-126-7ww`: Done-when, acc 1, L59, L61, L79, L100 updated; notes appended |
| `cc_v2` | L14 | R1P-097 | Low | Applied | §56.4 BD-453: replaced unsupported `MVC-0 n-octadecane` example with `the GF-02a synthetic PCM card under data/journeys/j-a-01-touch/, §38.6 stage 2` | `fc-bd-453-piz`: Done-when, acc 1, L109 updated; notes appended |
| `cc_v2` | L15 | R1P-102 | Low | Applied | §56.4 BD-127: replaced `emit and round-trip` with emit once and place under all five `Destination` variants, logging per-file BLAKE3 and role-based refusals (`FCHEM-DATA-ROLE-DESTINATION`) | `fc-bd-127-p62`: Done-when, acc 1, L96 updated; notes appended |
| `cc_v2` | L16 | R1P-103 | Low | Applied | §56.4 BD-556: `at BD-100/BD-142` → `at BD-142` | `fc-bd-556-dha`: Done-when, acc 1, L77 updated; notes appended |
| `cc_v2` | L17 | style | Low | Applied | Rewrapped L1471, L2740, L9910, L6125 and all other Phase B/C long prose lines (preserving §56.7 `BD-183 records host availability.` matcher line) to ≤122 chars | None |
| `cc_v3` | L1 | R1P-123 | Low | Applied | §37.5 row 7: restored `**TARGETs**` label alongside `fallback none` blocking rule | None (BD-133 already carried `(TARGETs)`) |
| `cc_v3` | L2 | R1P-120 | Low | Applied | §51.1 KILL-GYM-04 Trigger and §34.3 MVC-0 row: added rate-refusal arm exception before `UNMEASURED-KILLED` | `fc-bd-185-kj94`: Design L52 updated with rate-refusal arm exception; notes appended |
| `cc_v3` | L3 | R1P-124 | Low | Applied | §9.7 L1932 and L1948: updated `ForecastRegistration` struct fields to L1 `ForecastRegistrationRef` | `fc-bd-504-9l7w`: synced Scope L12 and Design L47 `seal: ForecastRegistrationRef` to §9.7; notes appended |
| `cc_v3` | L4 | R1P-126 | Low | Applied | §44.2 row 4 and §56.5 BD-149: dropped `fchem-elements` option; shared M0 `FCHEM-IO-*` constants stay in molgraph/polymer (§29.6 IO owners) and are re-exported by `fchem-io` | `fc-bd-149-jn56`: Done-when, acc 1, L50 updated; notes appended |
| `cc_v3` | L5 | R1P-127, -144, -147 | Low | Applied | App. K: `-AMBIGUITY-UNDECLARED` and `-PANEL-INCOMPLETE` *Defined in* corrected to `§29.6 (also ...)`; FCHEM group prose recounted `229` → `243` | None |
| `cc_v3` | L6 | R1P-150 | Low | Applied | §56.5 BD-310: scoped default re-open trigger to `for a capped lane, a free capped slot in §28A's order (A01 and A03 sit outside the cap)` | `fc-bd-310-v5sh`: Done-when, acc 1, L56 and L109 updated; notes appended |
| `cc_v3` | L7 | R1P-154 | Low | Applied | §56.4 BD-141: separated `journey READMEs (from each journey.toml)` from `refusal catalogue (from the §29.6 tables: both registers and the alias table)` | `fc-bd-141-r7lw`: Done-when, acc 1, L46 updated; notes appended |
| `cc_v3` | L8 | R1P-122 | Low | Applied | §56.4 BD-300: narrowed `measured/reference` back to `measured` | `fc-bd-300-1dys`: Done-when, acc 1, L49 updated; notes appended |
| `cc_v3` | L9 | R1P-125 | Low | Applied | §56.5 BD-147 and BD-152: rewrote `e2e:` tags to bead-owned fixtures in J-B-05 / J-A-02+J-B-05 journey schemas per §56.0 rule 3 | `fc-bd-147-9kt9` (Done-when, acc 1, L77, L108), `fc-bd-152-ukt7` (Done-when, acc 1, L56, L71); notes appended |

### Checkpoint 3 — final verification (all 67/67 findings applied: 7 Highs incl. elevated `cc_v2` M4, 22 Mediums, 38 Lows)

- `check_plan_ids.py`: `defined=1853 referenced=1789 undefined=21 dup_in_K=0`; `beads=258 edges=685 unknown_deps=[]`; `cycles=0`; `sinks_not_named_elsewhere=0`; `topo_order_violations=0` (only the 21 known provenance false positives).
- `check_beads_dag.py`: `ALL OK` (258 beads, 685 edges, chains `7, 27, 42, 52`, 75/75 projections OK, 0 draws-on mismatches, largest WP SCC 35 unchanged, all R2/R3/R4/R5/R7 negative controls refused).
- `r3x_coverage.py`: `entries=99`, `no disposition in owner log (0): []`, `no R3X citation in plan (0): []`.
- `import_beads.py verify`: `plan: 258 beads, 685 edges; br: 258 issues, 685 blocks edges between BD issues` → `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id`.
- `import_beads.py lint`: `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`.
- `br dep cycles --json`: `count: 0`.
- `br sync --status`: `Dirty issues: 0`, `Status: In sync`.
- Strict 258-bead audit (python3): `dw_body=258/258`, `acc1=258/258`, `acc_2..n_unchanged=258/258`, `mismatches=[]`.
- Prose wrap audit (all Phase B + Phase C touched lines): 0 prose lines > 122 chars (only 1 Rust struct field comment at L1949, 129 chars).
- No new IDs needed to be minted. No files deleted. Plan edited exclusively via targeted exact-string replacements; `br` updated exclusively via `br update`/`br dep add` with `RUST_LOG=error --lock-timeout 60000` and never `--force`.

PASS R1P FIX agy_f1 DONE
