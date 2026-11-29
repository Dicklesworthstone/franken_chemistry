# R6X engineering integration — K-ENG

Compared the assigned entries with PLAN_R5 and the live plan, including the summary's central diagnosis and
engineering section. The plan has no product workspace yet. The verification below consists of read-only
source inspection, arithmetic and protocol models, disposable Git fixtures and plan checks. The acceptance
arms on production runners and filesystems are implementation obligations.

| Item | Priority | Type | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|---|
| R07 | P1 | Contract risk | Applied with correction | §0.6, §41.7, §50.1, §56.2 | — | Historical FrankenSim commit resolves locally. Public retrieval and clean consumer qualification are separate claims. |
| E01 | P0 | Definite conflict | Applied | §42.5, §43.2–3, §46.6–8, §50.1, §56.4, App. J/K | — | Lineage owns the OS group. Batch leases and reaping have different lifetimes. |
| E02 | P0 | Definite conflict | Applied | Part 0, §21.3, §46.1/5, §50.1, §53.1, §56.2/4 | — | BD-003 adds early build admission without a BD-183/606 edge. |
| E03 | P1 | Contract risk | Applied | §42.2/6/7, §46.7, §50.1, §56.3/4 | — | Explicit bounded profile and production saturation. |
| E04 | P1 | Definite mismatch | Applied | §46.6–7, §50.1, §53.1, §56.3/4, App. J | — | Kept the instantaneous interpretation. Affinity, bandwidth, process count and kernel tasks are distinct. |
| E05 | P0 | Definite error | Applied | §42.5/8, §50.1/2, §56.4, App. J | — | The R5 gate already allowed an unACKed result to be absent or complete. Retry now resolves the committed key. |
| E06 | P1 | Contract risk | Applied | §42.8, §46.4, §50.1, §55.1, §56.4, App. J | — | Chose the immutable-segment alternative with a synced atomic head pointer. |
| E07 | P1 | Contract risk | Applied | §42.3/5/8, §43.3, §46.4/6, §50.2, §56.4, App. J | — | Bounded client response, OS reaping and durable commit tracked independently. |
| E08 | P1 | Contract risk | Applied | §41.7, §47.6, §50.1, §56.3/4, App. J | — | Immutable closure, fresh or attested output, read policy and separate reproducibility evidence. |
| E09 | P1 | Contract risk | Applied | §47.6, §50.1, §53.1, §56.2/3/4, App. J | — | DSR keeps its candidate-pinned checkout. Installed policy/verifier and protected writer grant promotion authority. |
| E10 | P1 | Definite error | Applied | §47.6, §50.1, §56.2/3, App. J | — | Chose bare integration plus detached review and a two-ref transaction. |
| E11 | P1 | Contract risk | Applied | §43.2/6, §46.4, §50.1, §56.4, App. J | — | Separate bounded control socket, observation receipt, data deadline and incomplete-frame disposal. |
| E12 | P1 | Definite error | Applied | §43.2–4/6, §50.1, §56.4, App. J/K | — | Completed same work, termination and logical-prefix replay have separate predicates. |
| E13 | P1 | Contract risk | Applied | §42.6, §43.4, §46.1, §50.1, §54.3, §56.4 | — | Production tests at selected pin/profile. BD-183 still records availability, and BD-606 qualifies live execution. |
| E14 | P1/P2 | Contract risk | Applied | §42.8, §46.6, §53.1, §56.4, App. J | — | Stable job identity and fenced unresolved residue. |
| E15 | P2 | Definite error | Applied | §46.7, §50.1, §56.3 | — | Interval equality at declared precision and explicit conservative unknown charges. |
| E16 | P2 | Definite error | Applied | §54.16, §50.4, §56.3, App. J | — | Feasibility and objective monotonicity under capacity increase. |
| E17 | P2 | Enhancement | Applied | §46.5–8, §50.1, §54.16, §56.3/4, App. J | — | Approved larger host pool admits independent lineages only. |
| E18 | P2 | Enhancement | Applied | §54.16, §50.4, §56.3, App. J | — | Operation calendars and receipts measure review, authority and rework. |
| E19 | Ambition | Enhancement | Applied | §37.6, §43.5, §50.2, §56.6 | — | Names X01's compiled swelling work as the first M3 consumer, via A03/SRP and the worker. |
| E20 | P1/P2 | Enhancement | Applied | §29.6–7, §42.8, §50.1, §54.3/16, §55.1, §56.4, App. J/K | BD-675, FCHEM-SUB-STORE-RESTORE-INCOMPLETE | M1 restore qualification can exit with a deferred disposition and restore fenced. |

## Verification evidence

- **R07, FrankenSim.** Read-only `git show` at `fc82b4ab2ecdd38a47aab309cd0e8321953a50dc`. SHA-256 of
  `crates/fs-thermochem/CONTRACT.md` is `35417accff57489d32954130c2627756217cd3b4e9a360daa3bb4ba27fb64eab`.
  SHA-256 of `crates/fs-evidence/src/admitted.rs` is
  `19b29dcb353546af69b340149999bc994e649e392e643248546ab803d6965062`. The LICENSE identifies MIT with the
  OpenAI/Anthropic rider. Also verified the plan's later observed `819d36bd96a13087f08802f16c4de0148db36554`,
  `crates/fs-la/build.rs:305–349`: receipt or explicit salt is required. File SHA-256
  `b0b5217a7390738583c8621d4d291d49305bb97a7e9f77f57493c732186d172d`. Neither drafting revision is a
  substitute for a production pin and its probe receipt.
- **E03, E07, E13, Asupersync.** Read `9c64d5d890577de8d5ae414adf8250c14bc196bd:src/runtime/builder.rs`
  near 3192–3243 and 5090–5137. Native blocking defaults to a maximum of 512, default admission is unbounded,
  zero workers can run work inline, waiting submitters are outside the pool queue cap, and cancelled captures
  can remain until retired. Shutdown timeout bounds the caller's wait. Read the commit message and
  `src/runtime/builder_inline_tests.rs:6891`, the parked-child root-join regression. The commit reports that its
  final version and tests were unrun in that session. The plan's production revision remains to be selected.
- **E08, E09, DSR.** Read `e58169f330499c1e3c9240386780268ce8204107:src/quality_gates.sh` around 152–204,
  395–407, 688–690 and 732–775. DSR invokes configured commands and compares endpoint snapshots, with ignored
  outputs outside the snapshot inventory. The Cargo Book's build-script contract confirms script execution and
  preserved OUT_DIR contents. [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)
- **E01, E04, E14.** Linux documents memory ownership after migration, quota per period and the pids controller's
  kernel-task count. Recovery uses the qualified launcher's stable identity rather than requiring first-party
  unsafe FFI. [Linux cgroup v2 documentation](https://docs.kernel.org/admin-guide/cgroup-v2.html)
- **E06.** The torn-append model is consistent with documented garbage in an extended journal. The Python record
  model used 3 × 44 bytes and mutated the middle payload at byte 52. Of the 133 cuts including the complete
  input, all 45 cuts from byte 88 onward kept the two previously published commands when the head still pointed
  there. All 132 cuts before a complete published three-record closure refused. An intact three-record closure
  parsed as three and middle corruption refused despite a valid-looking successor. SHA-256 here is the fixture
  checksum. The plan's store identity stays BLAKE3. [SQLite atomic commit, §6.2](https://www.sqlite.org/atomiccommit.html)
- **E10.** Git 2.54.0 in `$TMPDIR/R6X-K-ENG`: CAS advanced HEAD to `candidate` while the file still contained
  `base` and porcelain printed `M  file.txt`. The bare transaction installed both refs at
  `c5f804db925e344683e4c4e074890f646c705ee6`. A stale base returned 128 and left both refs there.
  A linked clean worktree and the same worktree made dirty were both listed as attached to `refs/heads/main`,
  demonstrating why bare status alone is insufficient. [Git update-ref](https://git-scm.com/docs/git-update-ref)
- **E15–E20.** Python ran from `$TMPDIR/R6X-K-ENG`. The E16 integer enumeration found no eligible 9-unit
  schedule at A=1 and no 8-unit schedule at A=2. At their optimal horizons it found 8 and 21 schedules
  respectively, with d starts in {4, 5, 6} in the latter set. E20 also checked a one-record derived SQLite
  projection and the missing digest produced by withholding its payload. These are bounded oracles and fixtures.

## Test decidability

| Item / acceptance arm | Defect → failing outcome | Honest → passing outcome | Separating rule |
|---|---|---|---|
| R07 / G-SUB-01 | Missing exact object while HEAD exists, or substituted digest → 0 compile dispatches and typed unavailable/refusal. Changed closure with old receipt → 0 accepted old receipts. | Exact authorized source and patches verify, then 1 qualified pinned API probe exits 0. | Full checkout, licence and patch record match, plus exact-closure compile receipt. |
| E01 / G-SUB-100 | 512 MiB warm cache moved between groups and 256 MiB new work attributed → 256 MiB in new boundary and 512 MiB charged elsewhere. Killing A's boundary also kills B. | With a 1,024 MiB contract, one boundary retains 512 + 256 = 768 MiB. A commits while B continues. Group crash/restart produces exactly one charge or explicit unknown for each affected lease. | One group owns every resident page and no unrelated lease dies on ordinary terminalization. No duplicate or unowned charge across two reconciliations. |
| E02 / G-SUB-100 build | Two 70 MiB descendants against 128 MiB request 140 MiB. Unqualified launch starts a script, or nine runnable/task admissions cross an eight-slot fixture cap. | Qualified build contains and charges the planted arms, 60 MiB honest build exits 0, and unqualified path emits 0 script-start markers. | Apply the OS boundary before script execution, check aggregate resource and teardown receipts. Cooperative exception fails the hard-qualification arm. |
| E03 / G-SUB-09 saturation | Native defaults permit 512 blocking threads and no pending ceiling. With 2,048 retained 64 KiB captures, retaining them all is 131,072 KiB. An inline fallback or shared saturated handoff lane violates control progress. | Two running, eight queued and eight waiting retain at most 1,152 KiB, with the other 2,030 refused or backpressured without retaining captures. Cancellation and handoff meet fixture deadlines during saturation. | Measure effective config, counts, captured bytes including cancelled work, total runnable grants and control progress. Reject the default or inline profile. |
| E04 / G-SUB-100 host | 16 eligible CPUs consume 800,000 CPU-µs in 50,000 µs under a 100,000 µs period. One process with 9 kernel tasks breaches an 8-task grant. | At most eight eligible CPUs in the fixture; kernel task creation past 8 refuses, while the receipt still reports one process. | Verify non-widenable CPU eligibility; measure quota/period, tasks, threads and process count separately. |
| E05 / G-GYM-100 | ACK-loss redispatch adds at least one evaluation and a second charge, or treats an orphan as committed. | Commit key once, suppress ACK, restart, then both clients return the same digest. Evaluation counts across initial plus retries are 1, 0, 0 new. A blob without published command stays orphaned. | Command presence at the verified head decides retry, independent of transport ACK. At most one outcome and one associated nonce/alpha/lab charge. |
| E06 / G-SUB-104 | Short write, torn sector or interior corruption accepted as published state, or a published nonce spent twice. Fixture middle-byte flip rejects the three-record chain. | All 45 unpublished-tail cuts after the two-record prefix recover two; intact three-record closure recovers three. Published short variants refuse (132/132). Rebuild produces identical query state. | Verify the entire chain reachable from the atomic head and the command transaction. ACK only after durability; unpublished suffix has no authority. |
| E07 / G-GYM-100 | At a registered 100 ms test deadline a 1,000 ms sync stalls the response, or the response frees an unresolved grant and dispatches attempt two. | The same stall returns pending by 100 ms with one reserved grant and zero new dispatches. Healthy or subsequently reconciled state commits one terminal outcome. | Verify the typed response deadline, durable intent, reaping and commit status, reservation through restart, and exactly one eventual terminal result. |
| E08 / G-SUB-103, G-WK-101 | Endpoints both hash to the SHA-256 of `base` beginning `cae66217` while the transient read hashes as `d67e2e94…`. Hidden sibling or stale OUT_DIR changes output without changing declared input closure. | Mutation cannot influence an accepted immutable snapshot. Reads deny or bind to the versioned closure. Two clean builds produce the declared matching products. | Independently check the allowed input/read closure, cache freshness or attestation, and artifact identity. Equal output alone cannot pass hermeticity. |
| E09 / G-SUB-103 | Candidate exits zero, omits one of two required controls or forges matching hashes. Protected matching receipts number 0 in the forged case. | Both controls have protected passing receipts (2/2). An upgrade has old-root authorization and passing migration controls. | Installed policy enumerates required outcomes under real principal boundaries. Advancement requires the trusted writer and every mandatory receipt. |
| E10 / G-SUB-103 | Direct CAS on clean main gives `candidate/base/M  file.txt`. A bare repo can still have an attached linked checkout. | In zero attached-main worktrees the bare transaction advances both refs. Stale expected base exits 128 with neither changed. Clean, dirty and linked checkout fixtures refuse without index/file changes. | Protected bare repo, no attached main checkout under the serialized invariant, matching old ref and atomic publication. |
| E11 / G-WK-100 | A 64 MiB frame paused at 32 MiB still needs 33,554,368 bytes even if 64 Cancel-sized bytes follow on the same stream. A saturated data queue has zero slots. | Healthy reserved control observes cancellation in both data stalls. Stalling control itself exercises the fenced timeout branch. Incomplete data starts zero evaluations in every arm. | Independently stall partial data, the queue and control. Require observation for data-only stalls and controlled timeout for a control stall. |
| E12 / G-WK-100, G-WK-06 | At a 100 ms deadline, a 120 ms attempt compared to a 90 ms completion spuriously fails digest parity. A bit flip 42 → 43 really changes the completed digest. | Completion twins match; the delayed twin reports termination; a cancel at item two reproduces a two-item logical prefix of a four-item work unit. | Same science closure and completed work for full digest equality, registered checkpoint for prefix equality, termination contract otherwise. No partial aggregate admission. |
| E13 / G-SUB-09 production | Plant the pre-fix parking behavior with two live children at ordinary healthy shutdown. The normal variant fails if it claims quiescence or remains stalled. | Healthy mode has zero live descendants and one ledger commit; explicit shutdown stall returns pending without successful closure. | Both paths must pass for each supported profile, storage mode and scheduler topology on the selected pin. The healthy test must fail the old semantics. |
| E14 / G-SUB-100 restart | Numeric identifier 123 appears again under a different nonce. Numeric-only lookup would signal it. Stale boot handle must not match. | Replacement gets 0 signals. Genuine identified survivor is terminated and charged once, including repeated recovery. Unknown residue keeps its grants. | Boot, instance, protected namespace and stable handle must match before signaling. Persistent lease accounting must be idempotent. |
| E15 / G-SUB-101 | For the stated fixture, always-zero returns 0, sum-of-wall 14, dropped final nonempty interval 9, double-charge mutant 12, restart-gap omission 11 when 14 is owed. | Observed union 11 and CPU sum 6; unresolved 3-second gap yields 14 with 3 estimated. An observed 4 against reservation 3 stays an overrun. Splitting a contiguous lease preserves union. | Compare exact clock-tick union and CPU sum. Mark full unknown reservation and reject clipped overruns or undercharge. |
| E16 / G-PORT-102 | Per-bead non-regression rejects all 21 nine-unit solutions because d can only start at 4, 5 or 6. A reported makespan of 11 as improvement also fails. | A=1 gives 10, A=2 admits the prior plan and improves to 9 with d later. | Enumerate schedule feasibility and the unchanged objective. Heuristic must retain the prior feasible incumbent. |
| E17 / G-SUB-101, G-PORT-102 | Same-lineage split requests 16 against cap 8, or two independent 8-core grants attempt to use a host authorized for 8. | Two independent 8-core lineages fit 16 authorized cores, with disjoint slots and both remaining currency checks passed. | Check both ledgers atomically and validate lineage identity and scheduler-slot/allocator agreement. |
| E18 / G-PORT-102 | Four simultaneous reviews on one slot, or one owner held 504 h for a one-hour ruling, yields an infeasible or falsely scarce schedule. | One-hour reviews start at 0, 1, 2, 3 h (three initially queue). A one-hour ruling and external wait release 503 owner-hours, enabling unrelated eligible work from hour 1. | Verify calendars and prerequisites per operation, compare forecast with observed receipt lead times and expose review bottleneck. |
| E19 / G-GYM-102 | Wrong-sign adjoint makes one inner product −16 instead of 32; tag at a kink says smooth, or wrong units/checkpoint are accepted. Equal-budget decision with no loss improvement misses. | Analytic y=2p+3q gives JVP 8 and duality 32=32; all three centered differences equal 8. abs(p) at zero has sides −1 and 1. Fixture decision loss 4 → 1 under equal spend is a positive control. | Use 10⁻¹² normalized numeric tolerance and exact identity/units. Separate fixture arithmetic from the first scientific consumer's preregistered fixed-budget decision test. |
| E20 / G-SUB-104 restore | Missing required digest (one in fixture), stale authority continuation, reset budget to 120, duplicated nonce or restored withdrawal all block activation. | Query and derived index reproduce one committed fixture row and digest. A checkpoint with spend 40 plus a later journal charge of 20 restores 60 spent and 60 remaining against cap 120. Consumed nonce stays spent, both withdrawals stay in force and one intent reconciles once. | Verify the full rights-bound closure and serialized authority/accounting at the restored tip and continuation, then compare queries, science and spend before enabling the writer. |

## Residue sweep

Each expression below was searched across the entire live plan with `rg -n -i`, including summary tables, gates,
kills, OPENs, milestones, beads, glossary and Appendices E/J/K. Remaining matches for current terms were checked by
section, and the obsolete Git command is retained only as a historical source observation.

| Items | Search expressions | Result |
|---|---|---|
| R07 | `fc82b4ab|819d36bd|FRANKENSIM_PIN|branch HEAD|exact source` | Historical citations stay source observations. §0.6, §41.7 and the week-one rows now require source closure and compile receipt. |
| E01, E04, E14 | `one cgroup per|per-attempt cgroup|session per|cold start.*first|memory\.max|process limit|historical.*pgid|every job ends` | Corrected worker/run ownership, host tables, BD-606, ADR-100 and INV-WK-10. The live supervisor may use its verified handle. |
| E02, E03, E13 | `bootstrap|thread caps|cooperative caps|builds and tests|G-SUB-09|RuntimeProfile|no copy exists` | Corrected Part 0, §21.3, §46.1/5, week-one probes, G-SUB-09 and M1 production qualification. §53.2 historical wording is a cross-integrator note below. |
| E05–E07, E20 | `acknowledged prefix|unacknowledged result|head.log append|four-step|bounded.*finalizer|no job outlives|unACKed|store-restore-incomplete` | Replaced delivered-ACK authority, append-only loose framing and unconditional close. The surviving ambiguous unACKed branch permits a complete verified commit or absence. New restore refusal is registered. |
| E08–E10 | `snapshot|OUT_DIR|xtask dsr-qualify|main.*update-ref|clean-candidate|before/after` | DSR endpoint checks stay as separate evidence. Candidate snapshot, installed verifier, protected receipts and bare CAS agree with beads and ADRs. |
| E11–E12 | `dedicated .*stdin|dedicated control reader|timing changes leave|scientific digests identical|same.scientific digest|INV-WK-07` | Removed single-stream cancellation assumptions and unconditional timing parity from the worker, gates and BD-110. CLI/MCP same-input semantic parity stays scoped to its own corpus. |
| E15–E18 | `never exceeds the union|live grants sum|8.core grant pool|adding capacity never|start times|resource edge|holds.*while it runs` | Replaced the weak accounting property, global host cap and overstrong schedule property. Review and active owner time now have calendar occupancy. |
| E19 | `in.process cross.scale|unimplemented until|fchem.cap.sens|finite differences` | Worker remains isolated, and the typed sensitivity path has a consumer and M3 gate. |

## Counts affected

- K-ENG adds one M1/WP-21 bead and two dependency edges: BD-675 → BD-084 and BD-109 → BD-675. The second edge consumes a
  disposition. It neither requires early product recovery qualification nor pulls any M2 work into M1. At the isolated
  K-ENG graph delta the total was 258 beads, with 95 at M1, and 673 edges. The checker found no change to the 35-member
  WP SCC or the 7/27/41/51 chain lengths at that point.
- One canonical SUB refusal with no alias, plus its Appendix K row. Recount the §29.6 SUB/canonical totals and K
  group/overall totals. The bead has its owning §56.4 row and one explicit Appendix K row. Existing gates, kills,
  milestones and algorithms keep their IDs. One M3 delivery row was added for sensitivity work.
- Graph and citation verification receipts belong to the live shared plan at the time of the checks. Counts in
  summary prose are for consolidation.

## Cross-integrator notes

- **K-GOV, R02 and ED-21.** §29.7 uses the existing integrity/coverage and registered invalidation semantics.
  Restore cannot recreate a withdrawn grant. Preserve that linkage as the status schema is finalized.
- **K-GOV, R06 and ORDER.** §54.16 consumes BD-600/ADR-117 and BD-601 retains the dependency. The newly declared
  BD-109 → BD-675 policy record needs to be emitted by the authoritative schedule specification. Keep owner packet
  prose in step: the sentence in §53.2 saying “no copy exists in `franken_chemistry/`” is now historical because the
  supplied AGENTS.md states RULE 1.1. The execution design already reads the current rule.
- **K-SCI1, X01.** §37.6 identifies compiled swelling as the first scientific consumer of typed sensitivities; keep
  its forward/backward checkpoint and law-closure linkage in the compiler's demonstration.
- **K-DATA, X08.** Any contributed executable capability needs the installed trust root in §47.6 and rights
  checks in §33.7. Recovery archives and redistributable replay capsules have different scopes.

## Integration checks

- The live bead DAG reports 75/75 branch projections passing, no orphaned beads or cycles, and no work-package
  draws-on mismatch. The ID check reports no duplicate Appendix K rows and no undefined K-ENG additions.
  Its other undefined references include known source identifiers and in-progress peer ranges.
- R3X coverage is 99/99. R6X coverage finds all 21 assigned citations and dispositions. Global R6X coverage
  remains open while other integrators finish their partitions. `git diff --check` passed.

PASS R6X K-ENG DONE

## Final re-verification (by proxy)

Done on K-ENG's behalf by Claude (Opus 5.5) because the Codex session reached its usage limit. The plan was not edited.
The live plan was 16,864 lines, SHA-256 `7d5c900e5bb02bb140e6a4a32602a62c997987baf36070a70dc2872862f9b26d`.

**Method.** The source of truth is K-ENG's own Codex session record, the file
`~/.codex/sessions/2026/11/28/rollout-2026-11-28T18-20-33-…`.
- It contains 20 `apply_patch` calls:
  - 16 changed the plan, and one of them (call 068) also updated this log;
  - one (call 060) created this log;
  - three never applied. Call 029 failed `apply_patch` verification, which runs before any write. Calls 030 and 039
    threw on changed context before calling `apply_patch`.
- The 16 successful plan patches were re-evaluated with mocked tools and replayed in order onto a copy of
  `snapshots/PLAN_R6.md` (byte-identical to the 70e50de plan). All 146 hunks applied cleanly.
- The net K-ENG delta against PLAN_R6 is 113 change blocks: 407 lines added and 178 removed.
- No `planning/tools/` edit is described in this log or recorded in the session. `git diff 70e50de -- planning/tools`
  is empty.

**Edits checked: 113 of 113 net change blocks (146 hunks across 16 patches).**
- 112 blocks occur verbatim, contiguously and exactly once in the live plan.
- No added line is duplicated, and no added line has a lower live count than expected.
- None of the 178 replaced lines survives beyond its expected count, so no stale write restored PLAN_R6 text.
- The remaining block is App. J's ADR-119 row. K-ENG's clause is still there: "§29.7 store restore carries program
  closure, authority and spend … byte identity, semantic equivalence and authority" kept apart. K-DATA (X06, X08)
  later extended the row by its own log, adding the evidence-option map, the archive/capsule distinction,
  G-GYM-532/533 and the `R6X review, E20, X06, X08` provenance. This is a peer extension, not an overwrite.

**New IDs.**
- BD-675 is in §56.4 between BD-084 and BD-109, with its Appendix K row.
- Its edges are present: BD-675 depends on BD-084, and BD-109 depends on BD-675.
- `FCHEM-SUB-STORE-RESTORE-INCOMPLETE` is in the §29.6 SUB row (owning crate and code) and in §29.7, with its
  Appendix K row.
- Every K-ENG item keeps at least one `(R6X review, <ID>)` citation. Lines citing each item: R07 2, E01 2, E02 1, E03 2,
  E04 1, E05 2, E06 1, E07 1, E08 3, E09 2, E10 1, E11 1, E12 2, E13 1, E14 1, E15 1, E16 1, E17 1, E18 1, E19 3,
  E20 4.

**Checker results (live plan).**
- `check_beads_dag.py` exits 0 with `ALL OK`:
  - 258 beads (95 in §56.4) and 673 edges, cycle-free, with no orphans or phase-exit misses;
  - 75 of 75 branch projections pass, and every built-in R2–R5 negative control is refused;
  - no §55.1 draws-on mismatch, the WP SCC still has 35 members, and the chains are still 7/27/41/51.
  These match the K-ENG delta stated above.
- `check_plan_ids.py` exits 0: `dup_in_K=0`, `cycles=0`, `topo_order_violations=0`, `unknown_deps=[]`. Its 21
  undefined references are the known provenance identifiers. None is a K-ENG ID.
- `r3x_coverage.py`: 99 entries; 0 missing dispositions and 0 missing citations.
- `r6x_coverage.py`: 80 items across all six logs; 0 missing dispositions and 0 missing citations.
- `git diff --check` is clean.

**Mutated-plan controls.** This log names none of its own beyond the checker's built-in controls, which ran as above.
Two extra controls were run on scratch copies only:
- dropping the BD-675 row makes the checker exit 1 with `('BD-109', 'BD-675', 'missing')`;
- moving BD-675 below BD-109 makes it exit 1 with `('BD-109', 'BD-675', 'not-earlier')`.

**Edits reapplied: none.** No K-ENG edit was missing or partly overwritten.

PASS R6X K-ENG REVERIFIED
