# Read the M0 exit record at a commit

Run from the repository root with `FCHEM_XTASK_BIN` pointing to the compiled `xtask` for this review.
The draft prints Markdown by default. Add `--json` to inspect all nine rows, each gate and its evidence,
the green list and the reasons the exit is blocked.

```sh
python3 -IB docs/delivery/BD-075/exit_record.py draft 30adb700 --evidence-rev 97847274
python3 -IB docs/delivery/BD-075/exit_record.py draft 30adb700 --evidence-rev 97847274 --require-exact-commit --json
python3 -IB docs/delivery/BD-075/exit_record.py draft c2fe160a --json
```

All three examples exit **3** because M0 is blocked. A conclusive exit returns 0.
`check` returns 1 for a record that disagrees with the evidence. Regenerate a draft for review before filing it.
Keep the original dated records intact.

`exit_record.py log` prints one §56.0 line for each blocker, row, kill criterion, gate, deferral and OPEN item of the
committed record, and exits like `check`. Every line names the files it was judged from by their digests. A row on its
fallback, like a kill that fired, is `FAIL`: the log vocabulary has no other word, and `fallback` and `form` say which it is.
A deferral's `PASS` means that its owner, date and acquisition are recorded; the arm is still not live.

## What changed between these reviews?

| Candidate | How receipts are counted | M0 verification gates met | BD-036 round trip | G-RUNG-01 | Green gates across the entire draft |
|---|---|---:|---|---|---:|
| `c2fe160a` | Reuse allowed | 9/29 | Carried | Pending | 12 |
| `30adb700` with filing `97847274` | Reuse allowed | 29/29 | Carried | CriterionMet | 69 |
| Same candidate and filing | Exact commit required | 0/29 | Stale | Pending | 39 |

At `c2fe160a`, the dependency digest of `G-VV-CG0-04` changed. The other four components and the
round trip passed. Counting the round trip again as a complete `G-RUNG-01` would give a thirteenth
green gate. The extra three passes above the nine are the historical week-one gates.

At `30adb700`, row 4 uses its fallback. Seven blockers remain with reuse allowed. The candidate has
no `G-SUB-103` record and its issue ledger still has BD-063, BD-068, BD-069, BD-074, BD-603 and BD-561
open. The later filing supplies measurements bound to that candidate. Its later issue closures have
no effect on the earlier ledger. Exact mode also withholds row 6 because `G-VV-CGR-03` is carried.

## Which inputs does a review use?

- The candidate supplies its source, lock, gate declarations, issue ledger, journey specifications and
  policy. By default it supplies its own records. Only `--evidence-rev` selects a later filing. The filing
  must descend from the candidate, and the checks still enforce each record's revision rule.
- The [merge comparison](../records/MERGE_COVERAGE.md) takes its expected tests from
  `xtask ci --lane merge --list --json` and binds the registry to the candidate. A partial list, a
  missing test direction or an unmatched journey receipt blocks credit even when the summary says PASS.
  For each profile the reader pairs the receipt with its complete JSONL log. It checks the candidate's
  ordered stages and owners, one run, all result, reach and no-stub rows, and the final digest of the
  original receipt bytes. The three rows for a stage must agree on its digest. Only the Rust producer
  and its tests can recompute that digest from the in-memory stage. A missing or inconsistent pair
  leaves the review pending. A recorded refusal retains its code and verdict.
- `xtask check-gates --strict-m0` checks a read-only export with separate commit history. It reports the
  receipt status and qualification of every component. A mismatch identifies the input group. A failed
  control defeats a pending component. An unavailable verifier leaves the exit blocked.
- `check-chem-claims` checks the complete registry against the comparison base. Its six green quantity
  batteries among 18 rows at `30adb700` have their own subject and test bindings. This count stays
  separate even when the gate policy requires exact commits.
- For a [candidate handoff](../FW-75/bind_candidate.py), supply `--candidate-index FILE`. The index pins
  the branch, policy, source view, base registry, nested receipt and body store. Exact policy cannot be
  relaxed. Use `--branch dual-isa` only for evidence on that branch. A local binary path can also be
  given with `--xtask-bin`. Check its recorded digest against the binary intended for review.

When comparing multiple handoffs for one resolved revision, the reader loads the original Git source
once. Each comparison still checks the complete exported tree against those bytes before and after the
two commands. It reopens the index, history, claims, receipt store and verifier. A changed source or a
missing verifier in a later review cannot inherit the previous result.

## Replay the controls

```sh
python3 -IB docs/delivery/BD-075/exit_record.py --test
python3 -IB docs/delivery/BD-075/test_exit_record.py
python3 -IB docs/delivery/FW-75/test_exit_verification.py \
  --xtask-bin "$FCHEM_XTASK_BIN" \
  --synthetic-dir "$HOME/projects/.release-staging/franken_chemistry_fw7509_control" \
  --log "$BIG_SCRATCH/fw7509-$(date -u +%Y%m%dT%H%M%SZ).jsonl"
```

Use a fresh log path. The last command also checks its §56.0 log with `xtask check-log`.
It retains a synthetic exact handoff for inspection and checks that a decoy directory cannot change
the diagnosis. The synthetic evidence exercises software behavior only and must never be filed.
