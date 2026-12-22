# Reality check, 2026-12-22

Previous review: [2026-12-21](REALITY_CHECK_2026-12-21.md). Audited at `6de94b56` (= `origin/main`) between 06:00 and
07:30 UTC while other agents kept editing the shared tree. Nothing was compiled: the disk guard failed for the whole
session (see "Not verified").

## Verdict

**One real product step landed within hours of the last review. The road to M0 got longer, and the project's own
sequencing now holds back the product more than any missing code does.**

- The staged `fchem` command exists: 25 verbs over the M0 crates and the annex kernels, a README "Try it" section and a
  recorded first session. The 21 December bridge plan asked for it, and it shipped that evening. Steering works when
  it names a concrete artifact.
- By §0.2, 0 of 27 goals and 0 of 11 scenarios are implemented, as on 11, 18 and 21 December. 0 of 18 claim rows are
  green. No M1 crate exists.
- Strict M0 gates at HEAD: 0 of 29. On 21 December 26 of them had receipts. All 26 are now void, because each gate's
  declared inputs changed after its receipt revision, by 1 to 125 files. Most of the change came from the 20 December
  work landed overnight (+37,413 lines in `crates/`, `annex/` and `xtask/`). The landing notes say parts of it were never
  compiled.
- Nobody has checked whether HEAD compiles. `sbh check` fails with 232 GiB free against its fixed threshold of about
  300 GiB. The suite rules say not to build while it fails. The owner allowed "exceptions if prudent" at 02:08Z, but
  the agents chose to wait, and so did this audit.
- The owner ruled "product first until M0 closes" on 21 December. Effort did not follow. Of 605 beads closed since
  15 December, about 60% are research and about 18% check the website, README and citations. 21 were on the M0 exit
  chain.
- `br ready` offers 14 beads. None is product work.

## What changed since 21 December

| Change | Effect |
|---|---|
| Staged `fchem` (FW-51.08, FW-51.10): 25 verbs including `compare` and `explain`; [Try it](../../annex/README.md#try-it); first-session transcript | First runnable product surface. It earns no milestone credit, and FW-51.08 and FW-51.10 stay open for test evidence. |
| FW-73.01 and FW-73.04 closed: how accurate a melting point must be, and the structure-to-phase charter | The research has an accuracy target and a stopping rule. |
| The owner answered yes to all four decisions of 21 December | BD-027.12 is implemented: the real-foam profile refuses for missing rights at M0. The three author emails are approved but not sent. |
| The 20 December work and all side clones landed on `main` | All 26 gate receipts are void. Five bug beads were filed against the landed code (below). |
| `import_beads.py verify` | It passed on 21 December and fails now: the five new bug beads are parented to plan beads, which Two-Track hygiene forbids. |

## What works now

From recorded evidence. I reran only what needs no build.

| Capability | Evidence |
|---|---|
| Exact formulas, reaction balance, PU recipe compile, weighing checks with conflict certificates | README examples; `annex/fchem-cli/tests/first_session.jsonl`; 79 `fchem-cli` tests passed at `b562899` (bead comment, 22 December). |
| Conditional network, foam, recharge, migration and durability kernels (`Estimated`) | annex examples, now behind `fchem` verbs; 818 test functions in the annex crates. Outside the product workspace. |
| Refusing to promise a service life, with a measurement plan | J-B-02 receipt; `fchem durability screen`; `fchem explain FCHEM-DUR-SERVICE-LIFE`. |
| Four sealed CC-BY-4.0 literature packs | `docs/delivery/FW-50/inspect_anchors.py`. |
| Plan integrity | Rerun: `check_plan_ids.py` and `check_beads_dag.py` report ALL OK (258 beads, 694 edges, 0 cycles). |
| Repository checks, with the prebuilt `xtask` of 18 December | Rerun: `check-schedule` PASS (13 of 13 crates, 5 of 5 probes); `check-chem-claims`, `check-closures` and `check-maturity` PASS, each listing what it does not check. `check-color` did not finish in 300 s. |
| Source hygiene | No `todo!()` or `unimplemented!()` in production code; `forbid(unsafe_code)` at every crate root; no positive `Color` built outside `fchem-admit` except in test modules (grep). |
| Website | frankenchemistry.com answers 200. |

## What does not work

| Gap | Detail |
|---|---|
| No main program | `fchem`, `fchemd` and `fchem-mcp` do not exist in the product workspace. The staged `fchem` compiles crate `examples/*.rs` files in as modules (`annex/fchem-cli/src/commands.rs`), so about 17,000 lines of user-facing logic live in example files, not library APIs. |
| No M0 gate holds at HEAD | 0 of 29 under `--strict-m0`. `ledger/ci/` last recorded a merge run on 16 December. |
| HEAD may not compile | Parts of the landed 20 December code were never compiled, and no build is allowed now. |
| Flagship journeys stop early | Latest receipts are from 19 December. J-A-01 reaches 3 of 10 stages on synthetic inputs; J-B-01 stops after stoichiometry; J-B-02 refuses as intended. |
| No M1 product crate | Worker, protocol, arena, IR, ledger, gym, wire and CLI crates are absent. KILL-PORT-02 forbids them before G-WEDGE-00. |
| No claim is green | 18 rows, all `ungated`: 6 `implemented`, 12 `unimplemented`. |
| Bugs in the landed code | `fc-bd-451-gpa.12`: a selected-candidate confirmation covers any query, and its unit count is never checked (no production caller yet). `fc-bd-560-821.11`, `fc-bd-124-5pv.8`, `fc-bd-556-dha.10`, `fc-bd-127-p62.12`: leakage the target audit misses, an empty file counted as two-person curation, a pack downgrade that keeps permissions whose evidence it dropped, emitters that store unknown units as SI and skip the licence lints. All are in progress. |

## Goals and scenarios

As on [21 December](REALITY_CHECK_2026-12-21.md#goals-and-scenarios), with one change: GOAL-15, the agent surface, moves
from "contract only" to STAGED. A command runs; the daemon, MCP and the Claim Passport do not exist.

## Where the effort goes

| Area | Size |
|---|---|
| 13 M0 crates | 134k lines of source, 135k lines in `tests/`, 1,910 test functions |
| `annex/` (staged kernels and `fchem`) | 26k source, 40k tests, 17k in examples |
| `xtask` (repository checks) | 89k source, 48k tests |
| `docs/delivery/BD-554` (research notebook) | 852k lines in 864 files, 532 of them Python |
| `planning/` | 310k lines |
| `probes/` | 176k lines |

The checks are two thirds the size of the product crates, and the research notebook is about six times the size of
both. The research is careful, and FW-73 now points some of it at the product. Most of it feeds no Rust code path yet.
The README's first J-A answer comes from a Python script (`docs/delivery/FW-73/decision.py`) and carries no typed
claim.

## What blocks progress

In order along the critical path to the first M1 crate:

1. **Builds.** `sbh check --need 20G` exits 1. rch is degraded: 17 of 20 workers healthy, 91 jobs queued, 22% of the
   last 100 builds succeeded. Until builds run, nothing that needs test evidence can close: FW-51.08, FW-51.10,
   BD-027.12, the five bug beads and every gate.
2. **Three emails.** BD-561.05 blocks BD-075 directly. The owner approved the requests on 21 December. They go from the
   owner's own account, so agents cannot send them.
3. **Five BD-027 steps in series.** BD-027.12 → .13 → .15 → .07 → .08 closes BD-027, which blocks 11 beads, among them
   BD-062, BD-068, BD-069 and BD-603. One agent holds .12 and .14 and is also fixing the five landing bugs. BD-027.07
   runs `cargo xtask ci` on a real candidate, so it needs builds too.
4. **71 open beads under the M0 exit**, in BD-027, BD-062, BD-063, BD-068, BD-069, BD-074, BD-075, BD-561 and BD-603.
   21 closed in the past week. At that rate the chain takes three to four weeks, inside M0's window (late January) only
   if builds run.
5. **Receipts cannot outlive the next commit.** All 34 gates in `registries/gate_inputs.toml` declare both
   `fchem-claims.json` (its `gate_evidence` edits are ignored) and `crates/fchem-vv/fchem-gate-tolerances.toml`. Any
   change to a claim row or a tolerance voids every receipt at once. `main` took 36 commits in 12 hours. Without a freeze of the declared inputs, a full refresh cannot finish
   on a revision that is still HEAD.

## Would closing every open bead close the gap?

**For engineering, on paper yes, in the wrong order.** Every goal and scenario still has at least one bead. Of 2,199
open beads, 2,151 wait on others: 792 are M1 and 779 M2. About 300 product beads (CLI, worker, protocol, gym, ledger)
are blocked, and none is ready.

**For science, no.** Beads cannot create measurements. Under the OPEN-OWN-06 default (no wet-lab spend), new data can
only come from the literature and from authors. `Validated` claims, DUR1 and above, and the bets that need measured
outcomes (BET-05, -08, -10, -14, -40, -42, -49) stay out of reach until data arrives. The three author emails are the
only live data request today.

## Gaps with no bead

1. **A gate-input freeze.** No bead keeps one candidate current through a full receipt refresh in the shared tree.
   FW-74.01 now covers it.
2. **A first compile and test of HEAD after the landing**, at one revision, before BD-027.07's full CI exists. FW-74.02
   now covers it.
3. **A warning before a push voids receipts.** Nothing tells an agent which receipts a change will void. FW-74.01's
   `--receipts` mode now covers it.
4. **Effort allocation.** Nothing in the tracker carries the "product first" ruling. Research beads are created and
   closed the same day as loose `fc-bd-001-*` issues outside the plan hierarchy, so the backlog never shows them. This
   is owner decision 3, not a bead.

## Bridge plan

**Superseded in detail by [BRIDGE_PLAN_2026-12-22.md](BRIDGE_PLAN_2026-12-22.md)** (v7: measured baseline, dated targets
T1–T8, workstreams W1–W10, method notes, an alien-artifact layer, and 57 beads under FW-74 to FW-80, 53 of them new in
this pass). The summary below is kept as written at
the time of this review. Two measurements changed the design since: receipts are voided in bursts, so a refresh in a
quiet window may need no freeze; and refresh time p is unknown, so FW-75.01 measures it first. A third, from the code
(bridge plan section 11.1), went further: the exit record counts only receipts run at the candidate, so a refresh run
from a pinned export cannot be voided at all, and FW-74.04 now runs the exit that way, with the freeze as a fallback.

Revised in place three times. The first pass ordered the existing work. The second removed the cause of stale
receipts. The third connected the data request to sealed predictions.

**1. Unblock builds (owner).** Either reclaim about 70 GiB on the Data volume (Time Machine local snapshots hold an
estimated 10.9 GiB), or turn "exceptions if prudent" into a rule agents can apply: rch-remote `cargo test` and
`cargo check` with `RCH_REQUIRE_REMOTE=1` may run while at least 100 GiB is free. Remote test jobs bring no artifacts
back, so they do not fill this disk.

**2. Send the three emails (owner).** The drafts are in [REQUEST_DRAFTS.md](BD-561/REQUEST_DRAFTS.md). An agent then
logs the dates in `data/chemreg/leads/requests.toml`.

**3. Verify HEAD once (FW-74.02).** Build and test every package of the root workspace and `annex/` at one revision,
one `-p` per command through rch. Each failure becomes a bug bead naming the crate and the test. "Landed, never
compiled" becomes a known state.

**4. Settle, freeze, refresh (FW-74.01, then BD-063.11).** Land or park every change to a declared gate input: the five
landing bugs, BD-075.13's claim rows, FW-60.03's mutation kills and any tolerance edit. Then name one candidate, hold
Agent Mail reservations on the union of declared inputs, run `activate_gates.py` for all 29 gates at it, and commit
receipts only. Release the reservations afterwards. Research, website and planning work continues during the freeze,
because none of it is a declared input.

**5. Close BD-027, then the rest of the M0 chain.** Free agents take BD-027.13, .15 and .07 as they unblock, and
BD-069.05: the build-time record (41.7 s) dates from 10 December, and KILL-WEDGE-01 fires above 90 s. The five landing
bugs stay with their agent only if that does not delay BD-027.12.

**6. After G-WEDGE-00.** FW-51.02 moves the staged `fchem` into the workspace and turns the example-file logic into
library calls. BD-108 and BD-112 follow. FW-73.02's frozen comparator becomes the null for the first M1 screen.

**7. Seal predictions before the data arrives (owner decision 4).** With external timestamps (`fc-bd-001-bixl3`), the
forecasts that the author datasets would score can be sealed now, before any reply. The first scored prediction then
exists the day the data returns, not after M1.

This plan loosens no gate, skips no receipt and moves no M1 crate ahead of G-WEDGE-00. The exit is slow because the
work is serial, unfrozen and short of builds, not because a rule is wrong.

## Tracker changes made

| Bead | Change |
|---|---|
| FW-74 (`fc-bd-001-fw-74-m0-one-candidate-rqvct`), FW-74.01 to FW-74.03 (`.1` to `.3`) | Created: the gate-input freeze with its receipt warning (P0, ready), the one-revision compile and test of HEAD (P0, ready once builds are allowed), and the close-out (waits on both and on BD-063.11). Three refinement passes; `import_beads.py lint --decomposed` reports nothing for them, and `verify` reports no new problem. |
| `fc-bd-451-gpa.12` | Comment: the command that makes `import_beads.py verify` pass again for all five landing bug beads. |
| BD-063.11 | Comment: run the full refresh at FW-74.01's candidate. |
| BD-074.05 | Comment: the README says twice that `fchem-cli` does not exist yet ("before `fchem-cli` exists"), while its Try it section builds `-p fchem-cli`. |
| FW-74.04; FW-75 (`fc-bd-001-fw-75-receipts-that-survive-unrelated-ed-ujjwq`, 8 children); FW-76 (`…-1blqg`, 8); FW-77 (`…-iu4mx`, 4); FW-78 (`…-px72l`, 8); FW-79 (`…-et617`, 13); FW-80 (`fc-bd-001-fw-80-m0-exit-flow-cut-the-chain-to-what-84d8b`, 5) | Created from the [bridge plan](BRIDGE_PLAN_2026-12-22.md) after three ambition rounds, then refined in five rounds; the last found nothing to change. A fourth ambition round (v7, with the alien-graveyard corpus) added FW-75.08, FW-78.08 and FW-79.13 and revised sixteen beads. Lint reports nothing for FW-74 to FW-80; `verify` and `check_beads_dag.py` pass. FW-79.01 (owner answered yes) and FW-79.07 (edges removed) are closed. |

## Decisions for the owner

| # | Decision | Recommendation |
|---|---|---|
| 1 | Builds wait on the disk guard. "Exceptions if prudent" (02:08Z) has not moved anyone, because no agent knows what counts as prudent. Turn it into a standing rule: rch-remote `cargo test` and `cargo check` with `RCH_REQUIRE_REMOTE=1` may run while at least 100 GiB is free? | **Answered yes at 07:14Z (FW-79.01).** Clippy, local builds and possibly the gate refresh are not covered; FW-79.10 asks about the refresh. |
| 2 | Send the three author emails approved on 21 December. | Send them today. |
| 3 | "Product first" did not take: research is about 60% of closures, and two agents work on it now. Limit research to one agent until G-WEDGE-00, and lower the four ready P1 research beads to P2? | Yes. |
| 4 | External timestamps for preregistered forecasts (`fc-bd-001-bixl3`). | Yes, then seal the forecasts the author datasets would score (bridge step 7). |
| 5 | Two more owner decisions wait in the ready queue: `fc-bd-001-nedcq` and `fc-bd-001-froji` (molar-mass enclosure rows, and two independent molar-mass checks at K-VER). | Not reviewed here. |

## Not verified

- No compile, test or journey run of my own: the disk guard failed throughout, and I followed the other agents in
  not taking the owner's "exceptions if prudent" for an audit.
- Gate status came from `target/debug/xtask`, built on 18 December, before input-digest reuse (`exec_inputs.rs`,
  19 December). I checked reuse separately: for each receipt, `git diff --name-only <receipt revision> HEAD` over the
  gate's declared inputs. All 26 changed. The smallest change, for CG4-01 and CG4-05, is
  `crates/fchem-vv/fchem-gate-tolerances.toml` plus substantive claim-row edits.
- The closure split comes from a keyword classifier over titles. Read the percentages as ±10 points. The M0-chain count
  (21) is by bead id and exact.
- Not rerun: Lean proofs, web tests, the research suite, `r3x_coverage.py` and `check_web_gates.py`.
