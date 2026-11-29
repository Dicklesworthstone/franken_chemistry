# R7 review: cc_8 (K-ENG audit, and Parts VI and IX, §41–§47, §54 and `planning/tools/` against the real code)

Reviewer cc_8, 2026-11-28, under `planning/brenner/intake/MO-07-plan-review-R7.md`.

**Plan under review.** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, 16,904 lines, v0.8, commit `daa9f03`.
`cmp` against `planning/reviews/snapshots/PLAN_R6X.md` shows the two files are byte-identical, so the line numbers
below hold for either.

**Scope.**
- **Job 1** audits the K-ENG partition (integrated by Codex): R07 and E01–E20.
- **Job 2** is a fresh review of Parts VI and IX, §41–§47, §54 and `planning/tools/`. I checked it against FrankenSim,
  asupersync, frankenscipy, frankensqlite, DSR and rch at the cited revisions, read-only with `git show`. I walked
  §56 from commit 1 under the default hosts, with no qualified runner (OPEN-SUB-100 and OPEN-SUB-170). I also wrote
  36 plan mutations and checked each against `planning/tools/check_beads_dag.py`.

Temporary files are under `$TMPDIR/cc_8/`. That directory holds the mutation harness `mutate.py`, the mutant plans in
`mut/` and a patched copy of the checker in `fixtool/`. I deleted nothing and edited no repository.

---

## 1. Verdict and steady-state call

**NOT STEADY.** There are three High findings, all in text that R6X added.

**R7-cc_8-01 (E02, the default-host walk).** Under the default hosts the walk from commit 1 stops at BD-005.
- E02 makes every substantial build `Unavailable` until one of two things exists: a qualified build boundary, or "an
  explicit written owner exception".
- The boundary needs a delegated cgroup v2 subtree on the rch workers. That is [U] and not qualified by default
  (OPEN-SUB-100).
- The exception has no ruling row, default, deadline or packet entry.
- As a result, BD-005, BD-008, BD-010, BD-017 and every M0 bead after them cannot satisfy their "Done when" texts. No
  branch record covers this case. §0.4 item 16, OPEN-OWN-01 and the §54.16 default scenario all still describe a plan
  that builds.

**R7-cc_8-02 (E20).** BD-675 is ordered before the records it must restore.
- Run intents (BD-607) are not upstream of it, and capability nonces (BD-608) are downstream of it.
- G-SUB-104's restoration arm therefore cannot produce E20's defect, a restored store that replays a consumed
  capability or re-dispatches an intent, at the bead that owns the arm.
- The bead's Deferred form fences restore activation permanently, and no later bead lifts the fence.

**R7-cc_8-03 (E13, E03).** BD-606 (table row 95) has the same flaw.
- It must run the G-SUB-09 production arms on "the real region/ledger/control path" with "terminal-intent handoff".
  But the store BD-084 (row 99) and run intents BD-607 (row 114) are not upstream of it.
- Under the defaults these arms are also recorded `Unavailable`, although they run in-process and are bounded by
  construction. The upstream asupersync shutdown fix that E13 targets was never compiled or run when it was committed
  (asupersync `9c64d5d89` commit message). So it is never exercised on the host that actually runs `fchemd`.

**Structural reason.** R6X attached its new gate arms to the bead that owns each mechanism. Nobody checked that the
bead's ancestors supply the records and paths the arm exercises (findings 02 and 03). It also tightened the build
rule without a branch for the default hosts (finding 01). `check_beads_dag.py` cannot see either problem, because it
models only the worker, no-runner, freeze and shelving branches.

Each fix is local: one new edge, two arm splits, and a ruling scope bound to the one owner answer the plan already
waits on. None of them changes a chain length. With the BD-607 → BD-675 edge added, the chains stay 7, 27, 41 and 51,
75 of 75 projections pass, and the checker prints ALL OK (§5.3). The next round can therefore converge.

The other 17 items are fully reflected. Their arithmetic recomputes: E03, E15, E16 and E19, plus the G-SUB-101 and
G-PORT-102 fixtures. Every asupersync, DSR, FrankenSim and frankenscipy claim I checked matches the code (§6).

---

## 2. Audit verdict table (Job 1, K-ENG)

| Item | Verdict | Where it landed | Acceptance test ID(s) | Findings |
|---|---|---|---|---|
| R07 | FULLY REFLECTED | §41.7 "Source admission" (9602–9615); §0.6 (311); §54.1 rows 3–4; BD-004, BD-005, BD-008 | G-SUB-01 source-admission test (9611–9614; §50.1) | 08 (Low) |
| E01 | FULLY REFLECTED | §46.6 rule 2 and table (10776); §43.3 (10049) | G-SUB-100; BD-606 | — |
| E02 | GAP | §46.1 "Build-runner admission" (10653–10661); §0.4 item 9 (176–183); BD-003 | G-SUB-100 build arm (10663–10666; BD-003) | 01 |
| E03 | SUBOPTIMAL | §42.2 RuntimeProfile (9660–9668); §42.6 saturation arm (9754–9759); BD-029; BD-606 | G-SUB-09 saturation arm | 03, 07 |
| E04 | FULLY REFLECTED | §46.6 CPU eligibility versus bandwidth, and kernel tasks (10787) | G-SUB-100 | — |
| E05 | FULLY REFLECTED | §42.8 Recovery (9839–9845), retry (9885) | G-SUB-104 write arm (BD-084) | — |
| E06 | FULLY REFLECTED | §42.8 step 4, Publish (9829–9838) | G-SUB-104 (9850–9857) | — |
| E07 | FULLY REFLECTED | §42.8 shielded finalizer and `FinalizationPending` (9872–9877) | G-GYM-100 (9895–9901); BD-607 | — |
| E08 | FULLY REFLECTED | §47.6 "Hermetic qualification" (11050–11055); §41.7 (9588); §37.6 (8346) | G-WK-101; BD-603 | Runs only once 01 is resolved |
| E09 | FULLY REFLECTED | §47.6 installed verifier as trust root (11099–11107) | G-SUB-103; BD-603 | — |
| E10 | FULLY REFLECTED | §47.6 "The move" (11084–11089) | G-SUB-103 bare and linked-worktree controls; BD-603 | 06 (review job) |
| E11 | FULLY REFLECTED | §43.6 separate authenticated control socket (10187) | G-WK-100 | — |
| E12 | FULLY REFLECTED | §43.3 (10063); G-WK-100 (10216) | G-WK-100 | — |
| E13 | GAP | §42.6 production runtime arm (9746–9752); BD-606 | G-SUB-09 production arm | 03 |
| E14 | FULLY REFLECTED | §46.6 stable job handles, never signalling a recycled pgid (10797) | G-SUB-100 | — |
| E15 | FULLY REFLECTED | §46.7 exact interval union, conservative unknown charges (10844) | G-SUB-101 (fixture recomputed, §6) | — |
| E16 | FULLY REFLECTED | §54.16 item 2 and capacity tests (13130) | G-PORT-102 A/B fixture (recomputed, §6) | — |
| E17 | FULLY REFLECTED | §46.7 `HostCapacity` (10849–10855) | G-SUB-101; BD-601's runner-slot join | — |
| E18 | FULLY REFLECTED | §54.16 item 1 (13118); BD-601 | G-PORT-102 operations demonstration | — |
| E19 | FULLY REFLECTED | §37.6 sensitivity extension (8364–8375); §43 (10131); §56.6 M3 row (13951) | G-GYM-102 sensitivity arm (fixture recomputed, §6) | — |
| E20 | GAP | §29.7 program recovery (6382–6404); ADR-119; BD-675; BD-109's policy edge | G-SUB-104 restoration arm (6399–6404); BD-675 | 02, 04 |

**Recomputed decidability statements for the GAP items.**
- **E02, G-SUB-100 build arm: sound as a test, with no branch for the default hosts.** The figures come from the K-ENG
  log's decidability table (line 77); I rechecked them (2 × 70 = 140 > 128).
  - Defect: two 70 MiB descendants against a 128 MiB request total 140 MiB and must be contained, and an unqualified
    path must emit 0 script-start markers.
  - Honest arm: a 60 MiB build exits 0.
  - Decision rule: the arm states its rule as "an unqualified path refuses before the script's start marker, a
    cooperative-exception receipt fails hard-envelope admission, and the qualified honest build succeeds".
  - The gap is what happens when the arm cannot qualify (01).
- **E20, G-SUB-104 restoration arm: cannot fail E20's defect where it is assigned.**
  - Defect (from the review): "permit a replayed capability after restore", plus a re-dispatched intent.
  - At BD-675 there is no capability verifier (BD-608, downstream) and no run-intent machinery (BD-607, not
    upstream), so that failing outcome cannot be produced (02).
- **E13, G-SUB-09 production arm: cannot be run as specified at BD-606.**
  - Defect: the planted pre-fix parking behaviour must fail the healthy case.
  - Honest arm: "The healthy case must reap and commit".
  - At BD-606 there is no commit path (BD-084 is downstream) and no terminal intent (BD-607 is downstream) (03).

---

## 3. Findings

| id | severity | job | item / section | problem | fix |
|---|---|---|---|---|---|
| R7-cc_8-01 | High | audit and review | E02; §46.1, BD-003, BD-016, OPEN-OWN-01, §0.4 item 16, §54.1, §54.16 | Under the default hosts every substantial build is `Unavailable` before dispatch. The only alternative, an "explicit written owner exception", has no ruling, default, deadline or packet entry. BD-005 onward cannot satisfy its "Done when" texts, no branch record exists, and four summaries still say the plan builds | Carry the bootstrap exception in OPEN-OWN-01's approval, with fixed scope, limits, expiry and receipt label. Name rch's cgroup v2 envelope as BD-003's launcher candidate. BD-003 records the build-path disposition and BD-016 carries it. State the "neither" branch. Fix the §0.4, §54.1, §54.16, OPEN-OWN-01 and App. K residue |
| R7-cc_8-02 | High | audit | E20; BD-675, BD-607, BD-608, §29.7, §50.1, §54.16, §56.1 | BD-675 must restore "a live intent, consumed nonce, withdrawn grant and spent campaign budget". BD-607 (intents) is not upstream of it and BD-608 (capability nonces) is downstream, so the arm cannot fail E20's defect, and the Deferred form fences restore activation for good | BD-675 demonstrates the record kinds it has. Add BD-607 → BD-675, so BD-607 adds the intent restore extension (PD-485) and BD-608 the capability-nonce extension (PD-486). Restore activation needs all three. Update the edge count and edge kind |
| R7-cc_8-03 | High | audit | E13, E03; §42.6, §46.1, §50.1, BD-606, BD-607, BD-029 | BD-606 precedes BD-084 and BD-607, yet must run the production arms on "the real region/ledger/control path" with "terminal-intent handoff". Under the defaults these in-process, bounded arms are recorded `Unavailable`, so the asupersync fix E13 targets is never exercised where `fchemd` runs | Split the arms. BD-606 runs the runtime legs (parked-child regression; saturation pool, queue and byte legs). BD-607 runs the ledger-finalizer, commit and intent-handoff legs. Both run on every host class that runs the production runtime, `macos-dev` included. BD-029's pointer moves to them |
| R7-cc_8-04 | Medium | audit | E20; §29.7, BD-675, §50.1 G-SUB-104 | "M1 tests the projection against a disposable SQLite index" has no admissible implementation at M1: `rusqlite` is a forbidden package (§41.5, 9439) and FD-17 frankensqlite is rev-less until M2 (9366) | At M1, rebuild the receipt-log query projection with no SQL engine. BD-150 keeps the fsqlite index arm |
| R7-cc_8-05 | Medium | review | `planning/tools/check_beads_dag.py`; BD-003 | The checker never compares the computed sources, sink or counts with §56.1's FACT. Emptying BD-675's dependency cell (a new source that would import ready) and dropping an edge both exit 0 with ALL OK (M09, M34) | Assert the sources, sink and totals against the §56.1 sentences (patch tested, §5.3). Add the two controls to BD-003's planted list |
| R7-cc_8-06 | Medium | review | E10 neighbourhood; BD-003, OPEN-SUB-12, §47.6 | The real repository is non-bare, has `main` checked out and has a GitHub `origin`. The plan defaults to "no remote" and gives BD-003 no bare-repository location, transition step or role for `origin`, and §47.6 refuses exactly the present layout | BD-003 creates the bare repository outside every checkout and detaches the development checkout. `origin` becomes a push-only publication mirror, never an authority and never forced |
| R7-cc_8-07 | Low | audit | E03; §42.2 | The RuntimeProfile does not say which bounds asupersync's builder enforces and which `fchem-runtime` must reserve itself. The upstream admission bound counts queued jobs only | Add the enforcer map with the builder citations |
| R7-cc_8-08 | Low | audit (correction check) | R07; BD-004 | Four FrankenSim revisions the plan cites as FACT (`fc82b4ab2e`, `819d36bd96`, `3e579e7e03`, `93cb0d8678`) are reachable only from the owner's local clone, not from `origin`'s refs | BD-004 first writes an authorized `git bundle` of every cited revision that `origin` lacks |

New IDs: PD-485 and PD-486, from cc_8's block. A grep for `PD-48[5-9]|BD-62[0-9]|-62[0-9]\b` over the plan returns one
hit (14894, `part-02.md:6255-628`, a line range), so the block is free.

---

## 4. Findings in detail

### R7-cc_8-01 (High): the default-host walk stops at BD-005

**What the plan says.**
- §46.1 (10653–10661, E02) admits before qualification only "read-only metadata and bounded-by-construction
  workloads", "plus an explicit written owner exception if granted". It ends: "Without either permission the build
  is `Unavailable` before dispatch."
- The boundary that would give permission is BD-003's G-SUB-100 build arm, which uses "a pre-existing OS launcher".
  On the rch workers that means a delegated cgroup v2 subtree.
- OPEN-SUB-100 (12404) says "Delegation on the rch workers is [U]". Its default is "None qualified", and it names
  "Early build-path arm (BD-003)" as how it is resolved. So under the default hosts the build arm does not qualify.

**What happens in the walk.**
- BD-001…BD-004 can close: BD-003's skeleton check is "`cargo metadata --format-version 1 --no-deps` through rch",
  which is read-only metadata.
- BD-005 cannot close. It is the `tier-a-smoke` and `runtime-smoke` compile receipt, and §54.1 row 4 records it
  `Unavailable`.
- A python scan of the bead rows finds seven that name `--locked` commands through rch: BD-003, BD-005, BD-007,
  BD-008, BD-010, BD-181 and BD-017. Those that compile (BD-005, BD-008, BD-010, BD-181 and BD-017) are substantial
  builds, and so is BD-009's timing kernel. Every M0 bead after BD-017 needs a compiled `xtask` or crate.
- BD-016 "closes on those week-1 dispositions" and selects only the worker branch. No branch, form or recorder covers
  "build path unavailable", so G-WEDGE-00 (BD-075) can never be reached. Mutation M35, which deletes BD-003's
  build-boundary clause, still exits 0.

**The exception the text offers cannot be obtained through the plan's own process.**
- A grep for `owner exception` finds one hit (10660).
- No OPEN row, default, deadline or §53.2 entry exists for it.
- §54.1 row 1's packet (OPEN-OWN-01…14, -40…43, -100) does not include it.

**Contradictions an implementer cannot resolve from the text.**
- §0.4 item 16 (198): "Every OPEN has a fail-closed default, so the plan runs from week 1 without any owner answer".
- OPEN-OWN-01 (12526): "Yes → the week-1 receipts run". Under E02, approval alone no longer runs them.
- §54.16 "Default inputs" (13166–13172) reports "M1's exit in its fail-closed worker form" under the stress inputs.
  But the stress scenario sets "every OPEN at its fail-closed default" (13166), and OPEN-OWN-01's default is "Nothing
  builds". Under E02, no qualified runner also means no build.
- AGENTS.md RULE 1.1 (lines 40–43) says it "is enforced by cooperative and sampled caps everywhere, and as a hard
  limit only by the OS execution boundary of a qualified host class". Read alone, that permits cooperative builds,
  which §46.1 now forbids.

**A launcher candidate exists.**
- rch's own sandbox crate, at the checkout I read (`7c79346d`), has `rabs-sandbox/src/cgroup_envelope.rs` (it writes
  `memory.max`), `rabs-wkr/src/root_admission.rs` (it needs a cgroup v2 domain delegation and uses nonce-named groups,
  pidfd and `cgroup.kill`) and `rch-common/src/remote_scoped_launch.rs` ("Configured scopes add cgroup containment").
- Whether the workers delegate is [U].

**The fix keeps E02's discipline.** No cooperative receipt satisfies hard qualification, which is the review's own
"owner-authorized, separately labelled bootstrap exception" (R6X review, E02, 1267–1278). The exception travels with
OPEN-OWN-01, the one owner answer that §54.1 already says everything waits on ("No robust move waits on owner answers
except workspace approval"). It therefore adds no new owner dependency.

**Change 1: §46.1, 10659–10661.**

Current:
```current
Before admission, allow read-only metadata and bounded-by-construction workloads only, plus
an explicit written owner exception if granted. An exception has its own scope, limits, expiry and receipt and
cannot satisfy hard-envelope qualification. Without either permission the build is `Unavailable` before dispatch.
```
Replacement:
```replace
Before admission, allow read-only metadata and bounded-by-construction workloads only, plus
the bootstrap build exception if OPEN-OWN-01's approval grants it (R7 review). Its scope is builds and tests through
rch (compiler, linker, build scripts and test binaries), never a science run, worker session or child-process
kernel; its limits are §46.3's cooperative controls (`jobs = 8`, test threads ≤ 8, a 3600 s timeout); it expires at
BD-003's build-arm PASS, at the owner's revocation, or at the next phase review unless that review renews it. Each
receipt is labelled `build-containment: cooperative-exception` and cannot satisfy hard-envelope qualification. BD-003
tries rch's own cgroup v2 envelope first as its pre-existing OS launcher (rch `rabs-sandbox/src/cgroup_envelope.rs`,
which needs a delegated subtree; OPEN-SUB-100). Without either permission the build is `Unavailable` before
dispatch: BD-016 records the build path `Unavailable`, every bead whose "Done when" needs a substantial build stays
blocked, never failed, and the program runs as OPEN-OWN-01's "No" answer until one permission exists.
```

**Change 2: BD-003, the closing clause.**

Current:
```current
Qualify the §46.1 minimal rch build boundary before substantial builds (G-SUB-100); absent runner records `Unavailable` and allows only admitted bootstrap workloads |
```
Replacement:
```replace
Qualify the §46.1 minimal rch build boundary before substantial builds (G-SUB-100), trying rch's cgroup v2 envelope first; record the build-path disposition (qualified, OPEN-OWN-01's cooperative exception, or `Unavailable`) for BD-016. Without a qualified boundary or the exception, only metadata and bounded-by-construction workloads run (§46.1; R7 review) |
```

**Change 3: BD-016.**

Current:
```current
`gate_evidence` rows for G-SUB-01…03 and G-WK-00 with value, artefact, commit and date; closes on those week-1 dispositions.
```
Replacement:
```replace
`gate_evidence` rows for G-SUB-01…03 and G-WK-00 with value, artefact, commit and date, and BD-003's build-path disposition (§46.1; R7 review); closes on those week-1 dispositions. Under a build path `Unavailable` the record states that every M0 build bead is blocked, never failed.
```

**Change 4: OPEN-OWN-01, §53.2 (12526).** This is two edits.

Current:
```current
| OPEN-OWN-01 | Approve the FrankenChemistry Cargo workspace and probe crate under `~/projects/franken_chemistry` (C059; C152 item 1) |
```
Replacement:
```replace
| OPEN-OWN-01 | Approve the FrankenChemistry Cargo workspace and probe crate under `~/projects/franken_chemistry`, and say whether the approval carries §46.1's bootstrap build exception (C059; C152 item 1; R7 review) |
```
Current:
```current
| Yes → the week-1 receipts run (G-SUB-01…03, G-WK-00, the X-R1-8 metadata check, the Apple-silicon timing receipt). No →
```
Replacement:
```replace
| Yes → the week-1 receipts run (G-SUB-01…03, G-WK-00, the X-R1-8 metadata check, the Apple-silicon timing receipt) through BD-003's qualified build path, or under the bootstrap exception labelled `build-containment: cooperative-exception` until that path qualifies; Yes without the exception and with no qualified path → only metadata and bounded-by-construction work runs and the build-dependent receipts are `Unavailable` (§46.1). No →
```

**Change 5: §54.1 row 2.**

Current:
```current
| 2 | Workspace and probe-crate approval under `~/projects/franken_chemistry` | OPEN-OWN-01; C059 | Written approval, recorded as an ADR |
```
Replacement:
```replace
| 2 | Workspace and probe-crate approval under `~/projects/franken_chemistry`, with or without §46.1's bootstrap build exception (R7 review) | OPEN-OWN-01; C059 | Written approval and any exception's scope, limits and expiry, recorded as an ADR |
```

**Change 6: §0.4 item 16 (198).**

Current:
```current
16. **Every OPEN has a fail-closed default,** so the plan runs from week 1 without any owner answer (§53).
```
Replacement:
```replace
16. **Every OPEN has a fail-closed default,** so the plan runs from week 1 without any owner answer except OPEN-OWN-01's
    workspace approval, which also says whether §46.1's bootstrap build exception applies; nothing builds before it
    (§53, §54.1; R7 review).
```

**Change 7: §54.16, "Default inputs".**

Current:
```current
Those inputs include no qualified
  Linux runner, so the schedule holds every worker and child-process arm on that resource and reports M1's exit in
  its fail-closed worker form: the worker gates `Unavailable` (§46.1), never a worker miss, and the worker-free work
  that still proceeds.
```
Replacement:
```replace
Those inputs include no qualified
  Linux runner, so the schedule holds every worker and child-process arm on that resource and reports M1's exit in
  its fail-closed worker form: the worker gates `Unavailable` (§46.1), never a worker miss, and the worker-free work
  that still proceeds. The build path is a scheduled input too (§46.1; R7 review). The schedule assumes OPEN-OWN-01
  approved, with BD-003's build arm qualified or its cooperative exception in force. With neither, it holds every
  build-dependent bead and reports M0's exit as blocked on the build path, never as a date.
```

**Change 8: App. K, OPEN-OWN-01 row.**

Current:
```current
| OPEN-OWN-01 | Approve the FrankenChemistry Cargo workspace and probe crate under ~/projects/franken_chemistry (C059) | §53.2 |
```
Replacement:
```replace
| OPEN-OWN-01 | Approve the FrankenChemistry Cargo workspace and probe crate under ~/projects/franken_chemistry, with or without the §46.1 bootstrap build exception (C059) | §53.2 (also §46.1) |
```

**Checker follow-up.** Once BD-003 names the build-path disposition and BD-016 records it, add a record-clause
predicate like the existing no-runner recorder check (mutation M15). Then a reworded or deleted clause fails, which
closes M35. This predicate is proposed and untested.

### R7-cc_8-02 (High): BD-675 is ordered before the records it restores

**What the plan requires.**
- BD-675 (13639) requires "G-SUB-104 restoration arm on a clean store with a live intent, consumed nonce, withdrawn
  grant and spent campaign budget" and "e2e: restore the journey and reconcile its active intent once".
- §29.7 (6382–6386) checkpoints "active intents and job identities, campaign expenditure, consumed nonces and
  revocations".
- The review's decisive defect (R6X review, E20) is that a backup can "permit a replayed capability after restore"
  and hide free retries.

**What the graph provides.** I computed this with `plan_beads_parse.ancestors`.
- BD-602 (grants and the campaign refusal) and BD-084 (the store) are ancestors of BD-675.
- BD-607 (run intents, §42.8) is neither an ancestor nor a descendant.
- BD-608 (capabilities with "nonces whose use is recorded in the durable store", 13681) is a descendant, through
  BD-608 → BD-109 → BD-675.
- Table positions: BD-675 is row 100, BD-607 row 114, BD-608 row 132.

**What happens at BD-675.**
- Its implementer can either build intents and capability nonces itself, giving a second owner for BD-607's and
  BD-608's concepts, or close on the Deferred form ("keep restore activation fenced").
- No later bead runs the arm. BD-109's edge is `policy`, and "its PASS is required only to activate a restored store"
  (13680). BD-150 only "exercise[s] §29.7's projection fixture".
- So under the plan as written, the test for E20's defect can never fail it. A cycle rules out the reverse fix,
  BD-675 → BD-608, because BD-608 already descends from BD-675.

**Test of the fix.** On a scratch copy I added BD-675 to BD-607's dependencies and changed 673 to 674. The patched
checker printed ALL OK, chains 7, 27, 41 and 51, and 75 of 75 projections (`$TMPDIR/cc_8/mut/fix_e20.md`).
- Both beads are already in WP-20 and WP-21, so no new work-package draws-on is needed.
- Row order holds: row 100 comes before row 114.

**Change 1: BD-675, "Done when".**

Current:
```current
M1 after store qualification. G-SUB-104 restoration arm on a clean store with a live intent, consumed nonce, withdrawn grant and spent campaign budget. Exact query/digest/accounting/index reconstruction, independent recovery copy and rights/authority manifest; refuse missing closure and stale authority history; e2e: restore the journey and reconcile its active intent once.
```
Replacement:
```replace
M1 after store qualification. G-SUB-104 restoration arm for the record kinds present at this bead: committed log and blob closure, a withdrawn allocator grant and a spent campaign-budget fixture (BD-602; campaigns stay refused under OPEN-OWN-02), a withdrawn admission and a consumed §42.8 command nonce, with a charge and a revocation journalled after the checkpoint. Exact query/digest/accounting reconstruction of the receipt-log projection (the fsqlite index arm is BD-150's), independent recovery copy and rights/authority manifest; refuse missing closure and stale authority history; e2e: checkpoint a committed multi-record ledger written by the qualified writer, restore it into a clean store and reproduce its committed queries exactly. BD-607 extends the arm to live run intents and BD-608 to consumed capability nonces (R7 review); restore activation stays fenced until both extensions pass.
```

**Change 2: BD-607, dependencies.**

Current:
```current
(§42.8; ADR-105; R3X review, AR07) | WP-20 | BD-084, BD-095 |
```
Replacement:
```replace
(§42.8; ADR-105; R3X review, AR07) | WP-20 | BD-084, BD-095, BD-675 |
```

**Change 3: BD-607, the intent restore extension.**

Current:
```current
e2e: a `J0-touch` study cancelled after the worker computes and before commit, then reconciled, logged.
```
Replacement:
```replace
e2e: a `J0-touch` study cancelled after the worker computes and before commit, then reconciled, logged. Restore extension (§29.7; G-SUB-104 restoration arm; R7 review): checkpoint with an active intent, restore through BD-675's `fchem store restore --verify` and reconcile it exactly once with no free retry; planted PD-485: a restore that re-dispatches a committed intent or drops the active one fails.
```

**Change 4: BD-608, the capability-nonce restore extension.** BD-675 is already upstream of BD-608.

Current:
```current
e2e: a legitimate owner `campaign.open` that still refuses `FCHEM-SUB-CAMPAIGN-UNAPPROVED` under OPEN-OWN-02's default, logged (G-CLM-100).
```
Replacement:
```replace
e2e: a legitimate owner `campaign.open` that still refuses `FCHEM-SUB-CAMPAIGN-UNAPPROVED` under OPEN-OWN-02's default, logged (G-CLM-100). Restore extension (§29.7; G-SUB-104 restoration arm; R7 review): a capability nonce consumed before a BD-675 checkpoint stays consumed after restore, and a revocation journalled after it is imported from the verified continuation; planted PD-486: a restored store that accepts the replayed capability fails (§47.7 rule 2).
```

**Change 5: §29.7, the G-SUB-104 restoration arm.**

Current:
```current
First demonstration: checkpoint a running journey with spent campaign budget, a consumed nonce,
an active intent and a withdrawn admission.
```
Replacement:
```replace
First demonstration: checkpoint a running journey with spent campaign budget, a consumed nonce,
an active intent and a withdrawn admission. BD-675 runs the store-level kinds, BD-607 adds the active intent and
BD-608 the consumed capability nonce; activating a restored store needs all three (R7 review).
```

**Change 6: §50.1, the G-SUB-104 row.**

Current:
```current
restore qualification on that path (BD-675)
```
Replacement:
```replace
restore qualification on that path (BD-675, extended by BD-607 and BD-608; R7 review)
```

**Change 7: §54.16 item 2, the edge kind.**

Current:
```current
BD-109 → BD-675 is `policy` for the recovery disposition; a fresh store can start with restore fenced.
```
Replacement:
```replace
BD-109 → BD-675 is `policy` for the recovery disposition; a fresh store can start with restore fenced.
   BD-607 → BD-675 is `science`: the intent restore extension runs BD-675's restore command (R7 review).
```

**Change 8: §56.1, the graph FACT.** The fix pass reruns the check that this sentence reports.

Current:
```current
finds 258 beads (week 1: 17; M0: 72; M1: 95; M2 outline: 74) and 673 dependency edges. The
R6X review added one bead, BD-675, and two edges, BD-675 → BD-084 and BD-109 → BD-675 (R6X review, E20).
```
Replacement:
```replace
finds 258 beads (week 1: 17; M0: 72; M1: 95; M2 outline: 74) and 674 dependency edges. The
R6X review added one bead, BD-675, and two edges, BD-675 → BD-084 and BD-109 → BD-675 (R6X review, E20); R7 added
BD-607 → BD-675 (R7 review).
```

### R7-cc_8-03 (High): BD-606 precedes the ledger and intent paths its production arms exercise, and the arms never run by default

**What §42.6 requires.**
- The production arm (9746–9752) runs "the upstream parked-child regression … and the real region/ledger/control
  path", and requires "The healthy case must reap and commit".
- The saturation arm (9754–9759) requires "cancellation and terminal-intent handoff within their declared deadlines".
- The review's acceptance (R6X review, E13) says "the ledger finalizer and control channel still behave correctly".
- The ledger finalizer and terminal intents are BD-607's (§42.8, E07). The commit path is BD-084's.

**What the graph provides.**
- BD-606 has neither BD-084 nor BD-607 as an ancestor (computed). BD-606 is row 95, BD-084 row 99, BD-607 row 114.
- BD-607 has BD-606, BD-084 and BD-029 as ancestors, and its only successor is BD-142.
- So at BD-606, the arm's honest outcome ("reap and commit") and its planted pre-fix failure cannot both be evaluated
  against the real path. An implementer either stubs the ledger, which E13 rules out ("Lab results qualify
  orchestration only"), or cannot satisfy the "Done when".

**The arms also never run under the defaults.**
- §46.1 (10641–10642) lists "the G-SUB-09 production runtime arms" among the arms recorded `Unavailable` with no
  eligible host, and BD-606's No-runner form records them `Unavailable` (13629).
- Yet both arms are in-process and bounded by construction. The saturation arm holds at most 1,152 KiB of captures
  (18 × 64 KiB), and the profile fixes the thread counts. ADR-100 therefore admits them on `macos-dev`, which is the
  host that runs `fchemd` (the §54.16 "Owner's macOS host" row).
- The target matters. asupersync `9c64d5d89` is the shutdown fix for "a root waiting on parked child joins". Its
  commit message says "This final code and its integration tests were not compiled or executed here; the RCH build
  fleet was unavailable". `shutdown_timeout` (`src/runtime/builder.rs:5137`) returns `bool`, and the regression test
  `shutdown_timeout_releases_current_thread_root_joining_parked_children` is at `builder_inline_tests.rs:6891`.
- Under the defaults, that path runs in production on the owner's host and is never qualified anywhere.

**BD-029 (M0) has a stray obligation.** It lists "production arm in §42.6", but §50.1 assigns the production arms to
BD-606, and BD-029 has neither the ledger nor intents.

**Change 1: §42.6, 9746–9747.**

Current:
```current
**Production runtime arm of G-SUB-09 (R6X review, E13).** On a qualified host, retain the compile/test receipt for the
selected Asupersync source and §42.2 RuntimeProfile.
```
Replacement:
```replace
**Production runtime arm of G-SUB-09 (R6X review, E13).** On every host class that runs the production runtime,
`macos-dev` included, retain the compile/test receipt for the selected Asupersync source and §42.2 RuntimeProfile.
Both arms are in-process and bounded by construction (fixture sizes and the profile's own thread, queue and byte
bounds), so ADR-100 admits them without a qualified runner. BD-606 runs the parked-child regression and the
saturation arm's pool, queue and byte legs before the first worker spawn; BD-607 runs the ledger-finalizer, commit and
terminal-intent handoff legs once the store (BD-084) and run intents exist (R7 review).
```

**Change 2: §46.1, the `Unavailable` list (10641–10645).**

Current:
```current
G-SUB-106
  and the G-SUB-09 production runtime arms; G-SUB-08's full-size process arms and the G-SUB-100 hard-boundary battery
  (PD-250); BD-120 and BD-189's timed runs; and the host-dependent CG and journey arms in §54.3–§54.5. Bounded handler
  tests, lab replay, golden frames and analytic fixtures still run (R6 review);
```
Replacement:
```replace
G-SUB-106;
  G-SUB-08's full-size process arms and the G-SUB-100 hard-boundary battery
  (PD-250); BD-120 and BD-189's timed runs; and the host-dependent CG and journey arms in §54.3–§54.5. Bounded handler
  tests, lab replay, golden frames, analytic fixtures and the in-process G-SUB-09 production arms (§42.6; R7 review)
  still run (R6 review);
```

**Change 3: BD-606, the arms.**

Current:
```current
Run both G-SUB-09 production arms on the selected pin and profile; retain the host disposition before dependent runs.
```
Replacement:
```replace
Run the G-SUB-09 parked-child regression and the saturation arm's pool, queue and byte legs on the selected pin and profile on each host class that runs the production runtime, `macos-dev` included (§42.6; R7 review); retain the host disposition before dependent runs.
```

**Change 4: BD-606, No-runner form.**

Current:
```current
Record the unrun `linux-cgroup2` battery, full-size G-SUB-08 arms, G-SUB-09 production arms and live e2e as `Unavailable`
```
Replacement:
```replace
Record the unrun `linux-cgroup2` battery, full-size G-SUB-08 arms and live e2e as `Unavailable` (the G-SUB-09 production legs run on `macos-dev`, §42.6; R7 review)
```

**Change 5: BD-607, the ledger legs.** This anchor is distinct from finding 02's.

Current:
```current
The shielded finalizer reserves handoff capacity; pending, durable retry lookup and stable group reconciliation follow §42.8.
```
Replacement:
```replace
The shielded finalizer reserves handoff capacity; pending, durable retry lookup and stable group reconciliation follow §42.8. G-SUB-09 production legs (§42.6; R6X review, E13; R7 review): on the production runtime at the selected pin and profile, a parked root with an in-flight ledger handoff reaps and commits, or takes the explicitly stalled `FinalizationPending` arm, and saturated-pool cancellation hands off terminal intents within their declared deadlines; the planted pre-fix parking behaviour fails the healthy case.
```

**Change 6: BD-029.**

Current:
```current
Versioned RuntimeProfile and effective-config/refusal tests (§42.2); production arm in §42.6 |
```
Replacement:
```replace
Versioned RuntimeProfile and effective-config/refusal tests (§42.2), including the ambient-default and inline-fallback refusals; the §42.6 production arms run in BD-606 and BD-607 (R7 review) |
```

**Change 7: §50.1, the G-SUB-09 row.**

Current:
```current
Lab nightly (BD-183); production before live admission and after relevant changes (BD-606)
```
Replacement:
```replace
Lab nightly (BD-183); production on every host class that runs it: runtime legs before the first worker spawn (BD-606), ledger-finalizer and intent-handoff legs (BD-607), and after relevant changes
```

BD-607 is not upstream of BD-082, so a worker admitted on a qualified runner before BD-607's legs pass keeps the
withheld production qualification. That is the row's existing fallback, "Withhold the affected qualification". No
edge is needed.

### R7-cc_8-04 (Medium): the M1 "disposable SQLite index" has no admissible implementation

§29.7 (6391) says "M1 tests the projection against a disposable SQLite index". At M1 neither available SQLite path
can be used:
- `rusqlite` is in `forbidden_packages` (§41.5, 9439).
- frankensqlite is FD-17, whose row is "suite | — | ledger (index) | M2" (9366), rev-less until the bump PR that
  opens its first consumer (BD-004; §41.6). A `Cargo.lock` source on a rev-less row fails `check-stack-lock`.
- The fsqlite index arrives at M2 (BD-150; §44.1 "fsqlite index (M2+)").

An M1 implementer would therefore violate §41 or hit the check. §42.8 already says "The SQLite index stays derived
and rebuildable", so the receipt-log projection is the M1 object. The fix is the one the plan's own rules determine.
Finding 02's BD-675 replacement already removes "index" from BD-675's M1 text. If that finding is applied
differently, change BD-675's "Exact query/digest/accounting/index reconstruction" to "Exact query/digest/accounting
reconstruction of the receipt-log projection".

**Change 1: §29.7.**

Current:
```current
M1 tests the projection against a disposable SQLite index; BD-150 runs the same reconstruction
against the M2 fsqlite index.
```
Replacement:
```replace
M1 tests the projection by rebuilding the receipt-log query state from the restored log with no SQL engine
(`rusqlite` is forbidden, §41.5, and FD-17 frankensqlite stays rev-less until its M2 bump); BD-150 runs the same
reconstruction against the M2 fsqlite index (R7 review).
```

**Change 2: §50.1, the G-SUB-104 row.**

Current:
```current
Restore arm: §29.7 checkpoint verification and index rebuild
```
Replacement:
```replace
Restore arm: §29.7 checkpoint verification and receipt-log projection rebuild (the fsqlite index rebuild with BD-150 at M2)
```

### R7-cc_8-05 (Medium): the checker does not assert §56.1's sources, sink or totals

`check_beads_dag.py` prints the sources and sinks (lines 67–69) but never compares them with §56.1, which states as
FACT "two sources, BD-001 (owner packet) and BD-013 (licence survey), and one sink, BD-180" (13379–13380) and "258
beads … and 673 dependency edges" (13349). Two mutations show what this misses:
- **M09:** BD-675's dependency cell becomes "—". The checker exits 0 with ALL OK. BD-675 becomes a third source and
  `docs/delivery/import_beads.py` would import it "none (a source of the graph)", ready at once. AGENTS.md calls a
  bead without dependency edges a conversion bug.
- **M34:** the redundant edge BD-109 → BD-084 is dropped. The checker exits 0, while the text still says 673.

This is the last checker run before the import, so the totals and sources are the cheapest invariant to hold.

**Fix (tool).** Tested on a copy in `$TMPDIR/cc_8/fixtool/`. The live plan still prints ALL OK. On M09 it fails
`sources/sinks differ from §56.1: computed ['BD-001', 'BD-013', 'BD-675'] / ['BD-180']` and the totals check. On M34
it fails `bead/edge totals differ from §56.1: computed 258 {...} 672`.

```diff
--- planning/tools/check_beads_dag.py
+++ planning/tools/check_beads_dag.py
@@ -67,6 +67,16 @@
 sources = [k for k in ids if not deps[k]]
 sinks = [k for k in ids if not succ[k]]
 print('sources', sources, '| sinks', sinks)
+# §56.1 states the graph's sources, sink and totals as FACT; a bead that loses its Depends-on cell or an edge that
+# silently disappears must fail here, not import as a new source (AGENTS.md: beads without edges are a conversion bug).
+facts = ' '.join(lines[s56:e56])
+m_src = re.search(r'There are (\w+) sources, (BD-\d+) \([^)]*\) and (BD-\d+) \([^)]*\), and one sink, (BD-\d+)', facts)
+m_tot = re.search(r'finds (\d+) beads \(week 1: (\d+); M0: (\d+); M1: (\d+); M2 outline: (\d+)\) and (\d+) dependency edges', facts)
+if not m_src or sorted(sources) != sorted([m_src[2], m_src[3]]) or sinks != [m_src[4]]:
+    fail(f'sources/sinks differ from §56.1: computed {sources} / {sinks}')
+per = Counter(sec[b] for b in ids)
+if not m_tot or [int(x) for x in m_tot.groups()] != [len(ids), per['56.2'], per['56.3'], per['56.4'], per['56.5'], nedges]:
+    fail(f'bead/edge totals differ from §56.1: computed {len(ids)} {dict(per)} {nedges}')
 print('per section', dict(Counter(sec[b] for b in ids)))
```

**Fix (plan): BD-003's planted list.**

Current:
```current
and the R5 no-runner recorder, release incidence, gated/addition, producer, own-exit, cycle, unknown-ID and record-clause controls (R5 review);
```
Replacement:
```replace
and the R5 no-runner recorder, release incidence, gated/addition, producer, own-exit, cycle, unknown-ID and record-clause controls (R5 review), and the R7 source-set and stated-total controls: a bead whose Depends-on cell is emptied, and a dropped edge, each fail (R7 review);
```

### R7-cc_8-06 (Medium): the move to a protected bare repository has no transition from the real repository

**The real repository.**
- `git -C ~/projects/franken_chemistry remote -v` shows `origin https://github.com/Dicklesworthstone/franken_chemistry.git`.
- `git worktree list` shows the non-bare repository with `[main]` checked out.

**The plan.**
- §47.6 (11084–11089, E10) says to "refuse a non-bare integration target or any worktree with `main` checked out".
  That is exactly the present layout, so BD-603's first `xtask integrate` refuses unless BD-003 has moved it.
- BD-003 states the end state ("Protected bare integration repository for `main` with detached development
  checkout"). It gives no location for the bare repository and no transition step, and it is silent on `origin`.
- OPEN-SUB-12's default says "No remote" (12403), as do BD-003 and §47.6's "Why" (11017).

**The risk.** An agent following the text could fetch GitHub `main` into the authority, which bypasses the CAS. It
could also force-push a divergent mirror, which AGENTS.md forbids. The transition below needs no destructive Git
command.

**Change 1: BD-003.**

Current:
```current
Protected bare integration repository for `main` with detached development checkout in `~/projects/franken_chemistry` (§47.6);
```
Replacement:
```replace
Protected bare integration repository for `main` at an operator-recorded path outside every development checkout and outside DSR's checked Git root, recorded in `docs/delivery/CI.md` and created from this repository's `main` by `git clone --bare`; the development checkout in `~/projects/franken_chemistry` then runs `git switch --detach` and fetches `main` only from the bare repository. The existing GitHub `origin` becomes a push-only publication mirror: after each `xtask integrate` CAS the operator pushes bare `main` to it, nothing is fetched from it into bare `main`, and a rejected non-fast-forward push is recorded as a mirror divergence, never forced (§47.6; OPEN-SUB-12; R7 review);
```

**Change 2: BD-003, the CI clause.**

Current:
```current
(CI host and remote: OPEN-SUB-12, default the owner's host with no remote)
```
Replacement:
```replace
(CI host and remote: OPEN-SUB-12, default the owner's host with the GitHub `origin` as a push-only mirror)
```

**Change 3: OPEN-SUB-12 default (12403).**

Current:
```current
No remote; each run's receipt and log hash in the merge log (`docs/delivery/CI.md`)
```
Replacement:
```replace
The authority is the local protected bare repository; the existing GitHub `origin` is a push-only publication mirror updated from bare `main` after each CAS, never an authority or a fetch source for it, and never force-pushed (R7 review); each run's receipt and log hash in the merge log (`docs/delivery/CI.md`)
```

**Change 4: §47.6 "Why" (11017).**

Current:
```current
**Why (R3X review, AR04).** The default is no remote, and a merge is a fast-forward of local `main`.
```
Replacement:
```replace
**Why (R3X review, AR04).** A merge is a fast-forward of the local authority's `main`; any remote is a mirror (R7 review).
```

### R7-cc_8-07 (Low): the RuntimeProfile should map each bound to its enforcer

At `9c64d5d89`, asupersync's builder (`src/runtime/builder.rs`) has the following knobs:

| Knob | Line | Behaviour |
|---|---|---|
| `spawn_admission` | 3102 | — |
| `global_queue_limit` | 3154 | — |
| `blocking_threads` | 3199 | Default `(0, 512)`; `(0, 0)` "configures no pool, so blocking work runs inline" |
| `blocking_admission_policy` | 3238 | "Admission is unbounded by default. A bound counts pending jobs … excluding running jobs and caller-owned futures waiting to submit"; "Drained blocking work retains cancelled captures until a blocking worker can retire them"; `Forbidden` "admits nothing and starts no thread" |
| `trace_storage_profile` | 3336 | — |
| `storage_bounds` | 3349 | — |
| `root_region_limits` | 3539 | — |

The effective settings can be read back through `Runtime::config()` (5049).

§42.2 (9660–9668) fixes "running, queued and caller-waiting work counts and retained bytes" but does not say that
asupersync enforces only the queued count. An implementer could treat `blocking_admission_policy` as covering waiting
callers and bytes. The saturation arm would catch that, so this is not a contract error. Stating it once saves a
wrong first implementation.

Current:
```current
Application entry and worker adapters reject ambient defaults.
```
Replacement:
```replace
Application entry and worker adapters reject ambient defaults. Map each bound to its enforcer (R7 review). The
asupersync builder enforces scheduler workers, `blocking_threads(min, max)` (default `(0, 512)`; `(0, 0)` runs
inline), `blocking_admission_policy` (unbounded by default; `Forbidden` admits nothing and starts no thread, which
is the explicit-refusal policy above), `global_queue_limit`, `spawn_admission`, `storage_bounds`,
`trace_storage_profile` and `root_region_limits` (asupersync `src/runtime/builder.rs:3102-3539` at `9c64d5d89`),
read back through `Runtime::config()` for the effective-settings check. Its admission bound counts queued jobs only,
excluding running jobs and callers waiting to submit, so caller-waiting counts and retained bytes are a
`fchem-runtime` reservation, taken before a capture is retained and released when its job retires.
```

### R7-cc_8-08 (Low): four FACT-cited FrankenSim revisions exist only in the owner's local clone

The K-ENG log disposes of R07 as "Applied with correction: Historical FrankenSim commit resolves locally. Public
retrieval and clean consumer qualification are separate claims" (log line 10). §41.7's rule (9606–9609) correctly
tests against the declared origin: "A historical revision that cannot be reconstructed from its declared origin or an
authorized bundle is `Unavailable`".

I re-verified, read-only, in `~/projects/frankensim`.
- `git merge-base --is-ancestor <rev> origin/main` and the same against `origin/master` are false for `fc82b4ab2e`,
  `819d36bd96`, `3e579e7e03` and `93cb0d8678`. They are true against `origin/main` for `30e9e625ff` and `d505dd70`.
- `git branch -r --contains fc82b4ab…` is empty.
- Local `main` and `origin/main` have diverged: `git rev-list --left-right --count origin/main...main` gives `410 180`,
  and `origin/main` is at `f5dc189e67`, dated 2026-11-28.

The plan cites these four as FACT, for example "pinned FrankenSim `fc82b4ab2e`" (5800), §19.1 (3915, `fc82b4ab2e`)
and §41.7 (9518, `819d36bd96`). If the local clone is rebased or reset before BD-004 runs, the rule turns them `Unavailable` and every
citation needs a rebaseline. The rule is right; the cheap step is to capture the evidence first. Whether GitHub
holds them under refs not fetched here is [U].

Current:
```current
G-SUB-01 exact-source restoration and refusal controls (§41.7) |
```
Replacement:
```replace
G-SUB-01 exact-source restoration and refusal controls (§41.7). First, before any pin is chosen, write an authorized `git bundle` of every FrankenSim revision the plan cites as FACT that the declared origin's refs lack (at R7, `fc82b4ab2e`, `819d36bd96`, `3e579e7e03` and `93cb0d8678` were reachable only from the owner's local clone), with its digest in the §41.7 source record (R7 review) |
```

---

## 5. Mutation testing of `check_beads_dag.py`

### 5.1 Method

`$TMPDIR/cc_8/mutate.py` applies one exact-text edit per case to a copy of the plan. It writes the copy to `mut/`,
runs `python3 -I planning/tools/check_beads_dag.py <copy>`, and counts a case as biting only if the exit status is
non-zero and the expected predicate's message appears. The live plan prints ALL OK and exits 0.
`planning/tools/check_plan_ids.py` reports beads=258, edges=673, cycles=0 and topological violations=0.

### 5.2 Results

Of the 33 harness cases, 32 bit on the expected predicate and M09 exited 0. M29 was then refined, and M34–M36 were
run separately.

| Case | Mutation | Expected predicate | Bites |
|---|---|---|---|
| M01 | BD-005's WP cell becomes `WP23` | malformed bead row | yes |
| M02 | BD-005 dependency token becomes `BD-004x` | malformed dependency tokens | yes |
| M03 | BD-009 relabelled BD-008 | duplicate ids | yes |
| M04 | BD-006 lists BD-005 twice | duplicate deps in a row | yes |
| M05 | BD-006 gains BD-998 | missing dependency | yes |
| M06 | BD-005 gains BD-016 | not-earlier | yes |
| M07 | BD-141 moved from BD-142 to BD-180 | phase exits | yes |
| M08 | BD-311 cut from BD-180 | orphans | yes |
| M09 | BD-675's dependency cell becomes "—" (new source) | (none exists) | **NO**: exit 0, ALL OK (finding 05) |
| M10 | D-003 widest-manifest sentence reworded | could not parse the D-003 manifest | yes |
| M11 | D-003 listed closure drops BD-504 | differs from the computed closure | yes |
| M12 | Worker-manifest sentence reworded | worker manifest text not found | yes |
| M13 | BD-110 loses its KILL-WK-03 form label | worker manifest/form mismatch | yes |
| M14 | BD-186 loses its No-runner form label | no-runner manifest/form mismatch | yes |
| M15 | BD-183 recorder clause reworded | no-runner recorder mismatch | yes |
| M16 | BD-081 loses BD-606 | qualification-predecessor-not-ancestor | yes |
| M17 | D-003 projected edge to BD-162 dropped | not-reaching-BD-180 | yes |
| M18 | D-003 release of BD-177's edges dropped | live->gated | yes |
| M19 | D-003 releases non-edge BD-176 → BD-169 | released-not-edge | yes |
| M20 | Widest producer list names gated BD-169 | fallback-no-live-producer | yes |
| M21 | BD-187 loses its widest D-003 freeze form | widest form | yes |
| M22 | BD-400 loses its Shelved form | has no shelved form | yes |
| M23 | BD-169 shelved-input header loses BD-400 | no shelved-input form | yes |
| M24 | BD-180's shelving-record clause removed | does not accept its shelving record | yes |
| M25 | Scoped closure drops BD-171 | scoped D-003 closure-drift | yes |
| M26 | Scoped seeds add BD-148 | scoped D-003 G-VV-101 | yes |
| M27 | Scoped release BD-180 → BD-155 dropped | branch D3s | yes |
| M28 | BD-558 loses BD-143 (M2 ready in M1) | branch normal | yes |
| M29 / M29b | BD-606 and BD-081 lose BD-183 | branch NR | M29 also orphaned BD-183, which the orphan check caught first. M29b keeps BD-183 reachable through BD-142 and fires `recorder-not-ancestor` on the ordinary and projected graphs: yes |
| M30 | BD-675 assigned WP-99 | unknown work package | yes |
| M31 | Part IX cites BD-9999 | unknown bead cited in Part IX | yes |
| M32 | WP-29's Draws on drops WP-21 | draws-on drift | yes |
| M33 | WP-29 row's first cell malformed | malformed work-package row | yes |
| M34 | Redundant edge BD-109 → BD-084 dropped; text still says 673 | (none exists) | **NO**: exit 0 (finding 05) |
| M35 | BD-003's build-boundary clause removed | (none exists) | **NO**: exit 0. No manifest models the build path (finding 01) |
| M36 | BD-675's Deferred form removed | (none exists) | **NO**: exit 0. Accepted: the form is self-recorded and releases no edge, so no projection depends on it |

### 5.3 Fix tests

- **Patched checker** (finding 05) on the live plan: ALL OK. On M09 and M34 it prints `FAILURES`.
- **Finding 02's edge** (`mut/fix_e20.md`: BD-675 added to BD-607's dependencies, 673 changed to 674), under the
  patched checker:
  - chains BD-016 7, BD-075 27, BD-142 41, BD-180 51;
  - "Projections: 75 of 75 OK";
  - "largest WP SCC 35";
  - ALL OK.

---

## 6. Checked and sound

**The default-host walk, apart from findings 01 and 03.**
- BD-001…BD-004 are satisfiable on the default hosts. BD-003's skeleton check is read-only metadata.
- BD-007's `a-star-check` is `cargo metadata` against `rev =`.
- The worker and no-runner branches (BD-016, BD-183, BD-606 and BD-082's KILL-WK-03 record) are complete for the arms
  they list, and the checker enforces them (M12–M16, M29b).
- §54.1 rows 3–4 already route a missing source or runner to `Unavailable` with a rebaseline.

**R07.**
- §41.7 separates declared-origin reconstruction, authorized bundles and rebaselines. G-SUB-01 decides correctly:
  - a missing revision with a usable HEAD → `Unavailable` before compiling;
  - a wrong blob → refused;
  - a changed input → the old receipt is rejected.
- The integrator's correction ("resolves locally") is true of the local clone. The plan's rule is the stronger
  declared-origin test (finding 08).

**E01, E04, E14.**
- §46.6 rule 2 gives group ownership per lineage (`ExecutionGroupId`, 10876).
- §46.6 separates CPU eligibility from bandwidth and kernel tasks from threads.
- The E14 rule, never signal a recycled pgid and act through a stable handle, is in 10797.
- Residue greps (appendix): `cgroup per` has 1 hit, the corrected "per `ExecutionGroupId`".
  ``per `ExecutionAttempt` `` and `attempt.{0,20}cgroup` have 0.

**E05, E06, E07.**
- §42.8 has: immutable framed segments; the fixed-format head pointer with atomic replace and directory sync; ACK only
  after the last sync; committed-prefix recovery with no interior skipping; and `FinalizationPending { intent,
  reaping, commit }`.
- G-SUB-104 cuts a multi-record fixture at every byte. It fails interior damage behind a valid-looking successor, and
  "retrying a committed command spends one nonce and returns one terminal outcome".
- Each arm has a failing defect and a passing honest case.

**E08, E09, E10.**
- §47.6 hermetic qualification denies undeclared reads, or uses an approved complete read trace (11053).
- The installed verifier is the trust root.
- The move is a single `git update-ref --stdin` transaction, refusing a non-bare target or a `main` checkout.
- rch's `rabs-sandbox` already declares "strict-hermetic versus host-audit isolation profiles" and "closed
  authoritative input views with abort-on-new-read" (`rabs-sandbox/src/lib.rs:1-17`), so BD-603's hermetic boundary
  has a concrete Linux candidate. Its deployment is [U]. BD-603 runs only once finding 01 is resolved.

**E11, E12.** The separate authenticated control socket (§43.6, 10187) and the completion-conditioned digest (§43.3,
10063; G-WK-100, 10216) are stated as binding rules with decidable arms.

**E13 and E03 against the code.** All the asupersync citations match at `9c64d5d89`:
- the commit message's "not compiled or executed here";
- `builder.rs:3192-3243` for the blocking-pool defaults, admission semantics and `Forbidden`;
- `Runtime::config` at 5049;
- `shutdown_timeout -> bool` at 5137;
- the regression test at `builder_inline_tests.rs:6891`.

The local asupersync HEAD `76ad00d6d` is 51 commits past the pin, consistent with §41.6's "selected pin" language.

**E15 (my code).** The union of [0,4), [2,6), [3,4), [6,9), [15,17) and [8,8) is 11 s, and adding the unresolved
reservation [9,12) gives 14 s. The sum of walls is 14 s, so a summing implementation also reports 14 where the honest
value is 11. Dropping [15,17) gives 9. The fixture separates all three implementations.

**E16 (my code, exhaustive).** The fixture is `a(A,2) → b(B,2) → c(A,5)`, with independent `e(A,3)` and `d(B,3)`.
- With A=1 the optimum is 10, with d able to start at 0, 4, 5, 6 or 7.
- With A=2 the optimum is 9, and d must start at 4, 5 or 6, so it can be delayed.
- A prior ten-unit schedule, {a:0, e:2, c:5, d:0, b:3}, stays feasible with A=2.
- This matches G-PORT-102 as stated.

**E17, E18.** `HostCapacity` is approved separately from the per-run contract. Concurrency beyond it is withheld on a
failed allocator or scheduler join (10855). Per-bead operations, calendars and rework actuals are in §54.16 item 1,
and BD-601 compares lead times at phase review.

**E19 (my code).** For `y = 2p + 3q` with direction (1, 2) and dual 4: JVP = 8, and ⟨VJPᵀ, d⟩ = ⟨4, JVP⟩ = 32. Centred
differences at h = 1/8, 1/64 and 1/512 give exactly 8.0, within 10⁻¹². X01 is the first consumer (8370, 13951).

**E20, apart from findings 02 and 04.**
- The program-recovery contract in §29.7 (checkpoint closure, continuation import, writer fencing, a withdrawal
  remaining in force, `FCHEM-SUB-STORE-RESTORE-INCOMPLETE`) is normative.
- ADR-119 keeps restore separate from replay capsules.
- BD-109's `policy` edge lets a fresh store start fenced.

**E03 arithmetic.** 18 × 64 KiB = 1,152 KiB, and 2,048 − 18 = 2,030 jobs must backpressure or refuse.

**The ten "Important architecture to preserve" items** (R6X review, 66–82). For the parts in my lens: asupersync
stays the one runtime, the bounded worker boundary and the ledger-before-ACK order are kept, CI goes through DSR
without GitHub Actions, and consume-never-fork stays intact. No K-ENG change weakens them. The fixes above add one
edge and split arms; none removes a gate or a refusal.

**Upstream revisions** (read-only `git show` or `git rev-parse`).
- **DSR `e58169f330`, `quality_gates.sh`:** the fail-closed header, `head|dirt_sha|lock_sha` snapshots,
  `DSR_QUALITY_RUN_DIR` and `DSR_QUALITY_LOG_DIR`, the before/after snapshot comparison, and exit codes 0, 1, 2, 4 and
  5 all match §47.6.
- **FrankenSim:** `fc82b4ab2e`, `819d36bd96`, `3e579e7e03`, `93cb0d8678`, `30e9e625ff` and `d505dd70` all resolve
  locally. `fs-la/build.rs` handles the receipt and salt near line 305 at `fc82b4ab`.
- **frankenscipy:** `f16c708bc` is 0.5.2 with licence "MIT" (`Cargo.toml:28-29`), and `44c93c16bd` is 0.4.0,
  matching BD-004.
- **frankensqlite:** `2fd94f0f7` and `d5c68ea3ab` resolve.

---

## Appendix: residue sweep

All greps are over `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, using python `re` where ugrep's complexity limit
refused the pattern.

| Pattern | Hits | Disposition |
|---|---|---|
| `cgroup per` | 1 | §46.6 "per `ExecutionGroupId`", the corrected E01 text |
| ``per `ExecutionAttempt` `` | 0 | — |
| `attempt.{0,20}cgroup` | 0 | — |
| `populated 0` | 1 | Group teardown; correct |
| `by the attempt id` | 0 | — |
| `pgid` | 3 | macOS kill path and E14's never-signal rule; correct |
| `keep the rule` | 0 | E02's old "builds and tests keep the rule" is gone |
| `cooperative controls` | 2 | §46.1 and BD-003; correct |
| `owner exception` | 1 | §46.1 (10660); no ruling row, default or packet entry (finding 01) |
| `bootstrap` | 2 | §37.3 (unrelated) and BD-003's "admitted bootstrap workloads" (finding 01) |
| `cooperative-exception` | 1 | §46.1 G-SUB-100 build arm; correct |
| `build-path` | 1 | OPEN-SUB-100 "Early build-path arm (BD-003)"; correct |
| `without any owner answer` | 1 | §0.4 item 16 (finding 01) |
| `week-1 receipts run` | 1 | OPEN-OWN-01 (finding 01) |
| `Nothing builds` | 3 | OPEN-OWN-01, §54.1 row 2, §54.13; correct as OPEN-OWN-01's default |
| `acknowledged prefix`, `unacknowledged`, `head log` | 0 | E05 and E06 residue gone |
| `redispatch` | 1 | The E14 rule; correct |
| `never exceeds` | 3 | Unrelated |
| `adding capacity`, `never delays` | 0 | E16 residue gone |
| `live grants` | 0 | — |
| `grants across a job` | 1 | §46.3 threads row, "grants across a job ≤ 8"; per job, consistent with E17 |
| `stdin reader`, `dedicated reader` | 0 | E11 residue gone |
| `scientific digest unchanged` | 0 | E12 residue gone |
| `xtask ci` | 3 | Correct |
| `before/after` | 3 | §47.6 DSR source and lock snapshots (11033) and config hashes (11076); one unrelated DSC row (15050); correct |
| `update-ref refs/heads/main` | 1 | FACT record; correct |
| `[Nn]o remote` | 3 | §47.6 "Why", OPEN-SUB-12 and BD-003; contradicted by the real `origin` (finding 06) |
| `fast-forward of local` | 1 | §47.6 "Why" (finding 06) |
| `finite differences` | 2 | §37.6 and G-GYM-102; correct |
| `store restore` | 2 | §29.7 and BD-675; correct |
| `RESTORE-INCOMPLETE` | 3 | §29.6, §29.7 and App. K; correct |
| `restoration arm` | 2 | §29.7 and BD-675 (finding 02) |
| `restore activation` | 2 | §50.1 and BD-675 (finding 02) |
| `disposable SQLite` | 1 | §29.7 (finding 04) |
| `index (reconstruction\|rebuild)` | 3 | §50.1 G-SUB-104 and BD-675 (finding 04); WP-21 (13256) spans M1–M2, so correct |
| `\b673\b` | 6 | §56.1 (13349, finding 02). §0.6.1 (342), "edges 671 → 673", is R6X history and correct as history; the fix pass adds its own row. §47.6 (11068) is DSR line numbers. "2.673 kcal/mol" appears three times (14226, 14462, 14634), unrelated |
| `On a qualified host` | 1 | §42.6 (finding 03) |
| `G-SUB-09 production` | 3 | §46.1, BD-606 ×2 (finding 03) |
| `production arm in §42\.6` | 1 | BD-029 (finding 03) |
| `real region/ledger/control` | 1 | §42.6 (finding 03) |
| `terminal-intent handoff` | 1 | §42.6 saturation arm (finding 03) |
| `jobs = 8` | 5 | Cooperative-config mentions; correct |
| App. J ADR-100…ADR-119 | 20 rows plus 20 index rows | ADR-100 (hard envelopes only through a qualified host class), ADR-103 (bare-repository CAS), ADR-104, ADR-105 and ADR-119 (E20) match the bodies; no stale wording |
| App. K rows for G-SUB-01, -09, -100, -101, -103, -104, G-WK-100, -101, G-GYM-100, -102, G-PORT-102, OPEN-SUB-12, -100, -170, OPEN-OWN-01, FCHEM-SUB-HOST-UNQUALIFIED, -STORE-RESTORE-INCOMPLETE | 17 | All resolve. OPEN-OWN-01's row needs finding 01's change 8 |
| Glossary (App. A, from 14081): `ExecutionGroupId`, `RuntimeProfile`, `FinalizationPending`, `HostCapacity`, `cgroup`, `head pointer` | 0 | No glossary rows, and no stale definition either; each term is defined once, in its §42 or §46 owner |

PASS R7 DONE planning/reviews/R7_cc_8.md
