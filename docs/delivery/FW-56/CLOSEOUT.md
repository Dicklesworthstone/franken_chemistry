# FW-56 close-out

2026-12-21, bead FW-56.04. Every checker was rerun in a fresh clone of `1d8e99f`. SilverValley reran them and did not write
FW-56.03; RoseDuck did.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-56.01 | Exact statements for the 5 enclosure rows, the K-VER families and the 2 unrowed verdicts | `docs/rigor/STATEMENTS.md` and `check_statements.py`: 5 rows, 4 families, 2 verdicts. The missing registry rows for the 2 verdicts are an open owner decision, `fc-bd-001-nedcq` | closed |
| FW-56.02 | Every statement has a trust row, and components checked only by shared code are named | `docs/rigor/TRUST_MODEL.md` and `check_trust_model.py`: 11 statements, 20 components, 31 checks, 4 assumed | closed |
| FW-56.03 | A lint for status fields that are assigned instead of derived, run by CI | `cargo xtask check-status-fields`, in the merge lane at `bb1f5d7`: 2 planted arms caught, 1 honest arm passes, 4 allowed fields with reasons | closed |

## Reruns

| Command | Exit | Result |
| --- | --- | --- |
| `python3 -IB planning/tools/check_statements.py` | 0 | 5 rows, 4 families, 6 definitions, 2 verdicts |
| `python3 -IB planning/tools/test_check_statements.py` | 0 | 19 passed |
| `python3 -IB planning/tools/check_trust_model.py` | 0 | 11 statements, all with trust rows |
| `python3 -IB planning/tools/test_check_trust_model.py` | 0 | 8 passed |
| `xtask check-status-fields` | 0 | 4 allowed, each with a reason |
| `xtask check-log docs/delivery/FW-56/log.jsonl` | 0 | 0 findings |

The two `xtask` rows used a binary built at `bb1f5d7`. Nothing under `xtask/` has changed since.

## Limits

- The checkers confirm that the functions and tests each statement names exist. They do not run those tests; the merge lane does.
- A statement that is exact can still rest on an assumption. The 4 assumed components are listed in the trust model.
- The status-field lint does not see macro-generated code, tuple structs or status words outside its list.

`CLOSEOUT.b3` lists the evidence files. Check it from the repository root with
`b3sum --check docs/delivery/FW-56/CLOSEOUT.b3`.
