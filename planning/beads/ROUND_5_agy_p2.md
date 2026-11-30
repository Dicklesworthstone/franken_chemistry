# Round 5 (cross-model polishing of the granular set): agy_p2

Partition: `planning/beads/partitions/R5_agy_p2.txt`, 84 families (841 children; Lane 2: `BD-094` through `BD-151` with
`BD-182`, `BD-185`, `BD-186`, `BD-193`, `BD-300`, `BD-350`, `BD-351`, `BD-401`, `BD-402`, `BD-451`–`BD-455`, `BD-502`,
`BD-504`, `BD-505`, `BD-554`–`BD-560`, `BD-562`, `BD-607`–`BD-610`), written and polished in rounds D1b/R3 by Claude
agents (`cc_e2`, `cc_p3`) and polished in round 4 by Codex (`cod_p1`; prior log `planning/beads/ROUND_4_cod_p1.md`).
Brief: `planning/beads/DECOMPOSE_BRIEF.md` ("Polishing the granular set", read for R5) and `planning/beads/BEADS_BRIEF.md`
("Rounds 2 onward"). Cross-model review by Gemini (`agy_p2`). `BD-120`, `BD-125` and `BD-142` were held until
`planning/beads/R2_PROPOSALS_FIX2_cc_v4.md` ended with its `PASS` line.

## Families
- BD-094 (3 children) — unchanged: all children match §42/§46, archive, and R4 closeout cleanly with §56.0 logging, unit/E2E coverage, and no drift.
- BD-095 (9 children) — unchanged: arena contract, refusal coverage, §56.0 logging, and R4 wording verified clean against §42 and archive.
- BD-607 (13 children) — unchanged: canonical `fchem-arena` protocol, tests, logging, and R4 reconciliation verified clean against §42/ADR-110 and archive.
- BD-609 (7 children) — unchanged: sandbox/isolation protocol, tests, logging, and R4 reconciliation verified clean against §46/ADR-112 and archive.
- BD-096 (7 children) — unchanged: scenario-pack loading, tests, logging, and R4 reconciliation verified clean against §42/§43 and archive.
- BD-097 (8 children) — unchanged: experiment-ledger wiring, tests, logging, and R4 reconciliation verified clean against §42 and archive.
- BD-098 (9 children) — unchanged: red-team scenario suite, refusal coverage, logging, and R4 closeout verified clean against §42/§49 and archive.
- BD-502 (7 children) — unchanged: red-team protocol checks, refusal coverage, logging, and R4 reconciliation verified clean against §49 and archive.
- BD-099 (8 children) — changed `BD-099.08` (`fc-bd-099-zb2.8`): fixed wrong ancestor ref `BD-066` (coating refusal `J-B-02`) → `BD-065` (`J0-network` `J-B-01`) in Inputs and Plan references; other 7 children unchanged.
- BD-100 (9 children) — unchanged: gym runner, machine-law envelope checks, tests, logging, and R4 closeout verified clean against §42/§46 and archive.
- BD-505 (7 children) — changed `BD-505.05` (`fc-bd-505-2vh.5`) to add explicit §56.0 15-field JSON-lines logging (`bead` = `BD-505.05`, `crate` = `xtask`) and non-zero failure exit; changed `BD-505.07` (`fc-bd-505-2vh.7`) to reflow D1P-025's 161-col line to ≤ 118 chars; other 5 children unchanged.
- BD-101 (13 children) — unchanged: gym scenario runners, refusal checks, logging, and R4 reconciliation verified clean against §42/§46 and archive.
- BD-102 (6 children) — unchanged: cumulative retry/lineage charge accounting, tests, logging, and R4 closeout verified clean against §46 and archive.
- BD-103 (9 children) — unchanged: red-team mutation harness, tests, logging, and R4 closeout verified clean against §49 and archive.
- BD-104 (7 children) — changed `BD-104.04` (`fc-bd-104-sy7.4`): replaced stale "when BD-505 closes" wait (2 occurrences) with non-blocking fixture-declared effect size per `D1P-029` (which rejected `BD-104 → BD-505`), noting CGR-80 reconciliation occurs at `BD-136`/`BD-142`; other 6 children unchanged.
- BD-105 (7 children) — unchanged: red-team report/scoring, tests, logging, and R4 closeout verified clean against §49 and archive.
- BD-106 (6 children) — changed `BD-106.06` (`fc-bd-106-st4.6`): reflowed D1P-024's >118-col prose lines to ≤ 118 chars and added explicit §56.0 15-field JSON-lines logging (`bead` = `BD-106.06`, `crate` = `fchem-gym`) with non-zero failure exit; other 5 children unchanged.
- BD-107 (3 children) — unchanged: CLI scaffold, tests, logging, and R4 closeout verified clean against §45 and archive.
- BD-108 (11 children) — changed `BD-108.11` (`fc-bd-108-lhk.11`): fixed wrong ancestor ref `BD-066` (coating refusal `J-B-02`) → `BD-065` (`J0-network` `J-B-01`) in Inputs and Plan references; other 10 children unchanged.
- BD-109 (9 children) — changed `BD-109.04` (`fc-bd-109-2qt.4`) to add explicit unit-test assertions and acceptance item for `FCHEM-GYM-EXCEEDS-MACHINE-LAW` (over-envelope) and `FCHEM-SUB-HOST-UNQUALIFIED` (non-bounded job on unqualified host, §46.6); changed `BD-109.05` (`fc-bd-109-2qt.5`) to add explicit unit-test assertion and acceptance item for `FCHEM-GYM-CAPABILITY` (missing session capability); other 7 children unchanged.
- BD-608 (8 children) — unchanged: principals, scoped capabilities, authority boundary, logging, and R4 reconciliation verified clean against §47.7/ADR-111 and archive.
- BD-110 (6 children) — unchanged: `fchem replay`, G-WK-06, tests, logging, and R4 closeout verified clean against §42/§46 and archive.
- BD-111 (7 children) — unchanged: `fchem doctor` findings (including `BD-111.05` reporting `FCHEM-SUB-HOST-UNQUALIFIED` without raising it), tests, and logging verified clean against §46.6 and archive.
- BD-112 (8 children) — changed `BD-112.06` (`fc-bd-112-20n.6`): added explicit unit-test assertion and acceptance item for `FCHEM-PROT-NO-ADMITTED-RUNG` (naming the rung gap, never a crate) on an observable with no admitted rung; other 7 children unchanged.
- BD-182 (9 children) — unchanged: SMARTS subset, canonical SMILES, PolyMetriX E2e with `FCHEM-IO-SMARTS-UNSUPPORTED`, logging, and R4 closeout verified clean against ADR-016.13 and archive.
- BD-401 (9 children) — changed `BD-401.09` (`fc-bd-401-tly.9`): fixed D1P-025 regex typo (`"entries cited\ningested into"` → `"entries\ningested into"`) and reflowed >118-col lines to ≤ 118 chars; other 8 children unchanged.
- BD-114 (9 children) — changed `BD-114.08` (`fc-bd-114-45p.8`) to replace stale `"when BD-091 closes"` / `"when BD-117 closes"` waits with non-blocking hand-offs (`BD-133`, `BD-134`, `BD-136`/`BD-142`) and explicit E2e assertion for `FCHEM-RUNG-OUT-OF-DOMAIN` (alias `FCHEM-REF-301`); changed `BD-114.09` (`fc-bd-114-45p.9`) to reflow >118-col D1P-025/R4 lines; other 7 children unchanged.
- BD-350 (9 children) — changed `BD-350.09` (`fc-bd-350-uth.9`): reflowed >118-col D1P-025/R4 lines to ≤ 118 chars; other 8 children unchanged.
- BD-116 (13 children) — changed `BD-116.12` (`fc-bd-116-g1o.12`) to reflow >118-col D1P-025 line; changed `BD-116.13` (`fc-bd-116-g1o.13`) to fix garbled D1P-025 Failure-modes sentence (`"keeps the\ncloses on ..."`) and reflow >118-col lines; other 11 children unchanged.
- BD-117 (15 children) — changed `BD-117.14` (`fc-bd-117-r78.14`) to reflow >118-col D1P-025 line; changed `BD-117.15` (`fc-bd-117-r78.15`) to fix garbled D1P-025 Failure-modes sentence (`"keeps the\ncloses on ..."`) and reflow >118-col lines; other 13 children unchanged.
- BD-118 (8 children) — changed `BD-118.07` (`fc-bd-118-bam.7`) to reflow >118-col D1P-025 lines; changed `BD-118.08` (`fc-bd-118-bam.8`) to fix garbled D1P-025 Failure-modes sentence (`"keeps the\ncloses on ..."`) and reflow >118-col lines; other 6 children unchanged.
- BD-119 (10 children) — changed `BD-119.02` (`fc-bd-119-cnj.2`): reflowed >118-col R4 line to ≤ 118 chars; other 9 children unchanged.
- BD-402 (10 children) — unchanged: W7 ensemble-sampler arms, `FCHEM-RUNG-ENSEMBLE-UNVERIFIED`, BD-505 OC verdicts, logging, and R4 closeout verified clean against §17.3 and archive.
- BD-451 (11 children) — changed `BD-451.10` (`fc-bd-451-gpa.10`) and `BD-451.11` (`fc-bd-451-gpa.11`): reflowed >118-col D1P-025 lines to ≤ 118 chars; other 9 children unchanged.
- BD-452 (12 children) — changed `BD-452.11` (`fc-bd-452-bqw.11`) and `BD-452.12` (`fc-bd-452-bqw.12`): reflowed >118-col D1P-025 lines to ≤ 118 chars (R4 title-rename proposal for `BD-452.11` retained); other 10 children unchanged.
- BD-121 (8 children) — changed `BD-121.07` (`fc-bd-121-j4i.7`) and `BD-121.08` (`fc-bd-121-j4i.8`): reflowed >118-col D1P-025/R4 lines to ≤ 118 chars (R4 title-rename proposal for `BD-121.07` retained); other 6 children unchanged.
- BD-554 (11 children) — changed `BD-554.10` (`fc-bd-554-afx.10`) and `BD-554.11` (`fc-bd-554-afx.11`): reflowed >118-col D1P-025 lines to ≤ 118 chars; other 9 children unchanged.
- BD-555 (9 children) — changed `BD-555.08` (`fc-bd-555-r02.8`) and `BD-555.09` (`fc-bd-555-r02.9`): reflowed >118-col D1P-025 lines to ≤ 118 chars; other 7 children unchanged.
- BD-122 (9 children) — changed `BD-122.08` (`fc-bd-122-qdp.8`) and `BD-122.09` (`fc-bd-122-qdp.9`): reflowed >118-col D1P-025/R4 lines to ≤ 118 chars (R4 title-rename proposal for `BD-122.08` retained); other 7 children unchanged.
- BD-610 (12 children) — changed `BD-610.11` (`fc-bd-610-wug.11`) and `BD-610.12` (`fc-bd-610-wug.12`): reflowed >118-col D1P-025 lines to ≤ 118 chars; other 10 children unchanged.
- BD-123 (5 children) — unchanged: month-3 branch records (pure no-code documents per §56.0 rule 6), owner ruling, digest checks, and R4 closeout verified clean against §34.2/§53 and archive.
- BD-124 (7 children) — changed `BD-124.05` (`fc-bd-124-5pv.5`) and `BD-124.07` (`fc-bd-124-5pv.7`): reflowed >118-col D1P-025/D1P-029 lines to ≤ 118 chars; other 5 children unchanged.
- BD-126 (9 children) — changed `BD-126.08` (`fc-bd-126-7ww.8`) and `BD-126.09` (`fc-bd-126-7ww.9`): reflowed >118-col D1P-025 lines to ≤ 118 chars (R4 title-rename proposal for `BD-126.08` retained); other 7 children unchanged.
- BD-453 (8 children) — changed `BD-453.07` (`fc-bd-453-piz.7`) and `BD-453.08` (`fc-bd-453-piz.8`): reflowed >118-col D1P-025 lines to ≤ 118 chars (verified all §8.4 verbatim structs in `BD-453.01`; R4 title-rename proposal for `BD-453.07` retained); other 6 children unchanged.
- BD-559 (9 children) — changed `BD-559.08` (`fc-bd-559-r1j.8`) and `BD-559.09` (`fc-bd-559-r1j.9`): reflowed >118-col D1P-025 lines to ≤ 118 chars (R4 title-rename proposal for `BD-559.08` retained); other 7 children unchanged.
- BD-560 (10 children) — changed `BD-560.09` (`fc-bd-560-821.9`) and `BD-560.10` (`fc-bd-560-821.10`): reflowed >118-col D1P-025/R4 lines and removed stray leading space in `BD-560.10` L51 (R4 title-rename proposal for `BD-560.09` retained); other 8 children unchanged.
- BD-557 (10 children) — changed `BD-557.09` (`fc-bd-557-413.9`) and `BD-557.10` (`fc-bd-557-413.10`): reflowed >118-col D1P-025 lines to ≤ 118 chars (R4 title-rename proposal for `BD-557.09` retained); other 8 children unchanged.
- BD-127 (11 children) — changed `BD-127.10` (`fc-bd-127-p62.10`) and `BD-127.11` (`fc-bd-127-p62.11`): reflowed >118-col D1P-025 lines to ≤ 118 chars (R4 title-rename proposal for `BD-127.10` retained); other 9 children unchanged.
- BD-556 (9 children) — changed `BD-556.08` (`fc-bd-556-dha.8`) and `BD-556.09` (`fc-bd-556-dha.9`): reflowed >118-col D1P-025 lines to ≤ 118 chars (R4 title-rename proposal for `BD-556.08` retained); other 7 children unchanged.
- BD-128 (11 children) — changed `BD-128.02` (`fc-bd-128-22d.2`) to add missing unit-test assertion and acceptance item for `FCHEM-PROT-KK-FAIL` (§48.3) matching Design step 6, Failure modes, and Done-when; changed `BD-128.10` (`fc-bd-128-22d.10`) and `BD-128.11` (`fc-bd-128-22d.11`) to reflow >118-col D1P-025 lines (R4 title-rename proposal for `BD-128.10` retained); other 8 children unchanged.
- BD-454 (10 children) — changed `BD-454.09` (`fc-bd-454-fmvl.9`) and `BD-454.10` (`fc-bd-454-fmvl.10`): reflowed >118-col D1P-025 lines to ≤ 118 chars (R4 title-rename proposal for `BD-454.09` retained); other 8 children unchanged.
- BD-129 (10 children) — unchanged: `J0-network` network stage beside R∅, tests, logging, and R4 closeout verified clean against §37.4 and archive.
- BD-131 (9 children) — unchanged: J-B-02 coating refusal journey on `J0-touch` contract, receipts, logging, and R4 closeout verified clean against §37.3/§39.11 and archive.
- BD-132 (10 children) — changed `BD-132.05` (`fc-bd-132-v9pc.5`): added missing unit-test assertions and acceptance item for `FCHEM-PROT-MOISTURE-SHIFT` (C085) and cited `BD-089` `FCHEM-PROT-TTS-INVALID` propagation before any worker call; other 9 children unchanged.
- BD-133 (10 children) — unchanged: wedge-1A Tg coupon, attempt-policy guard (`FCHEM-GYM-CLUSTER-REUSE`), arms, logging, and R4 closeout verified clean against §25.7/§37.4 and archive.
- BD-134 (12 children) — changed `BD-134.01` (`fc-bd-134-3ny7.1`) to add missing unit-test assertion and acceptance item for `FCHEM-RUNG-OUT-OF-DOMAIN` [301]; changed `BD-134.04` (`fc-bd-134-3ny7.4`) to replace `Unit: None separate` on `kind:code` with explicit unit tests and acceptance item for settings-mismatch abort, `FCHEM-RUNG-OUT-OF-DOMAIN` coverage accounting, and no-grant enforcement (§51.0); other 10 children unchanged.
- BD-351 (10 children) — changed `BD-351.09` (`fc-bd-351-g315.9`): reflowed >118-col R4 lines to ≤ 118 chars; other 9 children unchanged.
- BD-186 (12 children) — unchanged: J-A-04 compression-set physical stage, tests, logging, and R4 closeout verified clean against §36.4/§37.4 and archive.
- BD-135 (12 children) — changed `BD-135.11` (`fc-bd-135-qdmm.11`): reflowed >118-col D1P-027/R4 lines to ≤ 118 chars; other 11 children unchanged.
- BD-136 (18 children) — changed `BD-136.17` (`fc-bd-136-cez7.17`): reflowed >118-col D1P/R4 lines to ≤ 118 chars; other 17 children unchanged.
- BD-137 (11 children) — unchanged: offline mutation audit, CGR-08 defect review, tests, logging, and R4 closeout verified clean against §48.10/§51 and archive.
- BD-138 (11 children) — unchanged: month-6 ratio and cost report, KILL-VV-01 arms, tests, logging, and R4 closeout verified clean against §48/§51 and archive.
- BD-139 (13 children) — unchanged: month-6 owner rulings/defaults (pure no-code ruling/record docs per §56.0 rule 6), silence arm, and R4 closeout verified clean against §53 and archive.
- BD-140 (10 children) — unchanged: KILL-SUB-05 checkpoint, UA status records, arms, logging, and R4 closeout verified clean against §32.6/§51 and archive.
- BD-141 (17 children) — changed `BD-141.01` (`fc-bd-141-r7lw.1`) and `BD-141.09` (`fc-bd-141-r7lw.9`): reflowed >118-col R4 lines to ≤ 118 chars (R4 title-rename proposal for `BD-141.01` `243 → 244` retained); other 15 children unchanged.
- BD-185 (11 children) — unchanged: BET-20 realistic-instrument test, KILL-GYM-04, rate-refusal count (`BD-089`), logging, and R4 closeout verified clean against §23/§51 and archive.
- BD-193 (10 children) — unchanged: month-6 K1 feasibility checkpoint, KILL-RUNG-01/E036, arms, logging, and R4 closeout verified clean against §25/§51 and archive.
- BD-300 (13 children) — unchanged: worked end-to-end trace fixture (`data/journeys/trace-0/`), links (1)–(9), arms, logging, and R4 closeout verified clean against §54.15 and archive.
- BD-143 (9 children) — unchanged: M2 entry record and D-003 branch rows, tests, logging, and R4 closeout verified clean against §34.2/§54.4 and archive.
- BD-144 (14 children) — unchanged: `fchem-thermo-bridge`, `FCHEM-PROT-FH-NO-BRIDGE`, UA-07/08 fallbacks, CG0 arms, logging, and R4 closeout verified clean against §19/§36.5 and archive.
- BD-145 (15 children) — unchanged: `fchem-rung-meso`, cellular scaling, HS bounds, CG0-08/CG0-10 arms (`−0.243` KK residual verified), logging, and R4 closeout verified clean against §16/§48.3 and archive.
- BD-146 (13 children) — unchanged: `fchem-durability` endpoint contracts and three coating state variables, arms, logging, and R4 closeout verified clean against §9/§39 and archive.
- BD-147 (17 children) — changed `BD-147.02` (`fc-bd-147-9kt9.2`): added explicit `FCHEM-DUR-INSUFFICIENT-UNITS` unit-test assertions and acceptance item at `n − 1` for all 12 §9.6 table entries and `0/59` at `q_max = 0.01` (matching Failure modes); other 16 children unchanged.
- BD-504 (13 children) — changed `BD-504.05` (`fc-bd-504-9l7w.5`): added explicit unit-test assertion and acceptance item for `FCHEM-DUR-SERVICE-LIFE` [402] first refusal and no passport attached on a non-conforming prognosis; other 12 children unchanged.
- BD-148 (10 children) — changed `BD-148.04` (`fc-bd-148-uzm4.4`) to replace stale `"when BD-400 closes"` wait with non-blocking fail-closed hand-off to downstream composition (`BD-169`); changed `BD-148.06` (`fc-bd-148-uzm4.6`) to make `FCHEM-PROT-OUT-OF-BAND` and `FCHEM-PROT-THROUGH-TG` unit-test assertions explicit (+1 acceptance item); other 8 children unchanged.
- BD-149 (12 children) — unchanged: `fchem-io` named-consumer gating, KILL-PORT-03, G-ID-08 round-trip/refusal E2e, logging, and R4 closeout verified clean against §44/D-009 and archive.
- BD-150 (10 children) — unchanged: FD-17 `fsqlite` index for `fchem-ledger`, determinism/reconstructibility properties, lab oracles, logging, and R4 closeout verified clean against §29.7 and archive.
- BD-558 (10 children) — unchanged: `fchem.analytical-record.v1`, vendor importers, G-DATA-96 Shadow DMA E2e, logging, and R4 closeout verified clean against §35.5 and archive.
- BD-562 (9 children) — unchanged: `MwdAmbiguitySet` and set-bounded network functionals, tests, logging, and R4 closeout verified clean against §13.4 and archive.
- BD-151 (11 children) — changed `BD-151.07` (`fc-bd-151-s309.7`): reflowed >118-col R4 line to ≤ 118 chars; other 10 children unchanged.
- BD-455 (11 children) — changed `BD-455.01` (`fc-bd-455-159r.1`) and `BD-455.04` (`fc-bd-455-159r.4`) to align stale pre-R2-Phase-C §47.3 wording (`"never an authenticated signature"`) with rewritten §47.3 and §47.7 rule 5 (external custodian provenance follows §7.2 A3 and §27.3); changed `BD-455.08` (`fc-bd-455-159r.8`) to make exact canonical refusal-code assertions explicit for arms (1)–(4) (+1 acceptance item); changed `BD-455.11` (`fc-bd-455-159r.11`) to add missing §56.0 15-field JSON-lines logging spec and non-zero failure exit; other 7 children unchanged.
- BD-120 (11 children, held until `PASS R2P FIX2 cc_v4 DONE`) — changed `BD-120.01` (`fc-bd-120-h2g.1`) and `BD-120.11` (`fc-bd-120-h2g.11`) to reflow >118-col D1P-025 lines; changed `BD-120.10` (`fc-bd-120-h2g.10`) to remove the stale pre-D1P-025 parenthetical `"(a proposal asks for the edge or a §50.0 amendment)"` in step 5 and reflow >118-col lines (`BD-120.07` verified clean after `cc_v4`); other 8 children unchanged.
- BD-125 (12 children, held until `PASS R2P FIX2 cc_v4 DONE`) — changed `BD-125.06` (`fc-bd-125-6fz.6`) to add explicit unit-test assertions and acceptance item for planted manifest faults refusing `FCHEM-DATA-SPREAD-AS-UNCERTAINTY` and `FCHEM-DATA-CIRCULAR-TARGET`; changed `BD-125.11` (`fc-bd-125-6fz.11`) and `BD-125.12` (`fc-bd-125-6fz.12`) to reflow >118-col D1P-025 lines (`BD-125.12` verified clean after `cc_v4`; R4 title-rename proposal for `BD-125.11` retained); other 9 children unchanged.
- BD-142 (16 children, held until `PASS R2P FIX2 cc_v4 DONE`) — changed `BD-142.07` (`fc-bd-142-vjyv.7`) to reflow >118-col lines and remove a stray leading space in Done-when (`BD-142.07` acceptance items preserved as settled by `cc_v4`/`cod_p1`); changed `BD-142.13` (`fc-bd-142-vjyv.13`) to align stale pre-R2-Phase-C §47.3 wording (`"never an authenticated signature"`) on `ProvisionalGrant` with rewritten §47.3 (cooperative-default recorded attribution until OPEN-OWN-100 names an external custodian); other 14 children unchanged.

Reviewed 84 families and 841 children (`BD-120`, `BD-125`, and `BD-142` held until `planning/beads/R2_PROPOSALS_FIX2_cc_v4.md` ended with `PASS R2P FIX2 cc_v4 DONE`). Changed 45 families across 80 children (appending 12 acceptance criteria via `--add-acceptance`, never rewriting existing criteria); 39 families were unchanged.

Key cross-model catches beyond R3 (`cc_p3`) and R4 (`cod_p1`):
- Wrong ancestor refs fixed (`BD-066` coating refusal `J-B-02` → `BD-065` `J0-network` `J-B-01`) in `BD-099.08` and `BD-108.11`.
- Three stale pre-R2-Phase-C §47.3 statements (`"never an authenticated signature"`) aligned with rewritten §47.3 and §47.7 rule 5 in `BD-455.01`, `BD-455.04`, and `BD-142.13`.
- Four garbled D1P-025 regex artifacts fixed (`"keeps the\ncloses on ..."` in `BD-116.13`, `BD-117.15`, `BD-118.08`, and `"entries cited\ningested into"` in `BD-401.09`), plus stale pre-D1P-025 proposal parenthetical removed in `BD-120.10`.
- Stale non-ancestor waits (`"when BD-505 / BD-091 / BD-117 / BD-400 closes"`) replaced with non-blocking fixture/hand-off wording in `BD-104.04`, `BD-114.08`, and `BD-148.04`.
- Explicit unit-test assertions and acceptance items added for canonical refusal codes missing from `### Unit` (and `Unit: None separate` replaced on `kind:code` `BD-134.04`) across 11 children (`BD-109.04`, `BD-109.05`, `BD-112.06`, `BD-125.06`, `BD-128.02`, `BD-132.05`, `BD-134.01`, `BD-134.04`, `BD-147.02`, `BD-148.06`, `BD-455.08`, `BD-504.05`).
- Missing §56.0 15-field JSON-lines logging specs and non-zero failure exits added to `BD-505.05`, `BD-106.06`, and `BD-455.11`.
- All >118-col prose lines across the partition reflowed to ≤ 118 chars (0 remaining across all 841 children).

## Proposals

No new plan defects were discovered in this partition. Standing child-title proposals carried forward from R4 (`ROUND_4_cod_p1.md`; left untouched in R5 because child titles are not renamed during a polishing round):

- Update the issue titles for `BD-121.07`, `BD-122.08`, `BD-125.11`, `BD-126.08`, `BD-127.10`, `BD-128.10`, `BD-452.11`, `BD-453.07`, `BD-454.09`, `BD-556.08`, `BD-557.09`, `BD-559.08`, and `BD-560.09` to replace `"ledger when BD-084 closes"` / `"the ledger entry when BD-084 closes"` with `"BD-142 ledger ingestion"` per §50.0 (D1P-025).
- Update `BD-141.01`'s issue title from `"243 canonical codes"` to `"244 canonical codes"` to match §29.6 (register 164 + table 80 = 244 canonical codes), its body, and its superseding acceptance item.

## Questions for the lead

- Two 0-byte untracked files (`BD-111.05` and `BD-119.02`) were accidentally created at the repository root at 19:12 during an early scratch dump-script argument mismatch. Under RULE 1 (no file deletion without express owner permission) they were left untouched. Fail-closed default: keep them in place until the owner authorizes removal.

## Checks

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

### `RUST_LOG=error br dep cycles --json --lock-timeout 60000` (exit 0)

```text
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

### `python3 -I planning/tools/bead_coverage.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --list` (exit 0)

```text
issues read: 3052
subsections: 359; named by a bead 358; exempt 1; uncovered 0
Appendix K IDs: 1569; uncovered 0 — by family: 
uncovered subsections: 
uncovered IDs: 
```

### Post-R5 partition-wide hygiene audit (`R5_agy_p2.txt`: 84 families, 841 children)

```text
Partition: 84 families, 841 children
R5 edited children: 80 across 45 families
long_prose (>118): 0 []
stale_47_3: []
stale_when (in desc): []
garbled D1P-025: []
unit_none_code: []
Log lines: 84 (changed=45, unchanged=39), missing=[], dups=[], extra=[]
Diff between edited_fams and changed_logged: only_in_edited=set(), only_in_log=set()
```

No plan edits were made by this round, no `--force` was passed, no issue was closed/deleted/reopened, no plan-to-plan edge was altered, no git commit was made, and no file was deleted.

PASS BEADS R5 agy_p2 DONE
