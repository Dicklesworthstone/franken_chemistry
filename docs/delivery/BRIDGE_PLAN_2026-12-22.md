# Bridge plan, 2026-12-22

Companion to [the reality check of 22 December](REALITY_CHECK_2026-12-22.md). That review found that the staged `fchem`
command works and nothing else in the product does; that 0 of 29 M0 gates hold at `6de94b56`; that no one has compiled
HEAD since the 20 December work landed; and that effort goes mostly to research and to checking the website. This plan
closes those gaps in order. It is revised in place; the last section records what each revision changed.

The plan's own rules stay as they are. Nothing here loosens a gate, skips a receipt, mints authority or moves an M1
crate ahead of G-WEDGE-00 (KILL-PORT-02). Where a step needs the owner, it says so and gives a fail-closed default.

## 1. Goal and dates

M0 runs for months 0–2 from the first commit on 2026-11-28 (§54.2), so its window ends on **2027-01-28**. By then:

| # | Target | Measured by | Baseline (22 Dec) |
|---|---|---|---|
| T1 | HEAD compiles and every suite passes at one named revision | FW-74.02's `candidate_tests.jsonl` | not run since 20 Dec |
| T2 | G-WEDGE-00 holds with every M0 gate receipt valid at one candidate | `xtask check-gates --strict-m0 --target-rev <sha>` | 0 of 29 met; 0 of 26 receipts valid |
| T3 | The M0 exit chain shrinks every week | weekly arrivals and closures (FW-79.05) | +28 arrived, 21 closed in 7 days; 71 open |
| T4 | The staged `fchem` moves into the workspace by a mechanical step | FW-76 close-out | 13 `#[path]` includes; no passport, schema or robot-docs |
| T5 | One research result runs as a Rust verb with a typed claim | FW-77 close-out | 0 |
| T6 | Forecasts for the three requested datasets are sealed before any reply | FW-78.03 commit time vs BD-561 log | none written; emails unsent |
| T7 | The owner sees each week where effort went, by plan lane | FW-79.05 report | estimated by title keywords, ±10 points |
| T8 | `br ready` always holds a product or M0-exit bead | FW-79.06 | 0 of 14 |

## 2. Baseline, measured on 22 December

These numbers set the design. Each comes from a command recorded in the reality check or below.

**Receipts go void within hours.** Between 15 and 22 December `origin/main` took 299 commits. 103 of them changed a file
that at least one gate declares in `registries/gate_inputs.toml`. Counted per gate, the median gate saw 59 voiding commits
in the week, so its receipt lived about 2.8 hours on average. The two broadest gates (G-VV-CGR-01 and -02, which declare
all of `crates/` and `registries/`) saw 103; the narrowest (G-VV-CG4-01 and -05) saw 9.

**What voids them.** By top-level path, the voiding commits touched `xtask/tests` (30), `xtask/src` (27),
`crates/fchem-vv` (21), `crates/fchem-formulation` (14), `crates/fchem-claim` (11), `crates/fchem-packs` (11),
`crates/fchem-formula` (10), `crates/fchem-elements` (10) and `crates/fchem-molgraph` (9). Only 5 touched
`fchem-claims.json` or `crates/fchem-vv/fchem-gate-tolerances.toml`, although all 34 gates declare both. So the shared
policy files are not the main cause; package-wide `source:` declarations are.

**The registry is coarser than the plan.** §49.3 rule 2 says a reusable receipt's digest covers "sources (from cargo
dep-info)". The registry instead declares whole package directories (`source:crates/fchem-formula/`), so a change to any
test, example or document in that package voids every gate that compiles it. Excluding `tests/`, `examples/`, `benches/`
and Markdown from the package declarations would have cut the week's gate-void count from 2,023 to 1,401 (−31%) and
raised the median receipt life from 2.8 to 4.5 hours. That is an upper bound on the gain from dep-info precision,
because each gate does compile its own test file.

**Quiet windows exist.** The 103 voiding commits are bursty. Their longest gaps last week were 20.3, 14.0, 13.5, 12.1, 11.4
and 8.9 hours. If refreshing all receipts takes p hours, the share of the week in which an immediate refresh would have left
every receipt valid was 0.84 for p = 0.5, 0.73 for p = 1, 0.59 for p = 2, 0.40 for p = 4 and 0.21 for p = 8. So the size of
p decides whether the refresh needs a freeze at all. Nobody knows p: receipts record no run time. (Section 11.1 later
found that this holds only for a refresh run from the shared tree; one run from a pinned export cannot be voided.)

**p matters more than precision.** What counts for an exit is every gate valid at once, so the union of all declared
inputs decides the windows. Narrowing sources alone (dep-info) cut the week's union-voiding commits from 103 to 98; dropping
the two whole-tree declarations of G-VV-CGR-01 and -02 alone cut them to 95; both together cut them to 68 and raised the
all-green share from 0.40 to 0.51 at p = 4 and from 0.21 to 0.30 at p = 8. A voiding commit voids about 20 gates on average
(2,023 gate-voids over 103 commits), so rerunning only the voided gates saves little. Running gates in parallel saves
most: p falls from the sum of gate times towards the longest one.

**Measured, so dropped.** Digesting only the rows of `fchem-claims.json` and the tolerance tables each gate reads would
have saved at most 5 of 103 voiding commits. It is not in this plan.

**The M0 chain grows.** The nine M0-exit epics (BD-027, 062, 063, 068, 069, 074, 075, 561, 603) hold 71 open non-epic
beads. 28 arrived and 21 closed between 15 and 22 December. While arrivals exceed closures the chain has no finish date.
None of the 71 carries an estimate, so no critical-path schedule can be computed from the tracker. `xtask plan schedule`
computes one (optimistic makespan 138 hours) from the plan's typed spec, starting at BD-001, and ignores what is closed.

**Capacity.** `sbh check --need 20G` fails (232 GiB free, fixed floor about 300 GiB), so no agent builds. rch had 17 of
20 workers healthy, 91 jobs queued and a 22% success rate over its last 100 builds across all projects. The last
incremental build-time record is 41.7 s at `6d029021` on 10 December; KILL-WEDGE-01 fires above 90 s.

**The ready queue.** `br ready` held 14 beads: 8 research, 3 owner decisions, 1 owner action, 1 data curation and 1
admission bug. None was product work.

## 3. Goal coverage

Rule: every plan goal is either in this bridge, covered by an existing bead before M1, or planned for a later milestone.

| Goals | Status (21–22 Dec) | Where it is handled |
|---|---|---|
| GOAL-01 claims, -02 authority, -03 identity, -10 database, -12 licence firewall, -13 gauntlet, -14 resource limits, -16 flagships as data, -17 suite use, -43 infeasibility | PARTIAL | M0 chain (W3, W5) and its existing beads |
| GOAL-15 agent surface | STAGED (command runs; no daemon, MCP or passport) | W6 (FW-76) here; daemon and MCP at M1 (BD-108, BD-112) |
| GOAL-04 ladder, -05 continuum, -06 instruments, -08 design, -09 curve analysis, -11 durability, -40 process | STAGED | W6 and W7 make the staged verbs library-first; promotion at M1 |
| GOAL-07 gym, -41, -42, -44 to -49 | none found | later milestones; W8 writes forecasts in the gym's §10.1 shape so M1 imports them |
| The research aim in AGENTS.md (structure to phase behaviour) | no plan goal | FW-73.04 charter; W7 turns its first result into a verb |

## 4. Workstreams

### W1. Build capacity (FW-79)

**Gap.** No build can run, so FW-74.02, the receipt refresh, BD-027.07, BD-069.05 and every product test wait.

**Status, 22 December 07:14Z.** The owner answered FW-79.01: "Yes, allow those remote-only tests and checks". Plain
`cargo test` and `cargo check` through the rch shim with `RCH_REQUIRE_REMOTE=1` may run while at least 100 GiB is free.
Not covered: Clippy, local builds, cleanup, and possibly the gate refresh, which runs `activate_gates.py` on a worker
rather than through the shim. FW-79.10 asks about the refresh (default: it waits for `sbh check`). Beads whose Done-when
includes Clippy record it as pending until it is allowed. The ruling also excludes building a binary and bringing it
back, so anything that runs `fchem` (golden capture, the end-to-end steps, Rust model runs for forecasts) runs inside
`cargo test` through `CARGO_BIN_EXE_fchem`, as the staged CLI's tests already do, and returns its results as log lines.
FW-79.11 moves idle folders, verified and without deletions, until `sbh check` passes.

**Steps.**
1. Owner ruling FW-79.01: rch-remote `cargo test` and `cargo check` with `RCH_REQUIRE_REMOTE=1` may run while at least
   100 GiB is free. Default if unanswered by 2026-12-29: agents keep waiting.
2. Owner action: thin Time Machine local snapshots and move idle folders under the 2026-12-21 approval.
3. FW-79.04: one day of this project's rch job outcomes, without worker names; fix the top cause on our side.

**Exit.** A build is running, or the owner has ruled no.

### W2. HEAD integrity after the landing (FW-74.02, FW-79.07, FW-79.03)

**Gap.** The 20 December work was never compiled. Five bug beads exist against it, and `verify` fails on their parent
edges. Two empty root files and 212 untracked images sit in the shared tree.

**Steps.** FW-74.02 compiles and tests all 18 packages at one revision; the five bug beads land; FW-79.07 removes the
parent edges; FW-79.03 asks the owner about the stray files (default: leave them).

**Exit.** `candidate_tests.jsonl` shows every package passing at one revision, and `verify` passes. The `verify` half
was met on 22 December: the parent edges were removed at `cfffb254` (FW-79.07, closed).

### W3. M0 exit at one candidate (FW-74)

**Gap.** Every M0 gate must hold at one revision, receipts last hours, and the refresh time p is unknown.

**Design: a snapshot refresh. Pin one revision, run everything there from an export, and after fixes repeat at a new
pinned revision; freeze only what cannot run from an export** (section 11, A2).
1. **Measure p first.** BD-063.11's next refresh records each gate's wall time, queue wait and outcome. FW-75.01 makes
   that permanent.
2. **Cut p.** Run gates as separate rch jobs (each within RULE 1.1), not one after another (FW-75.05). p then tends to the
   longest gate plus queue wait.
3. **Pin the revision.** `git archive` the candidate r into `$BUILD_SSD` (an export has no `.git` and cannot commit, so
   it is neither a worktree nor a clone) and run every gate there with `FCHEM_GIT_REV` set, together with the other
   inputs `exit_record.py` names (merge-lane log, `tests.json`, `loc.json`, journey receipts). Commits landing meanwhile
   change nothing: every receipt names r, and the exit record (BD-075) counts a gate only when its receipt names the
   candidate.
4. **Check at the candidate, not at HEAD.** `check-gates` computes digests from the tree it runs in, so it runs in the
   export with `--target-rev r --receipt-store DIR`. `activate_gates.py record --apply` and `exit_record.py draft r` run
   in the shared checkout: both need `.git`, and both read r's own files through Git, so later edits there do not
   matter.
5. **On failure, fix and repeat.** Each failing gate gets a bug bead, staffed first. When the fixes land, the next attempt
   pins the newest revision containing them and reruns everything, because the record takes no receipt from another
   revision. FW-79.13 asks the owner whether the record should accept a receipt whose digest matches the candidate, as
   INV-WEDGE-04 allows (default no). If yes, the keeper's green frontier (FW-75.04) can pick a candidate without a
   rerun.
6. **Freeze only what cannot run from an export.** FW-74.01's freeze, the quiet-start table (section 11, A3) and the
   gate order of section 10.2 apply only to a gate that must run from the shared tree.
7. **Commit once.** Receipts stay in the out-of-tree store (`docs/delivery/FW-75/store/` is not a declared input) until an
   attempt passes; then the receipts and the record go into one commit at whatever HEAD is then. INV-WEDGE-04: committing
   a receipt does not stale it, and the record names r.

**Other steps.** Staff BD-027.13, .15, .07 and .08 as they unblock; BD-069.05 re-measures the incremental build;
BD-561.05 (the owner sends three emails); BD-062, BD-068, BD-603, BD-074 and BD-075 in their order.

**Exit.** `check-gates --strict-m0 --target-rev <candidate>` passes in the candidate's export, and `exit_record.py draft`
for it has no stale line.

### W4. Receipts that survive unrelated edits (FW-75, new)

**Gap.** Nobody knows p. Gates run one after another. Package-wide declarations are coarser than the plan's dep-info
rule, and two gates declare the whole tree. No tool tells an agent which receipts a change voids, or which revision is
currently all green.

**Steps, in order of expected effect on the all-green share.**
1. FW-75.01: record each gate's wall time, queue wait and outcome in `activate_gates.py`'s activation record
   (`docs/delivery/records/` is not a declared input, so this can land at any time), and summarise p per refresh.
2. FW-75.05: run the refresh as one rch job per gate, at most k at once (k from FW-79.04's fleet record), writing
   receipts to the out-of-tree store; p becomes the longest gate plus queue wait.
3. FW-75.04: the keeper and green frontier: after each push, compute each receipt's freshness at the new revision by
   digest, rerun voided gates when capacity allows, and publish the newest all-fresh revision.
4. FW-75.06: audit what G-VV-CGR-01 and -02 actually read. If they read less than all of `crates/` and `registries/`,
   propose the narrower declaration as a plan-conformant change (§49.3 rule 2: a gate that reads outside its declared set
   is ineligible for reuse, so a narrower set must be proven by a read trace, never assumed). The traces exist:
   `activate_gates.py run` captures each gate's test reads under strace, and dep-info gives its compile-time reads.
5. FW-75.02: derive each gate's `source:` file set from cargo dep-info, as §49.3 rule 2 says; keep the declared set as
   the outer bound and refuse reuse when dep-info names a file outside it.
6. FW-75.03: a pre-push check that lists the receipts a change will void (FW-74.01's `receipts` mode, made a command).
7. FW-75.08 (closed on 22 December by a peer): a deterministic simulator of refresh policies on the recorded commit
   stream, with invariants checked on every step, and the quiet-start table (section 11, A3 and A4). Since section 11.1
   it serves only a gate that cannot run from an export.

Steps 2 to 6 edit `xtask/` (a declared input of 11 gates) or the registry, so they land between refreshes, never during
one. Step 2 is on the exit path. Steps 3, 4 and 5 make digest reuse cheaper and safer for `check-gates` and for agents'
pre-push checks, but the exit record counts only receipts run at the candidate (section 11.1), so they shorten the exit
only if FW-79.13 rules that digest matches count. Steps 4 and 5 complement each other (section 11.7), so their effect is measured together.
Steps 4 and 5 change what a digest covers. They need an independent review (the §54.16 resource table lists "Code and gate changes that require independent review") and planted tests showing
that every read input still voids its receipt.

**Exit.** p measured; the all-green share over a week, computed by the keeper, at least 0.6 (baseline estimate 0.40 at
p = 4 hours); no gate loses a read input from its digest (planted-input tests).

### W5. M0 exit flow (FW-80, new)

**Gap.** The chain grows by 7 a week and has no estimates.

**What the numbers require.** 37 days remain from 22 December to 28 January. With 71 open beads, arrivals of 4 a day
and closures of 3 a day, the chain empties by 28 January only if closures reach about 6 a day (71 = (μ − 4) × 37 gives
μ ≈ 5.9), or arrivals fall to about 1 a day at today's closure rate (λ = 3 − 71/37 ≈ 1.1). Cutting the chain to the
beads the exit needs lowers both numbers. Counts are not the whole story: BD-027.12 → .13 → .15 → .07 → .08 is strictly
serial, so its own durations set a floor.

**Steps.**
1. FW-80.01: classify each of the 71 open beads as exit-required (cites a §54.2 acceptance row or a G-WEDGE-00 row) or
   not, from its body. Propose moving the others out of the exit path; the owner approves in one batch.
2. FW-80.02: give every exit-required bead a three-point estimate (least, likely, most, in hours) with its basis, and put
   the likely value in `estimated_minutes`. Calibrate estimates against closed beads (section 11, B1): once ready, the
   median bead took 0.9 times its estimate and the 80th percentile 4.0 times.
3. FW-80.03: let `xtask plan schedule` read closed state from the tracker, so it schedules remaining work only, and
   report the probability of finishing by 28 January from calibrated durations (sections 10.4 and 11), with a staffing
   order: ready beads by criticality index divided by calibrated duration.
4. FW-80.04: an intake rule: a new bead under an M0-exit epic states which exit row it serves, or goes elsewhere.

**Exit.** Closures exceed arrivals for two consecutive weeks, and a remaining-work schedule with a finish probability
exists.

### W6. Staged `fchem` ready to move (FW-76)

**Gap.** About 17,000 lines of user-facing logic sit in `examples/`. Output has no Claim Passport, no per-verb schema and
no robot-docs; there is no `fchem journey run`.

**Steps.**
1. FW-76.01 moves annex example logic into libraries. Golden payloads are recorded first and compared byte for byte
   after, so the move cannot change a result.
2. FW-76.02 moves the M0-crate examples after the refresh (they are declared gate inputs).
3. FW-76.03 adds the passport. `authority.admitted` is a type that can only be empty in `annex/`, so a staged verb cannot
   print admitted authority even by mistake.
4. FW-76.04 adds per-verb schemas and an executed robot-docs page generated from the verb registry and §29.6.
5. FW-76.05 adds `fchem journey run`, giving receipts with the same digest as `cargo xtask journey run`.
6. FW-76.07 adds `annex/fchem-cli/scripts/e2e.sh`: every verb's documented invocation, every refusal path a test reaches,
   and the README Try it commands, in a clean `HOME`, with one §56.0 JSON line per step and a summary table. It is the
   test FW-51.09's clean-session check runs.
7. FW-76.08 maps every staged `fchem_*` import to its M1 route. §44.2 row 27 gives `fchem-cli` two fchem dependencies,
   `gym` and `runtime`, but the staged command imports nine M0 crates and three annex crates directly, and FW-76.05
   and FW-78.04 would add `fchem-vv`. Without the map, T4's "mechanical move" is not true.

**Exit.** No `#[path]` include into `examples/`; every verb has a passport, schema and executed example; `e2e.sh` passes.

### W7. Research into the product (FW-77)

**Steps.**
1. FW-77.01 `fchem screen melting`: the frozen neighbour rule, `Estimated`, refusing outside its families. Each answer
   carries an interval whose coverage is stated by family from the rule's own held-out errors (FW-77.04, method notes),
   labelled HYPOTHESIS until scored on structures the rule has not seen.
2. FW-77.02 `fchem decide touch`: the J-A comparisons with tri-state verdicts (`Satisfied`, `Violated`,
   `Indeterminate`) and the inputs that flip them.
3. FW-77.04: the coverage statement for FW-77.01, computed per family, with its assumptions written out, plus an
   interval weighted by chain-length distance whose coverage degrades by a named term rather than failing silently at
   the chain ends (section 11, D1).
4. FW-79.02 asks the owner to cap research at one agent until G-WEDGE-00 (default: no change).

**Exit.** Both verbs match the Python oracles on every recorded case; every melting answer states its interval and the
coverage claim behind it, or refuses.

### W8. Data path and sealed forecasts (FW-78)

**Steps.**
1. BD-561.05: the owner sends the three approved emails.
2. FW-78.01 inventories what each dataset would contain, the model that could forecast each quantity, prior exposure,
   and the decision each quantity informs (if any).
3. FW-78.02 writes forecasts in the §10.1 shape with NULL-0 and NULL-1 companions.
4. FW-78.03 seals them on `main` before any reply; the label is "Estimated, sealed-scored (unwitnessed)" (§27.3).
5. FW-78.04 adds `fchem score` over `fchem_vv::gauntlet::scores`, refusing a rule that is not proper for the
   representation.
6. FW-78.06 ranks the leads by the expected value of their data for the decision it informs (method notes), so
   follow-ups go first where the answer could change a choice. A lead that informs no decision scores zero and says so.
7. FW-78.07: score sequentially as batches arrive, with an anytime-valid comparison against the null arms, so an early
   look at partial data cannot inflate the result (method notes). Across all comparisons, claim a success only through
   e-BH, which controls the false discovery rate under any dependence (section 11, C2).
8. FW-79.09 asks the owner whether follow-ups may ask authors to send file digests before files (§27.3's BlindedArchive
   mode). That strengthens the record's ordering, though it still mints no authority before UA-16. Default: no.
9. FW-78.08: an append-only Merkle log over the sealed forecasts, with tree heads committed to `main` and consistency
   proofs between heads, so a later reader can check that no sealed forecast was changed or dropped (section 11, C1). It
   mints no authority and leaves the label unchanged; ordering against data arrival still waits for UA-16.

**Exit.** The seal predates every logged reply; the scorer refuses improper rules and reports anytime-valid results.

### W9. Steering (FW-79)

**Steps.** FW-79.05 weekly closures, arrivals and ready counts by lane from the bead hierarchy; FW-79.06 a ready-queue
supply check; the reality check repeats weekly until G-WEDGE-00, using FW-79.05's numbers.

### W10. Documentation (BD-074.05, FW-51.09)

README says `fchem-cli` does not exist while Try it builds it, and links the 21 December review. BD-074.05 has the
comment. FW-51.09 runs the first-session commands in a clean shell.

## 5. Order and dates

| Week | Must happen | Depends on |
|---|---|---|
| 22–28 Dec | FW-79.01 and FW-79.09 rulings; FW-74.02 compile and test; five bug beads land; FW-79.07; FW-80.01 classification; FW-78.01–03 sealed (needs no build); FW-75.01 in the runner; FW-76.01, .03, .05, .07 and FW-77.02 start in `annex/` | W1 for anything compiled |
| 29 Dec–4 Jan | BD-027.13 and .15; first refresh with p measured; FW-80.02 estimates and FW-80.03 finish probability; FW-76.04; FW-78.06 lead ranking; FW-78.08 forecast log; FW-79.13 ruling | FW-74.02 green (the log and the ruling need no build) |
| 5–11 Jan | BD-027.07 CI; FW-75.05 parallel refresh into the store; FW-74.04's first snapshot attempt (a dry run); FW-75.04 keeper in shadow; FW-77.04 and FW-77.01 | p known |
| 12–18 Jan | BD-027.08; remaining M0 chain; FW-75.06 and FW-75.02 between refreshes; FW-76.02 after a committed exit bundle or a green frontier | first refresh done |
| 19–28 Jan | G-WEDGE-00 at one candidate; KILL-PORT-02 lifts; FW-51.02 moves `fchem` | T2 |

If T1 has not happened by 2026-12-29, the M0 date is at risk; the reality check of that day says so first.

## 6. What may change during a refresh

With the snapshot refresh (W3, section 11) nothing needs to wait: the run reads a pinned export, and any commit may land
meanwhile. The rest of this section applies only to a gate that must run from the shared tree.

From `registries/gate_inputs.toml`: no gate declares `annex/`. Under `docs/` only five files are declared
(`docs/delivery/BD-555/gate_evidence.json`, `docs/delivery/BD-555/log.jsonl`, `docs/delivery/SINGLE_ISA_BRANCH.md`,
`docs/examples/recipe_foam_balance.toml`, `docs/templates/CONTRACT.md`). Two gates declare all of `crates/` and
`registries/`; 11 declare `xtask/`; 244 declarations point into `data/journeys/`. So W6 and W7 work in `annex/` and new
`docs/delivery/FW-7x/` folders continues during a refresh. FW-76.02, all of W4, and any edit to `crates/`, `xtask/`,
`registries/` or `data/journeys/` waits.

## 7. Risks to this bridge

| Risk | Sign | Response |
|---|---|---|
| No build capacity before January | FW-79.01 unanswered on 29 Dec | The reality check that day reports the M0 date at risk |
| Attempts keep failing | two snapshot attempts in a row with failed gates | a bug bead per failure, staffed first; FW-80.03 forecasts the attempts left |
| A gate cannot run from an export | `record` refuses it, or it reads `.git` | that gate alone runs from the shared tree under FW-74.01's freeze |
| The chain keeps growing | arrivals exceed closures two weeks running | FW-80.04 intake rule; owner moves non-exit beads |
| The bridge adds process instead of product | more W9 beads closed than W6 and W7 beads | stop adding steering beads |
| Sealed forecasts leak | a reply logged before the seal commit | those forecasts are marked `post-access` and excluded |

## 8. What this bridge does not do

It creates no crate, mints no authority, changes no gate's meaning, buys no laboratory time (OPEN-OWN-06), and edits
nothing under `data/journeys/` or `ledger/`.

## 9. Tracker map

| Workstream | Epic | Children |
|---|---|---|
| W2, W3 | FW-74 `fc-bd-001-fw-74-m0-one-candidate-rqvct` | .1 freeze (fallback), .2 compile and test, .3 close-out, .4 snapshot refresh |
| W4 | FW-75 | .1 timing, .2 dep-info, .3 pre-push list, .4 keeper (P2, shadow), .5 parallel refresh, .6 broad-gate audit, .8 simulator (closed), .7 close-out |
| W5 | FW-80 | .1 classify, .2 estimates, .3 remaining-work schedule, .4 intake rule, .5 close-out |
| W6 | FW-76 `fc-bd-001-fw-76-staged-fchem-ready-to-move-library-1blqg` | .1–.5, .7 end-to-end script, .8 dependency routes, .6 close-out |
| W7 | FW-77 `fc-bd-001-fw-77-research-into-the-product-the-neig-iu4mx` | .1, .2, .4 coverage, .3 close-out |
| W8 | FW-78 `fc-bd-001-fw-78-seal-forecasts-for-the-three-reque-px72l` | .1–.4, .6 lead ranking, .7 sequential scoring, .8 forecast log, .5 close-out |
| W1, W2, W3, W9 | FW-79 `fc-bd-001-fw-79-steering-and-capacity-owner-ruling-et617` | .1–.7 (.1 and .7 closed), .9 digest-first ruling, .10 refresh ruling, .11 disk, .12 check on 29 Dec, .13 digest matches in the exit record, .8 close-out |

## 10. Method notes

The math each step relies on, with what it assumes. Each is used only where its assumptions can be checked.

### 10.1 Why the empirical gap distribution, not a Poisson model

Sections 10.1 and 10.2 apply only to a refresh run from the shared tree (section 11.1).


The week's 103 voiding commits over 155.4 hours give a rate of 0.663 an hour. If they arrived as a Poisson process, the
share of time with no voiding commit in the last p hours would be e^(−0.663p): 0.52, 0.27, 0.07 and 0.005 for p = 1, 2,
4 and 8. The measured shares were 0.73, 0.59, 0.40 and 0.21. Commits come in bursts, so quiet windows are nearly six times more
common at p = 4 than a Poisson model says, and 40 times more common at p = 8. The keeper and the window rule therefore use
the measured gap distribution of the last two weeks (a renewal view), recomputed daily, never a fitted rate. Section 11.1
shows the distribution also says when to start: a stretch that has been quiet longer is likelier to stay quiet.

### 10.2 Ordering gates during a freeze

While frozen, an input f costs peers its edit rate r_f (voiding commits a week that touch f) for every hour it stays
reserved. It is released when the last gate declaring it finishes. Treat each input as a zero-length job with weight
r_f that must follow every gate declaring it, and each gate as a job of length p_g and weight 0. Minimising the total
reserved cost is then 1|prec|Σ w_j C_j: weighted completion time under precedence, on one runner. It is NP-hard in
general. Sidney decomposition with Smith's ratio rule gives a 2-approximation (Chekuri and Motwani 1999; Margot,
Queyranne and Wang 2003). With 34 gates the greedy form is enough: repeatedly run the set of remaining gates whose
completion releases the most edit rate per hour of run time. With k parallel runners, list-schedule the same order.
r_f comes from `git log` over the last two weeks; p_g from FW-75.01. `xtask plan schedule --exact` handles up to 10
operations and can check the greedy order on the smallest freezes.

### 10.3 Dep-info as a verifying trace

In the terms of *Build Systems à la Carte* (Mokhov, Mitchell and Peyton Jones, 2018), a reusable receipt is a verifying
trace: it records the hashes of the inputs a gate read, and reuse is sound when every read input is recorded and
unchanged. Cargo's dep-info lists the files `rustc` read at compile time, including `include_str!` targets. It does not
list files a test opens at run time. So FW-75.02 narrows only `source:` entries; `fixture:`, `obligation:`, `policy:` and
data entries stay as declared; and a gate whose dep-info names a file outside its declared set is refused reuse, as
§49.3 rule 2 requires. Early cutoff on compiled artefact hashes is not used: builds are not bit-reproducible across
workers, so it would rarely fire. Run-time reads are already captured: `activate_gates.py run` traces each gate's tests
under strace, and `record` refuses a gate that read outside its declared entry. Dep-info plus that trace is the full
read set, and only the full read set may narrow a declaration.

### 10.4 Finish probability for the M0 chain

Each exit-required bead gets a three-point estimate (a, m, b). Sample durations from the PERT distribution
(mean (a + 4m + b)/6), and, as the primary result since v7, from m times a ratio resampled from closed beads'
ready-to-close times (section 11, B1); list-schedule the dependency graph on the observed number of agents, and repeat 10,000 times with a
fixed seed. Report the probability of finishing by 2027-01-28, the median finish, and each bead's criticality index (the
share of samples in which it lies on the longest path). The beads with the highest index get staffed first. Little's law
(open count = arrival rate × time in system) checks the result against the observed flow: if the simulated finish
needs a closure rate far above the measured 3 a day, the estimates are wrong, not the law.

**Result, 22 December** (`docs/delivery/FW-80/FORECAST_2026-12-22.md`, `planning/tools/m0_finish.py`, seed 8003). The
calibration has 49 closed beads: median ratio 0.75, conformal factor 2.83 at α = 0.2, Kaplan–Meier 80th percentile
4.15 with open beads censored. Owner rulings are left out, because their time is the owner's reply. The blind check put
7 of 10 inside the 80% bound, but only two of the five beads that carried their own work. The graph of 95 rows (the
outstanding code, a retry row for failed candidate attempts at pass probability 0.5, the pin, seven shared runs, the
beads) finishes by 2027-01-28 in every run, with a median of 27 December, and an owner action (BD-561.05, FW-79.10) on
the critical sequence in about six runs in ten. Little's law disagrees: 45 arrivals and 48 closures in 14 days drain
the 71 open beads in 331 days at the net rate. Here the estimates are not what is wrong; the graph leaves out arrivals,
failures beyond the retry row, and runs that cannot start. On 22 December the rch queue put a new test job about 14
hours from its start, and `sbh check` still failed at 5.98% free against 8.06%. So the date depends on one candidate
passing, on arrivals stopping (FW-80.04) and on the two owner actions, more than on agent hours.

### 10.5 Coverage for the neighbour melting screen

The rule's `compare` mode withholds the target before choosing references, so its recorded errors are held-out
errors. Two results give a radius from such errors:

- **Split conformal.** For n absolute errors on a calibration set the model never saw, the ⌈(n + 1)(1 − α)⌉-th smallest
  error is a radius with marginal coverage of at least 1 − α, if the errors are exchangeable.
- **Jackknife+** (Barber, Candès, Ramdas and Tibshirani, 2021). With leave-one-out predictions, where every fitted part
  of the model is refitted without the target, coverage is at least 1 − 2α under exchangeability.

The neighbour rule's two polar constants were fitted on the same panel it is scored on (`NEIGHBOUR.md`: "the two
constants are empirical for the polar series"). So split conformal does not apply directly. FW-77.04 recomputes each
held-out prediction with the constants refitted without the target and states the 1 − 2α jackknife+ bound. It also
reports the split-conformal radius for comparison, labelled as lacking its guarantee.

Calibrate each family separately (Mondrian conformal), because acids and alcohols (MAE 1.45 K, 18 of 20 within 3 K)
and alkanes (MAE 0.78 K and 0.63 K, 11 of 11) have different error scales. With n = 20 and α = 0.1 the quantile is the
19th smallest of 20 errors. With the 11 alkanes, α = 0.1 uses the largest error and α = 0.05 is impossible
(⌈12 × 0.95⌉ = 12 > 11), so the verb refuses that alkane interval.

Exchangeability is doubtful. The two largest acid misses sit at the ends of the chain-length range (C6, 5.03 K; C22,
4.88 K; `docs/lab-notebook/NEGATIVE_RESULTS.toml`), and every panel is already exposed. The statement is therefore
labelled HYPOTHESIS until the rule is scored on structures it has not seen. The rule's existing stress interval covers only input perturbation and omits model error;
the conformal radius is what adds model error. The pinned `fs-eproc` (FD-08 in `franken-stack.lock`) has a
`MondrianConformal` type in its `hardening` module; FW-77.04 uses it if the pin admits use from `annex/`, and otherwise
implements the quantile rule in `annex/` and checks it against `fs-eproc` on the same errors.

### 10.6 Which author to chase first

For a decision d with utility U(d, θ), a prior π(θ) from today's `Estimated` inputs, and a dataset y with likelihood
p(y | θ), the expected value of sample information is EVSI = E_y[max_d E(U(d, θ) | y)] − max_d E(U(d, θ)). It is bounded
above by the expected value of perfect information, EVPI = E_θ[max_d U(d, θ)] − max_d E(U(d, θ)), which is cheap to
compute first: a lead with EVPI near zero cannot change the decision and drops out. Compute both by Monte Carlo, with
FW-77.02's verb as U for J-A. Serrano 2021 and Vevere 2025 would send DSC curves and conductivity data, which bear on
J-A's flipping inputs (melting point and fusion heat). Palle 2023 would send DMA sweeps and sol-fraction replicates, which
bear on J-B's network predictions, a different decision. So leads are ranked within the decision they inform, never
across decisions with different utilities.

### 10.7 Scoring as data trickles in

Replies may arrive in batches over weeks. Looking at partial data and stopping when the score looks good inflates a
fixed-sample test. For each observation, let d_i be the null arm's score minus the model's (positive when the model does
better). A test supermartingale built on the d_i, such as `fs_eproc::PairwiseRace` over its `BettingEProcess` (FD-08), has, by Ville's inequality, P(sup_t E_t ≥ 1/α) ≤ α under the hypothesis that the model is no better than the null.
`fchem score` reports E_t after every batch, and a result only once E_t passes 1/α. It never reports a p-value from a
test that assumed a fixed sample size. The label stays "Estimated, sealed-scored (unwitnessed)".

## 11. Alien-artifact layer

Ambition round 4. It applies the `alien-graveyard` corpus (`/Users/jemanuel/projects/alien_cs_graveyard/alien_cs_graveyard.md`,
231 sections) and the `alien-artifact-coding` method router to the bridge's measured failure signatures. Every
candidate had to match a measured symptom, compile to a concrete artifact (a table, ledger, automaton, monitor or
certificate) and name its fallback. Candidates that did not are listed under 11.7 with the reason. The round followed
the router's loop to the end: after the first draft, re-diagnosis against the code (11.1, first finding) overturned
two of its own proposals, and they are recorded under 11.7.

None of this is on the product path. It adds three beads and revises sixteen, all in W3, W4, W5, W7, W8 and W9, so it
competes with W6 and W7 for agents, and the risk "the bridge adds process instead of product" (section 7) applies to
it. The S-tier items earn their place because each removes a measured cause of delay to G-WEDGE-00; the B-tier items
wait until the beads they extend are already being worked.

### 11.1 New measurements behind this round

**A refresh run at a pinned revision cannot go stale, and the exit record counts nothing else.** Three pieces of code,
read on 22 December, settle what "fresh at one candidate" means in practice:
- `docs/delivery/records/activate_gates.py` runs the gates with `FCHEM_GIT_REV` set, and its `record` step checks every
  declared file against an export of that revision, byte for byte. A receipt therefore names one revision.
- `docs/delivery/BD-075/exit_record.py` (landed at `6e6a1f25`) counts a gate only when its record's revision equals the
  candidate; anything else is printed as "stale" and leaves the line Pending. A receipt whose digest still matches,
  which INV-WEDGE-04 would count as fresh, does not count in the record.
- `xtask/src/check_gates/exec_inputs.rs` (`verify_reusable_receipt`) computes the live digests from the tree it runs
  in, not from `--target-rev`. Checking an older candidate means running `check-gates` in that candidate's tree.

So commits that land while a refresh runs cannot void it, provided it runs from a `git archive` export of a pinned
revision (FW-75.05's driver already does) and is checked there. Quiet windows and a freeze are not needed for validity.
FW-75.08's simulator, built and closed the same day by a peer, points the same way with synthetic 20-minute gates:
waiting for quiet was the worst of its five policies (89.8% all-green within 24 hours, median 5.76 hours), and starting
at once won. What can still delay the exit is a gate that fails at the pinned revision: it needs a fix, and then every gate reruns at
the new revision, because the record takes no receipt from another revision. The cost of the exit is therefore the
number of failed attempts times (p plus the fix time), and the levers are p, early detection of failures, and the fix
loop. The quiet-window measurements below stay true; they matter only for a refresh that must run from the shared tree,
and for the keeper if FW-79.13 lets the exit record accept digest matches.

**A quiet period predicts its own length.** Over 8–22 December, 533 commits reached `origin/main`, and 204 of them voided
some receipt under today's `registries/gate_inputs.toml`. The chance that a quiet stretch already e hours old lasts p
hours more rises with e. For p = 2 hours: 0.17 when started right after a voiding commit (n = 203 gaps), 0.40 after 30
minutes of quiet (n = 77), 0.53 after 1 hour (n = 51) and 0.68 after 2 hours (n = 34). For p = 4 hours: 0.11, 0.25,
0.29 and 0.41. The hazard falls with age, as bursty arrivals produce.

**Estimates are right at the median and wrong in the tail.** 41 closed beads carry an estimate. Measured from when a
bead became ready (the later of its creation and the close of its last `blocks` dependency) to its close, the ratio of
actual to estimated time had a median of 0.9, and 54% finished within their estimate; but the 80th percentile was 4.0.
Measured from creation instead, the median was 7 and the 80th percentile 16, because that span includes waiting on
dependencies, which the schedule of section 10.4 models separately. So the simulation must use ready-to-close ratios,
or it counts waiting twice; and a forecast from point estimates alone misses the tail that sets the date.

### 11.2 Scored candidates

EV is (impact × confidence × reuse) / (effort × adoption friction), each scored 1–5 by judgement; the graveyard gate is
EV ≥ 2.0. Relevance weighs symptom fit 0.35, architecture fit 0.25, proof readiness 0.20 and operability 0.20, each 0–5.
Tiers: S ship-blocking, A next, B backlog.

| # | Candidate | Graveyard source | Symptom | I·C·R / E·F | EV | Rel. | Tier | Lands in |
|---|---|---|---|---|---:|---:|---|---|
| A2 | Snapshot refresh: pin one revision, run every gate and exit input there from an export, check there; after fixes, repeat at a new pinned revision | §8.16 (snapshot isolation: readers never block writers) | a freeze blocks peers; carried receipts count as stale | 5·5·3 / 1·1 | 75 | 5.0 | S | FW-74.04, FW-75.05 |
| B1 | Conformal calibration of bead durations (estimate → bound) | §12.1 conformal prediction | no credible M0 date | 4·4·4 / 1·1 | 64 | 5.0 | S | FW-80.02, FW-80.03 |
| C2 | e-BH across all forecast-versus-null comparisons | §0.18 anytime-valid recipes | many comparisons, one false success | 4·3·3 / 1·1 | 36 | 4.65 | A | FW-78.07 |
| B2 | Staffing order by criticality ÷ calibrated duration | Smith's ratio rule (1956); weighted shortest job first (Reinertsen 2009) | agents take beads by priority only | 4·3·3 / 2·1 | 18 | 4.25 | A | FW-80.03 |
| D1 | Conformal prediction beyond exchangeability, weighted by chain-length distance | §12.1 | coverage claim breaks at chain ends | 4·3·2 / 2·1 | 12 | 4.0 | A | FW-77.04 |
| C1 | Append-only Merkle log of sealed forecasts with consistency proofs (RFC 6962/9162 tree) | §11.17 CT-style private logs; §11.13 authenticated data structures | a seal proves content, not that nothing was later rewritten | 4·4·2 / 2·2 | 8 | 3.65 | A | FW-78.08 (new) |
| A3 | Quiet-start rule from the conditional survival of quiet periods | §0.14; renewal theory | a shared-tree refresh voided mid-run | 2·4·2 / 1·1 | 16 | 3.95 | B | FW-75.08 |
| A1 | Bitemporal receipt-validity ledger; green frontier maintained per commit | §8.11 bitemporal facts; §8.15 incremental view maintenance; §6.1 self-adjusting computation | no one knows which revision is all-green by digest | 2·4·4 / 3·1 | 10.7 | 3.3 | B | FW-75.04 |
| A4 | Deterministic trace-driven simulator of shared-tree refresh policies, invariants checked every step | §6.20 deterministic simulation testing; §3.10 hindsight logging | choosing a shared-tree policy costs rch time | 2·4·2 / 2·1 | 8 | 3.75 | B | FW-75.08 (new) |
| B3 | Anytime-valid alarm on the chain's net flow | §0.14, §0.18 | allocation drift seen only at reality checks | 3·3·3 / 4·1 | 6.8 | 3.65 | B | FW-79.05 |
| A5 | One Merkle root over the receipt store, with an inclusion proof per gate | §11.13 | the exit bundle is 34 loose files | 3·4·1 / 2·1 | 6 | 3.65 | B | FW-75.05 |

Ecosystem scan: every artifact is a Python script under `docs/delivery/` or `planning/tools/`, beside
`activate_gates.py`, or a call into the pinned `fs-eproc` (C2, D1). `hashlib` covers the Merkle trees. No new crate or
dependency is proposed.

### 11.3 Compiled artifacts

**A2, the snapshot refresh** (FW-75.05's `refresh.py` and FW-74.04). One attempt:
1. Pick a revision r on `origin/main` (by default the newest).
2. `git archive r` into `$BUILD_SSD/fchem-candidate-<r>/`. An export has no `.git` and cannot commit, so it is neither a
   worktree nor a clone.
3. From the export, run every gate as its own rch job with `FCHEM_GIT_REV=r` (FW-75.05), and produce the other inputs
   `exit_record.py` names at r (the merge-lane log, `tests.json`, `loc.json`, journey receipts).
4. Run `check-gates --strict-m0 --target-rev r --receipt-store DIR` in the export (it digests the tree it runs in). If
   it passes, run `activate_gates.py record --apply` and `exit_record.py draft r` in the shared checkout; both need
   `.git` and read r's own files through Git.
5. If anything fails, file one bug bead per failure. When the fixes land, the next attempt pins the newest revision
   containing them and reruns everything.
6. When an attempt passes, commit the receipts and the record once, at whatever HEAD then is. INV-WEDGE-04 says
   committing a receipt does not stale it, and the record names r.

Nobody waits and nothing is reserved. Each attempt also records every gate's outcome, so the per-gate failure rate f_g
at a fresh revision is measured from the second attempt on. The freeze (FW-74.01) stays only for a gate that cannot run
from an export.

**B1, calibrated durations** (`docs/delivery/FW-80/calibration.toml`). For each closed bead with an estimate, the ratio of
its ready-to-close time to its estimate. A bound at level 1 − α for a new bead is its estimate times the
⌈(n + 1)(1 − α)⌉-th smallest ratio. With the 41 beads available today and α = 0.2, that is the 34th smallest ratio, 4.2.
Ratios are computed per kind of bead (Mondrian) once each kind has at least 20. The simulation of section 10.4 draws
each bead's duration as its likely estimate times a ratio resampled from the calibration set, not from a PERT curve
around the three-point estimate alone. The ready time comes from the tracker export (creation time and the close times
of `blocks` dependencies); the export records no claim time, so time between ready and claimed stays inside the ratio.
Closed beads are biased towards quick ones, because the slow ones are still open. So FW-80.02 also fits a Kaplan–Meier
curve to the ratios with every open, ready, estimated bead entered as censored at its current age, and reports both. The
closed-only bound is labelled a lower estimate of the tail.

**B2, the staffing order** (FW-80.03 output). Ready exit-required beads sorted by criticality index ÷ calibrated median
duration. The criticality index is the share of simulated runs in which the bead lies on the longest path. The
snapshot loop's failed gates enter it as beads like any other.

**C2, the discovery rule.** With m comparisons (each forecast against NULL-0 and NULL-1) and e-values E_1…E_m, e-BH rejects
the k largest, where k is the largest index such that E_(k) ≥ m/(αk). It controls the false discovery rate at α under any
dependence between comparisons (Wang and Ramdas, 2022). `fs_eproc::e_benjamini_hochberg` implements it. Discoveries are
claimed at a stopping time fixed in the scoring state; an e-process stopped there is still an e-value (optional
stopping), so e-BH applies.

**D1, the weighted interval.** For a target of chain length n*, weight each calibration error by
w_i = exp(−|n_i − n*|/τ), with τ fixed before seeing any target. Coverage is then at least
1 − α − Σ_i w̃_i · d_TV(Z, Z^(i)) (Barber, Candès, Ramdas and Tibshirani, 2023). The theorem needs weights fixed in
advance; chain lengths are a chosen design, not a sample, so weights that depend only on n_i and n* qualify. Under
exchangeability the second term is zero and the usual guarantee returns; when errors drift with chain length, as the C6
and C22 misses suggest, coverage degrades by that term instead of failing silently. The term cannot be measured, so the
verb names it rather than printing a number for it. When the normalised weight on the target itself exceeds α, the
weighted quantile is infinite and the verb refuses. The verb reports both intervals, the weight profile and the
effective sample size (Σw)²/Σw².

**C1, the forecast log** (`docs/delivery/FW-78/log/`). Each sealed forecast body is a leaf. The tree hash follows RFC 6962
(SHA-256, with distinct leaf and node prefixes). A tree head (size, root) is committed to `main` after each append.
`log.py prove-inclusion` and `log.py prove-consistency m n` produce the two proofs, and `log.py verify` checks them. A
consistency proof between two committed heads shows that the later tree extends the earlier one, so no sealed forecast
was changed or removed. The log proves internal ordering and integrity only. Ordering against data arrival still needs
an external witness, which is UA-16's open question. The log is designed so that a witness can cosign tree heads later
without changing past entries. It mints no authority and does not change the label "Estimated, sealed-scored
(unwitnessed)".

**A3, the quiet-start table** (`docs/delivery/FW-75/start_rule.toml`, written by FW-75.08). For each p in a grid, the
smallest quiet age e such that Ŝ(e + p)/Ŝ(e) ≥ θ, where Ŝ is the empirical survival of voiding-commit gaps over the last
14 days and θ = 0.6. Each row stores n and the Wilson 90% lower bound; a row with n < 20 is marked `insufficient`, and
the rule falls back to "start after 2 hours of quiet". Used only for a refresh that runs from the shared tree.

**A1, the validity ledger** (`docs/delivery/FW-75/validity.jsonl`). One append-only row per receipt: gate, digest,
`valid_from` (the run revision), `valid_to` (the first later revision that changed a declared input, or open), and
`recorded_at`. A new commit closes only the intervals of gates whose declared paths it touched, so the cost per commit
is proportional to changed paths times gates declaring them. The green frontier is the newest revision inside every
gate's open interval. It serves `check-gates` reuse and the pre-push list (FW-75.03); the exit record ignores it unless
FW-79.13 rules otherwise.

**A4, the simulator** (`docs/delivery/FW-75/simulate.py`, FW-75.08). Replays the recorded commit stream against the
registry under the shared-tree policies (start at once, quiet-start, freeze), checks four invariants on every step (no
candidate declared all-green with a voided receipt; no validity interval extending past a commit on a declared input; no
freeze holding an input no unrefreshed gate declares; at most k jobs at once), and writes the quiet-start table.

**A5 and B3** are small additions to existing beads: a Merkle root over the store with per-gate inclusion proofs; and
an e-detector over daily net flow, alarming when the evidence that arrivals exceed closures passes 1/α.

### 11.4 Galaxy-brain cards

**Card A2: a photograph, not a lock.**
Equation: gate g counts for candidate r iff its record names r, the honest arm passes and the planted arm is caught. If
gate g fails at a fresh revision with probability f_g, an attempt passes with probability Π_g (1 − f_g), and the
expected number of attempts is its reciprocal.
Values: f_g is not yet measured (0 of 26 receipts were valid at `6de94b56`). With 34 gates failing 2% of the time each,
0.98^34 ≈ 0.50, so about 2 attempts; at 5% each, 0.95^34 ≈ 0.17, about 6 attempts. One broken crate tends to fail many
gates together, and correlated failures make a clean attempt likelier than the product says, so these are pessimistic.
Intuition: a photograph cannot be spoiled by what happens after it is taken; the only question is whether everything
in it was ready.
Assumptions: every gate can run from an export; the record's exact-revision rule stands.
What changes the decision: FW-79.13 accepting digest matches (then carrying receipts forward and the keeper matter); a
gate that reads something an export lacks.

**Card B1: what an estimate is worth.**
Equation: bound(b) = est(b) × q̂, q̂ = the ⌈(n + 1)(1 − α)⌉-th smallest ratio.
Values: n = 41, α = 0.2: q̂ = 4.2 (the 34th smallest ratio); median ratio 0.9.
Intuition: once ready, half the beads finish within their estimate, and one in five takes more than four times as long.
On a serial chain such as BD-027.12 → .13 → .15 → .07 → .08 the slow ones decide the date.
Assumptions: closed beads stand for open ones. They do not quite, since the slow ones are still open, so the
Kaplan–Meier curve with open beads censored is reported beside the closed-only bound. Ready time is computed correctly
from `blocks` edges.
What changes the decision: FW-80.02's blind check on ten recent beads; per-kind ratios once a kind has 20.

**Card C2: many comparisons.**
Equation: reject the top k with E_(k) ≥ m/(αk).
Values: m = 12 comparisons at α = 0.1: the strongest alone needs E ≥ 120; the top two need E ≥ 60 each.
Intuition: scoring many forecasts makes one lucky success likely; e-BH charges for every comparison made.
Assumptions: none on dependence; discoveries claimed at a stopping time fixed in advance.
What changes the decision: the number of comparisons fixed in FW-78.02, which sets m before any data.

**Card D1: chain ends.**
Equation: coverage ≥ 1 − α − Σ_i w̃_i d_TV(Z, Z^(i)), w_i = exp(−|n_i − n*|/τ).
Values: the two largest acid misses are at C6 (5.03 K) and C22 (4.88 K), the ends of the range.
Intuition: judge a prediction mostly by how the rule did on nearby chain lengths.
Assumptions: τ is fixed before any target is seen; the bound's second term is named, not assumed zero.
What changes the decision: new unexposed structures at the chain ends.

**Card A3: when to start a shared-tree refresh.**
Equation: start at quiet age e* = min{e : Ŝ(e + p)/Ŝ(e) ≥ θ}.
Values (if p = 2 h, θ = 0.6): Ŝ ratio 0.17 at e = 0, 0.53 at 1 h, 0.68 at 2 h, so e* = 2 h. Expected attempts to an
undisturbed refresh fall from about 1/0.17 ≈ 5.9 to 1/0.68 ≈ 1.5, at the price of first waiting for two quiet hours,
which the trace offered 34 times in 14 days.
Intuition: right after a commit, more commits usually follow; a tree quiet for two hours tends to stay quiet.
Assumptions: the last 14 days' gaps hold for the next refresh; n = 34 at e = 2 h.
What changes the decision: a snapshot refresh makes it unnecessary (card A2).

### 11.5 Proof obligations and fallbacks

| Artifact | Obligation | Fallback trigger | Conservative mode |
|---|---|---|---|
| A2 | Every gate record and every exit input names r; `exit_record.py draft r` shows no "stale" line; the export has no `.git` | a gate cannot run from an export | FW-74.01's freeze for that gate only, run from the shared tree |
| B1 | The quantile index follows the stated formula; per-kind split only with at least 20 beads | fewer than 20 calibration beads | the pooled ratio, labelled as such |
| C1 | Inclusion and consistency proofs verify for every committed head; leaves never change | a proof fails | stop appending; report; the plain `SEAL.toml` digest list stands |
| C2 | m and the stopping rule are fixed before any data; e-values are valid under the null | m changes after data | report per-comparison E only, no discoveries |
| D1 | τ and the weight form are fixed and recorded before any target | — | the unweighted Mondrian interval |
| A3 | Table recomputation is deterministic from the git trace; every row stores n and its lower bound | n < 20 for a row | start after 2 hours of quiet |
| A1 | A digest change on a declared path always closes the interval (planted-input tests) | the ledger and `check-gates --dump-exec-inputs` disagree | trust `check-gates`; rebuild the ledger |
| A4 | Same seed and trace give byte-identical output; the four invariants hold on every step | an invariant fails | the policy under test is not used |

Budgets: an attempt runs at most k gate jobs at once, each within RULE 1.1, and at most one attempt a day until
FW-75.01's p shows more fit; on exhaustion it stops and reports the failures. The simulator caps its own run at 10
minutes and 4 GiB.

Composition. Under the snapshot refresh one driver launches gates. The keeper (A1) records and launches nothing while an
attempt runs; A3 and A4 apply only to the shared-tree fallback, so no two controllers act on the same run.

Rollout: the first snapshot attempt is a dry run on the HEAD of the day: everything at one pinned revision, the record
drafted, nothing committed. The keeper runs in shadow (compute and report, launch nothing) until FW-79.13 is answered.

### 11.6 Recommendation contracts for the two S-tier items

| Field | A2 snapshot refresh | B1 calibrated durations |
|---|---|---|
| Change | Pin r; export it; run every gate and exit input at r; check and draft the record there; after fixes, repeat at a new pinned revision | Duration = likely estimate × a resampled ready-to-close ratio; 80% bound = estimate × 4.2 today |
| Evidence | `exit_record.py` counts a gate only when its record names the candidate; `activate_gates.py` binds receipts to `FCHEM_GIT_REV`; `check-gates` digests the tree it runs in (11.1) | Section 11.1: median ratio 0.9, 80th percentile 4.0, n = 41 |
| Graveyard sections | §8.16; snapshot isolation (Berenson et al., 1995) | §12.1 |
| EV, tier | 75, S | 64, S |
| Adoption wedge | A dry-run attempt on the HEAD of the day, nothing committed | Printed beside the PERT result for one week, then replaces it |
| Budget, on exhaustion | k jobs at once, each within RULE 1.1; one attempt a day; then stop and report the failures | 10,000 runs, fixed seed, under 5 minutes; else stop and report |
| Expected-loss model | States: every gate passes at r, or some fail. An attempt costs p rch hours; a failure adds its fix time and another attempt. A freeze costs peer hours and prevents no failure, so it is never cheaper when an export works | States: finish by 28 January or not. Actions: staff the chain as is; move agents from research (FW-79.02); ask the owner to cut exit scope (FW-80.01). The forecast exists to make that choice early |
| Fallback trigger | A gate that cannot run from an export | A kind with fewer than 20 calibration beads: pooled ratio, labelled |
| Behaviour preserved | No gate, receipt format or record rule changes; the record's own checks decide | New report; the PERT result is kept for comparison |
| Before → after target | One attempt whose `exit_record.py draft r` has no "stale" line | The 80% bound covers at least 7 of 10 blind beads (FW-80.02) |
| Primary risk, countermeasure | A gate reads outside the export (such as `.git`): `record` refuses reads outside the declared entry, and that gate alone takes the freeze fallback | Closed beads are the quick ones (long ones are still open): Kaplan–Meier over ratios with open ready beads censored at their age |
| Repro pack | The pinned revision, the store, `refresh.json`, the record draft | Tracker export revision, seed, script |
| Paper status | Textbook (snapshot isolation); the code facts are read, not assumed | Standard split conformal |
| Interference test | None needed: one driver launches gates; the keeper only records | None; offline |
| Demo link | None; not user-facing | None |
| Rollback | FW-74.01's freeze from the shared tree | PERT-only forecast, labelled optimistic |
| Baseline comparator | A shared-tree refresh with a quiet window or a freeze | Section 10.4's PERT on raw estimates |

### 11.7 Rejected, with reasons

- **Optimistic certification with carried receipts (A2 as first drafted).** Run, then at the end rerun only gates whose
  digest moved and carry the rest forward. A carried receipt keeps its old revision, and `exit_record.py` prints it as
  "stale"; the snapshot refresh needs no carrying at all. If FW-79.13 rules that digest matches count, revisit it.
- **A quiet-start rule and a policy simulator on the exit path (A3 and A4 as first drafted, S and A tier).** Both
  assumed commits during a run could void it. Run from a pinned export, they cannot. Both are kept at tier B for a
  refresh that must run from the shared tree.
- **Greedy maximum-coverage order for narrowing declarations.** The greedy rule's (1 − 1/e) guarantee needs a
  submodular gain. The measured gain is the opposite: narrowing sources alone removed 5 union-voiding commits, dropping the
  CGR whole-tree declarations alone removed 8, and both together removed 35 (section 2). The two levers complement each
  other, so W4 evaluates FW-75.02 and FW-75.06 together rather than ranking them separately.
- **Dominator trees for the M0 chain.** In a dependency graph every transitive dependency must close (AND semantics), so
  dominators add nothing beyond the critical path and criticality indices.
- **Sheaf or topos framing of receipt consistency.** The global section is exactly the intersection of validity intervals
  that A1 computes; the framing adds no artifact.
- **Contextual bandits for choosing k or the start time.** Too few refreshes to learn from.
- **Adaptive submodular sequencing of author follow-ups.** Three leads; the EVPI and EVSI ranking (FW-78.06) already
  decides.
- **Sliced digests of `fchem-claims.json`.** Measured in section 2: at most 5 of 103 voiding commits.

## Revisions

- **v1:** workstreams W1–W8 from the reality check; first 26 beads (FW-76 to FW-79).
- **v2 (ambition round 1):** measured baseline (receipt life, what voids receipts, quiet windows, chain flow); dated
  targets T1–T8; goal coverage table; W3 rewritten to refresh in a quiet window with the freeze as fallback; new W4
  (receipt durability, FW-75) and W5 (M0 exit flow, FW-80); week-by-week order; risks; non-goals.
- **v3 (ambition round 2):** union-of-inputs analysis (precision alone moves windows little; p is the lever); claim-row
  slicing measured and dropped; W3 restructured around parallel refresh, an out-of-tree receipt store (INV-WEDGE-04,
  `--receipt-store`) and a green frontier; W4 reordered by expected effect, with the broad-gate audit; W5 given the flow
  rates the date requires; W6 gains an end-to-end script; W7 gains a coverage statement; W8 gains lead ranking,
  sequential scoring and a digest-first ruling.
- **v4 (ambition round 3):** section 10 method notes: empirical gaps against a Poisson model (windows 5.7 times more
  common at p = 4); freeze order as 1|prec|Σ w_j C_j with Sidney decomposition; dep-info plus strace as a verifying
  trace; PERT Monte Carlo finish probability with criticality indices; Mondrian jackknife+ coverage with refitted
  constants; EVPI then EVSI to rank leads within a decision; anytime-valid scoring with Ville's inequality. Two
  citations corrected against source (`fs-eproc` API; the chain-end misses).
- **v5 (bead refinement round 1):** W1 status after the FW-79.01 ruling (Clippy and possibly the refresh not covered;
  FW-79.10); W2's `verify` half met; W6 gains FW-76.08 after finding that §44.2 row 27 allows `fchem-cli` only `gym`
  and `runtime`; FW-75 and FW-76 bodies carry the ruling scope.
- **v6 (bead refinement rounds 2 and 3):** coverage from plan items back to beads found three without one: FW-79.11
  (disk, so Clippy and the refresh can run), FW-79.12 (the 29 December check, deferred to that date) and the freeze
  order (now in FW-74.04, which became P0); estimates set on 38 open beads; the binary constraint written into FW-76.01,
  FW-76.02 and FW-78.02; FW-76.02 lands between refreshes rather than waiting for a freeze that may never happen.
- **v7 (ambition round 4, with the `alien-graveyard` corpus and the `alien-artifact-coding` router):** section 11.
  Three new measurements. The exit record counts a gate only when its receipt names the candidate, and receipts name the
  revision they ran at, so a refresh run from a pinned export cannot be voided by later commits: W3 becomes a snapshot
  refresh, and the quiet window and the freeze become fallbacks for gates that cannot run from an export. A quiet
  stretch's chance of lasting rises with its age (0.17 to 0.68 for a 2-hour refresh), which now matters only for that
  fallback. Bead estimates are right at the median but 4 times too low at the 80th percentile once a bead is ready.
  Eleven candidates kept after scoring by EV and relevance: the snapshot refresh (FW-74.04, FW-75.05) and calibrated
  durations with a staffing order (FW-80.02, .03) at tier S; e-BH across forecast comparisons (FW-78.07), a
  chain-length-weighted interval (FW-77.04) and a Merkle forecast log (FW-78.08, new) at tier A; a quiet-start table and
  shared-tree simulator (FW-75.08, new, built and closed the same day by a peer), a validity ledger (FW-75.04, now P2), a store root (FW-75.05) and a net-flow
  alarm (FW-79.05) at tier B. FW-79.13 (new) asks whether the record should accept digest matches. Rejected, with
  reasons: optimistic certification with carried receipts, and the quiet-start rule and simulator on the exit path
  (both first drafts of this round, overturned by reading the exit record's code); greedy narrowing order (the measured
  gain is supermodular, 5 + 8 apart, 35 together); dominators, sheaves, bandits and adaptive sequencing. Wrong property
  tests caught in FW-80.03: list schedules are not monotone in the agent count (Graham's anomalies), so the test now
  checks Graham's bound instead. The v5 and v6 entries now appear in order.
- **v8 (first results, 22 December):** FW-80.02 and FW-80.03 done; section 10.4 records the calibration, the blind check
  and the forecast, and why the graph and Little's law disagree.
