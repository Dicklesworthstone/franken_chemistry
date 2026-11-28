# MOR run 20261127T185330Z — state

Primary question: see MOR_CASE.md § Decision Contract.
Lead: Claude Code operator session. Generation passes run as isolated subagents (fresh context, no access to other
raw outputs or to `planning/brenner/analyses/`).

| Assignment | Operator | Pivotal subquestion | Status |
|---|---|---|---|
| P00-BASELINE | Baseline claim mapper | Minimum load-bearing claims and unknowns for the primary question | dispatched 19:03Z |
| P01-SD-fsim-buildability | Systems / Dependency (with focused execution) | Can FrankenChemistry consume the needed fs-* crates as dependencies today, and what is the real transitive cost? (U1) | dispatched 19:03Z |
| P02-FM-durability-chains | Failure mode + Causal | What credible mechanism chains make a soft-touch coating sticky and a cooling foam lose function, and which model links are missing? (U5) | dispatched 19:03Z |
| P03-FQ-compute-budgets | Fermi / Quantitative | What do the candidate bottom-up rungs cost against the RULE 1.1 budget for flagship estimands? (U2) | dispatched 19:03Z |
| P04-SB-calibration | Statistical / Bayesian | What estimands, data and scoring make computed-property claims calibratable, given E013? (U5, U6) | dispatched 19:03Z |

Normalization, audit, conflict detection and synthesis follow after all raw outputs exist.

## Final (2026-11-27)

- final/ snapshot: MOR_CASE.md, MOR_CLAIMS.jsonl, MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md (copied, not
  edited).
- `validate_mor_run.py --phase final`: 0 errors, 2 warnings (AUD01 records at lines 1 and 41 lack
  `evidence_inspected`; left as written rather than backfilled after the audit).
- Downstream consumer: COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (Appendix H folds in the report's
  recommendations).
