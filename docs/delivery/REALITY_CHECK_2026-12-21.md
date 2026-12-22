# Reality check, 2026-12-21

Previous review: [2026-12-18](REALITY_CHECK_2026-12-18.md). The audit ran while `main` moved from `ff23c7b` to `07e381b`.
Each check below names its revision where that matters.

## Verdict

**The foundations are real and careful. There is still no product, and most recent effort is not building one.**

- By the plan's own definition of "implemented" (§0.2), 0 of 27 goals and 0 of 11 scenarios are done. The count was the
  same on 11 and 18 December.
- The calendar is not the problem. The project is about 3.5 weeks old, and M0 is planned for months 0 to 2.
- M0 cannot close today without the owner. One foam dataset has no public licence, and the bead that handles it
  treats an unanswered question as a blocker.
- The `fchem` command that the owner asked for in "Weeks 1-2" does not exist. It was waiting behind 136 open issues
  that it does not technically need.
- Since 18 December `docs/delivery/BD-554/` gained 347,691 lines of research. No M1 product crate was started.

Would closing every open bead close the gap? On paper yes: every goal and scenario has at least one bead. In practice
the order was wrong, because the first usable tool came after almost everything else. This review changes that order.

**Since this review:** FW-51.08 and FW-51.10 added a staged `fchem` command in `annex/` the same evening
([how to run it](../../annex/README.md#try-it)), and BD-063.11 committed receipts for 26 of the M0 gates. The findings below
describe the state before both.

## What works now

| Capability | Evidence |
|---|---|
| Exact formulas, balancing, polyurethane recipes, weighed foam balance | README examples run through rch on 21 December. Output matched the README, including the refusal of an unbalanced reaction. |
| Staged gel, network and foam-recharge models | `annex/` examples ran and matched the README. All are `Estimated` and outside the product workspace. |
| Refusing to promise a service life | The J-B-02 receipt refuses with `FCHEM-DUR-SERVICE-LIFE` and names the measurements that would decide. |
| Repository checks | 21 xtask checks passed. Two more failed only on uncommitted edits in the shared tree and passed on a clean clone. Some passes are thin: `check-maturity` passes on an empty list. `doctor` exits 1, partly because the website engine was built from other sources. |
| Recovery since 18 December | `check-closures`, `check-non-deletion`, `check-test-liveness`, journey coverage and `import_beads.py verify` all failed then and pass now. |
| Website | frankenchemistry.com answers with HTTP 200. |

## What does not work

| Gap | Detail |
|---|---|
| No main program | None of `fchem`, `fchemd` and `fchem-mcp` exists. The only user binary is `fchem-pack`, for data packs. Everything else is `cargo run --example`, with a different grammar per crate. |
| No strict M0 gate is met | `check-gates --strict-m0 --target-rev HEAD` reports 0 of 29 met. Records go stale with each commit. BD-063.11 has the tool that fixes this. Another agent's run on the real gates is under way, and no receipt is committed yet. |
| Flagship journeys stop early | J-A-01 reaches 3 of 10 stages on synthetic inputs. J-B-01 stops after stoichiometry. Everything past that is `Absent`. |
| No M1 product crate | Worker, protocol, gym, arena, ledger and CLI crates are all absent. |
| No claim is green | All 18 rows of the claims registry read `unimplemented` and `ungated`. |

## Goals and scenarios

A goal counts as `PARTIAL` when tested code for some of it is in the scheduled workspace, and as `STAGED` when it exists only
in `annex/` or `probes/`. "None found" means a keyword search of the Rust source found nothing for it.

| Status | Goals |
|---|---|
| PARTIAL | GOAL-01 typed claims, GOAL-02 authority, GOAL-03 identity, GOAL-10 database (four sealed packs), GOAL-12 licence firewall, GOAL-13 gauntlet, GOAL-14 resource limits, GOAL-16 flagships as data, GOAL-17 suite use, GOAL-43 infeasibility (recipes only) |
| STAGED | GOAL-04 ladder, GOAL-05 continuum laws (no worker), GOAL-06 instruments and GOAL-09 curve analysis (one probe), GOAL-08 design (a recipe command), GOAL-11 durability, GOAL-15 command line (contract only), GOAL-40 process (gel and cure pieces) |
| None found | GOAL-07 gym, GOAL-41, GOAL-42, GOAL-44, GOAL-45, GOAL-46, GOAL-47, GOAL-48, GOAL-49. Most are planned for later milestones. |

Scenarios: NS-01, NS-02 and NS-08 are partial, through the three journeys. NS-03 to NS-05 have probe code at most.
NS-06, NS-07, NS-09, NS-40 and NS-41 have not started.

**One goal is missing from the plan.** AGENTS.md states the research aim: "derive phase behavior from molecular structures
and fundamental physics." No plan goal, accuracy target or stopping rule covers it, although it takes most of the effort.
Its first structure-only forecasts missed the screen on nitrogen (0 of 3) and left hydrogen incomplete (2 of 3).

## What blocks progress

1. **BD-027.12, foam data rights.** It holds BD-027 and, through it, the M0 exit (79 open issues upstream). Plan §0.4 item 16
   says the plan never waits for an owner answer. This bead does, because its Done-when calls an unresolved proposal a
   blocker. §37.5 row 7 does not ask M0 for a foam value.
2. **Work order.** BD-108, the first planned `fchem` verbs, has 376 open issues upstream. BD-112, `fchem journey run`, has 412.
3. **The ready queue.** Before this review `br ready` offered 23 items. Most need a laboratory, outside data or an owner
   decision, so an agent looking for product work found almost none.
4. **Follow-through.** 477 beads closed since 18 December. 282 of them were loose issues outside the plan hierarchy. One plan epic closed, BD-554.

## Bridge plan

The plan went through three passes in place. The first staged the binary. The second added a command that answers a
question. The third tied the research to a product decision.

**1. Ship the staged `fchem` now (FW-51.08, FW-51.09).** `annex/` already holds M1 code ahead of its milestone, and the checks
pass with it there. The commands already expose one `execute` function each, so most of the work is dispatch and a shared
output format. The binary earns no milestone credit. FW-51.02 later moves it into the workspace.

**2. Answer a formulator's question (FW-51.10, FW-51.11).** `fchem compare` says whether two recipes really differ given the
declared uncertainty, and which measurement would settle it. Two recipes that share an ingredient lot can have overlapping
ranges while one is always higher. Reading two reports side by side gets that wrong. A tie needs two witness points, so a
loose bound cannot pass as a finding.

**3. Aim the research at the product (FW-73, five children).**
- FW-73.01 computes how many kelvin of melting-point error can change a cooling-foam decision. That sets the accuracy target.
- FW-73.02 freezes the neighbour melting rule as a comparator for M1's screen. It was within 3 K for 18 of 20 fatty acids and
  alcohols, and for 11 of 11 n-alkanes in each of two compilations.
- FW-73.04 writes the charter with a stopping rule for new lines of work. No running study is stopped.

**4. Close M0.** Take the ruling below, land the remaining crate changes, stop changing gate inputs, let the
`activate_gates.py` run finish, then commit only receipts. Any later change to a gate's inputs voids its receipt.

## Tracker changes made

| Bead | Change |
|---|---|
| FW-51.08 to FW-51.11 | Created. FW-51.08 is ready now. |
| FW-73, FW-73.01 to FW-73.05 | Created. FW-73.01 and FW-73.02 are ready now. |
| FW-51, FW-51.02, FW-51.06 | Amended to use the staged binary, with two new dependencies. |
| BD-027.12 | Comment with ruling text and the change that would follow. |
| BD-074.05 | Comment: the README lists twelve M0 crates, and there are thirteen. |
| Nine research beads | Labelled `kind:external-lab`, because their own text requires new physical work. Not deferred. |

The plan graph is unchanged (258 beads, 694 edges, no cycles). The new beads add no lint findings. `lint --decomposed` still exits 1 on
older `FW-*` beads that lack headings.

## Decisions for the owner

| # | Decision | Recommendation |
|---|---|---|
| 1 | BD-027.12: may M0 close with the real-foam profile refusing for lack of rights? | Yes. Coverage stays a gap and the data becomes M1 work. A licence request can go out in parallel. |
| 2 | BD-561.05: send the three author data requests? | Send. The drafts are in [REQUEST_DRAFTS.md](BD-561/REQUEST_DRAFTS.md). This also blocks M0. |
| 3 | BD-603.11: ADR-124 works directly on `main`, but `xtask integrate` refuses a checked-out branch. Which one gives way? | Adapt the tool to ADR-124 and keep its protection against stale bases. |
| 4 | How should effort split between research and product? | Product first until M0 closes and `fchem` runs. Defer the nine laboratory beads. |

All four were raised on 18 December.

**Answered on 21 December: yes to all four.** The owner sends the author requests. The nine laboratory beads are deferred.

## Not verified

- **Test suites.** I have no result of my own. Every attempt at the `fchem-vv` journeys, `fchem-formulation` and annex network
  tests ended without one, mostly because no build worker was free. The latest recorded results are in the 20 December
  comment on BD-074.07: every listed suite passed, except two `fchem-claim` tests on stale gate records.
- **Not rerun:** Lean proofs, web tests, the research suite, `r3x_coverage.py`, `check_research_register.py` and `check_web_gates.py`.
- **Gate status** was read with a prebuilt `xtask` from `bb1f5d7`.
