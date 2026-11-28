# R3X audit V6: AR01–AR25 and the additional consistency corrections

Auditor V6. Read-only audit of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, which is byte-identical to
`planning/reviews/snapshots/PLAN_R3.md` (checked with `cmp`). Plan line numbers below are R3 lines; the review's line
numbers refer to PLAN_R2. The integrator logs are `R3X_I-AR_INTEGRATION.md` (all of it) and
`R3_agy_1_INTEGRATION.md` (I7, for AR05's bootstrap). R4-cc_4-01…10 are cited, not re-reported.

Upstream sources read, all read-only:
- DSR at `e58169f330499c1e3c9240386780268ce8204107`, the same file as `~/.local/bin/dsr`.
- FrankenSim at the plan's `819d36bd96` (via `git show`) and at its working checkout `1db0c116997d`.
- This host: macOS 27.0.1, arm64.

**Disclosure.** I ran `dsr ci` once. It printed `[ERROR] Unknown command: ci`, and it may have written a session log
under DSR's state directory. I ran no other binary except `ulimit` probes in throwaway subshells.

## 0. Re-verification of I-AR's four corrections

| Correction | Verdict | Evidence |
|---|---|---|
| AR01: macOS has no hard per-job memory cap; `RLIMIT_RSS` is advisory; only a delegated `linux-cgroup2` runner is hard | **Correct** | This host is macOS 27.0.1 arm64. Under bash, `ulimit -v` and `ulimit -m` each fail with "cannot modify limit: Invalid argument" (zsh reports `-m` as a bad option). `man 2 setrlimit` says RLIMIT_RSS means "if memory is tight, the system will prefer to take memory from" larger processes. The plan's §46.6 FACT holds. The *consequence* is not propagated, so findings V6-01 to V6-03 apply |
| AR04: DSR has no `ci` command | **Correct** | The dispatcher (`dsr`, about line 21870) routes `config`, `doctor`, `check`, `watch`, `build`, `release`, `fallback`, `quality`, `repos`, `health`, `prune`, `signing`, `status`, `report`, `version`, `canary`, `installer`, `sbom`, `slsa` and `docker`, and none of them is `ci`. The one probe returned "Unknown command: ci". The README's "Commands" list holds exactly the 14 the plan names. It omits `quality`, which is the natural host for the adapter (V6-06) |
| AR12: the fs-la `build.rs` depgraph receipt covers only the workspace that mints it | **Correct** | At `819d36bd96`, `xtask/src/main.rs:8386` takes the root from `CARGO_WORKSPACE_DIR`. `depgraph.rs` `cmd_depgraph_receipt` (:85) derives the receipt twice and has a verify mode, and runs `cargo` with `current_dir(root)` (:1521, :1542). The receipt binds `Receipt.root` and `selection` (`depgraph_receipt_format.rs`, scope `single-root-normal-build-fs-la-closure-v2`). Separately, `fs-la/build.rs:304-324` parses any well-formed receipt and labels it `operator-observed-receipt` without checking that it describes the build in progress (V6-15) |
| §49.3: the boolean parser was fixed in FrankenSim `b46da54755` | **Correct** | `b46da54755` (2026-09-01) changed payload-less `Bool` to `Bool(bool)`, with `json_parser_preserves_boolean_values`. It is an ancestor of every plan pin. Rule 5's restriction, conformance test and retirement path are right; only the test's owner is missing (V6-25) |

**Does the plan state the AR01 consequence?** No.
- §46.6 admits on `macos-dev` "only kernels bounded by construction … no child processes", and any other unqualified
  host is treated "As `macos-dev`". §46.3 and §46.6 rule 5 put every worker, and every kernel not bounded by
  construction, in a child.
- OPEN-SUB-100's default is "None qualified".
- So under the defaults, no host can run the worker or any child kernel. That blocks G-WK-01, -05, -06, -07, -100,
  `J0-touch`'s worker stages and BD-183's process half.
- Part 0 item 9 and §46.1 never say so. KILL-SUB-03, OPEN-SUB-100 and §54.16 say the opposite ("journeys still run
  there") and name only BD-119 and BD-189.
- I-AR's consolidation note 9 ("M1 may exit with KILL-SUB-03 for macos-dev") holds only if the worker gates are
  recorded `Unavailable` (no eligible host). The plan never maps them that way.

## 1. Verdict table

| Entry | Verdict | Where it landed | Acceptance test(s) | Findings |
|---|---|---|---|---|
| AR01 | RESIDUE | §46.3, §46.6, ADR-100, KILL-SUB-03, OPEN-SUB-100, BD-183, BD-606, §0.4 item 9 | G-SUB-100, G-SUB-08 | V6-01 (High), V6-02 (High), V6-03, V6-04, V6-05 |
| AR02 | FULLY REFLECTED | §46.7, ADR-101, BD-602, CG5-04 | G-SUB-101 | (RunReceipt currencies folded into V6-08) |
| AR03 | FULLY REFLECTED | §46.8, §46.2, ADR-102, BD-602 | G-SUB-102 | — |
| AR04 | SUBOPTIMAL | §47.6, ADR-103, BD-603, OPEN-SUB-103, OPEN-SUB-12 | G-SUB-103 | V6-06 |
| AR05 | FULLY REFLECTED | BD-003 (memberless, `cargo metadata --no-deps`), BD-017 (lock, `--locked`), G-SUB-02 "measured from BD-017's first member" | G-SUB-02 | — |
| AR06 | RESIDUE | §42.5, §42.8, ADR-104, BD-084 | G-SUB-104 | V6-07 (Low) |
| AR07 | RESIDUE | §42.8, ADR-105, BD-607, CG4-03 | G-GYM-100, CG4-03 (PD-36, PD-200) | V6-26 (Low) |
| AR08 | RESIDUE | §43.2, §43.6, ADR-106, BD-110, G-WK-06, §29.6 G-GYM-14 | G-WK-06, G-GYM-14 | V6-08 (High), V6-09, V6-10 |
| AR09 | FULLY REFLECTED | §43.2, §43.6, ADR-106, BD-077, BD-081; §43.4 failure row (kind ratchet is not an extensibility criterion) | G-WK-100 | — |
| AR10 | RESIDUE | §45.1 INV-SUB-12, §45.5, ADR-107, BD-604, BD-062, §49.3 rule 4 | CG5-01, G-VV-103 | V6-11 (High), V6-12, V6-13, V6-14 |
| AR11 | FULLY REFLECTED | §45.3, §45.6, ADR-108, BD-609 | G-GYM-101 | — |
| AR12 | SUBOPTIMAL | §41.7, ADR-109, BD-079, BD-082 | G-WK-101 | V6-15, V6-16 |
| AR13 | RESIDUE | §41.6, ADR-109, BD-605, G-SUB-03 | G-SUB-105 | V6-17, V6-18 |
| AR14 | RESIDUE | §42.7, ADR-110, G-SUB-02, `registries/runtime-identity.toml` | G-SUB-02, G-SUB-106 | V6-19 (Low) |
| AR15 | FULLY REFLECTED | §47.7, ADR-111, BD-608, OPEN-OWN-100 | G-CLM-100 | — |
| AR16 | FULLY REFLECTED | §43.4, ADR-112, G-WK-01, G-WK-07, KILL-WK-01 amended, KILL-WK-03, §51.2, BD-082 | G-WK-01, G-WK-07 | — (BET-02 (570) is R4-cc_4-06; my sweep found no other performance-to-science residue) |
| AR17 | RESIDUE | §54.0 rule 2, §45.4, ADR-113, BD-062, BD-063, BD-600 | G-VV-100 | V6-20 |
| AR18 | RESIDUE | §54.0 rule 6, ADR-114, BD-311, §50.4, §51.1 | G-PORT-100, KILL-PORT-100 | V6-21 |
| AR19 | RESIDUE | §54.0 rule 7, ADR-114, BD-610, BD-123, BD-175, KILL-RUNG-01 scope | G-VV-101, G-PORT-101 | R4-cc_4-03 (cited); V6-22 |
| AR20 | FULLY REFLECTED | §37.6, ADR-115, BD-184, §56.6 | G-GYM-102 | — |
| AR21 | FULLY REFLECTED | §54.16, ADR-116, BD-601, OPEN-PORT-100; graph facts kept (§56.1) | G-PORT-102 | — |
| AR22 | SUBOPTIMAL | §56.7 item 6, ADR-117, BD-600 | G-VV-102 | V6-23 |
| AR23 | RESIDUE | §44.4, ADR-118, G-SUB-06, G-SUB-07, KILL-SUB-04 | G-SUB-06, G-SUB-07 | V6-24 (High) |
| AR24 | FULLY REFLECTED | §29.7, ADR-119, §56.6 M3 | G-GYM-103 | — |
| AR25 | FULLY REFLECTED | §45.5 rule 5, FACT on `fs_math::det`, ADR-107, BD-604 | G-VV-103 | — |
| Corr. 1 (§49.3 string enums) | SUBOPTIMAL | §49.3 rule 5 | (none named) | V6-25 (Low) |
| Corr. 2 ("one class per crate", "all ledger/wire/io Exact") | RESIDUE | §45.1 crate table note, BD-062, BD-604 | CG5-01 | V6-11, V6-13 |
| Corr. 3 (`forbid(unsafe_code)`, trusted boundary) | RESIDUE | §44.5 | INV-SUB-08 | V6-04, V6-05, V6-13 |
| Corr. 4 (full commit ids, fetched blob hashes) | FULLY REFLECTED | §41.7 "Portable source evidence", BD-605, BD-553 | G-SUB-105 (b) | — |
| Corr. 5 (OPEN count off by one) | GAP (accepted deferral) | I-AR: OPEN, reconciled by BD-600's first render (G-VV-102). App. K now lists 132 `OPEN-` rows, so the count must be regenerated in any case | G-VV-102 | — |

The review's two "should survive" lists, for my area, all survive:
- The base task graph facts (193 beads and 453 edges before the R1/R2 additions; §56.1, 11247).
- The tight-binding (TB) upper estimate (4,550 s = 75 min 50 s, 950 s over the cap; 3206, 3261–3263, 3728, G-RUNG-64).
- App. K's ID-uniqueness check.
- The exact-binomial figures (59/59 → 0.049508; 93 units; 1/16; G-GYM-07's tails).

## 2. Findings

### R3XA-V6-01 · High · AR01 · plan 175–177, 8931, 10243, 10413, 11070, 11072

**Problem.** The plan fixes the platform facts but not their consequence. §46.6 admits on `macos-dev` "only kernels
bounded by construction … no child processes", and treats any other unqualified host "As `macos-dev`". §46.3 and §46.6
rule 5 send every worker, and every kernel not bounded by construction, to a child. OPEN-SUB-100 defaults to "None
qualified".

Under those defaults, no host can run:
- the worker;
- G-WK-01, whose admission requires every job to stay within its `ResourceContract`, which is unenforceable here;
- G-WK-05, G-WK-06, G-WK-07 and G-WK-100;
- `J0-touch`'s worker stages (BD-130);
- BD-183's process half.

Four places contradict this or understate it:
- KILL-SUB-03 and OPEN-SUB-100 say "journeys still run there under cooperative containment".
- OPEN-SUB-100 and the §54.16 capacity row block only BD-119 and BD-189.
- §54.16 assigns "every local journey" to the macOS host.
- Part 0 item 9 and §46.1, the RULE 1.1 text, do not state what the dev host can and cannot run.

An implementer following KILL-SUB-03 would run worker sessions on the macOS host with no hard cap. One following §46.6
would find M1's worker gates unrunnable and no status for that case. KILL-WK-03 would then be misread as a worker
miss, although §54.0 rule 7 makes it `Unavailable`.

**(a) §0.4 item 9 (175–177).**
```old
   cumulatively. It is enforced by cooperative and sampled caps everywhere, and as a hard limit only by the OS
   execution boundary of a qualified host class, whose receipt states which limit was enforced (§46.6). Larger runs,
```
```new
   cumulatively. It is enforced by cooperative and sampled caps everywhere, and as a hard limit only by the OS
   execution boundary of a qualified host class, whose receipt states which limit was enforced (§46.6). The owner's
   macOS host has no per-job hard memory cap, so it runs only in-process kernels bounded by construction. The worker
   and every child-process kernel need a qualified `linux-cgroup2` runner, and none is qualified by default
   (OPEN-SUB-100; KILL-SUB-03). Builds and tests through rch carry cooperative caps only. Larger runs,
```

**(b) §46.1 (8931).**
```old
budgets are advisory (§42.1). Only an enforced cap is a law.
```
```new
budgets are advisory (§42.1). Only an enforced cap is a law. **Consequence (DESIGN; ADR-100; R3X review, AR01).**
No host this plan controls enforces the memory cap today. The owner's macOS host has no per-job hard memory limit
(§46.6), and no rch worker is yet qualified as `linux-cgroup2` (OPEN-SUB-100). Until one is, cooperative caps keep
the rule (`[build] jobs = 8`, thread grants, arena budgets, `timeout`), and receipts say so. Every job that is not
bounded by construction, the worker included, refuses `FCHEM-SUB-HOST-UNQUALIFIED` (KILL-SUB-03). The worker gates
are then `Unavailable` (no eligible host; §54.0 rule 7), never `MEASURED-MISS`, and §43.4's fail-closed rule
governs claims.
```

**(c) KILL-SUB-03 (10243).**
```old
| Hard-bounded heavy kernels refuse `FCHEM-SUB-HOST-UNQUALIFIED` on that host class or route to a qualified `linux-cgroup2` runner (OPEN-SUB-100); bounded-by-construction kernels and journeys still run there under cooperative containment (§46.6; R3X review, AR01) |
```
```new
| Every job not bounded by construction (§46.6 rule 5: every child-process kernel and every worker session) refuses `FCHEM-SUB-HOST-UNQUALIFIED` on that host class or routes to a qualified `linux-cgroup2` runner (OPEN-SUB-100). Only in-process, bounded-by-construction kernels and the worker-free journey stages still run there, under cooperative containment that the receipt states. Worker gates that no qualified host can run are recorded `Unavailable` (§54.0 rule 7), not as a KILL-WK-03 miss (§46.6; R3X review, AR01) |
```

**(d) OPEN-SUB-100 (10413).**
```old
| None qualified: hard-bounded heavy kernels refuse `FCHEM-SUB-HOST-UNQUALIFIED`, and KILL-SUB-03 is recorded for `macos-dev`. Bounded-by-construction kernels and journeys still run on `macos-dev` under cooperative containment | One G-SUB-100 run on one rch worker (BD-606) | M1 (BD-606); blocks heavy kernels (BD-119, BD-189) |
```
```new
| None qualified: every job not bounded by construction (every child-process kernel and every worker session) refuses `FCHEM-SUB-HOST-UNQUALIFIED`, and KILL-SUB-03 is recorded for `macos-dev`. Only in-process, bounded-by-construction kernels and worker-free journey stages run, on `macos-dev`, under cooperative containment. G-WK-01, -05, -06, -07 and -100 are recorded `Unavailable` (no eligible host; §54.0 rule 7), and §43.4's fail-closed rule governs claims | One G-SUB-100 run on one rch worker (BD-606) | M1, before BD-081's first worker spawn (BD-606); blocks every child-process kernel and the worker: BD-081, BD-082, BD-110, BD-130's worker stages, BD-183's process half, BD-119, BD-189 |
```

**(e) §54.16 capacity rows (11070, 11072).**
```old
| `linux-cgroup2` runner | A qualified Linux host (§46.6) | **Yes**; none qualified by default (OPEN-SUB-100) | BD-606, G-SUB-08's memory arm, heavy kernels (BD-119, BD-189) |
```
```new
| `linux-cgroup2` runner | A qualified Linux host (§46.6) | **Yes**; none qualified by default (OPEN-SUB-100) | BD-606, G-SUB-08's memory arm, every child-process kernel and every worker session: BD-081, BD-082, BD-110, BD-130's worker stages, BD-183's process half, BD-119, BD-189 (R3X review, AR01) |
```
```old
| Owner's macOS host | Development and timing | Shared | BD-009 and every local journey |
```
```new
| Owner's macOS host | Development and timing | Shared | BD-009 and the in-process, bounded-by-construction stages of every local journey; never a worker or child-process stage (§46.6) |
```

**(f) Optional new row after OPEN-SUB-100.** This gives an operator route if delegation is unavailable on every rch
worker. The ID comes from audit block 170; it is unused (grep: no `OPEN-*-17x` exists).
```new
| OPEN-SUB-170 | Can a Linux runner without a delegated cgroup v2 subtree qualify a narrower class for the worker only (`linux-rlimit`: the external `prlimit --as` per process, which Linux enforces as a hard address-space limit, a worker contract with no descendants, and an empty process-group scan before the terminal receipt)? Its memory promise would be "address space ≤ 16 GiB per process", which is weaker than charged memory per job (§46.6, ADR-100; R3X review, AR01) | operator | No: the worker waits for OPEN-SUB-100 | One G-SUB-100 run of the `linux-rlimit` battery (fork and `setsid` escape arms included) on one rch worker | M1, before BD-081's first worker spawn |
```

### R3XA-V6-02 · High · AR01 · plan 8955 (§46.3 Process row), 8963–8964, 9030, 9975, 11480 (BD-183)

**Problem.** BD-183 is the bead that builds the child-process path, and it keeps three pre-AR01 rules.
1. "A kernel estimated above the TARGET threshold (60 s or 2 GiB) runs in a child". This contradicts §46.6 rule 5 ("No
   estimate keeps a kernel in process … whatever its estimate says"). It keeps an underestimated kernel in process,
   which is exactly the failure AR01 named. §46.3's Process row says the same.
2. "a planted 20 GiB allocator … on every host class". On `macos-dev` the planted defect is itself a run above
   16 GiB on a host that cannot cap it, so the liveness test breaks RULE 1.1. §46.6 also admits no child processes
   there. §46.3's G-SUB-08 paragraph ("On a host class without a qualified boundary, the allocator arm records
   termination only") implies the same unsafe run.
3. BD-183 has no no-runner form. Under OPEN-SUB-100's default, its 20 GiB arm and its `J0-touch` child-stage e2e cannot
   run anywhere. Yet BD-606, which has a no-runner form, and BD-081 both depend on it.

This is a definite error, and no acceptance test covers it. The fix adds PD-250 from audit block PD-250…259 (grep:
unused in the plan).

**(a) §46.3 Process row (8955).**
```old
A kernel estimated above a TARGET threshold (60 s or 2 GiB), and every worker, runs in a child
```
```new
Every kernel that is not bounded by construction (§46.6 rule 5), whatever its estimate, and every worker, runs in a child; the 60 s or 2 GiB TARGET only flags an estimate for review
```

**(b) §46.3 G-SUB-08 paragraph (8964).**
```old
host class without a qualified boundary, the allocator arm records termination only and never claims that 16 GiB was
```
```new
host class without a qualified boundary, the allocator arm is the scaled one (a fixture child that allocates exactly
2 GiB against a declared 1 GiB contract, so it stays within RULE 1.1 by construction; PD-250), records detection and
termination only, and never claims that 16 GiB was
```

**(c) §46.6 `macos-dev` "Admits" cell (9030).**
```old
Only kernels bounded by construction: allocation bounded by their arena `bytes`, no foreign threads, no child processes. Anything else refuses `FCHEM-SUB-HOST-UNQUALIFIED` or is submitted to a `linux-cgroup2` runner |
```
```new
Only kernels bounded by construction: allocation bounded by their arena `bytes`, no foreign threads, no child processes, plus G-SUB-08's scaled fixture child, whose own allocation is bounded by construction (PD-250). Anything else, the worker included, refuses `FCHEM-SUB-HOST-UNQUALIFIED` or is submitted to a `linux-cgroup2` runner |
```

**(d) G-SUB-08 (9975).**
```old
on `macos-dev` it records cooperative containment and sampled detection, never a hard cap (§46.6, ADR-100; R3X review, AR01)
```
```new
on `macos-dev` it runs only the scaled allocator arm (a 2 GiB fixture against a 1 GiB contract), records cooperative containment and sampled detection, and never claims a hard cap. The 20 GiB arm runs only where the boundary is hard, and scheduling it on an unqualified host class is refused `FCHEM-SUB-HOST-UNQUALIFIED` (PD-250) (§46.6, ADR-100; R3X review, AR01)
```

**(e) BD-183 (11480), three replacements.**
```old
A kernel estimated above the TARGET threshold (60 s or 2 GiB) runs in a child (`fchem` internal exec mode, or the worker);
```
```new
Every kernel that is not bounded by construction runs in a child (`fchem` internal exec mode, or the worker), whatever its estimate (§46.6 rule 5);
```
```old
G-SUB-08's process half both ways (a planted 20 GiB allocator and a non-checkpointing kernel each stopped and charged; honest controls untouched) on every host class, with KILL-SUB-03 recorded per host class (OPEN-SUB-05);
```
```new
G-SUB-08's process half both ways (a planted 20 GiB allocator and a non-checkpointing kernel each stopped and charged; honest controls untouched) on a qualified `linux-cgroup2` host only, because elsewhere the planted defect would itself break RULE 1.1. On `macos-dev` the scaled arm runs instead: a fixture child that allocates exactly 2 GiB against a declared 1 GiB contract, which the sampler must detect and the group kill must end. PD-250 (a 20 GiB arm scheduled on an unqualified host class) is refused by the battery planner. KILL-SUB-03 is recorded per host class (OPEN-SUB-05);
```
```old
e2e: a `J0-touch` child stage under the watchdog with RSS samples in the JSON-lines log (R1 review) |
```
```new
e2e: a `J0-touch` child stage under the watchdog with RSS samples in the JSON-lines log, on a qualified runner (R1 review). **No-runner form** (OPEN-SUB-100 default): the bead closes on the in-process arms, the scaled `macos-dev` arm and the recorded KILL-SUB-03 disposition; the 20 GiB arm and the e2e are listed deferred with BD-606, never `PASS` |
```

### R3XA-V6-03 · Medium · AR01 · residue in summaries: 3764, 3890, 4552, 4935, 5147, 6804, 8030, 9545, 12182, 12990, 14463

**Problem.** Several summary statements still call RULE 1.1 "hard" or say it is "enforced" with no qualifier. Two
also define `FCHEM-SUB-HOST-UNQUALIFIED` as applying to a "hard-bounded job", which matches no class §46.6 defines.
§37.4 says each run stage runs cooperatively on `macos-dev`, but worker stages refuse there.

```old
`fchem-runtime` enforces RULE 1.1 (≤ 16 GiB, ≤ 8 cores, ≤ 3,600 s) on every run, build, test, gym run and worker
```
```new
`fchem-runtime` applies RULE 1.1 (≤ 16 GiB, ≤ 8 cores, ≤ 3,600 s), hard only on a qualified host class (§46.6), to
every run, build, test, gym run and worker
```
```old
                      EnvelopeExceeded{ limit: EnvelopeLimit } }               // hard RULE 1.1 cut (§28.4)
```
```new
                      EnvelopeExceeded{ limit: EnvelopeLimit, enforced_by: Mechanism } } // hard only on a qualified host class (§46.6)
```
```old
the hard envelope with asupersync cancellation (cancel → drain → finalize; §42), then updates every part of the state.
```
```new
the RULE 1.1 envelope (hard only on a qualified host class, §46.6) with asupersync cancellation (cancel → drain →
finalize; §42), then updates every part of the state.
```
```old
### 28.4 Counted, never dropped; hard envelopes, retries charged
```
```new
### 28.4 Counted, never dropped; enforced envelopes, retries charged
```
```old
FCHEM-SUB-HOST-UNQUALIFIED (a hard-bounded job on a host class that cannot enforce its contract, §46.6)
```
```new
FCHEM-SUB-HOST-UNQUALIFIED (a job not bounded by construction, the worker included, on a host class that cannot enforce its contract, §46.6)
```
```old
| FCHEM-SUB-HOST-UNQUALIFIED | Hard-bounded job on a host class that cannot enforce it |
```
```new
| FCHEM-SUB-HOST-UNQUALIFIED | A job not bounded by construction on a host class that cannot enforce its contract |
```
```old
Each run stage executes under `fchem-runtime`'s RULE 1.1 envelope: ≤ 16 GiB, ≤ 8 cores, ≤ 3,600 s, hard on a qualified host class and cooperative, with its receipt saying so, on `macos-dev` (§46.6).
```
```new
Each run stage executes under `fchem-runtime`'s RULE 1.1 envelope: ≤ 16 GiB, ≤ 8 cores, ≤ 3,600 s, hard on a qualified host class. On `macos-dev` only in-process stages bounded by construction run, cooperatively and with the receipt saying so; a worker or child-process stage refuses `FCHEM-SUB-HOST-UNQUALIFIED` there (§46.6).
```
```old
**plus** a hard RULE 1.1 envelope, because asupersync budgets are advisory
```
```new
**plus** the RULE 1.1 envelope, hard only through a qualified host class's OS boundary (§46.6), because asupersync budgets are advisory
```
```old
| Hard RULE 1.1 envelopes refuse; failed and retried attempts are charged cumulatively |
```
```new
| RULE 1.1 envelopes refuse at admission and stop the job at its limit, as hard limits only on a qualified host class (§46.6); failed and retried attempts are charged cumulatively |
```
```old
| 9 | IW-15 | §28.4 hard envelopes; §46.3 enforcement |
```
```new
| 9 | IW-15 | §28.4 envelopes (hard only on a qualified host class, §46.6); §46.3 enforcement |
```
```old
| GOAL-14 | RULE 1.1 hard envelopes in the runtime | §4.1 |
```
```new
| GOAL-14 | RULE 1.1 envelopes in the runtime, hard only through a qualified host class (§46.6) | §4.1 |
```

### R3XA-V6-04 · Medium · AR01, correction 3 · plan 4944–4945 (§28.4)

**Problem.** §28.4 has `fchem-runtime` use "a counting allocator in worker processes". A process-wide counting
allocator is a `#[global_allocator]` with `unsafe impl GlobalAlloc`. `#![forbid(unsafe_code)]` (§44.5; INV-SUB-08)
rejects that in every first-party crate, the worker included. FrankenSim uses counting allocators only in tests, for
example `crates/fs-couple/tests/impact_graph.rs:67` at `819d36bd96`. The sentence therefore promises a mechanism the
plan bars. It also reads as a memory bound on the worker, which §46.6 denies.
```old
**DESIGN (IW-15).** `fchem-runtime` enforces the envelope (§46): thread pools capped at 8, a counting allocator in
worker processes, and deadlines that drain to a NoClaim partial. The cap is hard only through a qualified host class's
```
```new
**DESIGN (IW-15).** `fchem-runtime` applies the envelope (§46): thread pools capped at 8, arena byte budgets checked
at every `Checkpoint`, and deadlines that drain to a NoClaim partial. No process-wide counting allocator is used: a
`#[global_allocator]` needs `unsafe impl GlobalAlloc`, which INV-SUB-08 bars (FrankenSim uses one only in tests,
`fs-couple/tests/impact_graph.rs:67` at `819d36bd96`). The cap is hard only through a qualified host class's
```

### R3XA-V6-05 · Low · correction 3 · plan 8741 (§44.5)

**Problem.** The trusted boundary lists the external OS tools as `systemd-run`, `kill`, `git` and `dsr`. The plan
also runs:
- `ps`, the `macos-dev` sampler (§46.3, §46.7);
- `timeout` (§46.5, §56.0 rule 5);
- `rch`, for every cargo call (§46.5);
- `sbh` (§46.5).
```old
  - the external OS tools the plan runs, which are `systemd-run`, `kill`, `git` and `dsr` (§46.6, §47.6).
```
```new
  - the external OS tools the plan runs, which are `systemd-run`, `kill`, `ps` (the `macos-dev` sampler), `timeout`,
    `git`, `dsr`, `rch` and `sbh` (§46.3, §46.5, §46.6, §47.6).
```

### R3XA-V6-06 · Medium · AR04 · plan 9234–9236 (§47.6 FACT), 10416 (OPEN-SUB-103), 11380 (BD-603)

**Problem.** The correction that DSR has no `ci` command is right. But the FACT row copies only the README's command
list, so it misses `dsr quality`. The dispatcher routes it, and `src/quality_gates.sh` at `e58169f330` implements it.
It is the natural host for `xtask dsr-qualify`:
- it runs the `checks:` and `required_checks:` that `repos.yaml` registers for a tool;
- it fails closed;
- each check runs under a per-check deadline, 3600 s by default, which matches RULE 1.1;
- it writes an aggregate receipt binding the DSR version, the config hash, the ordered checks, their log hashes, and
  before/after source and lock snapshots;
- a tree that moves during the run invalidates the receipt (exit 1), and a dry run exits 2, never a pass.

Without this, OPEN-SUB-103 stays open-ended and BD-603 may build a second, parallel receipt mechanism. Also, `dsr
check` ("Detect throttled GitHub Actions runs") and `dsr watch` poll GitHub Actions, so rule 1 should name them as
excluded.
```old
  `fallback`, `watch`, `repos`, `config`, `doctor`, `status`, `report`, `prune` and `version`, with no `ci` command.
```
```new
  `fallback`, `watch`, `repos`, `config`, `doctor`, `status`, `report`, `prune` and `version`, with no `ci` command.
  Its dispatcher also routes `quality`, which the README's list omits. `dsr quality --tool <name>` runs the `checks:`
  and `required_checks:` that `repos.yaml` registers for that tool, fail-closed, each under a per-check deadline
  (default 3600 s). It writes an aggregate receipt binding the DSR version, the config hash, the ordered checks, their
  log hashes and before/after source and lock snapshots. A tree that moves during the run invalidates it (exit 1),
  and a dry run exits 2, never a pass (`src/quality_gates.sh:5-13`, `:530-543`). `check` and `watch` poll GitHub
  Actions, so rule 1 excludes them.
```
```old
| The adapter runs on the owner's host through rch, on the same command path; never GitHub Actions |
```
```new
| DSR hosts the adapter through `dsr quality --tool franken_chemistry`, with `cargo xtask dsr-qualify <candidate>` as the tool's one `required_checks:` entry in `repos.yaml`. DSR's aggregate receipt is kept beside the qualification receipt, and both must name the same tree. Never GitHub Actions. [U] until BD-603 runs it once |
```
```old
How the installed `dsr` hosts it is fixed here (OPEN-SUB-103).
```
```new
DSR hosts it through `dsr quality --tool franken_chemistry`, with the adapter as that tool's `required_checks:` entry (OPEN-SUB-103). A planted tree change during the run makes DSR's aggregate fail (exit 1), and `xtask integrate` then refuses the qualification receipt.
```

### R3XA-V6-07 · Low · AR06 · plan 8985 (§46.4)

**Problem.** The hot-path TARGET row still names the pre-AR06 protocol, "write + fsync". The §42.8 commit has four
steps and uses `F_FULLFSYNC` on Apple, so a 5 ms p50 TARGET there is unvalidated.
```old
| Receipt commit (write + fsync) | ledger | ≤ 5 ms p50, batched | none measured |
```
```new
| Receipt commit (the four-step durable commit of §42.8: file `sync_all`, install, directory `sync_all`, head-log append and `sync_all`; `F_FULLFSYNC` on Apple) | ledger | ≤ 5 ms p50, batched, measured per qualified filesystem (G-SUB-104) | none measured |
```

### R3XA-V6-08 · High · AR08 (and AR02 currencies) · plan 3895–3896, 3903–3904 (§22.4 `RunReceipt`)

**Problem.** §43.2 and §43.6 split `ScientificResult` from `ExecutionReceipt`, but the main-side `RunReceipt` was
never split.
- It is still "the unit `fchem replay` reproduces".
- It carries inline execution usage (`charged: Usage { core_s, wall_s, peak_mem, attempts, cancelled_children }`).
- It has no scientific digest and no `replay_of`.
- It keeps a single `DeterminismClass`.

An implementer would replay-compare timing and memory, which is exactly AR08's failure. `core_s`, `wall_s` and
`peak_mem` also predate §46.7's currencies: elapsed wall, CPU seconds, entitlement, and charged versus diagnostic peak
with its enforcing mechanism. The field name `PropertyProduct` below is illustrative; BD-604 fixes it.
```old
**DESIGN.** `RunReceipt` (owner `fchem-gym`, R1 §4.1) records *what executed*. It is the unit `fchem replay` reproduces
(IW-19 absorbed into IW-01) and the unit `explain` walks.
```
```new
**DESIGN.** `RunReceipt` (owner `fchem-gym`, R1 §4.1) records *what executed*. `fchem replay` reproduces its scientific
digests (the `ScientificResult` digests of §43.2) at their replay scope and writes a new receipt linked by
`replay_of`. The execution record (usage, timing, host class, attempts) is never compared (ADR-106; R3X review, AR08).
It is the unit `explain` walks (IW-19 absorbed into IW-01).
```
```old
    pub seeds: SeedSet, pub determinism: DeterminismClass, pub envelope: Envelope, // §45; ≤ 16 GiB, 8 threads, 3600 s
    pub charged: Usage { core_s: u64, wall_s: u64, peak_mem: u64, attempts: u32, cancelled_children: u32 },
```
```new
    pub seeds: SeedSet, pub properties: PropertyProduct,       // §45.5; each property composes by its own rule
    pub envelope: Envelope,                                     // §46.7 contract: ≤ 16 GiB charged, ≤ 8 cores, ≤ 3600 s
    pub science: Vec<ContentHash>,                              // ScientificResult digests: what replay compares
    pub execution: ExecutionRecord {                            // never part of any replay comparison (§43.6)
        elapsed_wall_ms: u64, cpu_ms: u64, entitlement: CoreGrant, charged_mem_peak: MemPeak, rss_peak: MemPeak,
        enforced_by: Mechanism, host_class: HostClassId, attempts: u32, cancelled_children: u32 },
    pub replay_of: Option<RunId>,                               // set by `fchem replay`
```

### R3XA-V6-09 · Medium · AR08 · plan 10083 (§50.2 G-GYM-14†), 9542 (CG4-02)

**Problem.** §29.6's G-GYM-14 row (5167) was corrected: it compares a "canonical semantic response" and excludes
execution receipts. §50.2's register copy still requires "byte-identical response bodies". A body that carries a
receipt cannot meet that, since its timing legitimately differs between the two runs. CG4-02 likewise requires
"bit-identical … receipts" after a checkpoint resume.
```old
| The same request through CLI and MCP returns byte-identical response bodies on a 200-request corpus; every admin verb refuses over MCP |
```
```new
| The same request through CLI and MCP returns an identical canonical semantic response on a 200-request corpus: the same scientific digest, refusal code and repairs, passport and next actions, with request ids, job handles and execution receipts excluded (§29.6; ADR-106; R3X review, AR08); every admin verb refuses over MCP |
```
```old
bit-identical trajectory and receipts in the declared class (C1 or C2)
```
```new
bit-identical trajectory and scientific digests at the declared replay scope (`same-isa` or `one-host`), with the resumed attempt's execution receipt linked by `replay_of` (ADR-106)
```

### R3XA-V6-10 · Low · AR08 · plan 6796, 6854, 7199, 10146, 11506

**Problem.** Five summary statements still describe replay as reproducing the whole receipt bit for bit.
```old
    replay: ReplayHandle,                       // `fchem replay <receipt>`; same-ISA bit replay (G5)
```
```new
    replay: ReplayHandle,                       // `fchem replay <receipt>`; scientific digests at their replay scope (G5)
```
```old
after worker admission G-WK-01. Same-ISA replay is bit-identical.
```
```new
after worker admission G-WK-01. Same-ISA replay reproduces its scientific digests (G-WK-06; ADR-106).
```
```old
| `fchem replay <receipt>` reproduces bit-identically on the same ISA |
```
```new
| `fchem replay <receipt>` reproduces the scientific digests at their replay scope on the same ISA; the new execution receipt links by `replay_of` |
```
```old
CG0 residuals < 1e-10; same-ISA bit replay; E2E receipt fresh at HEAD.
```
```new
CG0 residuals < 1e-10; same-ISA replay of scientific digests (G-WK-06); E2E receipt fresh at HEAD.
```
```old
the `fchem-vv` target becomes the replay check; M0 receipts replay identically |
```
```new
the `fchem-vv` target becomes the replay check; M0 receipts' scientific digests replay identically at their replay scope (ADR-106) |
```

### R3XA-V6-11 · High · AR10, correction 2 · plan 1012, 1123, 6792, 8364, 8763 (and 3903, in V6-08)

**Problem.** INV-SUB-12 as amended says: "receipts and claims carry each [property] separately (§45.5)" and "never
one class for the crate". But the types an implementer builds still carry one `DeterminismClass` with "weakest owner
wins":
- `ChemClaim`;
- `JourneyReceipt`;
- `RunReceipt`;
- the wire `EvalItem`, as a "floor".

The §6.7 composition table and the §45 summary table still compose it as one class. This is the total order AR10
removed, surviving at the type level, so a surviving contradiction an implementer would follow.
```old
    pub determinism: DeterminismClass,                // weakest owner wins (B6 §5.4)
```
```new
    pub properties: PropertyProduct,                  // §45.5; each property composes by its own rule (INV-SUB-12)
```
```old
    determinism: DeterminismClass,              // weakest owner wins (§45)
```
```new
    properties: PropertyProduct,                // §45.5; replay scope is the weakest owner's, the rest by their own rules
```
```old
    pub determinism: DeterminismClass,           // floor; the worker refuses what it cannot meet
```
```new
    pub required: PropertyProduct,               // what the claim needs (§45.5); the worker refuses what it cannot meet
```
```old
| Validity / determinism | Intersection of input domains (empty → refusal) / weakest owner's class | fs-evidence; B6 §5.4 |
```
```new
| Validity / numerical and replay properties | Intersection of input domains (empty → refusal) / each §45.5 property by its own rule: replay scope the weakest owner's, portability an intersection, bound provenance the weakest step | fs-evidence; B6 §5.4; §45.5 |
```
```old
| Composition | Weakest owner wins on every receipt (INV-SUB-12) | R1 glossary; B6 §5.4 |
```
```new
| Composition | Each §45.5 property composes by its own rule; only replay scope takes the weakest owner (INV-SUB-12; ADR-107) | R1 glossary; B6 §5.4 |
```

### R3XA-V6-12 · Medium · AR10 · plan 8797–8799 (INV-SUB-12), 8861 (§45.5 Replay scope row), 9764 (§49.1)

**Problem.** The amended INV-SUB-12 and §45.5 keep "the six tokens of §45.1", ordered strongest first, as the
replay-scope axis. Two of the six belong to other axes:
- `Exact` and `Deterministic` share the registry token `cross-isa` and differ only in numerical semantics.
- `Statistical` means "ensemble observables agree within declared intervals". That is a stochastic estimand, not a
  scope under which bytes repeat.

So the replay order still mixes in two other axes, which is the AR10 defect at smaller size. One consequence: a
kinetic-MC run that is `DeterministicPerIsa` per seed and `Statistical` as an ensemble gets one scope, below
`one-host`, and loses its per-seed replay. §49.3 rule 4 already orders only `one-host < same-isa < cross-isa`. §49.1's
field still lists five tokens.
```old
**INV-SUB-12 (amended by ADR-107; R3X review, AR10).** The six classes are kept as **replay-scope** tokens: they are
what FrankenSim's classes and B6's registry tokens say at the adapter boundary, and they are ordered, strongest first,
on that one axis only.
```
```new
**INV-SUB-12 (amended by ADR-107; R3X review, AR10).** The six classes are kept as names at the adapter boundary,
where FrankenSim's classes and B6's registry tokens use them. Each maps to a replay scope (`cross-isa`, `same-isa`,
`one-host`, `none`; §45.5), and only those four are ordered, strongest first. `Exact` adds `ExactValue` numerical
semantics, and `Statistical` adds a declared stochastic estimand; neither is a replay strength.
```
```old
| Replay scope | The six tokens of §45.1: the pinned environment, ISA, partition and seed support under which bytes repeat | Weakest owner (INV-SUB-12) | CG5-02, CG5-04, CG5-05 |
```
```new
| Replay scope | `cross-isa` · `same-isa` · `one-host` (fixed host and partition) · `none`: the pinned environment, ISA, partition and seed support under which bytes repeat. §45.1's `Exact` and `Deterministic` are both `cross-isa`, `Statistical` is a stochastic-estimand declaration whose runs carry the scope their seeds give (kinetic MC: `same-isa` per seed), and `Uncontrolled` is `none` | Weakest owner (INV-SUB-12) | CG5-02, CG5-04, CG5-05 |
```
```old
| `determinism` | `cross-isa`, `same-isa`, `one-host`, `statistical`, `fast-mode` | kitchen; B6 | Weakest owner's ceiling |
```
```new
| `determinism` (the replay-scope field; the next schema version renames it `replay_scope`) | `cross-isa`, `same-isa`, `one-host`, `none`; B6's `statistical` is recorded in a `stochastic_estimand` field beside the scope its seeds give, and `fast-mode` maps to `none` | kitchen; B6 | Weakest owner's ceiling (§49.3 rule 4) |
```

### R3XA-V6-13 · Medium · correction 2, correction 3, AR10 · plan 11206 (§56.0 rule 2(c))

**Problem.** The row-bead done-when still requires `#![deny(unsafe_code)]`, where §44.5 now requires `forbid` with a
recorded `deny` exception. It also requires "its determinism class", one per crate, where BD-604 rejects a crate-level
single class. Every row bead is closed against this rule.
```old
(c) `#![deny(unsafe_code)]`, its determinism class and its `loc_budget.toml` row exist;
```
```new
(c) `#![forbid(unsafe_code)]` (or §44.5's recorded `deny` exception), its per-operation numerical and replay properties (§45.5) and its `loc_budget.toml` row exist;
```
The line then needs reflowing.

### R3XA-V6-14 · Low · AR10 · plan 7193, 9580, 11979

**Problem.** "Determinism class" survives in the wire contract and the glossary. OPEN-VV-04, the error codes and
`Describe` may keep the term as the adapter-boundary name.
```old
inputs by hash, seed, determinism class, budget |
```
```new
inputs by hash, seed, required numerical and replay properties (§45.5), budget |
```
```old
Requests carry inputs by hash, seed, determinism class and budget;
```
```new
Requests carry inputs by hash, seed, the required §45.5 properties and budget;
```
```old
| **RunReceipt** | The record of what executed: inputs, state, versions, seed, determinism class, budget, outcome. |
```
```new
| **RunReceipt** | The record of what executed: inputs, state, versions, seed, §45.5 properties, envelope, scientific digests, an execution record outside replay, outcome. |
```

### R3XA-V6-15 · Medium · AR12 · plan 7988–7991 (§41.7 item 2(a)), 8011–8013 and 9990 (G-WK-101)

**Problem.** fs-la's `build.rs` does not check that a receipt describes the build it is in. At `819d36bd96`,
`add_depgraph_evidence` (304–324) parses any canonical receipt and returns kind `operator-observed-receipt` with its
digest.
- A receipt minted for FrankenSim's own root, for another package selection, or before a `Cargo.lock` change therefore
  builds cleanly into the worker.
- §41.7 item 4 checks only that `Hello`'s evidence kind matches the attestation, not that the receipt's `root`,
  `selection` and `packages` are this build's.
- G-WK-101's three arms do not plant this.

FrankenSim's xtask already has the needed check: `depgraph-receipt` verify mode re-derives the receipt with
`FRANKENSIM_DEPGRAPH_RECEIPT` set (`xtask/src/depgraph.rs:85-99`). This adds PD-251 (grep: unused).
```old
     `--package fchem-fsim-worker`. Whether it accepts a foreign workspace is [U], and BD-079's first check. If it does
     not, the operator files UA-100, asking for a workspace option.
```
```new
     `--package fchem-fsim-worker`. Whether it accepts a foreign workspace is [U], and BD-079's first check. If it does
     not, the operator files UA-100, asking for a workspace option. fs-la does not check that an exported receipt
     describes the build in progress (`build.rs:304-324` labels any canonical receipt `operator-observed-receipt`), so
     the qualification build runs `depgraph-receipt` in verify mode over the worker root immediately before and after
     `cargo build`. The attestation is emitted only if both verify and the receipt's `root` and `selection` name
     `workers/fsim-worker` and `fchem-fsim-worker` (R3X review, AR12).
```
```old
qualification identity must change. Identical qualified builds reproduce the applicable scientific outputs. An
executable with a substituted digest cannot use an old admission record.
```
```new
qualification identity must change. Identical qualified builds reproduce the applicable scientific outputs. An
executable with a substituted digest cannot use an old admission record. A well-formed receipt minted for another
root or selection, or before a lock change, is refused before the build (PD-251).
```
```old
an executable with a substituted digest cannot use an old admission record (`FCHEM-WK-ATTESTATION`) |
```
```new
an executable with a substituted digest cannot use an old admission record (`FCHEM-WK-ATTESTATION`); a foreign-root, foreign-selection or stale receipt is refused before the build (PD-251) |
```

### R3XA-V6-16 · Low · AR12 · plan 7990 (§41.7 item 2(a))

**Problem.** The [U] "Whether it accepts a foreign workspace" can be partly answered from source. At `819d36bd96`, the
xtask takes its root from `CARGO_WORKSPACE_DIR` (`xtask/src/main.rs:8386`). It runs `cargo metadata --locked` and
`cargo tree` with `current_dir(root)` (`xtask/src/depgraph.rs:1521`, `:1542`). So it does read a foreign root. What
remains open is whether its package selection and the `single-root-normal-build-fs-la-closure-v2` scope accept a root
outside FrankenSim's tree.
```old
Whether it accepts a foreign workspace is [U], and BD-079's first check.
```
```new
FACT (`819d36bd96`): it reads its root from `CARGO_WORKSPACE_DIR` (`xtask/src/main.rs:8386`) and runs both cargo
     commands there (`xtask/src/depgraph.rs:1521`, `:1542`). Whether its selection and its
     `single-root-normal-build-fs-la-closure-v2` scope accept a root outside FrankenSim's tree is [U], and BD-079's
     first check.
```

### R3XA-V6-17 · Medium · AR13 · plan 11351 (BD-010)

**Problem.** BD-010 still schedules a "weekly tripwire" that diffs rustdoc public-item digests "against the stored
baseline", with a planted public-item change filing a bead. The digests are computed at the lock rev, so no upstream
change can ever appear there. Its planted arm can only be a local edit, and that is G-SUB-105 (a)'s integrity arm.
This is pin hashing presented as upstream-evolution detection, which AR13 removed in G-SUB-03 and BD-605 but not here.
```old
per-crate source hashes stored; weekly tripwire scheduled; the tripwire diffs a rustdoc-JSON public-item digest per V0 crate (`cargo rustdoc -p <crate> -- -Z unstable-options --output-format json` through rch on the pinned nightly, so Cargo supplies each crate's `--extern` dependencies, which a bare `rustdoc` call would lack; R2, R3 review) against the stored baseline, and a planted public-item change makes it run `br create` with the crate, the item and both revisions |
```
```new
per-crate source hashes stored, and a rustdoc-JSON public-item digest per V0 crate at the lock rev (`cargo rustdoc -p <crate> -- -Z unstable-options --output-format json` through rch on the pinned nightly, so Cargo supplies each crate's `--extern` dependencies, which a bare `rustdoc` call would lack; R2, R3 review), as the baseline. G-SUB-105 (a) re-checks it every CI run, where a local edit fails. BD-605's read-only upstream audit diffs it at each newly observed upstream commit, in a scratch clone (G-SUB-105 (b)). A planted public-item change in an upstream scratch commit, never in the pinned clone, makes the audit run `br create` with the crate, the item and both full 40-hex revisions, while every lock stays byte-identical (ADR-109; R3X review, AR13) |
```

### R3XA-V6-18 · Low · AR13 · plan 9159–9160, 10408, 12076

**Problem.** Three places still call pin hashing a "drift tripwire".
```old
5. **Integrity.** Every artifact is BLAKE3-addressed; receipts bind inputs, versions, seed, class and budget; the drift
   tripwire watches pinned sources (§41.6).
```
```new
5. **Integrity.** Every artifact is BLAKE3-addressed; receipts bind inputs, versions, seed, §45.5 properties and
   budget; the integrity check hashes pinned sources on every run, and the read-only upstream audit reports upstream
   commits after the pin (§41.6; G-SUB-105).
```
```old
a normal-build hash preflight as drift tripwire only |
```
```new
a normal-build hash preflight as an integrity check only (G-SUB-105 (a)); upstream change is the read-only audit's (G-SUB-105 (b)) |
```
```old
hash preflight as a drift tripwire (§41.5) |
```
```new
hash preflight as an integrity check; upstream change is reported by the read-only audit (§41.5, §41.6) |
```

### R3XA-V6-19 · Low · AR14 · plan 10709 (§54.1 row 6), 11867 (glossary)

**Problem.** §54.1 row 6 and the glossary still bind asupersync to 0.7.0 in every workspace. The MCP workspace's
approved id follows its fastmcp pin (0.6.2; G-SUB-02, ADR-110). The week-1 workspaces are all 0.7.0, so row 6 is
right in effect, but it repeats the "everywhere" wording.
```old
shows at most one `asupersync` package (0.7.0), and exactly one wherever a crate depends on it
```
```new
shows at most one `asupersync` package, equal to that workspace's approved id in `registries/runtime-identity.toml` (0.7.0 for every week-1 workspace; ADR-110), and exactly one wherever a crate depends on it
```
```old
0.7.0, one package id per workspace (INV-SUB-03). |
```
```new
one package id per workspace, equal to its approved id: 0.7.0 in the main and worker workspaces, the fastmcp pin's 0.6.2 in the MCP workspace, with no `Cx` crossing that boundary (INV-SUB-03; ADR-110). |
```

### R3XA-V6-20 · Medium · AR17 · plan 11215–11216 (§56.0 rule 4), 11113 (§55.0 rule 1)

**Problem.** §54.0 rule 2, BD-062 and BD-063 generate obligations from the selected branch's claimed coverage. The
bead-closing rule and the work-package rule still demand "both arms live" on every gate. Under the single-ISA branch,
that blocks CG5-02's deferred cross-ISA arm and any branch-deferred arm, such as the worker arms under KILL-WK-03 or
OPEN-SUB-100.
```old
4. **Gate beads** close only on a recorded measurement with both arms live: the planted defect fails, the honest
   control passes (CGR-06).
```
```new
4. **Gate beads** close only on a recorded measurement of every arm the phase evaluator requires for the selected
   branch's claimed coverage (G-VV-100), with both directions live: the planted defect fails, the honest control
   passes (CGR-06). An arm the branch defers is listed with its owner, date and acquisition, never `PASS`.
```
```old
   *complete* only when every exit gate has a recorded measurement with live planted and honest arms (§54.0 rule 2).
```
```new
   *complete* only when every exit gate has a recorded measurement of the arms its selected branch requires, with
   live planted and honest arms (§54.0 rule 2; G-VV-100).
```

### R3XA-V6-21 · Medium · AR18 · plan 10631 (§54.0 table M2 row), 10674 (§54.0 rule 6), 10754, 10755 (§54.4)

**Problem.** G-PORT-100 and KILL-PORT-100 are defined (§50.4, §51.1), and BD-180 depends on BD-311. But no phase
acceptance or kill list from M2 to M6 names them. The §54.4 M2 acceptance lists safety gates and the MR47 battery
without the value gate. Since phase acceptance is what the exit evaluates (§54.0 rule 1), a refusal-only M2 could
still be recorded as a product exit.
```old
KILL-GYM-02, -06, -07; KILL-DUR-01 |
```
```new
KILL-GYM-02, -06, -07; KILL-DUR-01; KILL-PORT-100 |
```
```old
   - *Tooling exits.* M0 and M1 exits are tooling exits and say so.
```
```new
   - *Wiring.* Every product exit, M2 to M6, lists G-PORT-100 in its acceptance and checks KILL-PORT-100 at the exit
     (§54.4–§54.8; BD-180 reads BD-311's scorecards).
   - *Tooling exits.* M0 and M1 exits are tooling exits and say so.
```
```old
Worker: G-WK-02 quarterly from month 6.
```
```new
Worker: G-WK-02 quarterly from month 6. Portfolio: G-PORT-100 on BD-311's scorecards (§54.0 rule 6).
```
```old
to §54.5. Each phase review: KILL-PORT-03, KILL-VV-06 |
```
```new
to §54.5. Each phase review: KILL-PORT-03, KILL-VV-06. At the exit: KILL-PORT-100 (a freeze or fallback exit without a scored gain is recorded as a tooling exit; §54.0 rule 6) |
```

### R3XA-V6-22 · Medium · AR19 (extends R4-cc_4-03 with new locations) · plan 569, 716, 2761, 7658, 10137, 10335, 10350, 10422, 11562

**Owner's synthesis check.** "Missing PU network data should not automatically freeze independently supportable PCM
crystallization or coating transport work." This does not yet hold in every freeze statement.
- At its widest, §56.5's D-003 manifest gates PCM crystallization work:
  - BD-148, the finite-rate crystal-fraction law;
  - BD-169, the J-A-02 recharge;
  - BD-400, the capsule-population kernel.
- It also gates coating transport: BD-190 (film-migration transport) and BD-353 (the mobile-species inventory).
- §37.5's freeze row refuses J-A-02 with `FCHEM-PROT-SUPERCOOL-UNMODELLED`.

R4-cc_4-03 already covers these, and its scoped default (seed BD-153, closure BD-155 and BD-171) would leave all five
live. So the synthesis holds once R4-cc_4-03 is applied. I do not re-report it. NS-02 (717) is already consistent:
J-B-04's screen depends on BD-153 and BD-155.

**New locations, outside R4-cc_4-03's list.** These still state unscoped consequences:
- OPEN-DATA-11's "neither" branch;
- NS-01, which refuses the foam stage, whose data is MVC-1's foams;
- five restatements of KILL-RUNG-01's consequence (§15.4 "If killed", BET-01, §40.3, F8, RISK-08), which omit the
  tested scope that §51.1's KILL-RUNG-01 row already carries.

G-VV-101 and BD-610 test only that "PCM thermal and crystallization" work survives, and never test coating transport.
```old
neither → no new physics crate beyond the month-6 row |
```
```new
neither → no new physics crate beyond the month-6 row whose scoped evidence depends on the series; a row with its own eligible data opens by BD-123's scoped record (§54.0 rule 7; G-VV-101) |
```
```old
(under the freeze branch the month-3 record refuses the foam stage)
```
```new
(under the freeze branch BD-123's scoped record decides the foam stage: it runs on MVC-1 foam data unless its scoped evidence depends on the PU series, and only the dependent inputs refuse; §54.0 rule 7)
```
```old
| If killed | SR1b stays SeedPrior/Rank tooling; no predictive claim; no further rung investment. The architecture is unchanged | BET-01 (meta BET-1) |
```
```new
| If killed | Within the tested scope only (SR1b/SR2 on the crosslinked-PU network observables of G-RUNG-13; §54.0 rule 7): SR1b stays SeedPrior/Rank tooling; no predictive claim; no further rung investment for that family and observable. Other rungs, families and observables keep their own gates. The architecture is unchanged | BET-01 (meta BET-1); ADR-114 |
```
```old
KILL-RUNG-01: rungs stay Prior/Rank tooling; no predictive value claim; no further investment in value. |
```
```new
KILL-RUNG-01, within its tested scope (SR1b/SR2 on the PU network observables; ADR-114): rungs stay Prior/Rank tooling; no predictive value claim; no further investment in value for that family and observable. |
```
```old
| Network rungs stay Prior tooling; no further rung investment |
```
```new
| Network rungs stay Prior tooling; no further rung investment for the PU network observables (the tested scope; §54.0 rule 7) |
```
```old
KILL-RUNG-01 stops further value spend
```
```new
KILL-RUNG-01 stops further value spend within its tested scope (ADR-114)
```
```old
| K1 at month 9 | Rungs stay tooling; no further value spend | High |
```
```new
| K1 at month 9 | Within K1's tested scope (SR1b/SR2 on the PU network observables; ADR-114): rungs stay tooling; no further value spend for that family and observable | High |
```
```old
Removing only the PU-series dataset blocks PU-network qualification while PCM thermal and crystallization work still schedules;
```
```new
Removing only the PU-series dataset blocks PU-network qualification while PCM thermal and crystallization work (BD-148, BD-169, BD-400) and coating transport (BD-190, BD-353) still schedule;
```
```old
planted: removing only the PU-series dataset blocks PU-network qualification while PCM thermal and crystallization rows still schedule,
```
```new
planted: removing only the PU-series dataset blocks PU-network qualification while PCM thermal and crystallization rows (BD-148, BD-169, BD-400) and coating-transport rows (BD-190, BD-353) still schedule,
```

### R3XA-V6-23 · Medium · AR22 · plan 11813–11815 (§56.7 item 6)

**Problem.** The generation rule names the §50, §51, §53 and §54 registers, the bead tables, the branch manifests and
App. K. Other normative registers are repeated elsewhere and stay hand-maintained, with no generation rule:
- the §29.6 refusal catalogue, repeated in App. K (FCHEM-SUB-HOST-UNQUALIFIED's two definitions, 5147 and 14463);
- the §41.4 FD ledger, repeated in App. F (12526) and App. K (13832);
- the §44.1 topology and the §54.11 crate schedule, which hold the same crate rows;
- the §48 CG rows, counted again in §48.14 and §50.3;
- the §46.6 host-class table, mirrored in `registries/host-classes.toml`;
- the §55.1 work-package register.

These are AR22's failure class. FCHEM-SUB-HOST-UNQUALIFIED's stale definition (V6-03) is one instance.
```old
     the import, the branch manifests and Appendix K, all with their counts.
```
```new
     the import, the branch manifests and Appendix K, all with their counts. The same rule covers every other register
     whose rows recur elsewhere: the §29.6 refusal catalogue (echoed in Appendix K), the §41.4 FD ledger (echoed in
     Appendix F and Appendix K), the §44.1 topology and the §54.11 crate schedule (one crate row each), the §48 CG
     rows (counted in §48.14 and §50.3), the §46.6 host-class table (`registries/host-classes.toml`) and the §55.1
     work-package register (R3X review, AR22).
```

### R3XA-V6-24 · High · AR23 · plan 11371 (BD-021), 11218 (§56.0 rule 5), 8700 (§44.4), 9974 (G-SUB-07)

**Problem.** ADR-118, §44.4's new paragraph, G-SUB-07 and KILL-SUB-04 make LOC a diagnostic: a correctness, security
or data-integrity fix merges at any level, ceiling included, with a `DEBT-nnn` record. But three places still build
the barrier:
- BD-021, the bead that builds `xtask loc`, says "the ceiling admits only net-negative changes; a synthetic overrun
  blocks a merge".
- §56.0 rule 5 makes every bead past 100 % wait for a `BUDGET-AMEND-nnn` first.
- §44.4's own first sentence says that at the ceiling "CI admits only deletions, test fixes and net-negative
  refactors".

G-SUB-07 has no planted arm for the exemption, so an implementer following BD-021 would deadlock a required
positive-LOC fix, which is exactly AR23's failure, and no test would catch it. This adds PD-252 (grep: unused).
```old
80 % warns, 100 % needs `BUDGET-AMEND-nnn`, the ceiling admits only net-negative changes; a synthetic overrun blocks a merge;
```
```new
80 % warns, 100 % needs `BUDGET-AMEND-nnn`, and at the ceiling only deletions, test fixes, net-negative refactors and `DEBT-nnn`-recorded correctness, security or data-integrity fixes merge (ADR-118); a synthetic overrun blocks a feature merge, and a planted positive-LOC correctness fix at the ceiling merges with its `DEBT-nnn` record and 30-day repayment date (PD-252);
```
```old
A bead that would push its crate past 100 % of `target_high` needs a `BUDGET-AMEND-nnn` first.
```
```new
A bead that would push its crate past 100 % of `target_high` needs a `BUDGET-AMEND-nnn` first, except a
   correctness, security or data-integrity fix, which merges with a `DEBT-nnn` record (§44.4; ADR-118).
```
```old
at the ceiling, CI admits only deletions, test fixes and
```
```new
at the ceiling, CI admits only deletions, test fixes, `DEBT`-recorded fixes (below) and
```
```old
| `xtask loc` | At the ceiling CI admits
```
```new
| `xtask loc`; planted: a feature merge past the ceiling fails, and a positive-LOC correctness fix at the ceiling merges only with its `DEBT-nnn` record (PD-252) | At the ceiling CI admits
```

### R3XA-V6-25 · Low · correction 1 · plan 11442 (BD-059)

**Problem.** §49.3 rule 5 specifies a conformance test (booleans, nested empties, escapes, duplicate keys, through
each pinned consumer's parser) and a refusal that never coerces. No bead owns either, and neither has a planted
defect. This adds PD-253 (grep: unused).
```old
CGR-02 manifest parity |
```
```new
CGR-02 manifest parity; the §49.3 rule 5 conformance test through each pinned consumer's parser (booleans, nested empties, escapes, duplicate keys); planted: a JSON `true` in a flag field is refused, never coerced (PD-253) |
```

### R3XA-V6-26 · Low · AR07 · plan 2341 (§12.3 rule 4)

**Problem.** The rung rule still says that cancelled runs yield NoClaim, with no carve-out for an atomic item that
reached `Succeeded`. CG4-03 and §42.8 now keep such a result.
```old
4. Cancelled or budget-exhausted runs yield NoClaim plus a tombstone (G-VV-CG4-03); a refused slot inside a
```
```new
4. Cancelled or budget-exhausted runs yield NoClaim plus a tombstone (G-VV-CG4-03); an atomic item that reached
   `Succeeded` keeps its durable result, used only under a registered salvage rule (§42.8). A refused slot inside a
```

## 3. Residue-sweep appendix

All greps were run with `grep -cE` / `grep -nE` on the plan, which is identical to PLAN_R3. "Hits" are matching lines.

| # | Sweep | Grep | Hits | Disposition |
|---|---|---|---|---|
| 1 | RSS watchdog or sampling as a hard bound | `hard (cap\|limit\|bound\|envelope\|guarantee\|memory)\|[Hh]ard RULE 1\.1\|enforces RULE 1\.1` | 17 | §0.4 item 9, §0.5 Airlock (228–229), GOAL-14 §4.1 (653), §28.4 body, §46.3, §46.6, ADR-100 and OPEN-SUB-05 are qualified and correct. Residue at 3764, 3890, 4552, 4935, 8030, 9545, 12182 and 12990 → V6-03 |
| 2 | Watchdog | `watchdog` | 16 | §46.3, §46.6, BD-183, G-SUB-08 and BD-081 call it detection and accounting, never the guarantee. BD-183's estimate threshold, 20 GiB arm and missing no-runner form → V6-02 |
| 3 | AR01 consequence for the dev host | §46.6 `macos-dev` row; `journeys still run`; `heavy kernels (BD-119, BD-189)` | 2; 2 | KILL-SUB-03, OPEN-SUB-100 and §54.16 contradict §46.6 → V6-01. §0.4 item 9 and §46.1 omit the consequence → V6-01 |
| 4 | File fsync + rename as complete durability | `fsync\|sync_all\|F_FULLFSYNC`; `rename` | 13; 20 | §42.5 (8129) records the old protocol as superseded. §42.8 four steps, G-SUB-104, BD-084 and ADR-104 are correct. Residue: §46.4 (8985) → V6-07 |
| 5 | Byte-identical replay that includes cost or timing | `byte-identical\|bit-identical\|bit identity\|bit replay\|replay[a-z]* identically` | 38 | Data-identity uses are correct: G-ID-02, G-DATA-11, G-DATA-15, BD-150, the pack round trips and the licence text. §43.6, G-WK-06, BD-110 and §29.6 G-GYM-14 are correct. Residue: §22.4 → V6-08; §50.2 G-GYM-14† and CG4-02 → V6-09; 6796, 6854, 7199, 10146 and 11506 → V6-10 |
| 6 | "asupersync 0.7.0 everywhere", or a singleton gate failing fchem-mcp's 0.6.2 | `0\.7\.0`; `0\.6\.2\|\^0\.6` | 25; 20 | G-SUB-02, G-SUB-106, §42.7, INV-SUB-03 (App. K) and BD-006 are per workspace and correct. FD rows name FD-16's own version. Residue: §54.1 row 6 and the glossary → V6-19 |
| 7 | aarch64 missing allowed while a phase exit requires the cross-ISA arm | `aarch64`; `cross-ISA\|cross-isa` | 8; 33 | §45.4's single-ISA branch, BD-062, BD-063, G-VV-100 and §54.0 rule 2 are consistent. CG5-02's owner is "crates claiming `cross-isa`", which is empty on that branch. Residue: §56.0 rule 4 and §55.0 rule 1 → V6-20 |
| 8 | Pin hashing claimed to detect upstream evolution | `drift tripwire\|tripwire` | 16 | G-SUB-03, G-SUB-105 and BD-605 are split correctly. Tripwires on data (G-DATA-18, RISK-06) are unrelated. Residue: BD-010 → V6-17; §47.2 item 5, OPEN-SUB-01 and D-010 → V6-18 |
| 9 | An IPC or performance miss invalidating science | `T-B1-2\|G-WK-07\|KILL-WK-01` | 20 | G-WK-01, G-WK-07, KILL-WK-01 (amended), KILL-WK-03 ("A cost miss alone is KILL-WK-01"), §43.4, §51.2, BD-082 and the §54.3 KILL-WK-03 manifest are correct. §54.3 lists G-WK-07 as an acceptance gate, but its "On fail" is a performance status, not "Block G-WEDGE-01", so this is no residue. The only residue is BET-02 (570), which is R4-cc_4-06 |
| 10 | A total order of determinism classes | `weakest owner\|[Ww]eakest owner`; `DeterminismClass`; `strongest first\|total order` | 13; 6; 4 | INV-SUB-12 now says "not a total order", but six tokens stay ordered → V6-12. Type-level `DeterminismClass` with weakest-owner composition at 1012, 3903, 6792 and 8364, plus 1123 and 8763 → V6-11, V6-08. §49.1 → V6-12. "Determinism class" wording → V6-13, V6-14 |
| 11 | CRN streams keyed by run id | `CouplingId\|draw address\|keyed by` | 16 | §45.3 and §45.6 key draws by logical identity (CouplingId, ReplicateId, draw address); `RunId` is the intent hash (BD-607); G-GYM-101's arms hold. Clean |
| 12 | An empty workspace that must pass `cargo check --locked` | `memberless\|empty workspace\|cargo metadata --no-deps` | 3 | BD-003 (memberless; `cargo metadata --no-deps`), §54.1 row 3 and G-SUB-02 ("Cargo cannot resolve a memberless workspace") are correct. §56.0 rule 2(d) applies to a crate member. Clean |
| 13 | A pre-push hook gating a local fast-forward | `pre-push\|pre-receive`; `fast-forward\|update-ref` | 6; 8 | §47.6 records the githooks FACT. `xtask integrate` uses compare-and-swap `git update-ref`, and hooks are conveniences (rule 4). Clean |
| 14 | Refusal-correctness as the sole milestone success criterion | `G-PORT-100\|KILL-PORT-100`; `May claim at exit` | 9; 7 | §54.0 rule 6, §50.4, §51.1, BD-311 and ADR-114 are correct. M0 and M1 are tooling exits by rule. G-PORT-100 and KILL-PORT-100 are absent from every M2–M6 acceptance and kill list → V6-21 |
| 15 | Failure scoped wider than the tested hypothesis (cross-checked with R4-cc_4-03) | `no further rung investment\|no further investment\|further value spend`; `no new physics crate\|no physics crate\|freezes physics crates`; `D-003` | 7; 6; 60 | §51.1 KILL-RUNG-01, §54.10 (10853), BD-123, ADR-016.12 (scoped half), G-VV-101 and BD-610 are correct. R4-cc_4-03's eleven locations are cited, not repeated. New locations at 569, 716, 2761, 7658, 10335, 10350 and 10422, and G-VV-101 and BD-610 missing coating transport → V6-22. NS-02 (717) and the §44.1 "M2 (D-003)" row tags are consistent |
| 16 | PU-freeze vs the owner's synthesis (PCM crystallization, coating transport) | `PU series\|PU-series`; the §56.5 gated set | 41 | At its widest, §56.5 gates BD-148, BD-169 and BD-400 (crystallization) and BD-190 and BD-353 (transport), all covered by R4-cc_4-03's scoped default. The scoped default is not yet the default, so the synthesis does not yet hold in §56.5, BD-143 or the §37.5 freeze row (R4-cc_4-03), nor at the V6-22 locations |
| 17 | Hand-maintained repeated tables with no generation rule | `plan render\|hand edit`; register headings §29.6, §41.4, §44.1, §48, §54.11, §55.1 | 5; 6 | §56.7 item 6, BD-600 and G-VV-102 cover §50–§54, the beads and App. K. Other repeated registers are not covered → V6-23. Correction 5's count is deferred to the first render (I-AR) |
| 18 | Code size as a barrier | `BUDGET-AMEND\|net-negative\|DEBT-nnn`; `ceiling` | 10; — | §44.4's ADR-118 paragraph, G-SUB-07, KILL-SUB-04 and the 14-day freeze (DEBT-recorded fixes merge) are correct. Residue: BD-021, §56.0 rule 5, §44.4's first ceiling sentence and the missing G-SUB-07 planted arm → V6-24 |
| 19 | `unsafe` in mechanisms the plan promises | `counting allocator\|global_allocator\|GlobalAlloc`; `deny(unsafe_code)\|forbid(unsafe_code)` | 1; 3 | §28.4's counting allocator → V6-04. §56.0 rule 2(c) `deny` → V6-13. §44.5 is correct |
| 20 | Pinned sources and IDs | `OPEN-*-17[0-9]`, `G-*-17[0-9]`, `PD-25[0-9]` | 0 (only BD-170…179 and PD-170…179 exist) | OPEN-SUB-170 and PD-250…253 are free for the integrator to mint |
