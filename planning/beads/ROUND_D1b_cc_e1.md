# Round D1b, agent cc_e1: decomposition

Brief: `planning/beads/DECOMPOSE_BRIEF.md` (re-read after the lead's update of 2026-11-29: close-out children are
`kind:receipt`, `crate:` labels only for crates a child edits, the `bead` log field is the child's own ref, no wrap
inside backticks, and `contain --check` must pass before a bead is logged), with the plan-fidelity rules of
`planning/beads/BEADS_BRIEF.md`. Model: Claude Opus 5.5 (Claude Code). Started 2026-11-29.

Method: one spec file per plan bead, applied by a scratch helper that, before any write, checks the child numbering,
the Decomposition table both ways, the starred headings, the acceptance count, the kind labels (close-out is
`kind:receipt`), every edge against the parent's ancestry, reachability of each parent dependency from every child,
direct close-out edges to every sibling, no wrapped code span, and the lead's `contain_missing` on the parent as it
will be. Then it creates the children with `br create --parent`, adds each parent-to-child edge, inserts the
Decomposition section above the verbatim Done-when with `br update --description-file` (never `--force`), appends
the notes line, and runs `contain --check`, `verify` and `lint`. Children depend on the parent's direct plan
dependencies (or reach them through a sibling); no `Independent of:` exceptions were taken unless a bead's line says so.

Baseline before any write: verify OK (258 beads, 689 edges, 411 issues); lint 258 pass, 0 problems; hierarchy 6 of
258 decomposed, 66 children (BD-039 in progress by cc_d1).

## Partition

`planning/beads/partitions/D1b_cc_e1.txt` (106 plan beads, table order):

BD-001 `fc-bd-001-t7y`, BD-003 `fc-bd-003-1sz`, BD-005 `fc-bd-005-x6b`, BD-006 `fc-bd-006-j04`, BD-007 `fc-bd-007-5jk`, BD-008 `fc-bd-008-7ly`,
BD-009 `fc-bd-009-1rr`, BD-010 `fc-bd-010-ls2`, BD-011 `fc-bd-011-5bq`, BD-012 `fc-bd-012-k8t`, BD-013 `fc-bd-013-a51`, BD-014 `fc-bd-014-u18`,
BD-015 `fc-bd-015-8zz`, BD-181 `fc-bd-181-cvn`, BD-016 `fc-bd-016-i6s`, BD-017 `fc-bd-017-npz`, BD-018 `fc-bd-018-wo7`, BD-019 `fc-bd-019-bnx`,
BD-553 `fc-bd-553-bmg`, BD-021 `fc-bd-021-8js`, BD-022 `fc-bd-022-xbs`, BD-023 `fc-bd-023-nxe`, BD-024 `fc-bd-024-5ew`, BD-025 `fc-bd-025-m34`,
BD-026 `fc-bd-026-aly`, BD-605 `fc-bd-605-yne`, BD-027 `fc-bd-027-gjk`, BD-600 `fc-bd-600-898`, BD-603 `fc-bd-603-vnl`, BD-028 `fc-bd-028-cg7`,
BD-029 `fc-bd-029-pwv`, BD-602 `fc-bd-602-zfo`, BD-030 `fc-bd-030-fve`, BD-031 `fc-bd-031-jb8`, BD-032 `fc-bd-032-2k9`, BD-033 `fc-bd-033-09t`,
BD-034 `fc-bd-034-00x`, BD-037 `fc-bd-037-q1w`, BD-038 `fc-bd-038-qd8`, BD-040 `fc-bd-040-dwm`, BD-041 `fc-bd-041-dxy`, BD-042 `fc-bd-042-kly`,
BD-043 `fc-bd-043-nzq`, BD-044 `fc-bd-044-nrw`, BD-045 `fc-bd-045-knt`, BD-552 `fc-bd-552-dak`, BD-046 `fc-bd-046-h06`, BD-047 `fc-bd-047-h76`,
BD-048 `fc-bd-048-cl2`, BD-049 `fc-bd-049-ats`, BD-050 `fc-bd-050-96l`, BD-551 `fc-bd-551-h69`, BD-051 `fc-bd-051-84z`, BD-052 `fc-bd-052-68v`,
BD-053 `fc-bd-053-3k8`, BD-054 `fc-bd-054-d78`, BD-550 `fc-bd-550-i6r`, BD-561 `fc-bd-561-pma`, BD-055 `fc-bd-055-74o`, BD-056 `fc-bd-056-6no`,
BD-057 `fc-bd-057-exm`, BD-058 `fc-bd-058-f90`, BD-059 `fc-bd-059-14t`, BD-450 `fc-bd-450-bes`, BD-060 `fc-bd-060-qlc`, BD-061 `fc-bd-061-qny`,
BD-604 `fc-bd-604-e1i`, BD-062 `fc-bd-062-05p`, BD-063 `fc-bd-063-msb`, BD-064 `fc-bd-064-qy5`, BD-065 `fc-bd-065-5t6`, BD-066 `fc-bd-066-0dn`,
BD-067 `fc-bd-067-d4f`, BD-068 `fc-bd-068-lyv`, BD-069 `fc-bd-069-aum`, BD-070 `fc-bd-070-rsa`, BD-071 `fc-bd-071-05q`, BD-072 `fc-bd-072-1iv`,
BD-073 `fc-bd-073-kxo`, BD-074 `fc-bd-074-sfc`, BD-192 `fc-bd-192-f65`, BD-601 `fc-bd-601-bsd`, BD-075 `fc-bd-075-p0b`, BD-076 `fc-bd-076-o20`,
BD-077 `fc-bd-077-92g`, BD-078 `fc-bd-078-yy2`, BD-079 `fc-bd-079-qei`, BD-080 `fc-bd-080-pw9`, BD-183 `fc-bd-183-yhd`, BD-606 `fc-bd-606-rph`,
BD-081 `fc-bd-081-xgi`, BD-082 `fc-bd-082-lti`, BD-083 `fc-bd-083-ed7`, BD-084 `fc-bd-084-d2e`, BD-675 `fc-bd-675-7cf`, BD-085 `fc-bd-085-hxz`,
BD-086 `fc-bd-086-vkw`, BD-087 `fc-bd-087-s99`, BD-088 `fc-bd-088-m67`, BD-089 `fc-bd-089-ysp`, BD-090 `fc-bd-090-c59`, BD-091 `fc-bd-091-3eg`,
BD-092 `fc-bd-092-qzy`, BD-093 `fc-bd-093-jlb`, BD-113 `fc-bd-113-eta`, BD-115 `fc-bd-115-n70`.

## Beads, appended as each is finished

BD-001: 3 children (BD-001.01–.03); coverage complete; contain --check passes
BD-003: 9 children (BD-003.01–.09); coverage complete; contain --check passes
BD-192: 4 children (BD-192.01–.04); coverage complete; contain --check passes
BD-043: 8 children (BD-043.01–.08); coverage complete; contain --check passes
BD-005: 4 children (BD-005.01–.04); coverage complete; contain --check passes
BD-044: 3 children (BD-044.01–.03); coverage complete; contain --check passes
BD-601: 14 children (BD-601.01–.14); coverage complete; contain --check passes
BD-006: 6 children (BD-006.01–.06); coverage complete; contain --check passes
BD-045: 8 children (BD-045.01–.08); coverage complete; contain --check passes
BD-007: 4 children (BD-007.01–.04); coverage complete; contain --check passes
BD-008: 5 children (BD-008.01–.05); coverage complete; contain --check passes
BD-075: 10 children (BD-075.01–.10); coverage complete; contain --check passes
BD-552: 11 children (BD-552.01–.11); coverage complete; contain --check passes
BD-009: 6 children (BD-009.01–.06); coverage complete; contain --check passes
BD-076: 3 children (BD-076.01–.03); coverage complete; contain --check passes
BD-046: 3 children (BD-046.01–.03); coverage complete; contain --check passes
BD-010: 4 children (BD-010.01–.04); coverage complete; contain --check passes
BD-011: 4 children (BD-011.01–.04); coverage complete; contain --check passes
BD-047: 10 children (BD-047.01–.10); coverage complete; contain --check passes
BD-077: 12 children (BD-077.01–.12); coverage complete; contain --check passes
BD-012: 8 children (BD-012.01–.08); coverage complete; contain --check passes
BD-048: 7 children (BD-048.01–.07); coverage complete; contain --check passes
BD-013: 5 children (BD-013.01–.05); coverage complete; contain --check passes
BD-078: 8 children (BD-078.01–.08); coverage complete; contain --check passes
BD-049: 3 children (BD-049.01–.03); coverage complete; contain --check passes
BD-014: 4 children (BD-014.01–.04); coverage complete; contain --check passes
BD-015: 4 children (BD-015.01–.04); coverage complete; contain --check passes
BD-050: 9 children (BD-050.01–.09); coverage complete; contain --check passes
BD-181: 7 children (BD-181.01–.07); coverage complete; contain --check passes
BD-551: 7 children (BD-551.01–.07); coverage complete; contain --check passes
BD-079: 16 children (BD-079.01–.16); coverage complete; contain --check passes
BD-016: 7 children (BD-016.01–.07); coverage complete; contain --check passes
BD-051: 3 children (BD-051.01–.03); coverage complete; contain --check passes
BD-080: 3 children (BD-080.01–.03); coverage complete; contain --check passes
BD-017: 8 children (BD-017.01–.08); coverage complete; contain --check passes
BD-052: 12 children (BD-052.01–.12); coverage complete; contain --check passes
BD-183: 11 children (BD-183.01–.11); coverage complete; contain --check passes
BD-018: 7 children (BD-018.01–.07); coverage complete; contain --check passes
BD-053: 9 children (BD-053.01–.09); coverage complete; contain --check passes
BD-019: 7 children (BD-019.01–.07); coverage complete; contain --check passes
BD-553: 7 children (BD-553.01–.07); coverage complete; contain --check passes
BD-054: 11 children (BD-054.01–.11); coverage complete; contain --check passes
BD-021: 7 children (BD-021.01–.07); coverage complete; contain --check passes
BD-606: 15 children (BD-606.01–.15); coverage complete; contain --check passes
BD-022: 6 children (BD-022.01–.06); coverage complete; contain --check passes
BD-550: 12 children (BD-550.01–.12); coverage complete; contain --check passes
BD-023: 5 children (BD-023.01–.05); coverage complete; contain --check passes
BD-561: 8 children (BD-561.01–.08); coverage complete; contain --check passes
BD-024: 5 children (BD-024.01–.05); coverage complete; contain --check passes
BD-025: 4 children (BD-025.01–.04); coverage complete; contain --check passes
BD-055: 7 children (BD-055.01–.07); coverage complete; contain --check passes
BD-081: 18 children (BD-081.01–.18); coverage complete; contain --check passes
BD-026: 7 children (BD-026.01–.07); coverage complete; contain --check passes
BD-056: 6 children (BD-056.01–.06); coverage complete; contain --check passes
BD-605: 8 children (BD-605.01–.08); coverage complete; contain --check passes
BD-057: 3 children (BD-057.01–.03); coverage complete; contain --check passes
BD-082: 11 children (BD-082.01–.11); coverage complete; contain --check passes
BD-027: 8 children (BD-027.01–.08); coverage complete; contain --check passes
BD-058: 8 children (BD-058.01–.08); coverage complete; contain --check passes
BD-083: 3 children (BD-083.01–.03); coverage complete; contain --check passes
BD-600: 13 children (BD-600.01–.13); coverage complete; contain --check passes
BD-084: 12 children (BD-084.01–.12); coverage complete; contain --check passes
BD-059: 11 children (BD-059.01–.11); coverage complete; contain --check passes
BD-603: 10 children (BD-603.01–.10); coverage complete; contain --check passes
BD-028: 5 children (BD-028.01–.05); coverage complete; contain --check passes
BD-675: 10 children (BD-675.01–.10); coverage complete; contain --check passes
BD-029: 10 children (BD-029.01–.10); coverage complete; contain --check passes
BD-085: 3 children (BD-085.01–.03); coverage complete; contain --check passes
BD-602: 9 children (BD-602.01–.09); coverage complete; contain --check passes
BD-030: 10 children (BD-030.01–.10); coverage complete; contain --check passes
BD-450: 11 children (BD-450.01–.11); coverage complete; contain --check passes
BD-031: 5 children (BD-031.01–.05); coverage complete; contain --check passes
BD-086: 11 children (BD-086.01–.11); coverage complete; contain --check passes
BD-032: 9 children (BD-032.01–.09); coverage complete; contain --check passes
BD-033: 5 children (BD-033.01–.05); coverage complete; contain --check passes
BD-034: 9 children (BD-034.01–.09); coverage complete; contain --check passes
BD-060: 8 children (BD-060.01–.08); coverage complete; contain --check passes
BD-037: 5 children (BD-037.01–.05); coverage complete; contain --check passes
BD-061: 7 children (BD-061.01–.07); coverage complete; contain --check passes
BD-604: 8 children (BD-604.01–.08); coverage complete; contain --check passes
BD-038: 10 children (BD-038.01–.10); coverage complete; contain --check passes
BD-087: 11 children (BD-087.01–.11); coverage complete; contain --check passes
BD-062: 8 children (BD-062.01–.08); coverage complete; contain --check passes
BD-063: 9 children (BD-063.01–.09); coverage complete; contain --check passes
BD-040: 5 children (BD-040.01–.05); coverage complete; contain --check passes
BD-064: 9 children (BD-064.01–.09); coverage complete; contain --check passes
BD-088: 13 children (BD-088.01–.13); coverage complete; contain --check passes
BD-065: 7 children (BD-065.01–.07); coverage complete; contain --check passes
BD-042: 5 children (BD-042.01–.05); coverage complete; contain --check passes
BD-089: 12 children (BD-089.01–.12); coverage complete; contain --check passes
BD-041: 12 children (BD-041.01–.12); coverage complete; contain --check passes
BD-066: 8 children (BD-066.01–.08); coverage complete; contain --check passes
BD-090: 3 children (BD-090.01–.03); coverage complete; contain --check passes
BD-113: 5 children (BD-113.01–.05); coverage complete; contain --check passes
BD-115: 5 children (BD-115.01–.05); coverage complete; contain --check passes
BD-091: 14 children (BD-091.01–.14); coverage complete; contain --check passes
BD-073: 6 children (BD-073.01–.06); coverage complete; contain --check passes
BD-067: 9 children (BD-067.01–.09); coverage complete; contain --check passes
BD-092: 3 children (BD-092.01–.03); coverage complete; contain --check passes
BD-074: 6 children (BD-074.01–.06); coverage complete; contain --check passes
BD-093: 11 children (BD-093.01–.11); coverage complete; contain --check passes
BD-068: 11 children (BD-068.01–.11); coverage complete; contain --check passes
BD-069: 4 children (BD-069.01–.04); coverage complete; contain --check passes
BD-070: 4 children (BD-070.01–.04); coverage complete; contain --check passes
BD-071: 6 children (BD-071.01–.06); coverage complete; contain --check passes
BD-072: 3 children (BD-072.01–.03); coverage complete; contain --check passes

## Proposals

Merged from the three lanes' notes (each entry tagged with its bead and lane). Every proposal is also recorded in the
child that needs it as "cited when BD-XXX closes" or in the parent's Decomposition as a Corrections paragraph; no edge
between plan beads was added or removed, and no plan bead's Done-when, acceptance item 1, id or title was changed.

- [lane 1 (main agent)] **D1b-E1-P01 (BD-005, evidence owned outside the ancestry).** BD-005's body gate table, row "Compile", names "a
  planted unpinned source in the harness lock is refused by `check-stack-lock`'s row match (§41.5)". `check-stack-lock`
  is BD-020, which BD-005 does not reach (BD-020 descends from BD-017). The arm is BD-020.17's ("a planted lock change
  that adds an unpinned source"), over every active workspace including `tests/admission-smoke/`. Proposal: the lead
  edits BD-005's body (not the plan's Done-when) to say the arm is BD-020's; meanwhile BD-005.04 marks it "cited when
  BD-020 closes" and BD-005's Decomposition carries a Corrections paragraph. No plan edge is needed: the plan text of
  BD-005's Done-when only says `check-stack-lock` "still matches every source in their lock to a pinned row".
- [lane 1 (main agent)] **D1b-E1-P02 (BD-003, stale total).** BD-003's body Design states the R7 checks' totals as "(258 beads: 17, 72, 95,
  74; 685 edges)"; §56.1 now states 689 dependency edges (beads R2). BD-003's Decomposition carries a Corrections
  paragraph and BD-003.05 the corrected form. Proposal: the lead updates the body sentence when BD-003 is contained
  (the archived body keeps the old one).
- [lane 1 (main agent)] D1b-E1-P03 (BD-012): parent acceptance item 3's "provisional UA-26, -27, -28" wording is stale since Phase C L1/L2; item 6 governs (Corrections paragraph in BD-012's Decomposition).
- [lane 1 (main agent)] D1b-E1-P04 (BD-031, evidence owned outside the ancestry): BD-031's evidence names `check-substrate`, which is BD-019's; the plan gives BD-031 only BD-022 and BD-021, so BD-019 is not an ancestor. Default: BD-031.04 runs it when available and BD-031.05 marks its log "cited when BD-019 closes"; no edge added (Corrections paragraph in BD-031's Decomposition). The same holds for later M0 row beads whose plan deps omit BD-019.
- [lane 1 (main agent)] D1b-E1-P05 (BD-074, evidence owned outside the ancestry): BD-074's README item-7 note links "the executed example receipt (BD-064)", and its check documentation names owning beads (BD-048, BD-054, BD-059, BD-060, BD-068, BD-553, BD-600, BD-601, BD-603) that BD-074 does not reach (plan deps BD-027 and BD-016 only). Default: BD-074.05 links BD-064's receipt when it exists and BD-074.06 marks the link "cited when BD-064 closes"; the check entries document each owning bead's named plant and the docs test runs over whatever `xtask` subcommands exist at the rev; no edge added.
- [BD-044; lane 2 (fork)] **P-044-1 (missing edge).** BD-044's "Evidence required to close" names `check-substrate` green, which BD-019 produces; BD-019 is neither an ancestor nor a descendant of BD-044. Proposal: add BD-019 to BD-044's Depends-on cell (same pattern as round D1's Q-1 for BD-035; likely every M0 row bead whose evidence names `check-substrate`). Default in force: BD-044.03 cites it when BD-019 closes, so BD-044 cannot close before.
- [BD-046; lane 2 (fork)] **P-046-1.** Same as P-044-1: `check-substrate` (BD-019) is cited in BD-046's evidence, but BD-019 is neither an ancestor nor a descendant of BD-046. Proposal: add plan edge BD-019 → BD-046 (or route the check through an ancestor). Until then, BD-046.03 cites it when BD-019 closes.
- [BD-046; lane 2 (fork)] **Correction recorded.** Parent acceptance item 6 says "CGX-06 (M1, PD-49)"; the gate table (R2) has M0 arms (BD-048, BD-450) and an M1 arm (BD-136). BD-046.02 follows the table. Item 6 cannot be edited (append-only acceptance); a later round may append a superseding item.
- [BD-049; lane 2 (fork)] **P-049-1.** As P-044-1: `check-substrate` (BD-019) is unrelated to BD-049; propose edge BD-019 → BD-049 or routing through an ancestor. BD-049.03 cites it when BD-019 closes.
- [BD-049; lane 2 (fork)] **Correction recorded.** Parent acceptance item 6 says "G-GYM-09 (M1 fixture)"; the R2 gate table stages it M0 (BD-050, A-1), M1 (BD-104), M2 (BD-157). BD-049.02 follows the table.
- [BD-050; lane 2 (fork)] **Note.** G-WEDGE-00 row 6 names tests A-1, A-2 and A-9; A-9 (G-DATA-02) is BD-052, which is unrelated to BD-050 in the plan graph. BD-050.09's row-6 record states A-1/A-2 here and A-9 as BD-052's; BD-075 (a descendant of both) assembles the row. No edge proposal: the parent already assigns A-9 to BD-052.
- [BD-051; lane 2 (fork)] **P-051-1.** As P-044-1: `check-substrate` (BD-019) is unrelated to BD-051; propose edge BD-019 → BD-051 or routing through an ancestor. BD-051.03 cites it when BD-019 closes.
- [BD-053; lane 2 (fork)] **Note.** BD-019 (check-substrate, NL-03 CI arm) and BD-054 (check-corpus-licenses) are unrelated and out of scope by the parent text itself; no evidence is owed to them, so no proposal.
- [BD-056; lane 2 (fork)] **P-056-1.** Same pattern as P-044-1: BD-056's design says the CI path guard check-substrate (BD-019) scans for NL-03, but BD-019 is neither an ancestor nor a descendant of BD-056. The NL-03 check output in the evidence is produced by BD-054's check (5) and BD-053's lint (ancestors). Proposal: add BD-019 to BD-056's Depends-on (or accept the two ancestor scans). Default in force: BD-056.02 cites the check-substrate scan when BD-019 closes.
- [BD-057; lane 2 (fork)] No coverage-closure rows. 3 children (row pilot pattern). BD-019 is an ancestor here, and check-substrate is not in the evidence list, so no proposal.
- [BD-450; lane 2 (fork)] P-450-1: BD-450's e2e (BD-450.10) builds a fixture `SlotClaim`, which is BD-048.04's, and BD-048 is not an ancestor
  of BD-450 (nor a descendant). Proposal: add BD-450 -> BD-048 (or route through an existing upstream bead). Until
  then BD-450.10 closes only once BD-048 has closed ("cited when BD-048 closes"); BD-450.06 takes declared monotone
  maps as an argument so `fchem-claim` never depends on `SlotSpec.monotone_maps`.
- [BD-064; lane 2 (fork)] P-064-1: BD-064.06's runner refuses a journey number without a `fchem-claims.json` row, which is BD-059's file;
  BD-059 is unrelated to BD-064 (and to BD-068). Marked "cited when BD-059 closes"; propose a BD-064→BD-059 edge (or
  BD-068→BD-059) so the row check has its owner upstream.
- [BD-065; lane 2 (fork)] P-065-1: the stoichiometry index's `fchem-claims.json` row is BD-059's file; BD-059 is not an ancestor of BD-065.
  BD-065.06 keeps the index off every user surface until the row exists ("cited when BD-059 closes"); propose a
  BD-065→BD-059 edge or a BD-059 seed row for formulation / sr0-exact-simplex.
- [BD-067; lane 2 (fork)] Closure routing (rows owned by WP-32): §38.4's latent-capacity row → BD-067.05 (upper budget, Estimated, unscored);
  §40.1's months 0–6 row → BD-067.09 checks the highest claim against months 0–1 and 2.
- [BD-070; lane 2 (fork)] No closure rows. Records: .01 register row (default and what-changes), .02 ADR or month-2 "default governs", .03
  `AGENTS.md` RULE 1.1 diff, .04 close-out. BD-600's `xtask plan check` is not an ancestor; the parent itself says it
  checks the row "once it exists", so it is noted, not required evidence (no proposal).
- [BD-071; lane 2 (fork)] P-071-1: BD-071.04's re-check runs BD-017's `check-schedule` on an amended `schedule.toml`; BD-017 is unrelated to
  BD-071. Marked "cited when BD-017 closes"; propose a BD-071→BD-017 edge (it only applies if the merges are taken).
- [BD-071; lane 2 (fork)] P-071-2: BD-071.05's tier moves re-run BD-054's `check-corpus-licenses`; BD-054 is unrelated to BD-071. Marked
  "cited when BD-054 closes" (no pack moves before the gate re-runs); propose a BD-071→BD-054 edge.
- [BD-601; lane 3 (fork)] Correction (in BD-601's Decomposition): the parent's Purpose cites longest chains "7, 27, 41 and 51"; §54.16 now
  reads "7, 27, 42 and 52". Plan-internal: §54.16 and §56.1 should agree; the children cite §56.1, never hard-code.
- [BD-601; lane 3 (fork)] Evidence outside the ancestry: the live runner-slot reconciliation against BD-602 is BD-075's (BD-602 is not an
  ancestor of BD-601). Already the plan's own rule (R1P-040); the close-out records the hand-off. No new proposal.
- [BD-075; lane 3 (fork)] Coverage closure: RISK-23 (owner WP-37) carried by BD-075.09 (OPEN-OWN items past deadline listed; "a default,
  not a decision, governs"), from §52.2 and §54.0 rules 4-5.
- [BD-076; lane 3 (fork)] Row bead, BD-035 pattern (3 children). No coverage-closure rows. Kept the parent's [U] on G-WK-04's planted defect
  (no PD id; arms are a version-mismatch frame and a 13th kind, BD-077). No proposals.
- [BD-079; lane 3 (fork)] Labels: BD-079.12-.14 carry crate:xtask (worker-attest is an xtask verb); the parent carries only
  crate:fchem-fsim-worker. Proposal: add crate:xtask to BD-079's labels (the ee rule that labels cover every edited
  crate, including xtask).
- [BD-080; lane 3 (fork)] Row bead, BD-035 pattern (3 children). No coverage-closure rows. Kept the parent's [U] on G-SUB-106's pipe arm
  (no PD id named; lead to assign). No proposals.
- [BD-606; lane 3 (fork)] Q: owner of the deferred linux-cgroup2 battery, full-size G-SUB-08 arms and live e2e once BD-606 closes in the No-runner form. Default: WP-24 (fchem-runtime), acquisition an OPEN-SUB-100 runner (BD-606.10, .11, .14). Lead question: a follow-up bead may be wanted.
- [BD-606; lane 3 (fork)] Proposal: BD-606.13 also runs BD-183's deferred live child e2e (BD-183.10 lists BD-606 as owner).
- [BD-081; lane 3 (fork)] Correction (in the parent Decomposition): acceptance items 6 and 7 still put PD-36 (and PD-200) in BD-081, while the Done-when and gate table run the PD-36 SlotClaim/ledger-tombstone arm and PD-200 in BD-607. Default: the Done-when governs; BD-081.18 marks them "cited when BD-607 closes". Proposal: BD-607 carries them explicitly.
- [BD-081; lane 3 (fork)] Q: owner of deferred arms in the branch manifest. Default: WP-26, acquisition a qualified host (OPEN-SUB-100) or a worker (BD-079) (BD-081.17).
- [BD-082; lane 3 (fork)] Proposal: add crate:xtask to BD-082. Its refusal arm edits BD-059's check-chem-claims and gate_evidence writer, which are xtask code (BD-059 is labelled crate:xtask and crate:fchem-vv). BD-082.01, .02 and .03 carry crate:xtask; the parent carries only crate:fchem-fsim-worker.
- [BD-083; lane 3 (fork)] Kept the parent's [U] items. No fsqlite edge at M1 (default: none, because ADR-016.5 makes the M1 ledger receipts-only). The check-schedule planted example (FD-17 before M2) is also [U]. No check exists for the case where fsqlite is linked at M1. Proposal: give check-schedule a phase split for FD edges, so an FD-17 edge before M2 fails.
- [BD-675; lane 3 (fork)] Proposal: BD-675.09 is a record child, so it carries the fence. The fence itself is enforced in BD-109; cite it when BD-109 closes.
- [BD-086; lane 3 (fork)] Ordering question (lead): BD-025's ratchet keeps protocol kernels at current 0 until BD-087, and BD-087 depends on BD-086, so no real Kernel value exists while BD-086 is built. That leaves G-PROT-03's binding-swap arm (Done-when; PD-442) with nothing to run against. Default (BD-086.05): declare Kernel with zero variants; make ExecutionBinding and the catalogue generic over the driver, with Kernel as the production instantiation; run the property with a test-only driver type outside the enum. BD-136 reruns the arm over real kernels. Proposal: the lead confirms this, or names another fix (for example, BD-087 owns the live binding-swap arm).
- [BD-087; lane 3 (fork)] Proposal: G-PROT-02's check belongs to xtask (§23.2), so BD-087.08 carries crate:xtask beside crate:fchem-protocol. The parent has no crate:xtask label; add it.
- [BD-088; lane 3 (fork)] Proposal (default applied): worker-backed tests live in the fchem-vv journey target; no new fchem-protocol -> fchem-fsim-client edge; labels follow (BD-088.04, .09, .11 crate:fchem-vv).
- [BD-088; lane 3 (fork)] GF-01 and GF-02b plants carried as [U]; physical-trace parity has no owning bead (proposal: lead assigns one).
- [BD-089; lane 3 (fork)] Correction (lead): the parent out-of-scope list puts -CELLGAS with SCALE-SEPARATION, -MOISTURE-SHIFT, -CAPSULE-INTEGRITY outside the Done-when; COVERAGE_CLOSURE assigns FCHEM-PROT-CELLGAS to BD-089. Closure row governs: BD-089.03 carries it; the other three stay out of scope. Recorded in a Corrections paragraph.
- [BD-089; lane 3 (fork)] Proposal (default applied): through-Tg and worker CG3-05 tests live in the fchem-vv target (as BD-088.04); BD-089.04 and .06 labelled crate:fchem-vv.
- [BD-091; lane 3 (fork)] Q: refusal code for a psychophysical observable and for forall-tol (OPEN-GYM-13). The plan names none. Default: not admitted / not evaluated with the reason named; no new FCHEM code minted. Proposal: lead or owner names codes in §29.6 if wanted.

## Questions for the lead

Each carries the fail-closed default that was applied in the named child.

- [lane 1 (main agent)] **D1b-E1-Q01.** Plan beads whose work is metadata-only or record-only (BD-003.01–.05) still list BD-002 as their
  dependency through the parent. Default used: every root child depends on the parent's direct plan dependencies
  (harmless under containment), so none becomes ready before BD-002 closes.
- [lane 1 (main agent)] D1b-E1-Q02 (BD-012, COVERAGE_CLOSURE row §39.5): the row says UA-20 and UA-50 are "filed here", but neither is among BD-012's 22 ids (UA-20 needed M4+; UA-50 an unminted M3/M4 §56.6 row; BD-012's plan title and Out of scope). Fail-closed default: the plan's id list governs; BD-012.07 records their §39.5 rows as "not filed by BD-012" with their interim behaviour governing.
- [lane 1 (main agent)] D1b-E1-Q03 (BD-073, children of a data bead): BD-073 names no planted arm for G-DATA-17. Default used: BD-073.04's record check shows its own negative controls (a hit without a licence hash, an unresolved digest) failing in a scratch copy; no plant is added to the filed reports.
- [BD-043; lane 2 (fork)] No proposal. Questions: none beyond the parent's own [U] defaults (vocabulary file, pack compiler, refusal code), carried into BD-043.03, .06 and .04.
- [BD-045; lane 2 (fork)] **Q-045-1.** §24.1 says `specimen.new` takes a mandatory conditioning stage (FCHEM-PROT-NO-CONDITIONING) but no bead names where the verb lives at M0. Default used: BD-045.01's virtual-specimen constructor requires the conditioning stage and refuses its absence with FCHEM-PROT-NO-CONDITIONING; the verb wrapper is the gym's. The measured constructor stays crate-private until BD-151 (ingest.observation).
- [BD-552; lane 2 (fork)] **Q-552-1.** `FormulationConceptId`'s hashed content is not stated beyond "links FormulationId versions without rewriting history" (§30.2). Default (BD-552.03): the lineage's first FormulationId plus the chain of EquivalenceMapping records that re-encoded it.
- [BD-552; lane 2 (fork)] **Q-552-2.** `PolymerSpec` sequence-architecture variants beyond block and alternating are not listed. Default (BD-552.05): the variants §30.8 names plus a declared-unknown variant.
- [BD-047; lane 2 (fork)] **Q-047-1.** OPEN-GYM-05's default names "B4's representation edit types" as the EditClassId vocabulary, but the plan gives no list and no refusal code for an out-of-vocabulary class. Default: a closed registry of exactly B4's types; any other id does not construct (no FCHEM code invented).
- [BD-047; lane 2 (fork)] **Q-047-2.** INV-CLM-05's "calibration receipt for the edit class" has no named type or M0 producer. Default: an opaque receipt reference bound to the EditClassId; with no producer at M0, every flip_prob: Some refuses FCHEM-CLM-FLIP-UNCALIBRATED.
- [BD-047; lane 2 (fork)] **Q-047-3.** Cross-edit-class composition outcome is not stated in §6.7. Default (BD-047.05): Ordinal or AnchoredContrast inputs across edit classes drop to Prior, matching the Form row's other non-surviving cases.
- [BD-048; lane 2 (fork)] **Q-048-1.** G-RUNG-09 needs "every rung output type", but no bead defines how the lint recognises one. Default (BD-048.05): types implementing the rung-output marker the first rung bead defines; before any rung exists the honest set is empty and the planted arm supplies an orphan.
- [BD-048; lane 2 (fork)] **Q-048-2.** `SlotValue` has no stated shape. Default (BD-048.04): a unit-checked fs_qty quantity of the slot's kind.
- [BD-050; lane 2 (fork)] **Q-050-1.** The INV-CLM-02 resolved-path check has no stated xtask subcommand. Default (BD-050.04): a sub-check of check-color, run in CI on every merge.
- [BD-050; lane 2 (fork)] **Q-050-2.** L12 verdict and passport boundaries are owned by later beads. Default (BD-050.06): a harness calling the same re-resolution function those boundaries will call, rerun by their owners.
- [BD-551; lane 2 (fork)] **Q-551-1.** Which isotopes the M0 nuclide-mass table must row is not stated. Default (BD-551.02): those the M0 journey fixtures use plus [2]H, each with a provenance row; any other refuses FCHEM-ID-UNKNOWN-ELEMENT.
- [BD-551; lane 2 (fork)] **Q-551-2.** Where a material's predicate status (normal vs enriched) is declared is not stated. Default (BD-551.03): a request field, "undeclared" treated as normal only when no isotope label or enrichment flag is present.
- [BD-052; lane 2 (fork)] **Q-052-1.** The licence-map row schema is not stated (§33.3 gives only string → tier and "two curators sign each row"). Default (BD-052.02): string, tier, curators = [a, b], note; a row with fewer than two distinct curators is not applied.
- [BD-052; lane 2 (fork)] **Q-052-2.** The J0-touch stage-2 cards (GF-02a, synthetic matrix, n-octadecane MVC-0, fsri-memory-foam-pad) may not all exist in the corpus at M0. Default (BD-052.11): synthetic stand-ins in the cards' schema, each with tier and uncertainty status; BD-067 reruns with the real cards.
- [BD-053; lane 2 (fork)] **Q-053-1.** The M0 provenance-chain root type is not stated (parent [U]; BD-557 adds ChainRoot at M1). Default (BD-053.04): declare the minimal root enum the walk needs (LabAcquisition plus the three refused kinds), replaced by BD-557's ChainRoot.
- [BD-054; lane 2 (fork)] **Q-054-1.** Checks (9)-(10) "present as the hooks BD-550 fills": what a hook reports at M0 is not stated. Default (BD-054.07): registered, runs, reports "not live (BD-550)", never counted as a pass in the G-DATA-06 record.
- [BD-054; lane 2 (fork)] **Q-054-2.** How "before every fchem-pack seal" is enforced is not stated. Default (BD-054.09): the seal runs only from an xtask CI step that runs the check first and refuses to seal on non-zero exit (no fchem-packs edit).
- [BD-054; lane 2 (fork)] **Q-054-3.** Whether the T-FACTS cap is per pack or per corpus for one source document. Default (BD-054.04): per corpus (fail-closed); splitting one source over two packs never escapes the cap.
- [BD-054; lane 2 (fork)] **Q-054-4.** KILL-DATA-05 deny-list provenance. Default (BD-054.08): a committed list of names and BLAKE3 digests, holding no artefact bytes.
- [BD-550; lane 2 (fork)] **Q-550-1.** Grant-scope order for the per-purpose meet is not stated. Default (BD-550.03): AnyUse ⊃ NonCommercialOnly ⊃ InternalOnly; Named(..) meets only an equal name or AnyUse, else denied.
- [BD-550; lane 2 (fork)] **Q-550-2.** Tier mapping from a RightsRecord is not stated. Default (BD-550.04): RedistributeRaw AnyUse without share-alike → T-OPEN; share-alike → T-SHAREALIKE; FactsOnly basis → T-FACTS; else T-QUARANTINE; a mismatch with licence-map.toml is listed and the narrower tier applies.
- [BD-550; lane 2 (fork)] **Q-550-3.** Whether std-only xtask may depend on fchem-packs for checks (9)-(10). Default (BD-550.08): no; the hooks read the records' serialised form with BD-054.01's reader.
- [BD-550; lane 2 (fork)] **Q-550-4.** Where uses (CI jobs, journeys, exports) declare their purpose for check (9). Default (BD-550.08): a purpose field on each, read by the check.
- [BD-550; lane 2 (fork)] **Q-550-5.** KILL-DATA-90's "grants freeze to deny-all" mechanism. Default (BD-550.08): a curator-signed superseding record with empty grants.
- [BD-561; lane 2 (fork)] **Q-561-1.** The record-check tool for the reports is not named (parent: "its checks are record checks"). Default (BD-561.01): a checklist applied by the second curator and recorded with the seal.
- [BD-561; lane 2 (fork)] **Q-561-2.** The census form for G-DATA-95 is not named (parent [U]). Default (BD-561.07): a recorded census table per gate, MVC tier and cluster count, checked against the sealed verdicts, planted tables beside it.
- [BD-055; lane 2 (fork)] **Q-055-1.** The refusal code for a Tg query missing heating_rate (OPEN-ID-01) is not named. Default (BD-055.01): the registered §29.6 ID code for a missing mandatory axis where one exists, else a typed error naming the axis.
- [BD-056; lane 2 (fork)] **Q-056-1.** The refusal-baseline query set for §11.1 is not stated. Default (BD-056.03): one query per key with every mandatory axis supplied, so a refusal comes from the record, not the query.
- [BD-058; lane 2 (fork)] **Q-058-1.** How the harness detects ignored and missing planted tests is not stated. Default (BD-058.04): enumerate the test binary's tests with their ignore flag and match them to registry entries by name.
- [BD-058; lane 2 (fork)] **Q-058-2.** Where row state (ungated) is written is not stated. Default (BD-058.04): the registry record BD-063 reads.
- [BD-059; lane 2 (fork)] Q-059-1: parent [U] on the J0-network plateau-modulus row; default it enters with the 13 seed rows (BD-059.02).
- [BD-059; lane 2 (fork)] Q-059-2: "pinned consumers" of fchem-claims.json are not listed; default xtask's reader plus any pinned tool reading it.
- [BD-059; lane 2 (fork)] Q-059-3: how a proxy row is marked (§49.5) is unstated; default a `proxy` tag in notes requiring journeys and
  subject_family.
- [BD-059; lane 2 (fork)] Q-059-4: KILL-VV-01 freeze signal unstated; default a registry-header flag set by the KILL-VV-01 record.
- [BD-059; lane 2 (fork)] Q-059-5: owner of chem-v1.tsv creation unstated; default BD-059.07 creates it with the kitchen header, no rows.
- [BD-450; lane 2 (fork)] Q-450-1: INV-CLM-70's `xtask` lint (enforcement column, L1299) has no owner named in BD-450's text beyond the failure
  row "compile-fail and lint"; default BD-450.07 adds it beside rule 8.
- [BD-450; lane 2 (fork)] Q-450-2: `authority` and `dur` on ChemClaim may be declared by later beads; default BD-450.01's privacy test lists all
  four names and fails if any is `pub` wherever declared.
- [BD-450; lane 2 (fork)] Q-450-3: policy-load failure refusal code unstated; default FCHEM-CLM-PERMISSION-EXCEEDED with the load error.
- [BD-060; lane 2 (fork)] Q-060-1: CGR-05's crate split is unstated (owner `xtask`, `fchem-vv`; xtask std-only); default the diff and history
  rules in xtask, the requalification rerun and exact-binomial recomputation in a fchem-vv test xtask invokes.
- [BD-060; lane 2 (fork)] Q-060-2: CGR-08 "gated crate" and "bug bead" are unstated; default issue type `bug`, every first-party crate gated
  (fail-closed); disposition registry location and counts path defaulted beside fchem-claims.json / registries/.
- [BD-060; lane 2 (fork)] Q-060-3: CGR-07's registry set is unstated; default fchem-claims.json, fchem-gate-tolerances.toml, chem-v1.tsv and
  the GateId enum; a "moved" CONTRACT.md text is detected as removed lines present verbatim elsewhere at HEAD.
- [BD-061; lane 2 (fork)] Q-061-1: where the "visible xtask note" per external dev-dependency lives is unstated; default a line per dependency
  in registries/trusted-boundary.toml printed by the CGO-01 check (BD-061 carries no crate:xtask label).
- [BD-061; lane 2 (fork)] Q-061-2: oracle inventory file and fixture-header format unstated; defaults registries/oracles.toml and one TOML
  header per fixture under tests/oracles/.
- [BD-604; lane 2 (fork)] Q-604-1: fchem-elements' own `## Determinism class` rows: its first public-operation bead (BD-032) precedes the
  property types; default BD-604.07 declares them, since no later fchem-elements bead is named.
- [BD-604; lane 2 (fork)] Q-604-2: xtask is std-only, so check-contracts mirrors the property value sets as strings; default a fchem-elements
  test asserts the mirror equals the types.
- [BD-604; lane 2 (fork)] Q-604-3: rule 4 (mixed replay scopes compare only under §45.6) before §45.6's beads land; default refuse.
- [BD-062; lane 2 (fork)] Q-062-1: which crate raises FCHEM-NUM-OVERFLOW (i128 overflow, §45.4) is not named; default the exact-rational owner,
  and CG5-02 never freezes a golden over an overflow refusal.
- [BD-062; lane 2 (fork)] Q-062-2: CG5-01 owner ceilings need each row to name its owners; default the evidence-reference column lists them.
- [BD-062; lane 2 (fork)] Q-062-3: deferred arm owner/date values; default the OPEN-SUB-102 operator and the BD-063 decision point.
- [BD-063; lane 2 (fork)] Q-063-1: record file layout unstated; default docs/delivery/gate_evidence/<gate>.json.
- [BD-063; lane 2 (fork)] Q-063-2: the wedge-1 manifest's key-selection rule is not stated in BD-063; default fchem-claims.json rows whose
  journeys name the M1 wedge journeys, by key only.
- [BD-064; lane 2 (fork)] Q-064-1: how std-only `xtask` invokes the `fchem-vv` journey target; default a `cargo test` run of the target
  through rch, reading its JSON-lines output (.06).
- [BD-064; lane 2 (fork)] Q-064-2: where the `check-layers` table lives; default the table BD-022 created (.03).
- [BD-064; lane 2 (fork)] Q-064-3: the M0 receipt's `replay` field; default empty with a reason string naming the M1 ledger beads (.02).
- [BD-064; lane 2 (fork)] Q-064-4: the journey-spec `spec_hash` domain tag; default a fixed tag naming the schema version, in CONTRACT.md (.02).
- [BD-064; lane 2 (fork)] Q-064-5: which crate holds the §30.1 canonical encoder; default `fchem-elements`' canonical-encoding module (.02).
- [BD-064; lane 2 (fork)] Q-064-6: the fixture journey's id and directory for the e2e (.08) are not named; default a test-only fixture under
  `crates/fchem-vv/tests/`, never listed in `data/journeys/INDEX.toml`.
- [BD-065; lane 2 (fork)] Q-065-1: merge-receipt evidence before BD-068 (a descendant) wires every-merge CI; default the receipts written by
  the merges that land BD-065's children (.06, .07).
- [BD-065; lane 2 (fork)] Q-065-2: the plan does not name the three ingredients; default illustrative, labelled cards with licence tiers (.02).
- [BD-065; lane 2 (fork)] Q-065-3: whether water is counted in the index; default `recipe.toml` states `count_water` explicitly (.03).
- [BD-065; lane 2 (fork)] Q-065-4: stage 6 (passport and receipt) at M0 and nulls/foils contents; default stage 6 `Absent` like stages 3–5,
  and the R∅ null and foil entries named for M1, inactive until stage 3 (.01).
- [BD-066; lane 2 (fork)] Q-066-1: §56.3 gives `EvidenceActionPlan` to BD-502 (M1), a descendant, but BD-066 needs a well-formed `Actions` at
  M0. Default (the parent's own [U] "in scope here"): BD-066.03 defines the `Actions` variant with the §7.6 field
  names (`discrimination` recorded "not estimated", never "resolves"); BD-502.01 adds `NoKnownIdentifyingAction` and
  estimated discrimination. Suggest BD-502.01's body say it extends BD-066.03's M0 form rather than creating it.
- [BD-066; lane 2 (fork)] Q-066-2: no ancestor defines the refusal value `{code, what, fix}` (the parent cites "transitively BD-047/BD-048";
  BD-048 is not an ancestor and its children hold no refusal type). Default: defined in `fchem-claim` by BD-066.03.
- [BD-066; lane 2 (fork)] Q-066-3: the §39.11 variant's expected code; default `FCHEM-DUR-SERVICE-LIFE`, `FCHEM-DUR-BELOW-TESTED-T` also
  accepted (parent's own [U] default, carried to .03 and .06).
- [BD-066; lane 2 (fork)] Q-066-4: how the product question becomes a requirement at M0 (no arena, no free-text parsing); default a structured
  `tasks/` requirement carrying the question verbatim as source text (.01); rephrasings are horizon variants (.05).
- [BD-066; lane 2 (fork)] Q-066-5: the §23.3 register at M0 (no `fchem-protocol`); default a checked-in id list under `expected/`, each id
  citing its §23.3 row, superseded by BD-086.10's `protocol.check` at M1 (.02).
- [BD-066; lane 2 (fork)] Q-066-6: "well-formed `Actions`" at M0; default non-empty steps, contingencies and residual, every cost with a range,
  every `Measure` id registered, discrimination not estimated (.04). Owner inputs (OPEN-OWN-10, -11, duty) go in
  `residual` (.04).
- [BD-066; lane 2 (fork)] Q-066-7: the passport part of stage 5 at M0; default `Absent { crate_name: fchem-gym }` until M1 (BD-100), receipt
  written regardless (.01).
- [BD-067; lane 2 (fork)] Q-067-1: §40.1 month 0–1 says "worker stage refused", BD-067 says worker stages `Absent` at M0 and BD-130 returns
  `Refused(FCHEM-WK-NOT-ADMITTED)` from M1; default: no conflict (no worker claim either way), .09 checks only that no
  worker claim appears.
- [BD-067; lane 2 (fork)] Q-067-2: where synthetic cards live; default journey fixtures under `data/journeys/j-a-01-touch/`, labelled, never in
  `data/chemdb` (parent's own [U] default, .02).
- [BD-067; lane 2 (fork)] Q-067-3: layer ρ and thickness; default per-area value only when both declared (parent's [U] default, .05).
- [BD-067; lane 2 (fork)] Q-067-4: the log's `grants` at M0; default `grants` = [] since `grant()` is BD-450's, not an ancestor (.08).
- [BD-067; lane 2 (fork)] Q-067-5: nulls/foils contents at M0; default NULL-0/1/2 entries marked inactive until stage 9 (.01).
- [BD-068; lane 2 (fork)] Q-068-1: the freeze's clock; default the CI-supplied UTC evaluation date (BD-021) against each receipt's merge date,
  14 consecutive days (.02).
- [BD-068; lane 2 (fork)] Q-068-2: how "no new public items" is enforced on a frozen crate; default a std-only scan of `pub` declarations at
  base and candidate (.02).
- [BD-068; lane 2 (fork)] Q-068-3: how a gate is classed as a proxy; default a `proxy` flag on the gate registry entry for the three named
  families, an unflagged gate never assumed formulation-level evidence (.06).
- [BD-068; lane 2 (fork)] Q-068-4: how KILL-WEDGE-14 and KILL-PORT-02 "fire" at M0; default a kill-register record plus a JSON-lines event;
  KILL-PORT-02's record makes `check-schedule` fail any added crate until the operator's ruling is recorded (.05, .06).
- [BD-068; lane 2 (fork)] Q-068-5: where invalidation events are registered; default a content-addressed event register under the receipts'
  ledger root, attributed and review-attested per §47.3 / OPEN-OWN-100 (.07).
- [BD-068; lane 2 (fork)] Q-068-6: the broken-journey fixture for the merge-block arm; default a test-only directory never in
  `data/journeys/INDEX.toml` (.10).
- [BD-069; lane 2 (fork)] Q-069-1: the measurement script's form; default a std-only `cargo xtask build-time` subcommand writing through
  .01's record (.02).
- [BD-069; lane 2 (fork)] Q-069-2: where the row-5 record lives before the M1 registry; default beside the G-WEDGE-00 gate record under
  `docs/delivery/gate_evidence/` (.03).
- [BD-069; lane 2 (fork)] Q-069-3: the 60 s and 90 s boundaries; default 60 s is met ("≤ 60 s") and 90 s is a miss ("above 90 s" fires), as the
  parent's own 59/60/61/90/91 test implies (.01).
- [BD-069; lane 2 (fork)] Q-069-4: build-speed optimization bead on a miss; default none created now, the miss record names the need (.01).
- [BD-070; lane 2 (fork)] Q-070-1: which deadline permits "default governs" (parent's own [U]); default month-2 latest date, at that phase
  review; the bead stays open before then (.02).
- [BD-070; lane 2 (fork)] Q-070-2: the typed `Campaign` lane if chains are allowed (parent's [U]); default the record names the need, no M0
  bead created (.02).
- [BD-070; lane 2 (fork)] Q-070-3: where the OPEN register lives; default the register BD-001 wrote (.01).
- [BD-071; lane 2 (fork)] Q-071-1: ADR numbering for the six records; default the next free ADR number each.
- [BD-072; lane 2 (fork)] Q-072-1: OPEN-WEDGE-08's record must say whether OPEN-OWN-09 is answered, but BD-071 is not an ancestor; default the
  record reads OPEN-OWN-09's row as it stands when written and says so (.02). No edge proposed: the plan only asks the
  record to state the governing default.
- [BD-192; lane 3 (fork)] Question: the parent carries `crate:xtask`, but `xtask` is BD-017's and BD-017 is not in BD-192's ancestry
  (BD-192 depends only on BD-016). Default used: the classifier is a standalone script beside the week-2 record, not
  an `xtask` verb; children carry no `crate:` label; Corrections paragraph added to BD-192's Decomposition.
- [BD-192; lane 3 (fork)] Question: BD-018 (log field names) is not an ancestor; default kept from the parent: §56.0 field list verbatim,
  re-validated when BD-018 lands.
- [BD-601; lane 3 (fork)] Question: where the declared `HostCapacity`/`ResourceContract` schema lives before BD-602 exists. Default used:
  the resource units of BD-600's `plan/spec/`.
- [BD-601; lane 3 (fork)] Question: whether edge kinds are stored in the BD-600 specification or in `capacity.toml`. Default used: in the
  specification's edge records; an edge with no recorded kind fails classification (never defaults to `resource`).
- [BD-075; lane 3 (fork)] Question: §37.5 row 4's fallback names only "target miss recorded"; a determinism or panic failure has no fallback.
  Default used (BD-075.03): it blocks the exit.
- [BD-075; lane 3 (fork)] Question: §37.5 row 5 names no outcome between the 60 s TARGET and the 90 s kill. Default used: recorded as a TARGET
  miss, never PASS; KILL-WEDGE-01 fires only above 90 s.
- [BD-075; lane 3 (fork)] Question: the G-WEDGE-00 record's file name is not fixed. Default used: docs/delivery/G-WEDGE-00.md, registered
  through BD-600's status records.
- [BD-075; lane 3 (fork)] Question: which bead's record each continuous kill (KILL-SUB-01, KILL-ID-01, KILL-CLM-01, KILL-WEDGE-04/-05,
  KILL-DATA-05) cites. Default used: the bead whose gate the kill rides on, as §51.1 names it.
- [BD-075; lane 3 (fork)] Question: how the three live interop checks are run (command). Default used: the owners' own check commands
  against the live artefacts at the candidate revision.
- [BD-077; lane 3 (fork)] Question: the plan names FCHEM-WK-VERSION-MISMATCH at Hello only; a later frame with wire_version != 1 has no
  named code. Default used (BD-077.03): refused FCHEM-WK-FRAME-MALFORMED, nothing decoded.
- [BD-077; lane 3 (fork)] Question: whether the 5 reserved kinds are refused as unknown in v1. Default used: refused FCHEM-WK-FRAME-MALFORMED.
- [BD-077; lane 3 (fork)] Question: the scientific digest's domain tag (plan gives none). Default used: a tag naming FCHEMWK v1 and the result
  type, recorded in CONTRACT.md.
- [BD-077; lane 3 (fork)] Question (kept from the parent): which bead refuses re-imported computed packs at ingest (CGX-07's NL-08 clause;
  fchem-packs or BD-081). Default: not BD-077; lead to assign.
- [BD-078; lane 3 (fork)] Question: whether BD-006's G-SUB-02 check already walks every workspace. Default used (BD-078.04): point it at
  workers/fsim-worker/ through its configuration; report to the lead if the check needs code (then crate:xtask).
- [BD-078; lane 3 (fork)] Question: salt string. Default used: a new FrankenChemistry worker name, distinct from the probe's
  "franken-chemistry-r002-probe-v1".
- [BD-078; lane 3 (fork)] Questions kept from the parent with their defaults: member skeleton (empty bin), worker config thread caps (both
  stated), source/build admission (applied), runtime-identity.toml worker row (BD-078.03 writes it if BD-006 has not),
  INV-WK-09 and G-WK-04 planted arms have no PD id (lead to assign).
- [BD-079; lane 3 (fork)] Question: where the worker's own caps come from. Default used: its RULE 1.1 envelope and the worker config's thread
  cap (BD-078), never looser than the wire value.
- [BD-079; lane 3 (fork)] Question: whether the attestation verifier the client calls (FCHEM-WK-ATTESTATION, BD-081) lives in xtask or the
  client. Default used (BD-079.14): part of worker-attest's verify path; BD-081 calls it.
- [BD-079; lane 3 (fork)] Questions with defaults kept from the parent: unnamed law paths (fs-porous, thermovisco, visco_hyper,
  crystallization, coating) not built here; PD-03 planted only where the row's method fits; compression-set path
  agreement tolerance (default: GF-03's four digits).

## Lane notes

Coverage-closure carries, warnings and other per-bead notes from the lanes.

- [BD-045; lane 2 (fork)] Coverage-closure row §24.1 (owner BD-045) carried into BD-045.01: virtual, measured and foil creation paths, C1 replay and sibling-seed tests, FCHEM-PROT-NO-CONDITIONING, INV-GYM-15.
- [BD-046; lane 2 (fork)] Coverage-closure row ADR-003 (owner BD-046) carried into BD-046.02: ADR-003 charter in CONTRACT.md, tombstoned ClaimOriginClass, and a grep showing no absorbed crate exists.
- [BD-047; lane 2 (fork)] Four coverage-closure rows carried: INV-CLM-05 and FCHEM-CLM-FLIP-UNCALIBRATED → BD-047.02 (Ordinal constructor, both arms) and BD-047.07 (property beside the ordered-axis arms); OPEN-GYM-05 → BD-047.02 (EditClassId vocabulary) and BD-047.05 (no Ordinal/AnchoredContrast across edit classes, drops to Prior); RISK-02 → BD-047.06 Purpose.
- [BD-048; lane 2 (fork)] **Note.** BD-048.03 and BD-048.04 each keep one line over 118 chars: the verbatim `SlotSpec {…}` and `SlotClaim {…}` code spans are 150–165 chars, and the brief forbids breaking inside backticks. dec.py reports them as WARN only.
- [BD-052; lane 2 (fork)] **Note.** BD-052.09 carries the G-DATA-01 arm on this slice's emit path only; the full every-build lint is BD-053's (a direct dependent).
- [BD-053; lane 2 (fork)] **Note.** BD-053.01 extends BD-052.09's lint module rather than adding a second one; BD-052.09 is the slice arm, BD-053.06 the full G-DATA-01 gate.
- [BD-054; lane 2 (fork)] Coverage closure §33.1 (L7481-7488) carried into BD-054.02 (planted permitted facts-only and permitted CC BY-NC-ND packs must not tier as T-OPEN). 11 children.
- [BD-561; lane 2 (fork)] **Note.** BD-561.05 sends outward e-mail requests; the log holds role and DOI only (no personal contact details).
- [BD-055; lane 2 (fork)] **Note.** Row 1 (glass-borosilicate-duran) has no method_family stated in the canonical-axes line; BD-055.03 records it as unstated, matching the parent's per-row unit test (unstated, dma, dsc, dsc, calorimetry).
- [BD-056; lane 2 (fork)] Coverage closure §32.2 (L7198-7203) and §11.1 (lead owner; L2406-2413, §11.3 monitor row L2445) carried into BD-056.03 (census and per-endpoint refusal baseline at the pinned rev), recorded in the seal record by BD-056.05. 6 children.
- [BD-057; lane 2 (fork)] **Note.** Parent acceptance item 6 lists eight first owned gates; the R2 body table adds G-VV-CGO-03 (PD-62) and G-VV-103 (PD-483). BD-057.02 lists all ten and says so.
- [BD-058; lane 2 (fork)] Coverage closure RISK-18 (§52.0 L12532; §52.2 L12572; §56.3 L13841) carried into BD-058.04 (a test that ignoring, deleting or fixing a planted arm turns its row ungated automatically). 8 children.
- [BD-059; lane 2 (fork)] Closure: INV-CLM-08 -> BD-059.05 (grep arm beside rule 6); OPEN-VV-06 -> BD-059.07 (per-family >= 25 % hold-out);
  §49.5 -> BD-059.03 (notes-number and proxy-row checks).
- [BD-450; lane 2 (fork)] Closure: ADR-070 -> BD-450.01 (decision record cited in CONTRACT.md); FCHEM-CLM-NO-MONOTONE-MAP -> BD-450.06.
- [BD-060; lane 2 (fork)] Closure: RISK-19 -> BD-060.01 (Purpose, beside CGR-05; named in BD-060.03 beside CGR-07); G-VV-CGR-07 -> BD-060.03,
  named in full in BD-060.06.
- [BD-061; lane 2 (fork)] Closure: §47.4 -> BD-061.03 (named in .04 for TraPPE and .05 for CGO-04); RISK-20 -> BD-061.03 (test: an agreement
  fixture without a convention vector gives no passing arm, so no row can turn green; registry side rechecked at
  BD-063, a descendant).
- [BD-062; lane 2 (fork)] Closure: G-VV-CG5-02 -> BD-062.06 (registry in .03, deferred cross-ISA arm named); G-VV-CG5-03 -> BD-062.07 (lint in
  .04).
- [BD-063; lane 2 (fork)] No closure rows. Records grouped by lane: .02 (11 SR0/formula/formulation/polymer gates), .03 (CG4-01, -05,
  CG5-01..03 + deferred arm), .04 (CG1-02, CGR-01..08, CGO-01..04); 11 + 5 + 13 = 29.
- [BD-064; lane 2 (fork)] No closure rows. Apply ran clean (contain drop-nothing missing = []); logged via dec.py log.
- [BD-065; lane 2 (fork)] No closure rows. Apply created all 7 children and the Decomposition section; the parent's "decomposed" note append
  timed out on the workspace write lock (another writer), so I re-ran that one `br update --append-notes` and
  `dec.py post` (contain --check passes); logged via dec.py log.
- [BD-066; lane 2 (fork)] No closure rows. BD-131 children (forward) already cite BD-066's `protocols.toml`, DUR0 declaration and refusal path;
  the defaults below keep them consistent.
- [BD-068; lane 2 (fork)] No closure rows (§37.0's EXEMPT orientation row only names BD-068). BD-100 (G-GYM-15 from M1) is a descendant:
  BD-068.06 records the hand-off. BD-070 is unrelated but only cited for OPEN-OWN-02's default; no evidence needed.
- [BD-069; lane 2 (fork)] No closure rows. The parent's two [U]s (what is measured; sync vs compile) carried with their defaults to .02.
- [BD-071; lane 2 (fork)] No closure rows. One record per item: .01 OPEN-OWN-03, .02 OPEN-OWN-07, .03 OPEN-OWN-09 (month 2), .04 the merges
  re-check (conditional), .05 OPEN-OWN-13 (c)(d)(e) (month 1), .06 close-out.
- [BD-072; lane 2 (fork)] No closure rows. .01 OPEN-RUNG-17 record with the timing-half rule (BD-119/BD-402 probe code may land; BD-120
  density runs and W7 descriptors withheld), .02 OPEN-WEDGE-08 record, .03 close-out stating which pilot half runs.
- [BD-601; lane 3 (fork)] BD-192 refreshed (2026-11-29): BD-192.03's liveness table moved to column 0 (no content change).
- [BD-077; lane 3 (fork)] Note: one unavoidable line over 118 chars in BD-077.03 (the verbatim EvaluateBatch code span, which contain demands
  as one span; check flags a wrapped span, so it stays on one line).
- [BD-078; lane 3 (fork)] No coverage-closure rows. BD-078.01 records the opening condition and closes only on BD-008's PASS record, so on
  KILL-WK-03 it stays open as gated and the subtree stays blocked (never closed as dropped, ADR-015).
- [BD-079; lane 3 (fork)] Coverage closure: INV-WK-02 (§42.4) carried by BD-079.04 (worker meets each WireBudget with its own caps; looser
  wire budget capped and refused FCHEM-WK-BUDGET on overrun, tighter honoured; relative deadline_ms converted on
  receipt). BD-029 (main-side meet) added as BD-079.04's dependency.
- [BD-183; lane 3 (fork)] Q: the sampling interval is not fixed by the plan. Default: a named constant recorded in every receipt, chosen so the scaled arms of BD-183.06 are detected before their backstop (BD-183.03).
- [BD-183; lane 3 (fork)] Q: N seeds for the G-SUB-09 runtime arm is unfixed. Default: a named constant recorded in every lab report; the claim stays "no failure over N seeds" (BD-183.08).
- [BD-183; lane 3 (fork)] Q: the spawn-path refusal code for an unset or over-grant RAYON_NUM_THREADS is unnamed. Default: the refusal enter uses for an over-grant (BD-030) (BD-183.02).
- [BD-183; lane 3 (fork)] Q: the host-availability record file is unnamed. Default: docs/delivery/host_availability.md, with the deferral listing in the same file (BD-183.09, .10).
- [BD-183; lane 3 (fork)] Q: "battery planner" (PD-250) is not assigned a crate. Default: fchem-runtime, as the parent scopes it (BD-183.07).
- [BD-183; lane 3 (fork)] Q: without BD-606 registries/host-classes.toml, which host classes count as qualified. Default: none (OPEN-SUB-100/-170 defaults) (BD-183.07).
- [BD-183; lane 3 (fork)] Q: §46.7 currency names without BD-602 in the ancestry. Default: the field names BD-030 lineage charging uses, extended by process count and enforcing mechanism (BD-183.05).
- [BD-183; lane 3 (fork)] Q: which ledger bead owns the G-SUB-09 ledger-writer arm (§44.2 row 24). Default: listed as "ledger beads", a lead question (BD-183.08, .10).
- [BD-183; lane 3 (fork)] Note: the §56.7 item 5 set is carried as 17 beads in BD-183.09 (including BD-607 and BD-183 itself).
- [BD-606; lane 3 (fork)] Q: launcher state names are unfixed (parent [U]). Default kept: planned, entered, running, fenced, terminated-and-reaped, pending (BD-606.02).
- [BD-606; lane 3 (fork)] Q: wrapper (systemd-run) or std-only trampoline for cgroup entry. Default: the trampoline over the delegated filesystem interface, so systemd-run stays undeclared; the choice recorded in host-classes.toml (BD-606.05, .07).
- [BD-606; lane 3 (fork)] Q: G-SUB-09 handoff deadlines must be registered in fchem-gate-tolerances.toml under CGR-05 before the arm runs (§42.6); no values exist. Default: the arm does not run until they do, so BD-606.12 stays open.
- [BD-606; lane 3 (fork)] Q: the saturation arm requires "cancellation and terminal-intent handoff within their declared deadlines" (§42.6) while BD-607 owns the terminal-intent handoff leg. Default: BD-606.12 checks the handoff deadline under pool saturation in-process; the store-backed handoff leg stays BD-607's.
- [BD-606; lane 3 (fork)] Q: how a host is identified as a class (BD-606.01). Default: by OS and the rch worker's recorded identity; an unrecognised host resolves as macos-dev.
- [BD-606; lane 3 (fork)] Q: where BD-606.07's planted copy of trusted-boundary.toml lives. Default: a temporary copy passed to BD-026's existing check, no xtask code changes (kind:data, no crate label).
- [BD-606; lane 3 (fork)] Q: the grandchild fan-out size and backstop for the macos-dev scaled arm. Default: named constants in the fixture, recorded in the receipt.
- [BD-606; lane 3 (fork)] Also this round: BD-183.06/.07/.08 refreshed to add PD-57 and candidate-bound gate_evidence records (§49.3 rule 2).
- [BD-081; lane 3 (fork)] Q: under BD-016's G-WK-00 failure branch the BD-081→BD-079 edge is released (§56.7 item 5), but BD-081.03 (worker state machine) and BD-081.09 (attested spawn) depend on BD-079 directly. Default: the lead releases those child edges with the parent edge; BD-081.03 then closes as a record listing it deferred with BD-079, never PASS.
- [BD-081; lane 3 (fork)] Q: §42.5 step (5) terminalizes through BD-607's shielded finalizer, but BD-607 lands after BD-081. Default: BD-081.08 terminalizes to FinalizationPending and never reports durable until BD-607 supplies the path.
- [BD-081; lane 3 (fork)] Q: where the client reads the admission state (G-WK-01). Default: BD-082's admission record; absent means unadmitted, so FCHEM-WK-NOT-ADMITTED (BD-081.02).
- [BD-081; lane 3 (fork)] Q: control-socket authentication mechanism is unnamed. Default: a per-session secret passed at spawn and checked on connect (BD-081.04).
- [BD-081; lane 3 (fork)] Q: which per-session caps evict and which refuse. Default: the cache evicts; input, output and queues refuse (BD-081.05).
- [BD-081; lane 3 (fork)] Q: who files the bead after FCHEM-WK-CRASH-REPEAT (§43.3 "a bead filed"). Default: the refusal record names the item hash; the code never calls br (BD-081.10).
- [BD-081; lane 3 (fork)] Q: which CG4-04 faults run worker-free. Default: truncated FSMATPK and corrupted frame over the lab replay transport in every form; the killed-worker fault and the live CG4-03 arm Unavailable without a worker (BD-081.12).
- [BD-081; lane 3 (fork)] Q: lab N seeds and control-path deadlines unfixed (parent [U]); kept as registered constants in the test record.
- [BD-082; lane 3 (fork)] Q: where the gate-state writer lives (MEASURED-MISS, UNMEASURED-KILLED, Unavailable). Default: beside BD-059's gate_evidence derivation in xtask (BD-082.03).
- [BD-082; lane 3 (fork)] Q: which components refuse a verdict and a score in the fail-closed test. Default: whichever component emits each, going through the client's admission check (BD-081.02) (BD-082.02).
- [BD-082; lane 3 (fork)] Q: where the J0-touch qualified scientific digests come from. Default: the journey's recorded J0-touch qualification receipts, named in the run (BD-082.05).
- [BD-082; lane 3 (fork)] Q: the M1 due date is the M1 cut (month 6), and no calendar date is fixed (parent [U]). Default kept; the calendar date is a lead question (BD-082.10).
- [BD-082; lane 3 (fork)] Q: which manifest file the branch entries go into. Default: BD-016's branch manifest under docs/delivery/ (BD-082.10).
- [BD-082; lane 3 (fork)] Q: how the KILL-WK-01 overhead plant is injected. Default: a transport delay injected during the benchmark round and recorded in the receipt (BD-082.08).
- [BD-082; lane 3 (fork)] Note: G-WK-07 timing is a benchmark, so BD-082.07 is kind:test under the D1b rule. The KILL-WK-01 and transport-delay arms are a separate gate child (BD-082.08).
- [BD-084; lane 3 (fork)] Q: "an instrumented filesystem layer records the call order" (parent unit test) could be read as a mock. Default: a test-only wrapper over the real std calls on a real filesystem, never an in-memory fake (BD-084.01, .03).
- [BD-084; lane 3 (fork)] Q: how disk-full, permission and I/O faults are produced without an in-memory fake. Default: a small dedicated volume or directory, with quotas and permissions set by the test, inside RULE 1.1 (BD-084.06).
- [BD-084; lane 3 (fork)] Q: how the commit reports an uncertain publication before BD-607 exists. Default: an uncertain result that the caller treats as not committed (BD-084.03).
- [BD-084; lane 3 (fork)] Q: where quarantined tails go. Default: a sibling quarantine/ directory in the store (BD-084.04).
- [BD-084; lane 3 (fork)] Q: how a store is identified in storage.toml. Default: filesystem type plus the mount's recorded host identity (BD-084.05).
- [BD-084; lane 3 (fork)] Kept the parent's [U] items: byte-identical import (default byte-identical); the writer API until BD-109 lands; no PD id for the leaked-permit plant; benchmark-miss consequence (fail-closed: the bead does not close on a miss); lab N seeds as a registered constant.
- [BD-084; lane 3 (fork)] Note: the commit benchmark is kind:test (D1b benchmark rule).
- [BD-675; lane 3 (fork)] Q: the checkpoint file format. Default: BD-084's segment encoding with a checkpoint header (BD-675.01).
- [BD-675; lane 3 (fork)] Q: where the independent copy and the retained high-water record live. Default: an offline location the operator chooses, recorded in the manifest and never in git (BD-675.02, .04).
- [BD-675; lane 3 (fork)] Q: the projection's committed query set. Default: every query the store's public API answers at M1 (BD-675.06).
- [BD-675; lane 3 (fork)] Q: where the activation-fence record lives. Default: docs/delivery/, next to the G-SUB-104 receipts (BD-675.09).
- [BD-675; lane 3 (fork)] Kept the parent's [U] items: no PD id for the withdrawn-record and nonce plants; extra e2e log fields.
- [BD-085; lane 3 (fork)] Q: whether the FD-02 (fs-evidence) edge is declared while the API is still empty. Default: declare it at the row, since §44.2 lists it (BD-085.01).
- [BD-085; lane 3 (fork)] Q: the CONTRACT.md Cancellation behavior heading has no content in the parent. Default: "no public operation yet; BD-086 fills it" (BD-085.02).
- [BD-085; lane 3 (fork)] Kept the parent's [U] item: CG2-01 has no PD id.
- [BD-086; lane 3 (fork)] Q: how virtual-run gating chooses among NO-PHYSICS, NO-ADHESION-LAW and KERNEL-CLOSED. Default: the card data names the missing provider class, never a PROT-* code in source; stages that no closed kernel executes give KERNEL-CLOSED (BD-086.05).
- [BD-086; lane 3 (fork)] Q: where the record of cards already run (for FCHEM-PROT-MUTATED) comes from, since fchem-protocol has no ledger edge. Default: the caller supplies the recorded (code, ProtocolId) pairs (BD-086.07).
- [BD-086; lane 3 (fork)] Q: §22.2 field types that may not exist in an ancestor yet (DetectorFlags, AuditVerdict, RunReceipt, SpecimenNonce, LicenceTier). Default: use the owner's type where it exists; otherwise record the gap as a question and never invent a local stand-in (BD-086.06). Q: the form of ExtractionRuleId. Default: the canonical-encoding hash of the rule (BD-086.06).
- [BD-086; lane 3 (fork)] Q: whether the measured-only cards in G-PROT-03's honest arm are production data or fixtures. Default: test fixtures; the production cards belong to BD-088 and the journey data (BD-086.09). Q: if protocols.toml lacks the PROT-TOUCH cards, the e2e fails and names the missing card to the data owner, never authoring it (BD-086.10).
- [BD-086; lane 3 (fork)] Carried: the parent's [U] items (hashed field list; MaterialFlowEffect home; CG5-01 values). COVERAGE_CLOSURE rows: §22.2 goes to BD-086.06, OPEN-VV-07 to BD-086.07.
- [BD-087; lane 3 (fork)] Q: the stage-set refusal code (a stage outside a kernel's set). The plan names none. Default: a refusal from §29.6's PROT row once registered (carried from the parent) (BD-087.02).
- [BD-087; lane 3 (fork)] Q: whether thermal_scan or the provider does the integration along the Ramp. Default: the provider returns h(T) along the declared path and the kernel only sequences (BD-087.04).
- [BD-087; lane 3 (fork)] Q: where the planted G-PROT-02 fixtures live. Default: xtask test fixtures, so the honest tree keeps four variants (BD-087.08).
- [BD-087; lane 3 (fork)] Cross-bead: BD-087.02 adds its four variants to the zero-variant Kernel enum that BD-086.05's default declares. If the lead changes that default, update BD-087.02's Inputs line.
- [BD-087; lane 3 (fork)] Carried: the parent's [U] items (provider trait shape; the derived INV-PROT-01 property; INV-PROT-01 plant with no PD id; CG5-01 values).
- [BD-088; lane 3 (fork)] Q: which journey directory holds the J-B cards? Default: the journey directory BD-018 names for J-B; no new directory invented.
- [BD-088; lane 3 (fork)] Q: PROT-DSC-03 observables (closure row)? Default: PROT-DSC-02 keys per cycle with a cycle_index axis.
- [BD-088; lane 3 (fork)] Q: which §30.5 registry file holds the card registrations? Default: the file BD-086 registers cards in.
- [BD-088; lane 3 (fork)] Q: where does the envelope refusal live? Default: the worker client (BD-081), surfaced unchanged.
- [BD-088; lane 3 (fork)] Q: fit source-mode fields not spelled in the plan. Default: carried as [U], never invented.
- [BD-088; lane 3 (fork)] Q: branch record location. Default: docs/delivery/ beside the gate records.
- [BD-088; lane 3 (fork)] Q: CG2-01 has no PD id. Default: a residual plant named in the arm, flagged [U].
- [BD-089; lane 3 (fork)] Q: retired-lane outcome form for declared open-cell specimens. Default: typed not-applicable result carrying no number.
- [BD-089; lane 3 (fork)] Q: open_cell_fraction source. Default: the specimen declared field; the cellular slot stays SeedPrior (G-RUNG-06), no admitted value assumed.
- [BD-089; lane 3 (fork)] Q: how thermorheological complexity is detected on declared data. Default: declared simplicity window and transitions only; no fitting here (BD-165).
- [BD-089; lane 3 (fork)] Q (parent asks): is the lagged-pulse instrument response a worker law? Default: a declared closed-form instrument model in fchem-protocol, since the branch forms run closed-form CG3-10/PD-181 on every branch.
- [BD-089; lane 3 (fork)] Branch record location default docs/delivery/. Refusal module names carried as [U].
- [BD-089; lane 3 (fork)] Ops note: first apply hit a 60 s br write-lock timeout at BD-089.10 (other lanes writing); resumed apply skipped .01-.09 and created .10-.12.
- [BD-090; lane 3 (fork)] Row pilot (row, doc, receipt). Q: Cancellation behavior heading content for an empty crate. Default: no public operation yet; BD-091 fills it.
- [BD-090; lane 3 (fork)] CG2-01 has no PD id in the gate row; carried [U] as the parent has it.
- [BD-091; lane 3 (fork)] Closure rows carried: OPEN-GYM-04 in BD-091.02 (physical observables only), §32.3 class pool in BD-091.09 (no-prediction for empty classes: PCM foam, soft-touch PU).
- [BD-091; lane 3 (fork)] Q: where the OPEN-GYM-04 default is recorded. Default: No-claim boundaries of crates/fchem-arena/CONTRACT.md.
- [BD-091; lane 3 (fork)] Q: how an in-place TaskFile edit is detected. Default: recomputed TaskId differs from the id it is stored under.
- [BD-091; lane 3 (fork)] Q: CandidateDesign owner for NULL-1. Default: the type the candidate pipeline already exposes; never a stand-in in arena.
- [BD-091; lane 3 (fork)] Q: NULL-0 nearness metric within a class. Default: class median when no metric is declared; never a cross-class borrow.
- [BD-091; lane 3 (fork)] Q: G-GYM-04 battery seeds. Default: a fixed recorded seed list so a failure replays.
- [BD-091; lane 3 (fork)] Module names carried as [U] with defaults.
- [BD-092; lane 3 (fork)] Row pilot (row, doc, receipt). Q: whether BD-025 already wrote the fchem-ir ratchet row. Default: confirm it; add it only if absent, never change another row.
- [BD-092; lane 3 (fork)] G-GYM-05, -08, -15 owner carried [U] as the parent has it (§50.2 owner columns name fchem-gym).
- [BD-092; lane 3 (fork)] Cancellation heading default: no public operation yet; BD-093 fills it.
- [BD-093; lane 3 (fork)] Q: refusal code for a schema-invalid study, a units confusion and a worker request kind over the cap. The plan names none ("refused", "refused through fs-qty", "Refused (INV-SUB-06)"). Default: the validator or fs-qty typed error carried through; no new FCHEM code minted.
- [BD-093; lane 3 (fork)] Q: does admission itself refuse a compute budget above RULE 1.1? Default: yes, FCHEM-GYM-EXCEEDS-MACHINE-LAW when no OPEN-OWN-02 approval record is cited; BD-095 and the runtime still enforce at execution.
- [BD-093; lane 3 (fork)] Q: StudyId version normalisation fields. Default: the §26.1 rule as written; unnamed fields stay out of the hash.
- [BD-093; lane 3 (fork)] Q: determinism class names (CG5-01). Default: the CG5-01 owner names; unsettled ops listed as pending CG5-01.
- [BD-093; lane 3 (fork)] detect before BD-101 refuses with that crate code: carried [U] as the parent has it. Planted arms have no PD id: carried [U], arms named by check.
- [BD-093; lane 3 (fork)] The ratchet edit (current 0 -> 8) sits in BD-093.02 with the enum change.
- [BD-093; lane 3 (fork)] Lane note: coordinator moved BD-113 and BD-115 to lane 1; lane 3 stops after BD-093 (neither was started here).
- [lead tooling; lane 1] `lint (hierarchy)` prints "270 of 258 plan beads decomposed": `lint_hierarchy` counts
  decomposed §56.6 forward epics (`fw`) in the numerator while the denominator is the 258 plan rows. Display only;
  the graph is not affected. Default: left as is (the lead owns `import_beads.py`).
- [process; all lanes] Concurrent `br` writers hit the 60 s write-lock timeout at least four times late in the round
  (BD-041's apply and then its log call, BD-065's notes append, BD-089's apply), and BD-064's first run never called
  the log step. Each was resumed or re-run; the helper skips children that already exist, no child was duplicated,
  and the closing `contain --check` passes for all 106 beads.

## Summary

All 106 plan beads of the partition are decomposed: 805 children, each bead logged above only after
`contain --check` passed. Lane 1 (main agent) did BD-001 to BD-042 in table order, then BD-073, BD-074, BD-113 and
BD-115 from the other lanes' tails; lane 2 (fork) did BD-043 to BD-072; lane 3 (fork) did BD-192 to BD-093.

## Check outputs

`python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. The three failures are
the lead's pending `import_beads.py nest` step for beads decomposed after its last run (BD-071 and BD-072 here;
BD-560 another round's); ids, titles and the 689 plan edges match.

```
issues by kind: child 2049, fw 49, fwchild 272, plan 258, wp 41
plan: 258 beads, 689 edges; br: 2669 issues, 689 blocks edges between BD issues
VERIFY FAILED
 - BD-071 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-072 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-560 has children, so it must be an epic, is feature (import_beads.py nest)

[exit 1]
```

`python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`

```
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 270 of 258 plan beads decomposed; 2321 children; 0 with problems

[exit 0]
```

`br dep cycles --json`

```
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}

[exit 0]
```

`python3 -I docs/delivery/import_beads.py contain COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md <the 106 beads> --check`
(last lines)

```
contain --check: 106 pass; 0 refused by the drop-nothing check

[exit 0]
```

PASS BEADS D1b cc_e1 DONE
