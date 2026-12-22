# FW-70 close-out

2026-12-21, bead FW-70.04. All three child beads (`FW-70.01`, `FW-70.02`, `FW-70.03`) were verified against
the current repository tree (`7192a9d25b42324b4977a38a1d0423166f0733d7` + working-tree `FW-70.02` composite
weakest-link changes), and every `docs/delivery/FW-70/log.jsonl` row passed `xtask check-log --json`.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-70.01 | Every statement has a computed class | `planning/tools/test_check_statements.py` (20/20 pass, including `test_every_statement_has_a_computed_class`, `test_every_dependency_table_can_end_independence`, `test_removing_the_second_checker_tests_drops_the_class`, `test_a_hand_written_class_is_refused`); `docs/rigor/classes.json` covers all 11 statements (5 `consistency`, 4 `certified`, 2 `independent`) with Lean proofs listed beside classes. | closed |
| FW-70.02 | Evidence pages show computed classes and weakest links | `web/src/claim-statements.json` maps 16 statement-backed public claims; `planning/tools/check_statements.py` (`composite_class`, `composite_classes`, `--check-composites`) and `web/src/rigor.ts` (`compositeClass`, `claimEvidenceSummary`) compute weakest-link classes (10 `consistency`, 5 `certified`, 1 `independent`) and render all 16 `<p class="rg-composite">` lines on `/evidence/index.html` (`web/src/claims.ts::evidencePage`). Planted weak-dependency regressions tested in `test_check_statements.py::test_composite_claim_takes_weakest_link_and_planted_weak_dep_lowers_class` and `web/src/weakest-link.test.ts` (2/2 pass). | closed |
| FW-70.03 | The gate runs in CI | `planning/tools/check_statements.py::rises_have_evidence` compares classes against earlier git revisions and refuses rises with no new active test (`test_a_class_rises_only_with_a_new_test`, `test_a_trust_record_edit_is_not_new_evidence`, `test_a_fall_is_reported_and_the_real_history_passes`). Wired into `web/src/check.ts` (`bun run build` and `bun run test:gates` in CI merge lane). | closed |

## Reruns

| Command | Exit | Result |
| --- | ---: | --- |
| `python3 -IB -m unittest discover -s planning/tools -p 'test_check_statements.py' -v` | 0 | 20 passed, 0 failed |
| `python3 -IB planning/tools/check_statements.py --check-composites` | 0 | 11 statements (5/4/2), 16 composite claims (10/5/1), 0 class moves; appended §56.0 row to `docs/delivery/FW-70/log.jsonl` |
| `cd web && bun test src/rigor.test.ts src/weakest-link.test.ts src/claims.test.ts src/build-checks.test.ts` | 0 | 19 passed, 0 failed (8,833 expect calls) |
| `cd web && bun run test` | 0 | 174 passed, 0 failed across 31 files (730,918 expect calls) |
| `cd web && OUT_DIR=<fresh> bun run build && OUT_DIR=<fresh> bun run test:gates` | 0 | `checkEvidence`, `checkLanguage`, `check_novelty.py`, `check_citations.py`, `check_statements.py`, `checkPage` (110 pages), and all 4 planted web gates pass; `/evidence/index.html` renders all 16 computed weakest-link summaries |
| RCH `j-30162926291649446` (`rch-worker`, base `7192a9d25b42`, overlay `8f0a6a2e1323`): `cargo test --locked -p xtask --test g_inv_wedge_01_journeys` (`bd_078_01_check_log_validates_gated_outcome_and_delivery_logs`) | 0 | 10 passed, 0 failed; `xtask check-log --json docs/delivery/FW-70/log.jsonl` passed over all 9 rows |

## Limits

- Computed classes index the checks and dependency boundaries present in the tree; a class is an index of
  evidence, not evidence itself (`FW-70.01` No-claim).
- Weakest-link propagation covers the 16 statement-backed public claims mapped in `web/src/claim-statements.json`;
  prose sections without formal statements in `registries/claim_statements.toml` remain governed by
  `claim-review.json`, `claim-language.json`, and `check_novelty.py`.
- The rise-gate checks that a new active test arrived with any class upgrade, not that the new test is
  scientifically sufficient (`FW-70.03` No-claim).

## Hashes

Verify tracked evidence files from the repository root with `b3sum --check docs/delivery/FW-70/CLOSEOUT.b3`.
Check the 9 validated rows of `docs/delivery/FW-70/log.jsonl` (`b3:2eca2d99b00a49a4ba41a465ce7dfaaceacf1062958eb35dd939bb4d8c7abdcc`).
