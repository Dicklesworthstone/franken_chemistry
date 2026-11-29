# Round 3 (polishing the granular set): cc_p2

Partition: `planning/beads/partitions/R3_cc_p2.txt`, 106 families, 805 children (BD-001 to BD-115 with BD-181,
BD-183, BD-192, BD-450, BD-550 to BD-553, BD-561, BD-600 to BD-606 and BD-675), all decomposed by cc_e1 in round D1b.
Brief: `DECOMPOSE_BRIEF.md`, "Polishing the granular set". Lanes: 1 (BD-001 to BD-038) by cc_p2, 2 (BD-040 to
BD-067) and 3 (BD-068 to BD-115) by two subagents; lines are appended as each family finishes, so lanes interleave.

Applied to every child that logs JSON lines (the D1b children each named a subset, none all fifteen): a bullet in
`### End-to-end and logging` naming the full §56.0 field set with `bead` = the child's own ref, and, where the
section said nothing about a failing run, what a failing run prints. Each family's line counts these as "logging".

## Families

- BD-068 (11 children): BD-068.10 step 3 logged `bead` = `BD-068` (the parent's ref); now `BD-068.10`, with a superseding acceptance item; logging: 11 children
  - Question: BD-068.10 acceptance item 1 still says "carry bead = BD-068"; default used: the appended item 4 (`bead` = `BD-068.10`) governs
- BD-001 (3 children): BD-001.01 carries its two uncovered COVERAGE_CLOSURE rows as content: RISK-09 (Purpose; the
  OPEN-OWN-04 entry asks C041 with C113 and C116, shows D-001's arithmetic, points to ADR-015's lanes; BD-139 records
  the answer) and §40.4 (new step 9: each ruling's J-A and J-B effects beside its default, copied from §40.4, with
  §40.4's rounded "0.05–0.46 ns" kept apart from §17.4's block); fidelity check, Done when, Inputs and references
  extended, one acceptance item; BD-001.03's fidelity rerun covers both. Rest checked against the archive, §53.2 and
  §54.13 (19 rulings, order, deadlines, D-001/D-002/D-015): carried. Logging: 2 children.
- BD-069 (4 children): BD-069.03 step 3 logged `bead` = `BD-069` (the parent's ref); now `BD-069.03`, with a superseding acceptance item, and its e2e section says what a failing run prints; logging: 4 children
  - Question: BD-069.03 acceptance item 1 still says "carries bead = BD-069"; default used: the appended item 4 (`bead` = `BD-069.03`) governs
- BD-040 (5 children): checked against the archive and §56.0 rule 2; BD-040.03 step 2 now quotes rule 2(c) ("per-operation
  table of §45.5's numerical and replay properties ... never one crate-level class"); bare "None." test headings in
  BD-040.03, .04 and .05 give their reason; logging: 5 children
- BD-070 (4 children): unchanged except logging: the register row, ruling record, `AGENTS.md` edit and close-out carry the archive, its [U] defaults and the §53.0 rules; logging: 4 children
- BD-071 (6 children): unchanged except logging: the six records, the merges re-check and the close-out carry the archive; the out-of-ancestry waits (BD-017, BD-054) stay as D1b proposals P-071-1 and P-071-2; logging: 6 children
- BD-072 (3 children): unchanged except logging: both operator records keep their defaults, the timing-half rule and the OPEN-OWN-09 separation; logging: 3 children
- BD-003 (9 children): BD-003.05 carries its uncovered COVERAGE_CLOSURE row §55.2. It quotes §55.2 row 3 and §56.1's
  "Draws on" rule, adds a design step and test (clean comparison on the actual plan; a planted scratch copy with one
  extra Draws-on WP must fail `draws-on drift`, [U] default since the plan names no planted manifest), two failure
  rows, a Done-when clause and one acceptance item; it points §55.2's other rows to BD-021, BD-137 and BD-124. The
  other children were checked against the archive, §47.6, §44.1, §46.1 and §56.1: carried. Logging: 9 children.
- BD-041 (12 children): BD-041.11 step 2 logged `bead` = `BD-041` (the parent's ref); now `BD-041.11`, with its
  failing-run print and a superseding acceptance item; BD-041.06 gains a fifth property for INV-DATA-04 and
  INV-DATA-15 (receipt per conversion, output interval brackets endpoints and nominal), which BD-041.04 had pointed
  to but no child carried, with an acceptance item; bare "None" test headings give their reason (.01-.05, .07-.11);
  logging: 12 children
  - Question: BD-041.11 acceptance item 1 still says "bead = BD-041"; default used: the appended item 5 (`bead` =
    `BD-041.11`) governs
- BD-073 (6 children): BD-073.03, .04, .05, .06 bare "None." property headings now give their reason; BD-073.06 quotes the budget verbatim ("No compute beyond hashing."); logging: 6 children
- BD-005 (4 children): BD-005.04 (the G-SUB-01 gate record) carries its uncovered COVERAGE_CLOSURE row OPEN-VV-05:
  the §53.1 row is quoted, the record states its outcome (FD-15's dev-dependencies admitted only under PASS), with a
  failure row, a Done-when clause, a plan reference and one acceptance item. .01-.03 were checked against the archive,
  §41.7, §44.1 and §46.1 (harness shape, AR05 lock discipline, source-admission arms both ways): carried. Logging: 4
  children.
- BD-042 (5 children): checked against the archive and §56.0 rule 2; BD-042.03 step 2 now quotes rule 2(c) ("never
  one crate-level class"); bare "None." test headings in BD-042.03, .04 and .05 give their reason; logging: 5 children
- BD-074 (6 children): all six bare "None." property headings now give their reason; BD-074.06 quotes the budget verbatim ("No compute beyond the docs test, through rch."); BD-074.03 keeps `crate:xtask` (it edits `xtask/tests/`, though the container has no crate label); logging: 6 children
- BD-006 (6 children): unchanged except logging: script unit fixtures (0/1/2 ids, fs-\* from two sources, wrong id,
  closures), the read-only lock property, the registry row check and the three arms (harness `^0.6` plant,
  `tier-a-smoke` closure, fs-\* git-vs-path plant), each both ways, match the archive and §41.5/ADR-110. Logging: 6
  children.
- BD-043 (8 children): unchanged except logging: checked against the archive and §30.1-§30.7, §37.5 row 3; every
  clause, arm, refusal default and the OPEN-DATA-10 default carried, tests named with their failure prints, `bead`
  values the children's own; logging: 8 children
- BD-007 (4 children): unchanged except logging: the `a-star-check/` workspace, its lock discipline (planted lock
  change, untouched root and BD-005 locks), the per-crate closure classification with planted forbidden closures, the
  FD-08/-09/-10/-18 decisions and OPEN-SUB-03 match the archive, §41.2, §41.4 and ADR-016.11. Logging: 4 children.
- BD-008 (5 children): unchanged except logging: the probe layout (canonical patch keys, salt, working-directory
  rule), source and build admission before compiling, the fs-material then fs-bo receipt with the no-salt control,
  the probe-scope singleton arm and the single-form G-WK-00 record (KILL-WK-03, `FCHEM-WK-NOT-ADMITTED`) match the
  archive, §43.1, §43.4 and §41.7. Logging: 5 children.
- BD-009 (6 children): unchanged except logging: the probe layout, SPEC.md before any timed run, the std-only kernel
  with force, list and energy-drift tests, the x86 reproduction inside C099's 10-20 % band and the aarch64 receipt
  or refusal record (OPEN-RUNG-05) match the archive and §21.2. Logging: 6 children.
- BD-010 (4 children): unchanged except logging: the V0 closure recompute on BD-005's lock (0 asupersync, 0 registry
  packages, planted closure), the source hashes against BD-004's `normal_build_inputs_blake3`, the twice-generated
  rustdoc digests and the lock and `.deps/` idempotence match the archive, §41.2 and §41.6. Logging: 4 children.
- BD-011 (4 children): unchanged except logging: the UA-07 and UA-08 records (P1, M2, the X-R1-1 and sorption-card
  fallbacks, owner routing under ADR-019), the ledger rows and the OPEN-OWN-14 citation match the archive and
  Appendix F. Logging: 4 children.
- BD-044 (3 children): checked against the archive and §56.0 rule 2; P-044-1 (missing BD-019 edge) already raised
  in D1b, not re-raised; BD-044.02's bare "None at the row." gives its reason; logging: 3 children
- BD-045 (8 children): checked against the archive, §8.6, §24.1, §30.2-§30.7; COVERAGE_CLOSURE row §24.1 is carried
  as content in BD-045.01 (virtual, measured and foil paths, C1 replay, sibling seeds, FCHEM-PROT-NO-CONDITIONING,
  nonces, INV-GYM-15); Q-045-1 already raised in D1b; BD-045.06's bare "None beyond the arms." gives its reason;
  logging: 8 children
- BD-552 (11 children): checked against the archive, §30.7 G-ID-90 and §30.8 (ED-13, ED-14, the four-identity
  table, the "signed" reading under §47.3 and §47.7 rule 4): carried; BD-552.03-.06's evidence now names the
  `CONTRACT.md` row their Done when requires; bare "None beyond the arms." headings in .07-.09 give their reason;
  Q-552-1 and Q-552-2 already raised in D1b; logging: 11 children
- BD-012 (8 children): unchanged except logging: the 22 asks by owner family against Appendix F, the KILL-SUB-05
  clocks, and §39.5's J-B ledger rows (COVERAGE_CLOSURE §39.5, carried as content in BD-012.07) match the archive.
  Logging: 8 children (.03-.06 also gain the failing-run line).
- BD-013 (5 children): BD-013.01's two-key signing gets its §47.3 meaning (an attributed, review-attested record,
  no signing keys, integrity not identity under §47.7 rule 4), plus a property test and a failure row (one
  attribution or no rationale stays T-QUARANTINE) and one acceptance item; BD-013.04's "counsel-signed `FactsOnly`
  basis" (the OPEN-DATA-90 default) gets the same gloss. The other children were checked against §33.2, §33.3,
  §33.7 and §34.1: carried. Logging: 5 children.
- BD-046 (3 children): checked against the archive and §56.0 rule 2; COVERAGE_CLOSURE row ADR-003 is carried as
  content in BD-046.02 (charter, tombstone, grep); the CGX-06 correction and P-046-1 already raised in D1b (the stale
  archived item 6 is no longer on the container); BD-046.02's bare "None at the row." gives its reason; logging: 3
  children
- BD-014 (4 children): unchanged except logging: the logged queries, the six-field hits with tiers (only CC-BY or
  T-FACTS counted; nothing quarantined tracked), the dated report with "none" and the G-DATA-17 (a) branch, and the
  E036 `UNMEASURED-KILLED` row match the archive and §34.1. Logging: 4 children (.03 also gains the failing-run line).
- BD-015 (4 children): unchanged except logging: the same protocol for ≥ 6 CC-BY DOIs with touch and absorption kept
  apart, the shortfall statement (OPEN-DATA-12 default) and the freeze branch (D-003) match the archive and §34.1.
  Logging: 4 children (.03 also gains the failing-run line).
- BD-192 (4 children): COVERAGE_CLOSURE RISK-04 carried: BD-192.02 now measures RISK-04's other two signals (the asupersync package-id count by rerunning BD-006's G-SUB-02 script, and the sibling-shim share of month 1–2 beads), with unit tests, log stages and failure rows, and gains an edge to BD-006 (in the ancestry through BD-016; container Depends-on cell updated); BD-192.03 adds RISK-04 to its Purpose, writes the two signal rows and their boundary tests (a past signal raises RISK-04 and does not fire KILL-WEDGE-01), and its quote of parent item 7 no longer names `bead` BD-192; two acceptance items each on .02 and .03 (one superseding); logging: 4 children
  - Question: what counts as a "sibling shim" bead (§52.1 F4, §52.2 RISK-04)?; default used: a bead whose delivered change adapts to, works around or patches a sibling project's API, lock or toolchain, listed with its basis; an unclassifiable bead counts as a shim
  - Question: F4 reads the RISK-04 signals over weeks 2–4, but no bead takes the week-3 and week-4 readings; default used: BD-192 takes the week-2 reading and states the window; the later readings fall to BD-069's monthly re-checks
- BD-181 (7 children): unchanged except logging: the §32.5 sibling revisions with reasons, the rch xtask build with
  re-resolve, restore and re-hash, both planted arms (wrong sibling rev, frankensqlite asupersync skew) with honest
  controls, the external-manifest compile (NL-03), `upstream.lock` and the OPEN-DATA-10 resolution match the archive
  and §32.5. Logging: 7 children.
- BD-016 (7 children): unchanged except logging: the four `gate_evidence` rows with both arms, BD-003's build-path
  disposition (blocked, never failed), the empty-directory rehearsal with lock idempotence, the branch manifest
  (5 gated, 4 released, 17 forms) committed before dependents, the projection check with three plants and the
  defaults list match the archive, §50.0 and §56.7. Logging: 7 children.
- BD-047 (10 children): checked against the archive, §6.3, §6.7, §6.9 and §38.8 stage 4; the four COVERAGE_CLOSURE
  rows (INV-CLM-05, OPEN-GYM-05, RISK-02, FCHEM-CLM-FLIP-UNCALIBRATED) are carried as content in BD-047.02, .05, .06
  and .07; Q-047-1 to -3 already raised in D1b; BD-047.08 states its planted rule live under CGR-06; BD-047.01-.05's
  evidence names the `CONTRACT.md` row their Done when requires; bare "None beyond ..." headings in .06-.08 give their
  reason; logging: 10 children
- BD-601 (14 children): BD-601.13 quoted parent item 10 with `bead` BD-601; the quote now states the value is the child ref `BD-601.13` (its body and acceptance already used it); the longest-chain figures stay corrected in the container; logging: 14 children
- BD-017 (8 children): BD-017.03 gains an ADR-name check (ADR-001 rung crates, ADR-002 `fchem-molgraph`, ADR-006
  specimen and durability apart; no alias on any row), so its COVERAGE_CLOSURE rows are tested in the data as well as
  by BD-017.06's alias plants, and its bare "None here." property heading gets its reason. BD-017.04 gains a test for
  its malformed-schedule failure row. BD-017.05 gains tests for design steps 3-4 and its failure rows: the distinct
  KILL-PORT-02 finding, the `fchem-elements` -> `fchem-core` extraction record, and the refusal on unreadable
  metadata. One acceptance item each. Logging: 8 children.
- BD-048 (7 children): checked against the archive, §12.2, §12.7 and §48.9 CGX-06; carried; BD-048.04 step 2 now
  names the field it tests (`SlotSpec.state_sensitive` = `true` ⇒ checkpoint required); BD-048.06's bare "None beyond
  the arms." gives its reason; Q-048-1 and Q-048-2 already raised in D1b; logging: 7 children
- BD-075 (10 children): unchanged except logging: the record frame, the nine rows by group, kills, non-wedge gates, live interop checks, deferrals and phase review (RISK-23) carry the archive with their fail-closed defaults; logging: 10 children
- BD-018 (7 children): BD-018.03 gains a test for its unreadable-`schedule.toml` failure row; BD-018.04 gains a test
  that INV-WEDGE-01's permitted scientific names pass the identifier lint (its "falsely flagged" failure row had
  none); one acceptance item each; BD-018.02's bare "None here." property heading gets its reason. Layout,
  schema rules (INV-WEDGE-02, -03, -06), the PD-455 arms both ways and the §56.0 log schema match the archive.
  Logging: 7 children.
- BD-049 (3 children): checked against the archive and §56.0 rule 2, §7.1, §7.7; carried; P-049-1 and the G-GYM-09
  correction already raised in D1b; BD-049.02's bare "None at the row." gives its reason; logging: 3 children
- BD-019 (7 children): BD-019.02 gains a unit test for its rustdoc-JSON-unavailable failure row (refuse, never
  pass by default) and one acceptance item. The singleton port and its parity run, the `Cx`, package and source
  rules, `check-runtime-identity` with its presence-only property and the nine plants match the archive, §41.6, §42.2
  and §47.5. Logging: 7 children.
- BD-050 (9 children): checked against the archive and §7.1-§7.7 (three kinds, claim binding, L2-L7 codes, L12,
  INV-CLM-02, OPEN-CLM-01/-03 defaults, G-WEDGE-00 row 6): carried; bare "None beyond the arms." headings in .04-.07
  give their reason; Q-050-1 and Q-050-2 already raised in D1b; logging: 9 children
- BD-076 (3 children): BD-076.01 and BD-076.02 logged their row checks only to a plain check log; each check now also emits a §56.0 JSON line with its own `bead` ref; logging: 3 children
- BD-553 (7 children): unchanged except logging and one wording fix (BD-553.02's bare "None here." property
  heading gets its reason): the §1/App. I index scan, the entries with `Unavailable{reason}` and rights-limited
  excerpts, the five-case locator resolver that never reads HEAD, `bundle-check` with its digest property, the HEAD
  plant both ways and the clean-clone four-case job match the archive, §0.6 and G-DATA-94. Logging: 7 children.
- BD-551 (7 children): checked against the archive and §13.1, §13.5 (INV-ID-92, G-ID-92, OPEN-DATA-13 default); one
  archive sentence was missing: BD-551.03 now states that Verified covers the calculation over the formula, never a
  lot's purity, identity or isotopic composition; BD-551.05's bare "None beyond the arms." headings give their reason;
  Q-551-1 and Q-551-2 already raised in D1b; logging: 7 children
- BD-021 (7 children): unit tests added for three untested failure rows: BD-021.02 timing unavailable (never zero),
  BD-021.03 KILL-SUB-04 on a program total above the summed ceilings (a correctness fix still merges, ADR-118),
  BD-021.05 a crate with no charter; one acceptance item each. Rows, thresholds (79/80/100 %, ceiling), records,
  date monotonicity and the four PD-252 arms match the archive and §44.4. Logging: 7 children.
- BD-051 (3 children): checked against the archive and §56.0 rule 2, §7.4, §44.2 row 11; carried; P-051-1 already
  raised in D1b; BD-051.02's bare "None at the row." gives its reason; logging: 3 children
- BD-077 (12 children): BD-077.03 unit test now names `FCHEM-WK-FRAME-MALFORMED` (the [U] default) for a non-Hello version mismatch, with an acceptance item; BD-077.01–.05 and .10 logged only to a test log, and their tests now also emit §56.0 JSON lines; logging: 12 children
- BD-022 (6 children): unit tests for two untested failure rows: BD-022.02 the INV-SUB-13 dependency-target rule
  (a crate with no `CONTRACT.md` as a dependency target fails) and BD-022.04 a crate with no `layer`; one acceptance
  item each. The ten pinned headings, the 80 % shrink rule (CGR-07) and the four plants both ways match the archive.
  Logging: 6 children.
- BD-023 (5 children): unit tests for two untested failure rows: BD-023.01 an untokenisable file (refuse, never
  pass) and BD-023.03 the M0 empty set (pass, never fail for absence); one acceptance item each. PD-54, PD-55 and
  the CGR-03 handle rule both ways match the archive and §7.7. Logging: 5 children.
- BD-024 (5 children): BD-024.02 gains a unit test for its malformed-JSON failure row and one acceptance item. The
  L1-L5 schema, the level and notation lints (ADR-017, DR-X2-10) and the plants match the archive. Logging: 5
  children.
- BD-025 (4 children): unchanged except logging: the three ceilings with M0 `current` 0, both count rules,
  absent-enum counting, the round-trip property and both INV-SUB-06 plants match the archive. Logging: 4 children.
- BD-052 (12 children): checked against the archive and §32.5-§32.11, §33.2-§33.3, §34.5, §48.6; carried (the CG0-09
  home is in BD-052.08); BD-052.02 now states that a curator "signs" a licence-map row as an attributed,
  review-attested record, never an authenticated signature (§47.3; §47.7 rule 4); bare "None beyond the arms."
  headings in .03, .09 and .10 give their reason; Q-052-1 and Q-052-2 already raised in D1b; logging: 12 children
- BD-078 (8 children): unchanged except logging: the gated opening record, workspace, patches, G-SUB-02/INV-WK-09/G-WK-04 arms and the `--locked` check carry the archive with both directions live; logging: 8 children
- BD-053 (9 children): checked against the archive and §7.4, §32.8, §32.10, §48.3 (NL-01-NL-05, NL-08, INV-DATA-94,
  INV-DATA-160, G-DATA-01/-02, CG0-09 with PD-18 and PD-412); carried; bare "None beyond the arms." Unit headings in
  .06, .07 and .08 give their reason; Q-053-1 already raised in D1b; logging: 9 children
- BD-026 (7 children): BD-026.02 gains unit tests for its two untested failure rows (both licence fields null; a
  pinned source absent, refuse never pass) and one acceptance item. NONGOAL-04 (COVERAGE_CLOSURE) is carried as
  content in BD-026.05; the registries, the SPDX mapping over three closures with its monotone property and the
  seven plants match the archive, §44.5 and §47.2. Logging: 7 children.
- BD-605 (8 children): unit tests for three untested failure rows: BD-605.03 an unreachable remote, BD-605.04 a diff
  matching no rule (every class, never none), BD-605.05 a failing `br create` (the audit fails, nothing dropped); one
  acceptance item each. NONGOAL-05 (COVERAGE_CLOSURE) is carried in BD-605.01; G-SUB-105 (a)-(c), the read-only
  property and the four plants match the archive and §41.6. Logging: 8 children.
- BD-054 (11 children): checked against the archive and §33.1, §33.6 checks (1)-(10), §51.1 (KILL-WEDGE-04,
  KILL-DATA-05); carried; coverage row §33.1 confirmed in BD-054.02 (permitted facts-only and CC BY-NC-ND fixtures
  never tier T-OPEN); bare "None beyond …" headings in .09 and .10 give their reason; Q-054-1-4 already raised in
  D1b; logging: 11 children
- BD-079 (16 children): BD-079.02 unit test now names `FCHEM-WK-SEAL-MISMATCH` and `FCHEM-WK-STACK-MISMATCH` (acceptance item added); BD-079.01, .02, .04–.09 logged only to a test log, and their tests now also emit §56.0 JSON lines; COVERAGE_CLOSURE INV-WK-02 confirmed carried by BD-079.04; logging: 16 children
- BD-027 (8 children): unit tests for three untested failure rows: BD-027.02 a build path `Unavailable` (blocked,
  never failed, §46.1), BD-027.03 the `timeout 3600` kill and the failing `sbh check`; one acceptance item each. The
  aggregator with its order-independence property, the lanes, `CI.md`, the visible arms and the two e2e logs match
  the archive, §46.1 and §46.5. Logging: 8 children.
- BD-080 (3 children): as BD-076: BD-080.01 and BD-080.02 logged their row checks only to a check log; each check now also emits a §56.0 JSON line; logging: 3 children
- BD-183 (11 children): unchanged except logging: the process-envelope pieces, G-SUB-08/PD-250/G-SUB-09 arms and the host-availability and deferral records carry the archive with their [U] defaults; BD-183.02, .07 and .10 now say what a failing run prints; logging: 11 children
- BD-550 (12 children): checked against the archive and §33.6 checks (9)-(10), §33.7 (ADR-093, G-DATA-93 arms
  (a)-(h), PD-446), §51.1 KILL-DATA-90; carried; BD-550.01 now states that `signed_by`, counsel-signed bases and
  signed expiries are attributed, review-attested records, never authenticated signatures (§47.3; §47.7 rule 4);
  BD-550.09's bare "None beyond the arms." gives its reason; Q-550-1-5 already raised in D1b; logging: 12 children
- BD-600 (13 children): BD-600.12's log design carried the parent ref (`bead` = `BD-600`); it now carries
  `BD-600.12` (DECOMPOSE_BRIEF log-field rule), with a superseding acceptance item. BD-600.08 gains a unit test for
  its non-deterministic-render failure row and one acceptance item. KILL-WEDGE-03's Superseded tombstone (BD-600.04)
  and §50.5's three rules (BD-600.06) carry the COVERAGE_CLOSURE rows; the eleven record kinds, eight compiler
  checks, evaluator metamorphic, render-parse identity, `--rendered` and the ten plants match the archive.
  Logging: 13 children.
  - Question: BD-600.12 acceptance item 1 still says "bead = BD-600"; default used: the appended item 5 (`bead` =
    `BD-600.12`) governs.
- BD-561 (8 children): checked against the archive and §34.7-§34.8, G-DATA-95, OPEN-OWN-06; carried; BD-561.07's
  bare "None beyond the arms." gives its reason; Q-561-1 and Q-561-2 already raised in D1b; logging: 8 children
- BD-606 (15 children): unchanged except logging: host classes, launcher, teardown, delegation probe, cgroup2 and macos-dev paths, PD-250/G-SUB-100/G-SUB-08/G-SUB-09 arms, the live stage and the disposition record carry the archive with their defaults; nine children now say what a failing run prints; logging: 15 children
- BD-055 (7 children): checked against the archive and §8.2, §30.6 (G-ID-02, KILL-ID-01, OPEN-ID-01, `rekey.v1`);
  carried; BD-055.05's bare "None beyond the arms." gives its reason; Q-055-1 already raised in D1b; logging: 7
  children
- BD-603 (10 children): BD-603.09's log design carried the parent ref; it now carries `BD-603.09`, with a superseding
  acceptance item. Unit tests are added for two untested failure rows: BD-603.04 a receipt inside the Git root, and
  BD-603.06 the dry run (exit 2) and the moved tree (exit 1), with one acceptance item each. Three bare property
  headings get their reasons (.01, .02, .06). The writer rule, pins, hermetic boundary, receipt fields, the digest
  property, the compare-and-swap refusals and the plants match the archive, §47.6 and ADR-103. Logging: 10 children.
  - Question: BD-603.09 acceptance item 1 still says "bead = BD-603"; default used: the appended item 5 (`bead` =
    `BD-603.09`) governs.
- BD-081 (18 children): unchanged except logging: session state machines, control socket, caps, lab replay, cancel, attested spawn, faults, G-WK-05/CG4-03/-04/G-SUB-09/G-WK-100/G-SUB-106 arms, the live stage and the branch record carry the archive; fifteen children now say what a failing run prints; logging: 18 children
- BD-082 (11 children): unchanged except logging: the fail-closed refusal, gate-state writer, G-WK-01 component arms, G-WK-07 benchmark, KILL-WK-01 arm and the two records carry the archive; `crate:xtask` on BD-082.01–.03 stays (D1b proposal to label the container); ten children now say what a failing run prints; logging: 11 children
- BD-056 (6 children): checked against the archive and §32.2, §32.5, §11.1 (INV-DATA-05, NL-03, OPEN-OWN-03);
  carried; coverage row §32.2 confirmed in BD-056.03 (census recounted at the pinned rev, differences listed);
  BD-056.02's bare "None beyond the arms." headings give their reason; P-056-1 and Q-056-1 already raised in D1b;
  logging: 6 children
- BD-028 (5 children): unchanged except logging and wording (three bare "None." property headings get §56.0 rule
  2's reason): the row, the empty crate with its safety attributes, `CONTRACT.md`, the seven row checks and the
  close-out match the archive and the §56.0 row rule; the failure rows are the row checks themselves. Logging: 5
  children.
- BD-057 (3 children): checked against the archive and §56.0 rule 2 (a)-(e), §44.2; carried (all ten owned gates
  listed, as D1b noted); no change beyond famwrite's field-set bullet; logging: 3 children
- BD-083 (3 children): as BD-076: BD-083.01 and BD-083.02 logged their row checks only to a check log; each check now also emits a §56.0 JSON line; logging: 3 children
- BD-084 (12 children): unchanged except logging: commit order, segments, publish, recovery, storage qualification, the write/recovery gate, permits with G-SUB-09, import, the commit benchmark and the `J0-network` stage carry the archive (no in-memory fakes); seven children now say what a failing run prints; logging: 12 children
- BD-058 (8 children): checked against the archive and §48.2, §48.10 (CGR-06, PD-57), §48.15, CG1-02 (PD-04);
  carried; coverage row RISK-18 confirmed in BD-058.04 (an ignored, deleted or fixed planted arm turns its row
  `ungated` with no manual step); bare "None beyond the arms." Unit headings in .06 and .07 give their reason;
  Q-058-1 and Q-058-2 already raised in D1b; logging: 8 children
- BD-029 (10 children): BD-029.09's log design carried the parent ref; it now carries `BD-029.09`, with a superseding
  acceptance item. BD-029.03's replay property states its sample size (64 seeds from a recorded master seed; [U]).
  Three bare property headings get their reasons (.02, .07, .09). RISK-22 and OPEN-VV-09 (COVERAGE_CLOSURE) are
  carried in BD-029.08's 12-oracle limit; the types, sole constructor, `meet` properties, regions, `RuntimeProfile`
  refusals (`FCHEM-SUB-RUNTIME-PROFILE`) and PD-34 match the archive and §42. Logging: 10 children.
  - Question: BD-029.09 acceptance item 1 still says "bead = BD-029"; default used: the appended item (`bead` =
    `BD-029.09`) governs.
- BD-675 (10 children): unchanged except logging: checkpoint, recovery copy, restore, continuation, refusals, projection, the G-SUB-104 restore arm, the live stage and the activation-fence record carry the archive; eight children now say what a failing run prints; logging: 10 children
- BD-085 (3 children): as BD-076: BD-085.01 and BD-085.02 logged their row checks only to a check log; each check now also emits a §56.0 JSON line; logging: 3 children
- BD-059 (11 children): checked against the archive and §49.1-§49.5, §48.10, §48.12 (rules 1-16, CGR-01, CGR-02,
  PD-52, PD-53, PD-253, PD-450); carried; coverage rows confirmed: INV-CLM-08 in BD-059.05 (grep arm), OPEN-VV-06 in
  BD-059.07 (≥ 25 % hold-out per family), §49.5 in BD-059.03 (notes-number and proxy-row checks); bare "None beyond
  the arms." Unit headings in .09 and .10 give their reason; Q-059-1-5 already raised in D1b; logging: 11 children
- BD-602 (9 children): BD-602.08's log design carried the parent ref; it now carries `BD-602.08`, with a superseding
  acceptance item. BD-602.04 gains a unit test for the failed-join half of its failure row and one acceptance item.
  Two bare property headings get their reasons (.06, .08). The eleven currencies, one allocator, the interval-union
  and sum properties against a clock-tick oracle, the E15 rules, two-ledger admission, `FCHEM-SUB-CAMPAIGN-UNAPPROVED`
  and the G-SUB-101/-102 arms match the archive, §46.7 and §46.8. Logging: 9 children.
  - Question: BD-602.08 acceptance item 1 still says "bead = BD-602"; default used: the appended item (`bead` =
    `BD-602.08`) governs.
- BD-086 (11 children): unchanged except logging: COVERAGE_CLOSURE OPEN-VV-07 confirmed carried by BD-086.07 (fixtures `InspiredBy` only) and §22.2 by BD-086.06 (the four record types, one shared `ExtractionRuleId`, PO-GYM-05); nine children now say what a failing run prints; logging: 11 children
- BD-450 (11 children): checked against the archive and §6 (INV-CLM-06, -70, -71), §7.6, ADR-070, GR-0-GR-8, IR-1-IR-4,
  G-CLM-03, G-CLM-70, CGX-06 PD-49; carried; coverage rows confirmed: ADR-070 in BD-450.01, FCHEM-CLM-NO-MONOTONE-MAP
  in BD-450.06 (with the planted non-monotone map); BD-450.10's JSON-lines `bead` is now its own ref `BD-450.10`, not
  the parent's, with a superseding acceptance item; bare "None beyond the arms." Unit headings in .08 and .09 give
  their reason; P-450-1 and Q-450-1-3 already raised in D1b; logging: 11 children
  - Question: BD-450.10's acceptance item 1 names `bead = BD-450` (the parent's ref) and cannot be edited; default used:
    the appended superseding item governs (`bead` = `BD-450.10`, §56.0 log rule), every other part of item 1 stands.
- BD-030 (10 children): BD-030.09's log design carried the parent ref; it now carries `BD-030.09`, with a superseding
  acceptance item. Four bare property headings get their reasons (.01, .05, .07, .09). Admission, `KernelBudget` at
  every `Checkpoint`, lineage charging with its split-invariance property, `ensure_thread_env`'s one in-place exec,
  the `[env]` check, the §42.2 reservations and G-SUB-08's in-process arms match the archive, §42 and §46.3; the
  process half stays BD-183's. Logging: 10 children.
  - Question: BD-030.09 acceptance item 1 still says "bead = BD-030"; default used: the appended item (`bead` =
    `BD-030.09`) governs.
- BD-031 (5 children): unchanged except logging and wording (three bare "None." property headings get §56.0 rule
  2's reason): the L0 row, the empty crate, `CONTRACT.md` with the `J0-network` stoichiometry step, the five
  ancestor checks and the close-out match the archive and the §56.0 row rule. Logging: 5 children.
- BD-087 (11 children): BD-087.02 now has a unit test for the `FCHEM-PROT-KERNEL-CLOSED` refusal its first acceptance item names (acceptance item added); `crate:xtask` on BD-087.08 stays; eight children now say what a failing run prints; logging: 11 children
- BD-060 (8 children): checked against the archive and §48.10 (CGR-05, CGR-07, CGR-08; PD-56, PD-58, PD-59, PD-451,
  PD-452), §48.13, KILL-VV-05; carried; coverage rows confirmed: RISK-19 in BD-060.01 (beside CGR-05, named again in
  .03), G-VV-CGR-07 in BD-060.03 and .06; bare "None beyond the arms." Unit headings in .05-.07 give their reason;
  Q-060-1-3 already raised in D1b; logging: 8 children
- BD-032 (9 children): BD-032.08's log design carried the parent ref; it now carries `BD-032.08`, with a superseding
  acceptance item. Four bare property headings get their reasons (.01, .02, .06, .08). The pinned pack with its
  OPEN-DATA-13 tier, `FCHEM-ID-UNKNOWN-ELEMENT`, the enclosure property, the §30.1 codec round trip, `Id<K>`
  (INV-ID-09) and the CG3-04 arms match the archive. Logging: 9 children.
  - Question: BD-032.08 acceptance item 1 still says "bead = BD-032"; default used: the appended item (`bead` =
    `BD-032.08`) governs.
- BD-061 (7 children): checked against the archive and §48.11 (CGO-01-04; PD-60-PD-63), INV-VV-03, OPEN-VV-11, FD-15;
  carried; coverage rows confirmed in BD-061.03: §47.4 (offline Oracles only, TraPPE dev-only, CGO-04) and RISK-20
  (an agreement without a convention vector turns no row green); BD-061.06's bare "None beyond the arms." gives its
  reason; Q-061-1 and Q-061-2 already raised in D1b; logging: 7 children
- BD-088 (13 children): BD-088.04 now tests the `FCHEM-WK-NOT-ADMITTED` fail-closed path it states (acceptance item added); `crate:fchem-vv` on the worker-backed children stays; eleven children now say what a failing run prints; logging: 13 children
- BD-033 (5 children): unchanged except logging and wording (three bare "None." property headings get §56.0 rule
  2's reason): the L1 row with its one edge, the empty crate, `CONTRACT.md`, the ancestor checks and the close-out
  (arithmetic rule, OPEN-SUB-06) match the archive and the §56.0 row rule. Logging: 5 children.
- BD-604 (8 children): checked against the archive and §45.5 (the five properties, rules 1-5), ADR-107, G-VV-103,
  CG5-01 map, PD-483; carried; BD-604.07's JSON-lines `bead` is now its own ref `BD-604.07`, not the parent's, with
  a superseding acceptance item; BD-604.06's bare "None beyond the arms." gives its reason; Q-604-1-3 already raised
  in D1b; logging: 8 children
  - Question: BD-604.07's acceptance item 1 names `bead = BD-604` (the parent's ref) and cannot be edited; default
    used: the appended superseding item governs (`bead` = `BD-604.07`, §56.0 log rule), every other part stands.
- BD-089 (12 children): unchanged except logging: COVERAGE_CLOSURE FCHEM-PROT-CELLGAS confirmed carried by BD-089.03 (planted and honest tests, open-cell retired lane); the canonical `FCHEM-PROT-RATE-EXTRAPOLATION` is emitted with the plan's alias noted; eleven children now say what a failing run prints; logging: 12 children
- BD-034 (9 children): BD-034.08's log design carried the parent ref; it now carries `BD-034.08`, with a superseding
  acceptance item. BD-034.01 gains a unit test for its ambiguous-`[` failure row (the [U] disambiguation default);
  BD-034.05's fuzz and round-trip properties state a sample size from a logged seed ([U] default); one acceptance
  item each. Three bare property headings get their reasons (.04, .07, .08). The grammar, the typed refusals
  (`FCHEM-ID-FORMULA-SYNTAX`, `-UNKNOWN-ELEMENT`, `FCHEM-NUM-OVERFLOW`, `FCHEM-ID-COMPOSITION-UNCLOSED`), PD-13 and
  CG3-01 match the archive and §13.2. Logging: 9 children.
  - Question: BD-034.08 acceptance item 1 still says "bead = BD-034"; default used: the appended item (`bead` =
    `BD-034.08`) governs.
- BD-090 (3 children): as BD-076: BD-090.01 and BD-090.02 logged their row checks only to a check log; each check now also emits a §56.0 JSON line; logging: 3 children
- BD-062 (8 children): checked against the archive and §48.8 (CG5-01-03; PD-39, PD-40, PD-41), §45.4, §21.4,
  OPEN-SUB-102; carried; coverage rows confirmed: G-VV-CG5-02 in BD-062.06 (registry in .03, cross-ISA arm deferred),
  G-VV-CG5-03 in BD-062.07 (lint in .04); bare "None beyond the arms." Unit headings in .05-.07 give their reason;
  Q-062-1-3 already raised in D1b; logging: 8 children
- BD-037 (5 children): unchanged except logging and wording (three bare "None." property headings get §56.0 rule
  2's reason): the L1 row with its one `fchem-molgraph` edge (ADR-016.1), the empty crate, `CONTRACT.md`, the
  ancestor checks and the close-out (D-009, the §44.5 slice rule) match the archive. Logging: 5 children.
- BD-091 (14 children): unchanged except logging: COVERAGE_CLOSURE OPEN-GYM-04 confirmed carried by BD-091.02 (physical observables only) and §32.3 by BD-091.09 (class pool, no-prediction for empty classes); twelve children now say what a failing run prints; logging: 14 children
- BD-063 (9 children): checked against the archive and §48.14 (the 29 M0 gates), §50.0, G-VV-100, D-013, KILL-VV-01;
  carried; no change beyond famwrite's field-set bullet; Q-063-1 and Q-063-2 already raised in D1b; logging: 9
  children
- BD-038 (10 children): BD-038.09's log design carried the parent ref; it now carries `BD-038.09`, with a superseding
  acceptance item. BD-038.02 gains unit tests for its moments-only failure row (INV-ID-91), and BD-038.05's no-panic
  property states a sample size from a logged seed ([U] default); one acceptance item each. Five bare property
  headings get their reasons (.01, .02, .04, .07, .09). PD-14 by type, PD-21 with `FCHEM-IO-MWD-INVALID`,
  `PolymerSpecId`, output-only network records, `FCHEM-IO-BIGSMILES-DESC` and the D-009 suite match the archive and
  §13. Logging: 10 children.
  - Question: BD-038.09 acceptance item 1 still says "bead = BD-038"; default used: the appended item (`bead` =
    `BD-038.09`) governs.
- BD-064 (9 children): checked against the archive and §37.1-§37.3 (the three journey rules, INV-WEDGE-02), §44.4
  (ADR-118), RULE 1.1; carried (the rules in BD-064.01, .04 and .05); BD-064.08's JSON-lines `bead` is now its own ref
  `BD-064.08`, not the parent's, with a superseding acceptance item; BD-064.07's bare "None beyond the arms." gives
  its reason; P-064-1 and Q-064-1-6 already raised in D1b; logging: 9 children
  - Question: BD-064.08's acceptance item 1 names `bead = BD-064` (the parent's ref) and cannot be edited; default
    used: the appended superseding item governs (`bead` = `BD-064.08`, §56.0 log rule), every other part stands.
- BD-092 (3 children): as BD-076: BD-092.01 and BD-092.02 logged their row checks only to a check log; each check now also emits a §56.0 JSON line; logging: 3 children
- BD-093 (11 children): BD-093.04 over-budget unit test now names `FCHEM-GYM-EXCEEDS-MACHINE-LAW` (its D1b default); nine children now say what a failing run prints; logging: 11 children
- BD-065 (7 children): checked against the archive and §31.7, §37.1, §37.3, §49.4 (J-B-01 stages 1-2, exact r via
  K-VER, `EveryMerge`); carried; BD-065.06's JSON-lines `bead` is now its own ref `BD-065.06`, not the parent's, with
  a superseding acceptance item; BD-065.05's bare "None beyond the arms." gives its reason; P-065-1 already raised in
  D1b; logging: 7 children
  - Question: BD-065.06's acceptance item 1 names `bead = BD-065` (the parent's ref) and cannot be edited; default
    used: the appended superseding item governs (`bead` = `BD-065.06`, §56.0 log rule), every other part stands.
- BD-113 (5 children): bare None property headings in BD-113.03–.05 now give their reason (row bead, no logic); BD-113.01–.03 now say what a failing run prints; logging: 5 children
- BD-115 (5 children): bare None property headings in BD-115.03–.05 now give their reason (row bead, no logic); BD-115.01–.03 now say what a failing run prints; logging: 5 children
- BD-066 (8 children): checked against the archive and §23.3, §37.1, §39.11 (MR47, `FCHEM-DUR-SERVICE-LIFE`, the
  `Actions` plan, DUR0 `Absent`); carried; BD-066.07's JSON-lines `bead` is now its own ref `BD-066.07`, not the
  parent's, with a superseding acceptance item; bare "None beyond …" Unit headings in .05 and .06 give their reason;
  Q-066-1-7 already raised in D1b; logging: 8 children
  - Question: BD-066.07's acceptance item 1 names `bead = BD-066` (the parent's ref) and cannot be edited; default
    used: the appended superseding item governs (`bead` = `BD-066.07`, §56.0 log rule), every other part stands.
- BD-067 (9 children): checked against the archive and §38.8, §40.1, §37.1 (J-A-01 stages 2-4, `w_pcm` = 3/10 via
  K-VER, the `unstated` NoClaim rule, both profiles); carried; BD-067.08's JSON-lines `bead` is now its own ref
  `BD-067.08`, not the parent's, with a superseding acceptance item; bare "None beyond …" Unit headings in .06 and .07
  give their reason; Q-067-1-5 already raised in D1b; logging: 9 children
  - Question: BD-067.08's acceptance item 1 names `bead = BD-067` (the parent's ref) and cannot be edited; default
    used: the appended superseding item governs (`bead` = `BD-067.08`, §56.0 log rule), every other part stands.

## Proposals

None new this round. Every change stays inside the plan: test, logging and wording fixes within each child's own
clause, coverage rows carried as content, and one new edge (BD-192.02 -> BD-006), which is in BD-192's ancestry
through BD-016 and so is allowed (DECOMPOSE_BRIEF, "What a child may depend on"). The D1b proposals these families
already carry (for example P-071-1 and P-071-2, and the `crate:xtask` container label noted at BD-082) are unchanged
and not re-raised.

## Questions for the lead

1. Stale `bead` value in an acceptance item. Each of these children logged the parent's ref as `bead`; its body now
   logs its own ref (DECOMPOSE_BRIEF log-field rule), and an appended item supersedes the stale one, which cannot be
   edited. Default used: the appended item governs. The stale items are item 1, except in BD-192.03, where it is
   the quote of parent item 7, superseded by item 6.
   - Lane 1: BD-600.12, BD-603.09, BD-029.09, BD-602.08, BD-030.09, BD-032.08, BD-034.08, BD-038.09.
   - Lane 2: BD-041.11, BD-450.10, BD-604.07, BD-064.08, BD-065.06, BD-066.07, BD-067.08.
   - Lane 3: BD-068.10, BD-069.03, BD-192.03.
   - BD-601.13 logged the parent's ref too. It was fixed in the body, and no acceptance item names the old value.
2. BD-192, what counts as a "sibling shim" bead (§52.1 F4, §52.2 RISK-04). Default used: a bead whose delivered
   change adapts to, works around or patches a sibling project's API, lock or toolchain, listed with its basis; an
   unclassifiable bead counts as a shim.
3. BD-192, the RISK-04 window. F4 reads the signals over weeks 2-4, but no bead takes the week-3 and week-4 readings.
   Default used: BD-192 takes the week-2 reading and states the window; the later readings fall to BD-069's monthly
   re-checks.

## Checks (run after all three lanes finished)

- `import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `VERIFY OK: br equals the plan (ids, titles,
  blocks edges); no cycles; ...`. 3052 issues (child 2276, fw 49, fwchild 428, plan 258, wp 41); 689 edges in both
  the plan and br. No "must be an epic" lines.
- `import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: 258 beads, 258 pass, 0 still skeletons, 0 with
  problems; hierarchy: 2704 children, 0 with problems.
- `br dep cycles --json`: `"count":0`.
- `import_beads.py contain COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md BD-NNN --check` on all 106 families:
  "0 pass; 0 refused" for each. `do_contain` skips a parent that is already a container, so this check refuses
  nothing but also compares nothing here.
- The real drop-nothing check: `contain_missing`, the same token test `contain` uses, run on each family's archived
  body and acceptance list (`planning/beads/archive/BD-NNN.md`) against its current children. 106 of 106 families
  drop nothing. The test is not vacuous: with no children, BD-018 alone shows 76 missing tokens.

PASS BEADS R3 cc_p2 DONE
