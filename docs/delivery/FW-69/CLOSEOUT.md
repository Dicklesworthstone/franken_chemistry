# FW-69 close-out

2026-12-21, bead FW-69.04. RoseDuck wrote the code. SilverValley, who did not, reran every check in a separate clone of
`bb1f5d7`, whose website and engine sources are unchanged since, and read the built pages with separate code.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-69.01 | One formatter, tested, with a lint against ranges built elsewhere | `web/src/display.test.ts`, 4 tests. A separate comparison of `outward()` with exact integer arithmetic over 300,000 ranges: 0 differ from the tightest outward rounding. | closed |
| FW-69.02 | The check runs in `bun run build` and the smoke | Build check and browser smoke both exit 0. `web/src/page-check.test.ts`, 7 tests, holds the planted faults. A separate Python reader recomputed the same 47 intervals: 0 wrong. | closed |
| FW-69.03 | Cards and command-line output pass the same checks as pages | `web/src/share-home.test.ts`, 4 tests. All 212 cards were composed and read separately: the 4 engine numbers are right and the rest is plan and study text. The command-line programs print exact fractions, pinned by `crates/fchem-formulation/tests/recipe_cli.rs`. | closed |

## Reruns

| Command, in `web/` unless it says otherwise | Exit | Result |
| --- | --- | --- |
| `bun test src/display.test.ts src/page-check.test.ts src/share-home.test.ts` | 0 | 15 passed |
| `bun src/build.ts`, then `pagefind`, then `bun src/check.ts` (the steps of `bun run build`) | 0 | 47 intervals and 7 verdicts on 110 pages, 0 problems |
| `bun src/smoke.ts` against that build, served locally | 0 | 13 figures; live hero values and a refusal match the engine |
| `cargo xtask check-log docs/delivery/FW-69/log.jsonl`, from the root | 0 | 8 rows |

The Rust tests were not rerun here. `recipe_cli.rs` last passed in the merge lane at `1b94d7b`, and neither
`fchem-formula` nor `fchem-formulation` has changed since.

## Limits

- The pages agree with the engine. Whether the engine is right is the engine's own evidence.
- Refusal badges are checked in the browser only; no page is built showing one.
- `bun run build` needs the share cards, which are not in git. Without them the earlier wording review fails, because
  each card's description is part of the wording it reviews. Run `bun run stills` first.
- One rounding slip was found outside these surfaces: a refusal in `fchem-claim`'s `shift_ot.rs` prints a lower bound
  to six decimals, rounded to nearest, so it can overstate the bound. The fix is written and waits for a build.

`CLOSEOUT.b3` lists the evidence files. Check it from the repository root with
`b3sum --check docs/delivery/FW-69/CLOSEOUT.b3`.
