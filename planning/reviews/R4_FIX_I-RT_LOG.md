# R4 fix integration log: I-RT (runtime and execution boundary, receipts and replay, determinism classes, §54.16)

Scope: R3XA-V6-01…12 and V6-14 (`R3X_AUDIT_V6.md`); R4-cc_4-06 and cc_4-09 (`R4_cc_4.md`). Reconciliation rule 14.
The plan was edited with the Edit tool only, each site located by content and re-read just before its edit. No file
was deleted. Sibling repos were read only with `git show` (frankensim `819d36bd96`; doodlestein_self_releaser
`e58169f330`). `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` returned
ALL OK after the bead edits. No dependency edge was added or removed.

## 1. Dispositions

| Finding | Severity | Disposition | Plan sections changed | New IDs minted | Note |
|---|---|---|---|---|---|
| R3XA-V6-01 | High | Applied with correction | §0.4 item 9; §46.1 (new Consequence paragraph); §46.3 KILL-SUB-03 paragraph; §43.4 (two places); §37.5 G-WEDGE-01 row 1 fallback; §42 failure table ("A kernel never checkpoints"); §51.1 KILL-SUB-03†; §53.1 OPEN-SUB-100†, OPEN-SUB-05†, new OPEN-SUB-170†; §54.16 capacity rows; BD-082 (new No-runner form); App. J ADR-100; App. K OPEN-SUB-170 | OPEN-SUB-170 (proposed by V6-01(f)) | Rule 14: under the defaults no host runs the worker or a child kernel, so those gates are `Unavailable` (a refinement of `UNMEASURED-KILLED`), never `MEASURED-MISS` |
| R3XA-V6-02 | High | Applied with correction | §46.3 Process row, G-SUB-08 paragraph; §46.6 `macos-dev` Admits cell, G-SUB-100 paragraph; §50.1 G-SUB-08†, G-SUB-100†; BD-183 (three replacements, plus a No-runner form); App. K PD-250 | PD-250 (proposed by V6-02) | The scaled 2 GiB arm runs on macOS. The 20 GiB arm runs only on a hard boundary, and scheduling it elsewhere is PD-250 |
| R3XA-V6-03 | Medium | Applied with correction | §21.3; §22.3 `RunOutcome`; §26.5; §28.4 heading; §29.6 SUB row; §37.3 Envelopes row; §42 Budgets row; §48 CG4-05; App. C row 9; App. K GOAL-14, FCHEM-SUB-HOST-UNQUALIFIED | — | §21.3 corrected: rch, `jobs` and `timeout` bound builds and tests, not `fchem-runtime` |
| R3XA-V6-04 | Medium | Applied | §28.4 IW-15 | — | The cite `fs-couple/tests/impact_graph.rs:67` at `819d36bd96` was checked with `git show` |
| R3XA-V6-05 | Low | Applied | §44.5 trusted-boundary tool list | — | — |
| R3XA-V6-06 | Medium | Applied with correction | §47.6 FACT (DSR), DESIGN item 2 "How DSR hosts it"; §53.1 OPEN-SUB-103†; BD-603 | — | `src/quality_gates.sh:5-13`, `:530-543` and the dispatcher's `quality` route were checked at `e58169f330` |
| R3XA-V6-07 | Low | Applied | §46.4 receipt-commit row | — | — |
| R3XA-V6-08 | High | Applied with correction | §22.4 prose and `RunReceipt` struct; §22 failure modes | — | Replay compares the `ScientificResult` digests only. The execution record is never compared |
| R3XA-V6-09 | Medium | Applied | §50.2 G-GYM-14†; §48 CG4-02 | — | — |
| R3XA-V6-10 | Low | Applied | §37.3 `JourneyReceipt` replay comment; §37.5 G-WEDGE-01 row 1; §38.8 step 11; §50.4 G-WEDGE-01; BD-096; residue: BD-130, §50.1 G-WK-06† | — | — |
| R3XA-V6-11 | High | Applied with correction | §6.3 `ChemClaim`; §6.7 composition row; §37.3 `JourneyReceipt`; §43.2 `EvalItem`; §45 summary Composition row; residue: §43.1, §43.2 Hello, §44.2 row 1, §45.1 Worker-laws row, §21.4 table, §38.8 step 5, Part VII map row 45, §29 passport JSON | — | No type carries a single weakest-wins `DeterminismClass` now. `PropertyProduct` is illustrative (BD-604 fixes the name) |
| R3XA-V6-12 | Medium | Applied with correction | INV-SUB-12; §45.5 Replay scope row; §49.1 `determinism` field, new `stochastic_estimand` field; §49.2 example rows; residue: §48.8 prose, App. J ADR-107, App. K INV-SUB-12 | — | Only replay scope is ordered: `cross-isa` > `same-isa` > `one-host` > `none` |
| R3XA-V6-14 | Low | Applied | §38.8 step 5; §48.9 CGX-07; glossary RunReceipt row | — | As V6-14 permits, the adapter-boundary term stays in OPEN-VV-04, `Describe` and the error codes |
| R4-cc_4-06 | Medium | Applied with correction | §2 BET-02 fallback | — | "or a scientific-admission failure" is added to the KILL-WK-03 arm |
| R4-cc_4-09 | Low | Applied with correction | §54.16 items 3 and 4 renumbered, Default inputs; §53.1 OPEN-PORT-100† default | — | The default now also states the no-runner consequence (rule 14) |

Totals: 15 findings. 6 Applied, 9 Applied with correction, 0 Rejected, 0 Merged.

## 2. Corrections to proposed fixes, with evidence

1. **V6-01(a), §0.4 item 9.**
   - It names OPEN-SUB-170 beside OPEN-SUB-100 and says "a qualified Linux runner", not "`linux-cgroup2`", since
     OPEN-SUB-170 may qualify a second class.
   - It adds the rule-14 consequence: "the gates that need one are `Unavailable`, never a worker miss (§46.1)".
   - It adds the `timeout` wall limit to "builds and tests through rch". §46.5 bounds them with `jobs = 8`,
     test-thread caps and `timeout`.
2. **V6-01(b), §46.1.**
   - "No host this plan controls enforces the memory cap today" became "No host this program uses is yet qualified to
     enforce the memory cap". Whether the rch workers delegate cgroup v2 is [U] (OPEN-SUB-100), so "enforces" would
     overstate a negative.
   - The paragraph names the exact arms: G-WK-01, -05 and -07; G-WK-06's live-worker arm; G-WK-100's process-transport
     arm; G-SUB-08's full-size process arms; BD-130's worker stages.
   - It states that `Unavailable` refines `UNMEASURED-KILLED` (§54.0 rule 7: these statuses "refine `MEASURED-MISS`
     and `UNMEASURED-KILLED` … they never relabel one as the other").
   - It routes G-WEDGE-01 to its KILL-WK-03 fallbacks, with the branch recorded.
   - It states that a later G-SUB-100 PASS reopens the arms.
3. **V6-01(c, d), KILL-SUB-03 and OPEN-SUB-100.**
   - The route is "a qualified Linux runner (OPEN-SUB-100, OPEN-SUB-170)".
   - In OPEN-SUB-100 the `Unavailable` list is narrowed to the worker arms of G-WK-06 and G-WK-100, not the whole
     gates. Evidence:
     - the §50.1 G-WK-06† row: "Under KILL-WK-03 the main-workspace arm runs";
     - BD-081: G-WK-100 runs "over the process and lab replay transports".
   - The blocks column names the beads' live-worker arms ("the live-worker arms of BD-081, BD-082, BD-110 and BD-130,
     BD-183's 20 GiB arm"), not the whole beads. Each of those beads has a fail-closed form that closes without a
     worker (BD-082 KILL-WK-03 form, BD-110 KILL-WK-03 form, BD-130 KILL-WK-03 form).
4. **V6-01(e), §54.16 runner row.** The row is renamed "Qualified Linux runner (`linux-cgroup2`, or `linux-rlimit` if
   OPEN-SUB-170 qualifies it)", with the same narrowing to arms as item 3.
5. **V6-01(f), OPEN-SUB-170.**
   - It is widened from "the worker only" to single-process jobs: the worker first, then `fchem` internal-exec child
     kernels. The `prlimit --as` mechanism and the no-descendant contract apply equally to a single-process child
     kernel, and those kernels are equally blocked (§46.6 rule 5).
   - It adds that an address-space limit bounds the process's resident memory from above, but not page cache or
     kernel memory. This is the reason it is weaker than charged memory (§46.6 rule 4).
   - It adds a qualification bar: "a class that cannot detect an escape does not qualify".
   - The fail-closed default keeps the gates `Unavailable`.
6. **V6-01, BD-082 No-runner form (new text).**
   - Rule 14 needs a recorded status for G-WK-01 when no host can run it. BD-082 is the bead that records G-WK-01 and
     G-WK-07.
   - The form records both as `Unavailable` with KILL-WK-03 and its fallback, still runs the fail-closed tests, and
     writes the existing G-WK-01 miss branch (the same gated set) with that status. It mints no new §56.7 branch, so
     the DAG projections are unchanged.
7. **V6-02, PD-250 and the scaled arms.**
   - *One meaning for PD-250.* The audit uses PD-250 for two things: the scaled arm in (b) and (c), and the
     misscheduled arm in (d) and (e). PD-250 now means only the planted arm that would itself break RULE 1.1, scheduled
     on a host class without a qualified boundary, which the battery planner must refuse. The scaled arms are honest
     fixtures, not planted defects.
   - *The watchdog threshold.* §46.3's watchdog and BD-183 now kill at "the job's contract memory, at most TARGET
     14 GiB". With the fixed 14 GiB threshold, a 2 GiB fixture against a 1 GiB contract would never be stopped, so the
     scaled arm could not pass.
   - *The fixture holds its pages.* It "touches and holds" its 2 GiB. Untouched allocations are not resident, so the
     RSS sampler (Linux `/proc`, macOS `ps`) would see nothing.
   - *A scaled non-checkpointing arm too.* The non-checkpointing kernel also gets a scaled macOS arm: a fixture loop
     against a short wall contract. A full non-checkpointing child is not bounded by construction, so §46.6 refuses it
     on `macos-dev`.
   - *Exit backstops.* Each fixture has its own exit backstop, so it stays bounded by construction even if the kill
     path fails, and the arm checks that the group kill ends it before the backstop.
   - *"Qualified host class".* BD-183 says "on a qualified host class only", not "`linux-cgroup2` only", since a
     `linux-rlimit` class would also cap a 20 GiB single process.
   - *The same defect in G-SUB-100.* G-SUB-100's battery includes fork-bomb and memory- and swap-exhaustion arms, so
     §46.6's G-SUB-100 paragraph and the §50.1 G-SUB-100† row now run only scaled fixtures on `macos-dev`. Their
     unbounded arms are refused there (PD-250).
   - *BD-183's No-runner form.* It names the arms that close the bead: unit tests, G-SUB-09's runtime arm, the scaled
     arms and KILL-SUB-03. The full-size arms and the e2e are recorded `Unavailable`.
8. **V6-03, §21.3.** The audit's text made `fchem-runtime` apply RULE 1.1 to builds and tests. It does not: §46.5
   bounds them with rch, `[build] jobs = 8`, test-thread caps and `timeout`. The sentence now separates the two.
9. **V6-06, OPEN-SUB-103 default.**
   - The audit made the unverified `dsr quality` hosting path the fail-closed default. A default must be what holds
     while the question is open.
   - The row keeps `dsr quality` as the chosen path, [U] until BD-603 runs it once. Until then the adapter runs on the
     owner's host through rch, which is the existing default.
   - §47.6 DESIGN item 2 ("How DSR hosts it") was rewritten to agree. It was residue that the audit gave no text for.
10. **V6-08, the `RunReceipt` struct.**
    - `replay_of: Option<RunReceiptRef>` replaces `Option<RunId>`. `RunId` is the pre-execution intent hash (§42.8),
      and a replay has its own intent and `RunId`.
    - `envelope: ResourceContract` replaces `Envelope`, the §46.7 type.
    - `processes` and `storage_bytes` are added (§46.7 currencies).
    - `charged_mem_peak` becomes `Option<MemPeak>`, because `macos-dev` has no charged memory (§46.6).
    - `enforced: EnforcedLimits` (§46.6 rule 3: `{host_class, mechanism, memory, cpu, pids, kill}`) replaces the
      separate `enforced_by` and `host_class` fields.
    - `attempts: Vec<ExecutionAttemptId>` replaces a `u32` count, since each attempt keeps its own `ExecutionReceipt`
      (§42.8).
11. **V6-11, §6.7 row.** The rule cell names all five §45.5 properties, adding numerical semantics (weakest input) and a
    stochastic estimand declared per operation, never inferred. The audit's cell omitted those two.
12. **V6-11 residue, §29 passport JSON.**
    - `"determinism":"C1"` became `"properties":{"numerical":"EmpiricalEstimate","replay":"same-isa"}`.
    - Under §48.8, C1 is either `cross-isa` (`Deterministic`) or `same-isa` (`DeterministicPerIsa`). The weaker reading
      was taken.
    - The value is `Estimated` with an SR2 blocker, so its numerical semantics are an `EmpiricalEstimate`.
13. **V6-12, §49.1.** The proposed `determinism` text records B6's `statistical` "in a `stochastic_estimand` field",
    but the schema had no such field. A `stochastic_estimand` row was added (`null` or the §45.5 estimand with its
    evidence refs; checked under §49.3 rule 4). Both §49.2 example rows gained `"stochastic_estimand": null`.
14. **cc_4-06.**
    - "or a scientific-admission failure" is added to the KILL-WK-03 arm. Under ADR-112 (§43.4, §43.5), KILL-WK-03
      covers identity, attestation, numerics, domain, unbounded-resource and availability failures, not only R002.
    - The provenance is "(ADR-112; R4 review)".
15. **cc_4-09.** The Default-inputs bullet adds the rule-14 consequence. Under the stress inputs (no qualified Linux
    runner), the schedule holds every worker and child-process arm on that resource and reports M1's exit in its
    fail-closed worker form, with the worker gates `Unavailable`. OPEN-PORT-100's fail-closed default was aligned.

## 3. Counts affected (for the consolidation pass; no summary count was edited)

- App. K `### OPEN — Open items (132)`: +1 for OPEN-SUB-170.
- The §53 OPEN register: +1 row (OPEN-SUB-170†), wherever §0.6.1 or another summary counts it.
- App. K `### PD — Planted defects (108)`: +1 for PD-250. PD-251…253, minted by others from the same audit block, are
  extra.
- Part VII section map, row 48: "108 planted defects across the plan (App. K)": +1 for PD-250.
- §49.1 row schema: +1 field (`stochastic_estimand`). No count of the schema's fields was found.
- No gate, kill, ADR, invariant, refusal code or bead was added. Bead and edge counts are unchanged.

## 4. Cross-integrator notes

1. **I-EV (cc_4-01).** The Part I propagation row (around plan line 939) still lists "determinism class" among "the
   ordered axes (numerical kind, colour, ER rung, determinism class)". Under ADR-107 and INV-SUB-12 as now amended,
   only replay scope is ordered. "replay scope" would agree.
   - The glossary "Determinism class" row ("the weakest owner wins") is consistent with replay scope. I left it.
   - I edited only the glossary RunReceipt row, which V6-14 targets.
2. **I-SUB (BD-081).** BD-081 has no no-runner form in the current text (no occurrence of `Unavailable`), although the
   I-SUB log says it uses the status. Its live spawns, G-WK-05, G-WK-100's process transport and G-SUB-106's pipe arm
   all need a qualified runner (§46.1), and its KILL-WK-03 form runs only on the G-WK-00 failure branch. Suggested
   form:
   > The golden-frame and lab-replay arms run; the live arms are recorded `Unavailable` (§46.1) and listed deferred,
   > never PASS.
3. **I-SUB (BD-606).** "G-SUB-100's battery (… a fork bomb …) on each host class, both arms" would run unbounded
   planted defects on `macos-dev`.
   - §46.6's G-SUB-100 paragraph and the §50.1 G-SUB-100† row now say that only scaled fixtures run there, and that
     the unbounded arms are refused (PD-250). BD-606 should say the same.
   - Its No-runner form should record the `linux-cgroup2` arm as `Unavailable`.
   - If OPEN-SUB-170 is answered yes, BD-606 also gains a `linux-rlimit` arm, and `prlimit` joins
     `registries/trusted-boundary.toml`.
4. **I-SUB (BD-026, agy_1-08).** §44.5 now lists `ps`, `timeout`, `rch` and `sbh` as external OS tools (V6-05).
   BD-026's declared set is `git`, `dsr` and `kill`, and BD-606 adds `systemd-run`. The bead that declares `ps` and
   `timeout`, which BD-183's watchdog uses, is still to be chosen. I did not add the declaration to BD-183, to avoid
   crossing I-SUB's trusted-boundary design.
5. **I-SUB (rule 10).** The §44.5 and §45.5 `CONTRACT.md` heading question touches the glossary "Determinism class"
   row, which cites FrankenSim's `## Determinism class` heading. Whatever heading I-SUB fixes should be reflected there.
6. **I-DEL (§54.3, BD-142).** M1's acceptance text and the G-WEDGE-01 gate record (BD-142) should name the no-runner
   exit. Under OPEN-SUB-100 and OPEN-SUB-170 at their defaults, the worker gates are `Unavailable` and M1 exits on its
   KILL-WK-03 fallbacks, with that branch recorded (§46.1, §37.5 row 1, §54.16 Default inputs, BD-082 No-runner form).
7. **I-DEL or consolidation (§56.7).** BD-082's No-runner form writes the existing G-WK-01 miss branch with
   G-WK-01 `Unavailable`, rather than minting a new branch, so `check_beads_dag.py`'s projections are unchanged. A
   distinct "no-runner" branch in §56.7 would be a DEL decision.
8. **Consolidation.**
   - G-PORT-102's On-fail ("Dates are reported under the stress scenario") is consistent with the new default and was
     left alone.
   - The App. K FCHEM-WK-DETERMINISM-UNMET text ("requested determinism class") is kept as the adapter-boundary term,
     which V6-14 permits.
