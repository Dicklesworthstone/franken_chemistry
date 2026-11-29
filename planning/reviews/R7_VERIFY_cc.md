# R7 verification V-R7 (Claude): the Gemini-written hunks

- **Verifier:** V-R7 (Claude family), under `planning/brenner/intake/MO-CONSOL-R7.md`, V-R7 tasks 1–3.
- **Date:** 2026-11-28.
- **Part 1 (this part):** F-GEM's hunks in `git diff daa9f03 9f6da02`, and its edits to `planning/tools/check_beads_dag.py`
  with their negative controls. Part 2 (C-R7's own hunks) follows once C-R7 finishes.
- **Plan read:** `git show 9f6da02:COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, not the live file C-R7 is editing.
  Line numbers below are at `9f6da02`.
- **Edits made:** none to the plan or any tool. No file deleted. Scratch work is in the session scratchpad
  `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/dc19ab3e-c86c-44ce-8456-d483719441fc/scratchpad/v/`
  (`calc/ed12.py`, `calc/mutants.py`, `calc/anc.py`, `calc/fsim_check.py`, `calc/hexscan.py`, `tooltest/`). The
  outputs that matter are quoted below.

---

## Part 1: F-GEM

### 1.1 Verdict

**No High finding.** F-GEM's ten dispositions are all correct. Its corrections hold, in particular the ED-12
correction that scopes the discrete `PersistentFailure` formula away from `ContinuousTimeBridge`. Every new number
recomputes, and all ten decidability statements hold, two of them only in part (§1.4).

Findings: **3 Medium, 5 Low**.

| ID | Severity | One line |
|---|---|---|
| V-R7-01 | Medium | Four places describe §9.7's exact marginal-only cases as only the "checkpoint-horizon `p_K`" cases. §9.7 also has exact points `p_{k*}`, `p_j` and `0`, and G-DUR-510 (e) cannot tell `p_{k*}` from `p_K` |
| V-R7-02 | Medium | §43.4's G-WK-01 still requires every G-SUB-09 production arm to pass, but BD-607's legs are not upstream of BD-082 or of any worker-consuming M1 bead |
| V-R7-03 | Medium | §54.2 and §54.3 still place all of G-SUB-09's production work at BD-606, omitting BD-607's legs (residue of the split) |
| V-R7-04 | Low | Two absorbing edge cases have no stated bound: continuous `PersistentFailure` after the last checkpoint, and discrete `PersistentFailure` with no dwell window |
| V-R7-05 | Low | `DiscreteInspectionOnly` has no stated event semantics. The absorbing between-checkpoint point `p_K` is right only under inspection semantics |
| V-R7-06 | Low | §46.1 cites "§46.3's cooperative controls" for `jobs = 8`, ≤ 8 test threads and 3600 s. The build values are set in §46.5 |
| V-R7-07 | Low | The §54.16 stress scenario still says "every OPEN at its fail-closed default", while *Default inputs* now assumes OPEN-OWN-01 approved |
| V-R7-08 | Low (tool) | The checker's new sources/sink and totals predicates have no in-memory negative controls, although §56.1 and BD-003 say the R7 checks have them. The build-path predicate checks a key phrase only |

**Why V-R7-01 and V-R7-02 are not High.** Each is a summary or cross-reference that is narrower than the owning
rule. In both cases the owning or adjacent text resolves the conflict, and every reading fails closed.
- **V-R7-01.** §9.7 states each exact case explicitly. The narrowed summaries could only cause over-refusal.
- **V-R7-02.** §50.1 already ties the worker-relevant legs to BD-606 ("runtime legs before the first worker spawn").
  BD-082's "Done when" does not cite G-SUB-09. The literal §43.4 reading withholds admission, which is fail-closed.

Both are on MO-07's Medium line: a real defect whose local fix the plan's own rules determine. Neither reading lets
an implementer emit a claim the epistemic contract forbids.

### 1.2 Hunk table

F-GEM's hunks are located with its 65 anchors (`planning/reviews/r7_verify/F-GEM_reverify.py`), mapped onto the 143
hunks of `git diff daa9f03 9f6da02 -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. That gives 38 hunks.
- The anchor script, rerun against the `9f6da02` blob, gives `PLAN_NEW: 65 | PLAN_OLD: 47 | TOOL_NEW: 7 | TOOL_OLD: 1 |
  errors: 0`.
- Hunks H031, H092, H142 and H143 also carry other integrators' lines. Only F-GEM's lines are judged here.

| Hunk (§) | F-GEM finding | Verdict | Evidence |
|---|---|---|---|
| H001 §0.4 item 9 | cc_8-01 | PASS | Matches §46.1's exception and its `Unavailable` branch |
| H002 §0.4 item 16 | cc_8-01 | PASS | The one owner-answer exception matches §54.1 ("No robust move waits on owner answers except workspace approval") |
| H003 §9.7 ED-12 | cc_7-01 + cc_9-01 | PASS on the math; V-R7-01, -04, -05 | `calc/ed12.py`: 6,000 random path worlds, 0 containment failures for every rule. Controls: the old union bound fails on 2,491 non-absorbing continuous worlds, and the discrete `PersistentFailure` formula fails on 752 continuous worlds. Absorbing `p_{k*}` and `P(F(t_h − dwell))` are exact in every draw. All stated numbers are exact in `Fraction` |
| H004 §9.8 INV-DUR-510, G-DUR-510 (a), (e) | cc_7-01 + cc_9-01 | PASS; V-R7-01 test gap | (e) numbers: `(0.10, 0.05)` → TF `0.05`, FC `[0.10, 0.15]` and `[0.10, 1]`; `(0.1, 0.1)` → PF `[0, 0.10]` (contains `0.10`, `0.01`, `0`); `(0.9, 0.9)` discrete → `[0.8, 0.9]`, which excludes the continuous truth `0`; absorbing `(0.1, 0.1)` → `0.10`; independent-law recovery `0.09` and exclusive-law recovery `0.10` → refuse |
| H006 §10.2 | cc_7-01 (residue) | Fixed residue; V-R7-01 | The old "else set-valued Fréchet bounds (§9.7)" is gone |
| H031 §29.6 DUR row | cc_7-01 + cc_9-01 | PASS; V-R7-01 | The code's trigger now includes the absorbing-flag conflict |
| H033 §29.7 M1 projection | cc_8-04 | PASS | `rusqlite` is in §41.5 `forbidden_packages`; FD-17 is rev-less until M2; BD-150 owns the fsqlite arm. Residue grep for `disposable SQLite`: 0 |
| H034 §29.7 restoration split | cc_8-02 | PASS | BD-675 runs the store-level kinds, BD-607 the active intent, BD-608 the capability nonce; the fence is in BD-109 |
| H050 §42.2 enforcer map | cc_8-07 | PASS | asupersync `9c64d5d89:src/runtime/builder.rs`, read-only: `spawn_admission` 3102, `global_queue_limit` 3154, `blocking_threads` 3199 (default doc at 3194), `blocking_admission_policy` 3238 (doc 3223: "excluding running jobs and caller-owned futures waiting to submit"; `Forbidden` "admits nothing and starts no thread"), `trace_storage_profile` 3336, `storage_bounds` 3349, `root_region_limits` 3539, `config` 5049 |
| H051 §42.6 production-arm split | cc_8-03 | PASS; V-R7-02, -03 | Commit `9c64d5d89` says "not compiled or executed here; the RCH build fleet was unavailable". `shutdown_timeout -> bool` is at 5137. `18 × 64 = 1,152 KiB`, `2,048 − 18 = 2,030`, `2,048 × 64 = 131,072 KiB` |
| H054 §46.1 `Unavailable` list | cc_8-03 | PASS | The G-SUB-09 production arms moved to "still run" |
| H055 §46.1 bootstrap exception | cc_8-01 | PASS; V-R7-06 | rch `7c79346d:rabs-sandbox/src/cgroup_envelope.rs` exists: measured nearest-first delegation and `DelegationRefusal::NoWritableDelegatedRoot`. "Blocked, never failed" is consistent with E036 through §54.0 rule 7 (`UNMEASURED-KILLED` records `Unavailable`, never `CriterionNotMet`) |
| H057 §47.6 "Why" | cc_8-06 | PASS | — |
| H058 §47.6 item 5 | cc_8-06 | PASS | The repo has a GitHub `origin` and `[main]` checked out, as the log says |
| H071 §50.1 G-SUB-09† | cc_8-03 | PASS | — |
| H072 §50.1 G-SUB-104† | cc_8-02, -04 | PASS | — |
| H077 §50.2 G-DUR-510† | cc_7-01 + cc_9-01 | PASS | PD-434, PD-480 and PD-495 listed |
| H083 §53.1 OPEN-SUB-12†, OPEN-SUB-100† | cc_8-06, -01 | PASS | — |
| H086 §53.2 OPEN-OWN-01 | cc_8-01 | PASS | The "Yes without the exception" branch is stated |
| H089 §54.1 row 2 | cc_8-01 | PASS | — |
| H092 §54.16 item 2 (BD-607 → BD-675 line only) | cc_8-02 | PASS | WP-20 → WP-21 already exists, so §55.1 draws-on is unchanged (the checker reports no mismatch) |
| H093 §54.16 macOS host row | cc_8-03 | PASS | — |
| H094 §54.16 *Default inputs* | cc_8-01 | PASS; V-R7-07 | — |
| H096 §56.1 counts | cc_8-02 | PASS | Parsed: 258 beads (17/72/95/74), 674 edges |
| H097 §56.1 BD-675 placement | cc_8-02 | PASS | BD-675 row 101; successors BD-607 (row 115) and BD-109 (row 132) |
| H098 §56.1 R7 checker sentence | cc_8-05 | PASS; V-R7-08 | — |
| H099 BD-002, BD-003, BD-004 | cc_8-01, -05, -06, -08 | PASS | BD-004's ten FrankenSim revisions are checked read-only in `~/projects/frankensim`: all 10 resolve, none is an ancestor of `origin/main`, `git branch -r --contains` is empty for each, and `origin/main...main` = `417 184`. My own scan of the plan's 44 hex tokens finds exactly these 10 local-only, plus the short forms `fc82b4a` and `6383b27` of two of them |
| H100 BD-016 | cc_8-01 | PASS | — |
| H102 BD-029 | cc_8-03 | PASS | — |
| H105 BD-183, BD-606 | cc_8-03 | PASS | BD-029 and BD-602 are ancestors of BD-606 |
| H106 BD-675 | cc_8-02, -04 | PASS | Ancestors include BD-029, BD-047, BD-450, BD-075, BD-602 and BD-084, the records it restores |
| H107 BD-607 | cc_8-02, -03 | PASS | Deps `BD-084, BD-095, BD-675`; ancestors include BD-029, BD-606 and BD-084 |
| H108 BD-109, BD-608 | cc_8-02 | PASS | The fence is a runtime policy, not a closing condition. BD-109 closes with the fence in force; the lift is recorded at BD-142, which has BD-675, BD-607 and BD-608 upstream |
| H112 BD-147 | cc_7-01 + cc_9-01 | PASS; V-R7-01 test gap | — |
| H136 App. K INV-DUR-510 | cc_7-01 + cc_9-01 | PASS | "coherent absorbing cases" is correctly broad |
| H138 App. K OPEN-OWN-01 | cc_8-01 | PASS | — |
| H142 App. K PD-480, -485, -486, -495 | cc_7-01, cc_9-01, cc_8-02 | PASS | — |
| H143 App. K FCHEM-DUR-PATH-LAW-UNDECLARED | cc_7-01 + cc_9-01 | PASS; V-R7-01 | — |
| `check_beads_dag.py` | cc_8-05, -01 | PASS; V-R7-08 | Mutation runs on 9f6da02 copies (`calc/mutants.py`), all exit 1 on the named predicate: BD-675 Depends-on emptied, redundant edge BD-109 → BD-084 dropped, stated count 675, stated M1 96, stated sink BD-142, BD-003 or BD-016 phrase deleted, BD-607 → BD-675 dropped while the count stays 674. Three cases exit 0: the deleted BD-016 "blocked, never failed" sentence and the deleted BD-003 `Unavailable` sentence (V-R7-08), and a dropped edge with the count changed to match (outside any count predicate's reach) |

### 1.3 Dispositions

| Finding | F-GEM disposition | V-R7 judgement |
|---|---|---|
| R7-cc_7-01 (H) | Applied with correction | **Right.** The reviewer's unscoped `PersistentFailure` formula is unsound under `ContinuousTimeBridge`. F-GEM's counterexample holds: `(0.9, 0.9)`, dwell 10, failure on `[9, 11] ∪ [19, 21]` gives truth `0` against the bound `[0.8, 0.9]`. My random worlds break that formula 752 times. The High call stands |
| R7-cc_9-01 (M) | Merged into cc_7-01 | **Right.** All its parts landed: the qualified opening, nondecreasing marginals, zero-recovery joint laws, `absorbing = false` on arm (a), the absorbing arm with PD-495, §29.6 and App. K |
| R7-cc_8-01 (H) | Applied with correction | **Right.** It closes residue in §0.4 item 9, OPEN-SUB-100†, BD-002 and §54.16, and adds the M35 predicate. Remaining: V-R7-06 (citation) and V-R7-07 (stress wording) |
| R7-cc_8-02 (H) | Applied with correction | **Right.** The edge, the three-bead split, the §56.1 bullet and the explicit fence lift are all correct. Checker results are unchanged: chains 7/27/41/51, WP SCC 35, 75 of 75 projections |
| R7-cc_8-03 (H) | Applied with correction | **Right on the split.** It left residue in §43.4 (V-R7-02) and in §54.2 and §54.3 (V-R7-03) |
| R7-cc_8-04 (M) | Applied | **Right** |
| R7-cc_8-05 (M) | Applied with correction | **Right.** The tool diff is the reviewer's tested patch plus the build-path predicate. Its controls are incomplete (V-R7-08) |
| R7-cc_8-06 (M) | Applied with correction | **Right.** `git clone --bare` and `git switch --detach` are non-destructive. Nothing is fetched into bare `main` and nothing is force-pushed |
| R7-cc_8-07 (L) | Applied | **Right.** Every cited line matches the code at `9c64d5d89` |
| R7-cc_8-08 (L) | Applied with correction | **Right.** The six extra commits are real, and my independent scan finds no further local-only revisions |

### 1.4 Decidability statements (F-GEM log §3), recomputed

| # | Test | Holds? | Recomputation |
|---|---|---|---|
| 1 | G-DUR-510 (e), PD-480 | Yes | Exact `Fraction`. PD-480 emits `[0.10, 0.15]` for TF, which excludes `0.05`, and `[0.10, 0.15]` for continuous FC, which excludes `1.0`. Honest arms contain every planted world |
| 2 | G-DUR-510 (e), PD-495 | Yes | Absorbing `(0.1, 0.1)` → `0.10`. `(0.10, 0.25)` between checkpoints → `[0.10, 0.25]`. `(0.2, 0.1)` and the 0.09 and 0.10 recovery laws → refuse. But the PF leg is non-diagnostic (V-R7-01) |
| 3 | G-SUB-100 build arm, build-path disposition | In part | Legs (b) and (c) are F-GEM's change and are stated in §46.1 ("refuses before the script's start marker"; "a cooperative-exception receipt fails hard-envelope admission"). The 70/128/60 MiB figures in (a) are the log's illustration. The plan's arm uses "the registered fixture limits" (R6X text, unchanged) |
| 4 | G-SUB-104 base arm | Yes | Matches §29.7 and BD-675 |
| 5 | G-SUB-104 intent extension, PD-485 | Yes | `reconciled == 1 ∧ redispatch == 0` matches BD-607's text |
| 6 | G-SUB-104 nonce extension, PD-486 | Yes | `accepted == 0` matches BD-608 and PD-486 |
| 7 | G-SUB-09 split | Yes | `1,152`, `2,030` and `131,072` recomputed |
| 8 | Checker R7 assertions | Yes | Reproduced independently (§1.2, last row) |
| 9 | G-SUB-103 transition and mirror | In part | The refusal half (non-bare target, attached `main`) is G-SUB-103's existing "bare/linked-worktree controls". The mirror half (no fetch from `origin`, no force-push) is an operator rule with no arm. The plan does not claim an arm; only the log does. No plan change needed |
| 10 | BD-004 bundle capture | Yes | The ten revisions were rechecked read-only (§1.2, H099) |

### 1.5 Findings, with exact text

#### V-R7-01 (Medium): the exact marginal-only cases are summarized as "checkpoint-horizon `p_K`"

**What is wrong.** §9.7 gives exact marginal-only points beyond `p_K` at a checkpoint horizon, for coherent
absorbing forecasts:
- `FirstCrossing` and `TerminalFailure` at `t_K ≤ t_h < t_{K+1}` under `DiscreteInspectionOnly` (`p_K` at a
  non-checkpoint horizon);
- `PersistentFailure{dwell}` under `DiscreteInspectionOnly`: `p_{k*}`;
- `PersistentFailure{dwell}` under `ContinuousTimeBridge`: `p_j` when `t_h − dwell = t_j`, and `0` when `t_h < dwell`.

Four places restate the exceptions narrowly: §9.7's own opening parenthetical, §10.2, the §29.6 trigger for
`FCHEM-DUR-PATH-LAW-UNDECLARED`, and its App. K row. Read literally, §29.6 refuses a point that §9.7 says is exact.

G-DUR-510 (e) cannot detect either failure. Its only absorbing `PersistentFailure` leg uses `(0.1, 0.1)`, where
`p_{k*} = p_1 = p_K`, so a mutant that returns `p_K` passes it.

`calc/ed12.py` finds `k* ≠ K` in 2,093 of 6,000 random draws. One exact case: absorbing onsets of 0.1 each at
t = 5, 15 and 25 give marginals `(1/10, 1/5, 3/10)` at checkpoints `(10, 20, 30)`. `PersistentFailure{10}` at
`t_h = 30` is then exactly `1/5`, under either rule, while `p_K = 3/10`.

**Fix.** Six edits. Edits 5 and 6 make the corrected cases testable. The §50.2 row summarizes arm (e) and can
stay as it is.

1. §9.7, lines 1964–1965.

   Current:
   ```current
   exceptions are an absorbing crossing at a checkpoint horizon and `TerminalFailure` at a checkpoint horizon, both equal
   to `p_K`; R7 review).
   ```
   Replacement:
   ```replace
   exceptions are the exact marginal-only cases below: `TerminalFailure` at a checkpoint horizon, equal to `p_K`, and
   the coherent absorbing cases, each equal to one checkpoint marginal or `0`; R7 review).
   ```
2. §10.2, line 2116.

   Current: ``(except the exact checkpoint-horizon `p_K` cases in §9.7)``

   Replacement: ``(except §9.7's exact marginal-only cases)``
3. §29.6, DUR row, line 6390.

   Current: ``outside §9.7's exact checkpoint-horizon `p_K` cases, or a declared path law``

   Replacement: ``outside §9.7's exact marginal-only cases, or a declared path law``
4. App. K, FCHEM-DUR-PATH-LAW-UNDECLARED row, line 17107.

   Current: ``(outside §9.7's exact checkpoint-horizon `p_K` cases)``

   Replacement: ``(outside §9.7's exact marginal-only cases)``
5. §9.8, G-DUR-510 (e), line 2030.

   Current: ``marginals `(0.10, 0.25)` give `[0.10, 0.25]` between checkpoints under `ContinuousTimeBridge`,``

   Replacement: ``marginals `(0.10, 0.25)` give `[0.10, 0.25]` between checkpoints under `ContinuousTimeBridge`, checkpoints `(10, 20, 30)` with marginals `(0.1, 0.2, 0.3)` give `PersistentFailure{dwell = 10}` at `t_h = 30` the exact point `p_2 = 0.2` under either between-checkpoint rule, and a mutant returning `p_K = 0.3`, or refusing, fails,``
6. BD-147, line 13988.

   Current: ``(0.10, 0.25)` between checkpoints gives `[0.10, 0.25]`,`` (the leading backtick of the
   `(0.10, 0.25)` code span is part of the match).

   Replacement: ``(0.10, 0.25)` between checkpoints gives `[0.10, 0.25]`, `(0.1, 0.2, 0.3)` at checkpoints `(10, 20, 30)` gives `PersistentFailure{10}` at `t_h = 30` the point `0.2` rather than `p_K`,``

**Decidability of the added leg.**
- (i) Defect: the `p_K` mutant returns `0.3 ≠ 0.2`, and a refusing mutant refuses where no refusal is allowed.
- (ii) Honest: exactly `0.2`. The windows are `{10, 20}` and `{20, 30}`, so `k* = 2` under the discrete rule;
  `t_h − dwell = 20 = t_2` under the continuous rule. Exact in `Fraction`.
- (iii) Rule: exact match within `1e-12`, with no refusal.

#### V-R7-02 (Medium): G-WK-01 admission still requires every G-SUB-09 production arm

**What is wrong.**
- §43.4's G-WK-01 row (line 10199), the gate's owning definition, says "The session protocol and selected-profile
  production runtime arms pass (G-WK-100, G-SUB-09)".
- Before R7, all those arms sat in BD-606, an ancestor of the admission bead BD-082. After the split, the
  ledger-finalizer, commit and terminal-intent handoff legs are BD-607's.
- Computed with `plan_beads_parse.ancestors`, BD-607 is neither an ancestor nor a descendant of BD-082. It is not an
  ancestor of the M1 beads that cite G-WK-01 either: BD-088, BD-097, BD-110, BD-130, BD-132, BD-136 and BD-186.

Read literally, G-WK-01 cannot pass at BD-082, because §54.0 rule 7 forbids counting `Pending` as met. Those beads
would then run under `FCHEM-WK-NOT-ADMITTED`. The reading the reviewer intended (R7-cc_8-03: "No edge is needed")
is the one §50.1 states: "runtime legs before the first worker spawn (BD-606)".

**Fix.** §43.4, G-WK-01 row, line 10199.

Current:
```current
The session protocol and selected-profile production runtime arms pass (G-WK-100, G-SUB-09), and every job
```
Replacement:
```replace
The session protocol and the selected-profile G-SUB-09 production legs that precede the first worker spawn pass (G-WK-100; BD-606, §42.6; BD-607's ledger-finalizer and intent-handoff legs qualify the receipt path, not admission; R7 review), and every job
```

This adds no edge and keeps G-SUB-09's fallback ("Withhold the affected qualification") for BD-607's legs.

#### V-R7-03 (Medium): §54.2 and §54.3 omit BD-607's G-SUB-09 production legs

This is residue of the split in phase summaries. The M0 acceptance row (line 12907) and the M1 acceptance row
(line 12920) still name only BD-183 and BD-606.

1. §54.2, M0 acceptance, line 12907.

   Current: `(its process half and G-SUB-09 go live at M1 with BD-183 and BD-606; §46.3)`

   Replacement: `(its process half and G-SUB-09 go live at M1 with BD-183, BD-606 and BD-607; §42.6, §46.3)`
2. §54.3, M1 acceptance, line 12920.

   Current: `G-SUB-09 lab nightly (BD-183) and production admission (BD-606)`

   Replacement: `G-SUB-09 lab nightly (BD-183) and production legs (BD-606 before the first worker spawn, BD-607 for the ledger-finalizer and intent-handoff legs; §42.6)`

#### V-R7-04 (Low): two absorbing edge cases have no stated bound

**Case 1.** Absorbing `PersistentFailure` under `ContinuousTimeBridge` with `t_h − dwell > t_K` has no stated
bound. It is `[p_K, 1]`, and it occurs in 732 of the 6,000 random draws.

§9.7, line 1991. Current:
```current
between checkpoints with `p_0 = 0`, and `0` if `t_h < dwell`).
```
Replacement:
```replace
between checkpoints with `p_0 = 0`, `[p_K, 1]` after the last checkpoint `t_K`, and `0` if `t_h < dwell`).
```

**Case 2.** Absorbing `PersistentFailure` under `DiscreteInspectionOnly` with no dwell-spanning window inside
`[0, t_h]` has no stated value. It is `0`.

§9.7, lines 1989–1990. Current:
```current
(the earliest checkpoint of the latest dwell-spanning window ending at or before
`t_h`)
```
Replacement:
```replace
(the earliest checkpoint of the latest dwell-spanning window ending at or before
`t_h`; `0` when no such window exists)
```

Both values are contained in every random world tested.

#### V-R7-05 (Low): `DiscreteInspectionOnly` has no stated event semantics

Two rules hold only if a functional under `DiscreteInspectionOnly` is evaluated on the inspected states:
- the discrete Fréchet union bound;
- the absorbing point `p_K` at `t_K ≤ t_h < t_{K+1}`.

Under latent-state semantics, the absorbing `TerminalFailure` between checkpoints differs from `p_K` in 1,828 of
6,000 draws (`calc/ed12.py`, semantics probe). The non-absorbing "`[0, 1]` at a non-checkpoint horizon" stays sound
under either semantics.

§9.7, line 1974. Current:
```current
(R7 review). With `absorbing = false`: `FirstCrossing` under `DiscreteInspectionOnly` gets the Fréchet union bound
```
Replacement:
```replace
(R7 review). Under `DiscreteInspectionOnly` the declared functional is evaluated on the inspected states at the
checkpoints `t_k ≤ t_h`, and under `ContinuousTimeBridge` on the latent path at every `t ≤ t_h`. With
`absorbing = false`: `FirstCrossing` under `DiscreteInspectionOnly` gets the Fréchet union bound
```

#### V-R7-06 (Low): §46.1 cites §46.3 for build controls that §46.5 sets

§46.3 is the enforcement-layer table. The build `jobs = 8`, ≤ 8 test threads and `timeout` ≤ 3600 s are set in
§46.5 (line 10871).

§46.1, line 10785. Current: `its limits are §46.3's cooperative controls`

Replacement: `its limits are the cooperative controls of §46.3 and §46.5`

#### V-R7-07 (Low): the §54.16 stress scenario still says "every OPEN at its fail-closed default"

*Default inputs* (line 13342) now has the base and stress schedules assume OPEN-OWN-01 approved with a build path,
to evaluate downstream feasibility. The stress definition says otherwise.

§54.16, line 13325. Current:
```current
  stress (high effort; every OPEN at its fail-closed default; no lab, no second ISA host, no qualified Linux runner).
```
Replacement:
```replace
  stress (high effort; every OPEN at its fail-closed default, OPEN-OWN-01's build path treated as *Default inputs*
  states; no lab, no second ISA host, no qualified Linux runner).
```

#### V-R7-08 (Low, tool): the new predicates have no in-memory controls

**What is wrong.**
- Every earlier predicate in `check_beads_dag.py` proves itself on each run with in-memory negative controls.
- The two new §56.1 predicates (sources/sink, and totals) have none. F-GEM's M09 and M34 controls ran as mutated
  plans in its `$TMPDIR` and are not in the repository.
- §56.1 (lines 13620–13623) nevertheless says the R7 checks come "with negative controls that empty a bead's
  Depends-on cell, drop an edge, or delete either disposition clause". BD-003 lists the same controls.
- The predicates themselves fire: my mutants V01–V05 and V10 all exit 1.
- The build-path predicate checks only the phrases `record the build-path disposition` and `BD-003's build-path
  disposition`. Deleting BD-016's "blocked, never failed" sentence or BD-003's `Unavailable` sentence still exits 0.
  That is acceptable for a presence check, so no change is proposed for it.

**Fix.** Tested on a copy of the 9f6da02 checker (`tooltest/check_beads_dag.py`). The real plan gives `ALL OK`, with
both new controls `-> refused`. V01, V02 and V06 still fail on their predicates.

`planning/tools/check_beads_dag.py`, lines 75–79. Current:
```current
if not m_src or sorted(sources) != sorted([m_src[2], m_src[3]]) or sinks != [m_src[4]]:
    fail(f'sources/sinks differ from §56.1: computed {sources} / {sinks}')
per = Counter(sec[b] for b in ids)
if not m_tot or [int(x) for x in m_tot.groups()] != [len(ids), per['56.2'], per['56.3'], per['56.4'], per['56.5'], nedges]:
    fail(f'bead/edge totals differ from §56.1: computed {len(ids)} {dict(per)} {nedges}')
```
Replacement:
```replace


def fact_issues(srcs, snks, per, n_edges):
    out = []
    if not m_src or sorted(srcs) != sorted([m_src[2], m_src[3]]) or snks != [m_src[4]]:
        out.append('sources/sinks')
    if not m_tot or [int(x) for x in m_tot.groups()] != [len(ids), per['56.2'], per['56.3'], per['56.4'],
                                                          per['56.5'], n_edges]:
        out.append('totals')
    return out


per = Counter(sec[b] for b in ids)
fi = fact_issues(sources, sinks, per, nedges)
if 'sources/sinks' in fi:
    fail(f'sources/sinks differ from §56.1: computed {sources} / {sinks}')
if 'totals' in fi:
    fail(f'bead/edge totals differ from §56.1: computed {len(ids)} {dict(per)} {nedges}')
```

The R7 negative-control block, at its end. Current:
```current
    controls.append(result)
if not all(controls):
```
Replacement:
```replace
    controls.append(result)
for label, args in (('a Depends-on cell emptied (a new source, one edge fewer)', (sources + ['BD-675'], sinks, per, nedges - 1)),
                    ('a dropped edge', (sources, sinks, per, nedges - 1))):
    result = bool(fact_issues(*args))
    print(f'  {label}: -> {"refused" if result else "CONTROL FAILED"}')
    controls.append(result)
if not all(controls):
```

The alternative is to leave the tool alone and reword §56.1 and BD-003 to say that the empty-cell and dropped-edge
controls are BD-003's planted manifests. The patch is better, because it keeps the checker's "in-memory negative
controls" contract.

### 1.6 Checker runs on the 9f6da02 plan

| Check | Result |
|---|---|
| `check_plan_ids.py` | exit 0; `beads=258 edges=674 unknown_deps=[]`, `cycles=0`, `topo_order_violations=0`; UNDEF only for the known provenance aliases |
| `check_beads_dag.py` | `ALL OK`; sources `BD-001`, `BD-013`; sink `BD-180`; chains 7/27/41/51; 75 of 75 projections OK; largest WP SCC 35; both R7 controls `-> refused` |
| `plan_beads_parse.py` | `beads 258 edges 674 badcols []`, no duplicate ids, no bad deps |
| `r3x_coverage.py` | no disposition 0, no R3X citation 0 |
| `r6x_coverage.py` | exit 0; no disposition 0, no R6X citation 0 |
| Code fences | 114 fence lines, even |
| F-GEM anchors (`r7_verify/F-GEM_reverify.py`, pointed at the blob) | 65 new present once, 47 old absent, 7 tool-new present, 1 tool-old absent, errors 0 |

### 1.7 For C-R7 and Part 2

- V-R7-01 … V-R7-07 are plan edits that C-R7 may already have made in its residue sweep (MO-CONSOL-R7 task 9 names
  "a marginal-only crossing bound stated for combinations it does not cover"). Part 2 checks the live plan for each
  one and reports any that are still open.
- V-R7-08 is a tool edit, outside C-R7's plan-only rules. The owner or a Claude integrator applies it, or §56.1 is
  reworded instead.

PASS V-R7 PART1 DONE

## Part 2: C-R7

I checked the live plan at `a4e34e2723c60bc1` (SHA-256 prefix, 17,114 lines), the same file C-R7's log names.
The scope is `git diff 9f6da02 -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/tools/check_beads_dag.py`:
26 plan hunks and 2 tool hunks. Every hunk maps to a claim in `R7_CONSOLIDATION_LOG.md` §9, and no hunk lacks a
log claim. Every number was recomputed from the plan text with my own scripts (scratchpad `v/p2/`: `recount.py`,
`regs.py`, `ed12_p2.py`, `mutants_live.py`, `toolmut.py`), never from C-R7's log.

### 2.1 Verdict

**No High and no Medium. Six Low.**
- C-R7 applied V-R7-01 … V-R7-08 correctly. Six of the seven plan items match my Part 1 replacement text word for
  word, and V-R7-04 is reworded. The V-R7-08 tool patch is stronger than the one I proposed.
- Every new number holds: the version row, the §0.6.1 R7 row, every recount and the new ED-12 leg.
- All checkers pass. F-GEM's content script misses exactly the four strings V-R7-01 replaced, as expected.
- The six Low findings:
  - two §9.7 clauses read wider than §9.7's rules (P2-01, P2-02);
  - two summaries name two of BD-607's three G-SUB-09 legs (P2-03);
  - the §0.6.1 R7 row credits all four R7 controls to the integrators (P2-04);
  - App. K's FCHEM paragraph keeps a canonical count that went stale in R6X (P2-05, pre-existing);
  - §56.1's FACT label still dates its last rerun to R6X (P2-06).
- P2-01 and P2-03 come from my own Part 1 replacement text, which C-R7 applied word for word. P2-06 sits in an
  F-GEM hunk that I passed in Part 1.

**New text, fresh eyes (V-R7 task 2).** C-R7 added four mechanisms:
- the `DiscreteInspectionOnly` / `ContinuousTimeBridge` evaluation sentence;
- the two absorbing edge clauses;
- the M4 kill listings;
- the in-memory §56.1 controls.

An implementer following them would not:
- build the wrong thing: each value §9.7 now states contains the true value in every random absorbing world I drew;
- hit a contradiction it cannot resolve: the stated bounds overlap, and none excludes another;
- be unable to satisfy a bead's "Done when": BD-147's new leg tests its own `fchem-durability` type, and the row
  parses with WP-17 and its dependencies BD-146 and BD-505 unchanged;
- produce a claim the epistemic contract forbids.

### 2.2 Hunk table

Line numbers are in the live plan.

| Hunk | Location | Change | Verdict | Evidence |
|---|---|---|---|---|
| C01 | L17 version row | 0.8 → 0.9; R1–R7; "R3X, R4, R5, R6, R6X and R7 integrations" | Correct | MO task 8 |
| C02 | L346 §0.6.1 R7 row | Filled | Correct except P2-04 | Verdicts and severities recounted from the five reviews: agy_1 14 (5/6/3), agy_2 10 (3/6/1), cc_7 12 (1/7/4), cc_8 8 (3/3/2), cc_9 11 (0/6/5; its -11 is "Low (pre-existing)"), so 55 = 12/28/15. Dispositions from the five logs: F-SCI-A 2/5/0/0, F-SCI-B 3/6/0/2, F-STAT 7/7/0/2, F-GEM 2/7/0/1, F-GOV 3/6/2/0, so 17/31/2/5. 10 PD IDs: 0 at `daa9f03`, 10 at `9f6da02`. Glossary 148 → 168. Churn: PLAN_R6X (= `daa9f03`) 16,904, `9f6da02` 17,109, live 17,114. 258 beads; edges 673 → 674 |
| C03 | L1965–1966 §9.7 opening | V-R7-01 edit 1 | Applied word for word; P2-01 | — |
| C04 | L1974–1975 §9.7 | V-R7-05 evaluation sentence | Applied word for word; correct | It agrees with the discrete Fréchet bound, the absorbing `p_K` at `t_K ≤ t_h < t_{K+1}` and every continuous rule. The non-absorbing "`[0, 1]` at a non-checkpoint horizon" stays a sound, loose bound |
| C05 | L1992–1993 §9.7 | V-R7-04 absorbing `PersistentFailure` edge cases | Values correct; case 1 reworded; P2-02 | `ed12_p2.py`: no window spans `dwell` (25 against the span 20 of `(10, 20, 30)`) gives exactly `0`. `[p_K, 1]` contains the truth in all 12,396 drawn worlds. Case 2's "if no window spans `dwell`" is equivalent to my "no such window", because L1980 defines the windows within `[0, t_h]` |
| C06 | L2033 G-DUR-510 (e) | V-R7-01 edit 5 | Applied word for word; holds | Exact in `Fraction`. Onsets 0.1 at 5, 15 and 25 give marginals `(1/10, 1/5, 3/10)`. Discrete rule: `k* = 20` gives `1/5`. Continuous rule: `F(30 − 10) = 1/5`. A `p_K = 3/10` mutant fails, and the leg sits in the `absorbing = true` clause |
| C07 | L2119 §10.2 | V-R7-01 edit 2 | Applied word for word | — |
| C08 | L5159–5160 §25.4 | "touch cooling over a dwell, cooling duration" → "contact transient over a dwell, sustained heat-absorption duration and recharge (labelled apart, never "cooling", under OPEN-OWN-05)" | Correct | F-GOV log §5 offered this to C-R7. It matches OPEN-OWN-05's default (L12688, L13150), §38.1's three separately labelled scores (L8594) and PROT-TOUCH-01/02 (L16528–16529). No "touch cooling" remains, and F-GOV's script passes |
| C09 | L6394 §29.6 DUR row | V-R7-01 edit 3 | Applied word for word | — |
| C10 | L10203 §43.4 G-WK-01 | V-R7-02 | Applied word for word; P2-03 | It now agrees with §50.1, §42.6 (L9871), BD-606 and BD-607 (L13800–13825) and §46.1 (L10770). No G-SUB-09 text still requires a BD-607 leg before admission |
| C11 | L10789 §46.1 | V-R7-06 | Applied word for word | §46.5 sets `jobs = 8`, the test-thread cap and the timeout |
| C12 | L11319 Part VIII map | 184 → 194 planted defects | Correct | 194 PD rows |
| C13 | L12199 §50.2 G-RUNG-51† phase | + "GF-72 arm with SRM-PF (M4 at the earliest)" | Correct | It matches §16.6 (L3343: "due when a phase claims that provider, M4 at the earliest, §54.9"), §54.9's SRM-PF row at M4 (L13013) and §56.6's BD-175 row (L14086) |
| C14 | L12785 §54.0 M4 kills cell | + KILL-GYM-510, -511, -530…533 | Correct | F-SCI-B log §5 note 2. The six §51 rows (L12412–12417) are dated "Month 24 (M4 exit)" |
| C15 | L12911 §54.2 | V-R7-03 edit 1 | Applied word for word | — |
| C16 | L12924 §54.3 | V-R7-03 edit 2 | Applied word for word; P2-03 | — |
| C17 | L12967 §54.6 kill row | + the six kills, "decided: measured, or `UNMEASURED-KILLED` if their gates have not closed (E036)" | Correct | The review tags X02, X05, ED-23, ED-24, X06 and X08 match the six §51 rows in order. The decision rule is §54.0 rule 3 |
| C18 | L13135 §54.12 Month 24 | + "G-GYM-510, -511, -530…533 (KILL-GYM-510, -511, -530…533)" | Correct | Same form as "G-GYM-40 arm (p) (KILL-GYM-40)" in the same row |
| C19 | L13329–13330 §54.16 stress | V-R7-07 | Applied word for word | It agrees with *Default inputs* (L13347–13350) |
| C20 | L13462 §56.0 | 257 → 258 | Correct | Checker: 258 beads |
| C21 | L13993 BD-147 | V-R7-01 edit 6 | Applied word for word; holds | Same arithmetic as C06. `plan_beads_parse`: BD-147 keeps WP-17 and its dependencies BD-146 and BD-505 |
| C22 | L14133 §56.7 item 1 | 257 → 258 | Correct | — |
| C23 | L14255–14256 App. A header | 148 → 168, 86 → 106, "R4, R6X and R7" | Correct | 168 rows = 62 + 106; 68 ⁺ (unchanged since `daa9f03`, so the 20 R7 terms are unmarked); 5 †; 95 unmarked (57 + 38) |
| C24 | L15451 App. K total | 1,519 → 1,529 | Correct | 1,529 ID rows across 25 families, no duplicates |
| C25 | L16623 PD header | (184) → (194) | Correct | 194 rows |
| C26 | L17112 App. K FCHEM-DUR-PATH-LAW-UNDECLARED | V-R7-01 edit 4 | Applied word for word | — |
| T1 | `check_beads_dag.py` L75–90 | `fact_issues` refactor | Correct | My Part 1 patch, word for word. The real plan still gives `ALL OK` |
| T2 | `check_beads_dag.py` L558–566 | Two in-memory controls, each with an expected predicate set | Correct; stronger than proposed | `toolmut.py` mutants (table 2.6) each make a control print `CONTROL FAILED` and exit 1. Under my `bool()` form, mutant T2 would still have refused the emptied-cell control, because `totals` fires alone |

### 2.3 C-R7's dispositions of V-R7-01 … V-R7-08

| Item | C-R7 | Verdict | Evidence |
|---|---|---|---|
| V-R7-01 (M) | All six edits applied | Correct | All four summaries now cite "§9.7's exact marginal-only cases". The only "checkpoint-horizon" left is App. K's INV-DUR-510 row (L15739), which also names the coherent absorbing cases, so it is correct. The new leg recomputes exactly (C06) |
| V-R7-02 (M) | Applied | Correct | C10 |
| V-R7-03 (M) | Both rows applied | Correct | C15, C16 |
| V-R7-04 (L) | Applied in pass 1 | Correct values; P2-02 on case 1's wording | C05 |
| V-R7-05 (L) | Applied | Correct | C04 |
| V-R7-06 (L) | Applied | Correct | C11 |
| V-R7-07 (L) | Applied | Correct | C19 |
| V-R7-08 (L, tool) | Patch plus controls with expected sets | Correct | §56.1's and BD-003's claim of in-memory controls ("empty a bead's Depends-on cell, drop an edge, or delete either disposition clause") is now true. I reproduced the mutated-plan runs the addendum asks for, against the live checker (table 2.6) |

### 2.4 Findings, with exact text

#### V-R7-P2-01 (Low): §9.7's opening calls every coherent absorbing case a point

This is my V-R7-01 edit 1, applied word for word.

**What is wrong.** The parenthetical reads as if every coherent absorbing case equals one marginal or `0`. The rules
below it give intervals under `ContinuousTimeBridge` between checkpoints:
- `[p_K, p_{K+1}]`, `[p_K, 1]` and `[0, p_1]` for `FirstCrossing` and `TerminalFailure`;
- `[p_j, p_{j+1}]` and `[p_K, 1]` for `PersistentFailure`.

In `ed12_p2.py`, the absorbing continuous `TerminalFailure` between checkpoints is a non-degenerate interval in 3,549
of 6,000 draws. INV-DUR-510 already says "the exact absorbing checkpoint cases of §9.7". The detailed rules govern,
so this is wording.

§9.7, line 1966. Current:
```current
the coherent absorbing cases, each equal to one checkpoint marginal or `0`; R7 review)
```
Replacement:
```replace
the coherent absorbing cases below that equal one checkpoint marginal or `0`; R7 review)
```

#### V-R7-P2-02 (Low): the new `[p_K, 1]` clause overlaps the between-checkpoint clause

**What is wrong.**
- My V-R7-04 text read "`[p_K, 1]` after the last checkpoint `t_K`". C-R7 wrote "`[p_K, 1]` if `t_h − dwell > t_K`"
  and dropped "last".
- §9.7 uses `t_K` both for the last checkpoint at or before `t_h` (L1971–1972, L1987–1989) and for a later
  `t_{K+1}`.
- So when a checkpoint exists after `t_h`, an input with `t_K < t_h − dwell < t_{K+1}` meets two clauses: "`[p_j,
  p_{j+1}]` between checkpoints" and "`[p_K, 1]`".

Both bounds are sound. With checkpoints `(10, 20, 30, 40)` and `t_K < t_h − dwell < t_h < t_{K+1}`, `ed12_p2.py`
finds the truth inside both bounds in all 12,396 worlds, and `[p_K, p_{K+1}]` is strictly tighter in all 12,396. An
implementer still cannot tell which bound to emit. The `FirstCrossing` clause two lines above already resolves the
same choice with "with no later checkpoint `t_{K+1}`".

§9.7, line 1993. Current:
```current
`[p_K, 1]` if `t_h − dwell > t_K`,
```
Replacement:
```replace
`[p_K, 1]` if `t_h − dwell > t_K` with no later checkpoint `t_{K+1}`,
```

#### V-R7-P2-03 (Low): two summaries name two of BD-607's three G-SUB-09 legs

This is my V-R7-02 and V-R7-03 text, applied word for word.

**What is wrong.** §42.6, the owning definition (L9871–9872), says "BD-607 runs the ledger-finalizer, commit and
terminal-intent handoff legs". The §43.4 and §54.3 parentheticals omit the commit leg. The admission scope itself is
right, because the commit leg follows the first worker spawn either way.

1. §43.4, G-WK-01 row, line 10203.

   Current: `BD-607's ledger-finalizer and intent-handoff legs qualify the receipt path`

   Replacement: `BD-607's ledger-finalizer, commit and terminal-intent handoff legs qualify the receipt path`
2. §54.3, M1 acceptance, line 12924.

   Current: `BD-607 for the ledger-finalizer and intent-handoff legs`

   Replacement: `BD-607 for the ledger-finalizer, commit and terminal-intent handoff legs`

#### V-R7-P2-04 (Low): the R7 row credits four R7 controls to the integrators

**What is wrong.** The row's integrator clause says "4 in-memory R7 negative controls". At `9f6da02` the checker held
two R7 controls, F-GEM's BD-003 and BD-016 build-path clauses (lines 540–546 of that blob). C-R7 added the other two
under V-R7-08 (live L558–566).

§0.6.1, R7 row, line 346 (two edits).

1. Current: ``1 bead edge added (BD-607 → BD-675) and 4 in-memory R7 negative controls in `check_beads_dag.py` ``

   Replacement: ``1 bead edge added (BD-607 → BD-675) and 2 in-memory R7 negative controls in `check_beads_dag.py` (F-GEM's build-path clauses)``
2. Current: ``and applied V-R7 part 1 (`V-R7-01…08`)``

   Replacement: ``and applied V-R7 part 1 (`V-R7-01…08`; V-R7-08 added the other 2 in-memory controls, for the §56.1 facts)``

#### V-R7-P2-05 (Low, pre-existing since R6X): App. K's FCHEM rule states 218 canonical codes

**What is wrong.** The FCHEM group paragraph says "one row per canonical code (218, …), per named alias (6 …) and
per B3 numeric alias (32 …)". That sums to 256, but the group header says 267. The group's rows are 229 canonical,
6 named aliases ("Alias of …") and 32 numeric aliases. §29.6 itself says "229 canonical codes, with 6 named aliases
and 32 numeric ones".

The snapshots show the paragraph at 218 since PLAN_R4. §29.6 moved to 229 in PLAN_R6X, and the paragraph did not
follow. C-R7's §7 table verified 229 / 6 / 32 but left the sentence unchanged. MO task 7 lists the App. K family
headers.

App. K, FCHEM group, line 16841. Current: `one row per canonical code (218,`

Replacement: `one row per canonical code (229,`

#### V-R7-P2-06 (Low): §56.1's FACT label dates its last rerun to R6X

**What is wrong.** The paragraph reports 674 edges, a count that includes the R7 edge, and it says "R7 added
BD-607 → BD-675". Its label still reads "rerun at R3, after the R3X review and after the R6X review". F-GEM's hunk
added the R7 sentence, and I passed that hunk in Part 1. C-R7's recount confirmed the numbers but not the label.

§56.1, line 13515. Current: `after the R3X review and after the R6X review, 2026-11-28)`

Replacement: `after the R3X review, after the R6X review and after R7, 2026-11-28)`

### 2.5 Recounts, from the live plan text

| Quantity | Stated | Recomputed | Verdict |
|---|---|---|---|
| App. K total | 1,529 | 1,529 ID rows, 1,529 unique | Correct |
| App. K PD | 194 | 194 rows; PD-480…486, -495, -497 and -505 present (none at `daa9f03`) | Correct |
| App. K other 24 headers | GOAL 27 … FCHEM 267 | Each equals its row count; G is 264 plus the 2 aliases = 266 rows | Correct |
| App. K FCHEM paragraph | 218 canonical | 229 | P2-05 |
| App. A | 168; 62 + 106; 68 ⁺; 5 † | 168 rows; 68 ⁺; 5 †; 95 unmarked | Correct |
| §48.0 / §48.14 | 74 (13/6/11/13/5/5/8/9/4); 29 live at M0 | 74 G-VV-CG rows with exactly that split; the §54.2 M0 list expands to 29 | Correct |
| §50.0 | 264 (186 outside G-VV) | Area cells sum to 264. G rows 266 − 2 aliases = 264; 264 − 78 G-VV = 186. §50.1–50.4 hold 190 gate rows (186 + G-VV-100…103) | Correct |
| §51.0 | 82 | Family cells sum to 82; 82 kill rows | Correct |
| §53.0 | 133 (114 + 19) | Cells sum to 133; 133 unique OPEN rows; owner rulings 19 | Correct |
| §29.6 | 267 (229 / 6 / 32) | 80 + 149 = 229; App. K holds 6 named and 32 numeric aliases | Correct |
| §55.1 | 41 WPs | 41 | Correct |
| §56.1 | 258 (17/72/95/74), 674 edges, sources BD-001 and BD-013, sink BD-180, chains 7/27/41/51, WP SCC 35 | The checker reproduces each | Correct |
| §0.6.1 R7 | 55 (12/28/15); 17/31/2/5; churn 16,904 → 17,109 → 17,114 | See C02 | Correct (P2-04 aside) |
| Fences | 116 | 116 fence lines, even. 114 start at column 0; Part 1's "114" counted only those, and two fences are indented | Correct |

### 2.6 Checker runs on the live plan

| Check | Result |
|---|---|
| `check_plan_ids.py` | exit 0; `beads=258 edges=674 unknown_deps=[]`, `cycles=0`, `topo_order_violations=0`; UNDEF only for the known provenance aliases (OPEN-OWN-LAB, OPEN-OWN-RIDER, UA-1…9) |
| `check_beads_dag.py` | exit 0, `ALL OK`. Sources `BD-001`, `BD-013`; sink `BD-180`; chains 7/27/41/51; 75 of 75 projections OK; largest WP SCC 35. 33 negative controls `-> refused`, 0 `CONTROL FAILED`, including the 4 R7 controls |
| `r3x_coverage.py` | exit 0; 99 entries; no disposition 0; no R3X citation 0 |
| `r6x_coverage.py` | exit 0; 80 items; no disposition 0; no R6X citation 0 |
| `plan_beads_parse.py` | exit 0; `beads 258 edges 674 badcols []`; no duplicate ids; no bad dependencies; Kahn 258 of 258 |
| `r7_verify/F-GEM_reverify.py` | exit 1, as expected. 65 PLAN_NEW, 47 PLAN_OLD, 7 TOOL_NEW and 1 TOOL_OLD checked. Exactly 4 errors: `§9.7 opening`, `§10.2 caveat`, `§29.6 DUR -PATH-LAW-UNDECLARED` and `App. K FCHEM-DUR-PATH-LAW-UNDECLARED`, the four strings V-R7-01 edits 1–4 replaced. Its G-DUR-510 (e) and BD-147 anchors still match, because those edits were insertions |
| `r7_verify/F-GOV_reverify.py` | exit 0, `ALL OK` (64 new strings once each, 36 replaced strings absent) |
| `r7_verify/F-SCI-A_verify_edits.py` | exit 0; 34 present, 13 absent, 0 problems |
| `r7_verify/F-SCI-B_verify_edits.py` | exit 0; `PROBLEMS 0` |
| `R7_FIX_F-STAT_reverify.py` | exit 0; `RESULT PASS` (47 groups, 91 new, 71 old, 0 failing) |

My checker mutants were rerun against the live checker on the live plan (`mutants_live.py`).
- **Exit 1, each on its predicted predicate:** V01 (BD-675's Depends-on cell emptied), V02 (a redundant edge
  dropped), V03, V04, V05, V06, V07 (a disposition clause deleted) and V10. V01 computes 673 edges, so BD-675 has
  one dependency and the control label "one edge fewer" is accurate.
- **Exit 0, the presence-check limits recorded in Part 1:** V08, V09 and V11.

Tool mutants (`toolmut.py`, each run on a copy beside `plan_beads_parse.py`):

| Mutant | Exit | Controls |
|---|---|---|
| T0, unchanged copy | 0 | Both controls `-> refused` |
| T1, `fact_issues` returns `[]` | 1 | Both `CONTROL FAILED` |
| T2, sources/sinks check removed | 1 | Emptied-cell control `CONTROL FAILED` |
| T3, edge argument ignored | 1 | Both `CONTROL FAILED` |

### 2.7 Notes

- **Line width.** C-R7's edits leave lines 1966 (166 characters) and 10789 (131) over 120. The plan already had 82
  prose lines over 120 at `9f6da02` and has 84 now. No checker enforces a width, so this is not a finding.
- **The R7 row, if part 2 is recorded there.** In §0.6.1 line 346, replace ``verifier V-R7 (Claude, part 1 on
  F-GEM's hunks: no High, 3 Medium, 5 Low, applied in C-R7)`` with ``verifier V-R7 (Claude, part 1 on F-GEM's
  hunks: no High, 3 Medium, 5 Low, applied in C-R7; part 2 on C-R7's hunks: no High, no Medium, 6 Low)``. Replace
  ``plus V-R7 part 1 addendum: 8 (0/3/5)`` with ``plus V-R7 addenda: part 1, 8 (0/3/5); part 2, 6 (0/0/6)``.
  Recount the churn cell after the edits.
- **No plan or tool edits.** I edited neither the plan nor any tool. All scratch work stays in the session scratchpad
  under `v/p2/`, and no file was deleted.

PASS V-R7 PART2 DONE
