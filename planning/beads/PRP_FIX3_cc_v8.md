# PRP cycle 1 FIX3 · cc_v8

**Result.** All five findings in `PRP_RECHECK2_cc_v8.md` are fixed: one Medium and four Low. The pass made two plan
edits, both in §26.6, and wrote four live `br` issues. No new ID was minted, so no register or Appendix K row changes.
The two plan edits restore §51.1's stronger kill conditions. Nothing was weakened.

**Concurrency.** The lead ruled every family free. BD-456 and BD-500 are logged by lane 3 (`ROUND_11_cc_p12.md` L26
and L28), and BD-181 and FW-24 have no active polisher. BD-181 sits in `R7_cc_p14.txt`, but that lane had no log
when I wrote. Each write read the issue fresh with `br show --json` and passed `--if-unchanged <updated_at>`,
`RUST_LOG=error` and `--lock-timeout 60000`. Each edit's old string was checked to occur exactly once before the
write.
The two rewritten acceptance lists use the full-list `--acceptance-criteria` form. Every earlier item is unchanged and
in order, and one new item is appended. Each issue got one `--append-notes` line naming its finding. Read-back matched
the intended description, acceptance and notes for all four issues. Status and dependency counts did not change. The
JSONL export carries all four notes lines.

## Findings

| Finding | Status | Live bead edits | Plan hunks |
|---|---|---|---|
| M1 | Fixed | **BD-456.07** (read at 03:53:56, written at 07:26:56 UTC). Step 3's "[U: entry form; default: gate id plus gate-record id]" now says that §48.2 fixes each entry: one per gate arm or rule, with its id, its planted defect where it has one and its test names; only formatting syntax is [U]. The bead's local test reads the entries back, and `check-contracts` checks headings. The Unit bullet becomes a local conformance read-back over both files: a planted list missing an arm, a planted defect or a test name fails, and the complete lists pass. A failure row was added. Done when and evidence now name the local read-back result and the heading check. New item 7 supersedes item 5's "entry form [U]" and, for entry content, item 6's "pass xtask check-contracts read-back". The GateKind read-back, both gates' arms, the arm table and the CG5-01 rows are unchanged. | None. §48.2 L11558–11560 supplies the entry rule. |
| L1 | Fixed | None. No bead quotes the §26.6 rows; FW-10.10 and FW-38.11 already state §51.1's conditions. | **§26.6 L5699–5700**, two exact-string replacements (below). The KILL-GYM-151 and -152 conditions now match §51.1 L12549–12550 word for word. Both fallbacks are kept, and `beads PRP` is added to each row's citation. |
| L2 | Fixed | **BD-181.02** (read at 11-29 21:54:08, written at 07:26:58 UTC). The log field "`inputs` the clone tree hash" now reads "`inputs` the clone's §41.5 `deps_clone_blake3` tracked-file hash", and the bullet was reflowed. §41.5 was added to Plan references. Tests and acceptance did not change; no acceptance item named the hash. | None. §41.5 L9597 and L9626–9632 and §32.5 L7297–7299 define the hash. |
| L3 | Fixed | **FW-24.10** (read at 05:06:24, written at 07:26:58 UTC). Step 7's quote now puts "(beads D1)" after "recorded beside them" and ends "(beads PRP)". After whitespace normalization, the quoted span (682 characters) occurs verbatim in §54.10 L13213, so item 7's "verbatim" holds. Acceptance did not change. | None. |
| L4 | Fixed | **BD-500.06** (read at 05:15:28, written at 07:26:57 UTC). Step 3's truncated §48.2 quote now gives the amended text verbatim (checked against L11558–11560). The "[U: the entry's form …]" bracket became one entry per arm: each of the four arms with its id, its planted defect (PD-182 on the FDR-for-FWER arm) and its pair-test name. Only formatting syntax stays [U], with "beside the `## Determinism class` table" as the default. The Unit bullet, a new failure row, Done when and evidence now name the local read-back, with `check-contracts` for headings. New item 7 clarifies item 5's listing. The GateKind read-back and the four arm oracles are unchanged. | None. |

## Plan hunks (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, Edit tool, exact strings)

P1, §26.6 L5699, old:

~~~text
| **KILL-GYM-151** | By the M4 exit G-GYM-61 has not passed, or no campaign decision cites an envelope cell or a robust-front flag (E036): per-candidate verdicts only (ADR-063; R3X review, S23). |
~~~

P1, new:

~~~text
| **KILL-GYM-151** | By the M4 exit G-GYM-61 has not passed on its planted worlds, or no recorded J-A or J-B campaign decision cites an envelope cell or a robust-front flag (E036): per-candidate verdicts only (ADR-063; R3X review, S23; beads PRP). |
~~~

P2, §26.6 L5700, old:

~~~text
| **KILL-GYM-152** | By the M4 exit G-GYM-62 has not passed, or no measurement chosen by `study.identify` has identified a combination the gap-ladder design left flat (E036): designs from the gap ladder only (§27.4; ADR-063; R3X review, S23). |
~~~

P2, new:

~~~text
| **KILL-GYM-152** | By the M4 exit G-GYM-62 has not passed on its planted worlds, or no physical measurement chosen by `study.identify` has identified a parameter combination that the gap-ladder design left flat (E036): designs from the gap ladder only (§27.4; ADR-063; R3X review, S23; beads PRP). |
~~~

`git diff` shows one hunk, `@@ -5699,2 +5699,2 @@`. A script confirms that each §26.6 condition equals its §51.1
row's text up to "(E036". App. K's one-line meanings (L16279–16280) still fit and were not changed.

## Notes lines appended

- BD-456.07: "PRP fix3 cc_v8: M1 (§48.2 conformance entry form; local read-back of entry content, check-contracts for
  headings)"
- BD-500.06: "PRP fix3 cc_v8: L4 (§48.2 conformance entry per arm; §48.2 quote follows the amended text; local
  read-back, check-contracts for headings)"
- BD-181.02: "PRP fix3 cc_v8: L2 (log field names the clone's §41.5 deps_clone_blake3 hash, not a Git tree hash)"
- FW-24.10: "PRP fix3 cc_v8: L3 (step 7's §54.10 quote made verbatim: (beads D1) restored to its place)"

## Final checks

All commands ran against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` after the last bead write at 07:26:58 UTC.

| Command | Result |
|---|---|
| `python3 -I docs/delivery/import_beads.py verify <plan>` | Exit 0, `VERIFY OK`. 258 plan beads and 694 edges; `br` has 3,052 issues and 694 BD `blocks` edges, and the hierarchy checks pass. `docs/delivery/` is byte-identical afterwards. |
| `python3 -I docs/delivery/import_beads.py lint <plan> --decomposed` | Exit 0. 258/258 plan beads pass, with 0 skeletons and 0 problems. The hierarchy check covers 2,704 children with 0 problems. |
| `python3 -I planning/tools/check_beads_dag.py <plan>` | Exit 0, `ALL OK`. Chains 7/27/42/52; every negative control is refused. |
| `python3 -I planning/tools/check_plan_ids.py <plan>` | Exit 0. 1,883 defined, 1,812 referenced, 21 known undefined references, zero Appendix K duplicates, zero cycles and zero topological-order violations. |
| `python3 -I planning/tools/bead_coverage.py <plan>` | Exit 0. 3,052 issues read; 358 of 359 subsections named, one exempt and zero uncovered. Zero of the 1,584 App. K IDs it matches are uncovered. |

Nothing was committed or deleted. No issue was closed, and `--force` was never passed.

PASS PRP FIX3 cc_v8 DONE
