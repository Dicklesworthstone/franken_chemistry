# Round 4 (polishing the granular set): cc_p5

Partition: `planning/beads/partitions/R4_cc_p5.txt`, 106 families, 805 children (BD-001 to BD-115 with BD-181,
BD-183, BD-192, BD-450, BD-550 to BD-553, BD-561, BD-600 to BD-606 and BD-675), decomposed by cc_e1 (round D1b) and
polished by cc_p2 (round 3, `ROUND_3_cc_p2.md`). Brief: `DECOMPOSE_BRIEF.md`, "Polishing the granular set", read for
R4. Lanes: 1 (BD-001 to BD-038, then BD-068 last) by cc_p5, 2 (BD-040 to BD-072 without BD-068) and 3 (BD-073 to
BD-115) by two subagents; lines are appended as each family finishes, so lanes interleave.

The plan changed after round 3: the R2 Phase C fix (cod_f1, H1) rewrote §47.3's signing rule from a universal
reading ("wherever this plan calls a record signed ... a recorded attribution, never an authenticated signature") to
suite-produced records under OPEN-OWN-100's cooperative default, with external evidence under §7.2 A3 and §27.3 and
owner-channel signatures under §47.7. Children that restated the old reading are aligned to it below.

## Families

- BD-040 (5 children): unchanged: row, schedule edges, LOC 4–8k, gate rows (CG0-03, CG0-04, CG3-01, CG3-07, CG3-11, G-DATA-15, G-DATA-90, G-ID-40) and the first-receipt rule match §44.2 row 6, §50.1 and §56.2
- BD-073 (6 children): BD-073.04 (record check) gains the per-hit licence-tier item (an unmapped licence tiered
  T-QUARANTINE, §33.2) and two scratch-copy controls, report removed and unmapped licence not quarantined, so every
  check item has a live negative control; its failure table, Done when and failing-run print follow (one acceptance
  item). .01-.03, .05, .06 checked against §34.1, §34.2, §50.1 G-DATA-17, OPEN-DATA-11/-12 and KILL-DATA-04: carried.
- BD-001 (3 children): BD-001.03's e2e section now says its rerun logs JSON lines like BD-001.01 and .02
  (`journey` null, the check in `stage`), with the full §56.0 field set (`bead` = `BD-001.03`); round 3 had skipped it
  because the section named no JSON lines. Otherwise checked against §53.2, §54.13 and the RISK-09 and §40.4 rows
  round 3 carried: right.
- BD-003 (9 children): unchanged: the nine children carry the archive, §47.6, §44.1, §46.1 (bootstrap exception,
  G-SUB-100 build arm) and the §56.1 controls with the 689-edge correction; round 3's §55.2 drift test stands. The
  scan's `bead` hit in BD-003.09 is the prose "this bead: BD-004", not a log value.
- BD-005 (4 children): unchanged: harness, lock discipline (AR05), the §41.7 compile-half arms both ways, the
  KILL-SUB-01/FD-20/`runtime-smoke` outcomes, the rerun policy, the BD-020 citation (D1b-E1-P01) and round 3's
  OPEN-VV-05 outcome are all carried and tested.
- BD-006 (6 children): BD-006.01's unit tests now assert both step-5 modes on the same fixtures (zero asupersync
  passes `at-most-one` and fails `exactly-one`; one approved id passes both; two ids fail both), which the design
  named but no test exercised; one acceptance item. The registry row, the three arms and the hand-offs stand.
- BD-007 (4 children): unchanged: the `a-star-check/` workspace, its once-generated lock with the planted lock arm,
  the per-crate closure classification with its planted forbidden closures, the FD-row decisions with OPEN-SUB-03 and
  the §41.6 hand-offs are carried and tested both ways.
- BD-041 (12 children): BD-041.02 unit tests now name `FCHEM-ID-COMPOSITION-UNCLOSED` for the negative-amount and
  Σ ≠ 1 refusals and test the mass-balance refusal (never normalized away); BD-041.04 gains unit tests for
  functionality from the distribution artefact only (PD-64), the volume `MixRatio` density rule and the COOH
  convention flag (default off), rules its design listed but no test exercised; BD-041.06's slot-permutation property
  runs over CG3-01's 1,000 permutations and states case counts ([U] default for the rest); one acceptance item each
- BD-042 (5 children): unchanged: row, three edges, LOC 2–4k, the 32-byte rule and the gate rows (G-ID-05, CG3-02, CGX-04, G-ID-90, G-ID-70, G-WEDGE-00 row 3) match §44.2 row 7, §30.7 and §50.1
- BD-008 (5 children): unchanged: the probe layout (own `[workspace]`, salt class name, canonical §43.1 patch keys,
  the working-directory rule), the §41.7/§46.1 admission arms both ways with the unbuilt form, the fs-material then
  fs-bo resolve and check with the no-salt control, the probe singleton arm and the G-WK-00/KILL-WK-03 record forms
  are carried and tested.
- BD-009 (6 children): BD-009.02 step 3 now also declares the drift run's timestep and start point (initial lattice
  and velocity seed), marked chosen [U], and BD-009.03's energy-drift check runs from them and logs both, so the
  drift bound is tied to a stated step and the result is reproducible; one acceptance item each. The reproduction
  band, the aarch64-or-refusal branch and the OPEN-RUNG-05 rule stand.
- BD-010 (4 children): unchanged: closure recompute, source hashes and the twice-generated rustdoc digests each carry
  their planted and honest arm; the before/after lock and `.deps/` hashes and the no-tripwire rule (G-SUB-105 to
  BD-605) are in the close-out.
- BD-011 (4 children): unchanged: the UA-07 and UA-08 records carry Appendix F's fields, P1/M2, X-R1-1 (and the
  sorption-card fallback), OPEN-OWN-14 and OPEN-DUR-02 defaults, the ledger rows and the citation.
- BD-012 (8 children): unchanged: the 22 ids split 6/5/3/5/3 across the filing children with Appendix F's rows
  verbatim, the KILL-SUB-05 clocks, the §39.5 J-B rows (UA-20 and UA-50 "not filed by BD-012", [U] default) and the
  exact-set property in the close-out.
- BD-043 (8 children): BD-043.04 unit tests name the unknown-tag refusal (`FCHEM-ID-STATE-REQUIRED`, the step 4 [U]
  default) and test the INV-ID-08 lot rule its failure table lists; one acceptance item; the rest matches §30.1–§30.7
- BD-074 (6 children): BD-074.02 (CHECKS.md) adds the §47.5 rows live at M0 that its list missed: the
  `check-stack-lock` integrity arm and `xtask upstream-audit` (G-SUB-105, "audit weekly from M0 (BD-605)") and the
  M0 arms of G-SUB-08 (in-process, BD-030), G-SUB-100 (BD-003), G-SUB-101 and G-SUB-102 (BD-602), and names the non-M0
  rows (`xtask scorecards` BD-311, G-WK-05/-06, G-SUB-09, G-SUB-104, G-GYM-100). BD-074.03 (docs test) checks all
  five entry fields, with two incomplete-entry plants (no planted defect; no honest control) and a failing-run print.
  One acceptance item each. .01, .04 (App. J ADR-015..019), .05, .06: carried.
- BD-044 (3 children): unchanged: row, single edge, LOC 4–8k with the 1.5–3k month-2 slice, the ten headings and the gate rows (G-ID-01, -06, -90, -04, G-DATA-97) match §44.2 row 8 and §44.5
- BD-045 (8 children): BD-045.07 gains the planted fixture case for its failure row (ambient RH copied into the
  specimen-moisture field fails the fixture check, §8.6), with an acceptance item; the rest matches §8.6, §24.1, §30.1–§30.7
- BD-192 (4 children): BD-192.02 gains unit tests for its two untested failure rows (a conflict without an open
  date stays PENDING; the append-only check catches a rewritten hours-log row), one acceptance item. .01, .03, .04
  checked against §51.1 KILL-WEDGE-01, §37.5 row 5, §52.1 F4 and §52.2 RISK-04: carried; R3's RISK-04 questions stand.
- BD-013 (5 children): BD-013.01 step 5 and BD-013.04 step 1 restated the old §47.3 reading ("a recorded
  attribution, never an authenticated signature"); both now follow the current §47.3 (beads R2, Phase C): a map row
  and the counsel-signed `FactsOnly` basis are records FrankenChemistry produces, so under OPEN-OWN-100's cooperative
  default the attestation is an immutable content-addressed record with author, reviewer and rationale, refused
  without them (§30.8), integrity without authenticated identity (§47.7 rule 4), no signing keys held, and each keeps
  its specified signer (two distinct curators; counsel). The round-3 signature-rule test and acceptance item stand
  unchanged; no acceptance item stated the old reading. The register, survey and asks are carried.
- BD-014 (4 children): unchanged: the bounded two-engineer-day search, the six-field hits with tiers (CC-BY or
  T-FACTS counting), the dated report with "none", the counting rule and the D-003 branch input are carried.
- BD-015 (4 children): unchanged: same protocol, CC-BY-only counting, touch and absorption kept separate
  (OPEN-OWN-05), the shortfall and freeze-branch statements are carried.
- BD-181 (7 children): unchanged: sibling revisions with reasons, the rch xtask build with re-resolve, restore and
  re-hash, both planted controls both ways, the external absolute-path compile, `upstream.lock` and the OPEN-DATA-10
  ADR or default are carried and tested.
- BD-016 (7 children): BD-016.06 lists OPEN-SUB-01, OPEN-SUB-02 and OPEN-OWN-02 among the defaults but its Inputs
  named no source for them; it now names BD-004 (OPEN-SUB-01, the `.deps/` fallback), BD-008 (OPEN-SUB-02, the probe
  receipt's toolchain) and BD-001 (OPEN-OWN-02's binding default), with a new edge BD-016.06 -> BD-008 (the parent's
  direct dependency, so allowed) and the container's Decomposition row updated. The gate rows, rehearsal, manifest
  counts (5 gated, 4 released, 17 forms) and projection plants stand.
- BD-552 (11 children): BD-552.02 step 2 aligned to the rewritten §47.3: an `EquivalenceMapping` is a record the
  suite produces, so under OPEN-OWN-100's cooperative default its attestation is an immutable content-addressed
  `equivmap` record carrying author, reviewer and rationale, refused without them, integrity without authenticating an
  identity (§47.7 rule 4), no signing keys, its author and reviewer requirement kept (the "recorded attribution, never
  an authenticated signature" phrasing dropped); BD-552.08's "signed `OneToOne`" points at that meaning; tests kept
  - Proposal: §30.8 still carries the pre-H1 reading for `equivmap`; plan text "so under OPEN-OWN-100's cooperative
    default the attestation is a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling
    names an external custodian; beads R1, Phase C)" (§30.8 L6797) → "so under OPEN-OWN-100's cooperative default the
    attestation follows §47.3 for a record FrankenChemistry produces; beads R1, Phase C; beads R2, Phase C)"
- BD-046 (3 children): unchanged: row, edges, the ADR-003 charter and tombstone grep, the CLM error rows and the corrected gate table (CGX-06 arms, G-CLM-02/-03/-70) match §44.2 row 9, §29.6 and §50.1
- BD-601 (14 children): BD-601.04 (scheduler core) gains unit tests for the §54.16 optimizer rules no test
  exercised: an exact optimizer's unchanged objective never worsens; start-time monotonicity binds only under the
  explicitly selected stable-schedule policy (d may start later by default, the Done-when's "allow a noncritical bead
  to start later"); an above-size exact run is refused and labelled heuristic. One acceptance item. The other 13
  children checked against §54.16 (items 1-4, the resource-class table, Generation, Default inputs, the G-PORT-102
  list) and the §50.4 row: carried.
- BD-017 (8 children): unchanged: the std-only first member with its `--locked` alias, the once-generated main lock
  with its BLAKE3 idempotence, the §44.3 rows under their ADR names (with round 3's ADR-name check), the parser, the
  rules with KILL-PORT-02 and the extraction record, the five G-SUB-05 arms both ways and the OPEN-ID-06 and
  OPEN-VV-01 records are carried.
- BD-018 (7 children): unchanged: the layout and `INDEX.toml`, the `JourneySpec` schema (INV-WEDGE-02, -03, -06),
  `--check-schema` with its six rejections, both INV-WEDGE-01 lints, the four PD-455 arms and the §56.0 field names
  (checked against the §56.0 sample line) are carried.
- BD-019 (7 children): unchanged: the singleton port with parity, the `Cx`, package and source rules, the
  presence-only `check-runtime-identity` (at most one id before BD-029, exactly one after, as BD-006.01's two modes)
  and the nine plants both ways are carried.
- BD-553 (7 children): unchanged: the index scan, the entries with `Unavailable{reason}`, the five-case resolver that
  never reads HEAD, `bundle-check` with its digest property, the HEAD plant and the clean-clone job over the four
  G-DATA-94 cases (the 28-string census over 873 manifests, as §50.1 states) are carried.
- BD-021 (7 children): unchanged: the §44.2 rows and slices, `xtask loc` with timing never zero, the 80/100 %/ceiling
  rules with KILL-SUB-04 never blocking a correctness fix, the debt and amendment records with date monotonicity,
  `check-scope` and the four PD-252 arms are carried. "Signed" here is the LOC delta's sign, not a §47.3 signature.
- BD-047 (10 children): BD-047.06's planted boundary arm names its refusal (`FCHEM-CLM-RAW-COLOR`, for a caller-minted
  `Validated` and `Verified`), with an acceptance item; BD-047.10 carries the archive's direct-dependents list (BD-048,
  BD-050, BD-052, BD-450, BD-067, BD-502); the rest matches §6.3, §6.7, §6.9 and §38.8
- BD-022 (6 children): unchanged: the ten pinned `CONTRACT_SECTIONS` strings with their span check, the heading and
  INV-SUB-13 dependency-target rules, the CGR-07 80 % shrink rule, `check-layers` with the no-`layer` refusal, and
  the four arms both ways are carried.
- BD-023 (5 children): unchanged: the CGR-03 literal and handle rules, the CGR-04 no-promotion lint with M0's empty
  set passing, the rename property, and PD-54, the handle plant and PD-55 both ways are carried.
- BD-024 (5 children): unchanged: the L1-L5 schema under `registries/`, the level lint with the malformed-JSON
  refusal, the ADR-017 notation lint, and the level and notation plants both ways are carried.
- BD-025 (4 children): unchanged: the three ceilings with M0 `current` 0 and the planned path, both count rules,
  absent-enum counting, the ADR-cited ceiling change, the round-trip property and both INV-SUB-06 plants are carried.
- BD-026 (7 children): unchanged: the BLAKE3 licence registry with the rider, `license_file` and root-`LICENSE`
  resolution with its refusals, SPDX over the three closures with the monotone property, the §44.5 trusted boundary
  (no `systemd-run` or `prlimit` here), the clean-room and process-call lint, and the seven plants both ways are
  carried.
- BD-048 (7 children): BD-048.04 gains a unit test that the retired `FCHEM-RUNG-STATE-REQUIRED` resolves to the one
  `FCHEM-ID-STATE-REQUIRED` refusal (§29.6 alias row), with an acceptance item; the rest matches §6.3, §12.2, §12.7, §48.9
- BD-605 (8 children): unchanged: the integrity arm over normal-build inputs and `.deps/` clones, the shared-rev rule
  with active-probe drift, the read-only scratch-clone audit with its lock-identity property, the fail-closed
  classifier, `br create` against a scratch tracker, the four G-SUB-105 arms and the e2e audit are carried. (A sig
  scan hit on "assign" here is not a §47.3 signature.)
- BD-027 (8 children): unchanged: the aggregator with its order-independence property, the registry self-check, the
  three lanes under `timeout 3600` with `sbh` first, `CI.md` with the ISA matrix and no GitHub Actions, the visible
  arms and the green and failing-check logs are carried.
- BD-600 (13 children): unchanged: the eleven record kinds, rule 7's three fields (the nine dispositions as §54.0
  rule 7 lists them), the eight compiler checks with §50.5's rules, the evaluator metamorphic, deterministic render
  with render-parse identity, `--rendered`, the first-render report, the ten plants and the M0 exit form are
  carried. Round 3's BD-600.12 question stands.
- BD-603 (10 children): unchanged: the out-of-tree authority with strong promotion disabled until BD-608's test
  (consistent with the G-WEDGE-01 row as cod_f1 revised it: the OS arm only after OPEN-OWN-100 chooses strong
  separation), the export, hermetic boundary, writer receipt, digest property, DSR hosting with the receipt join,
  `xtask integrate`'s one-transaction swap and the thirteen G-SUB-103 arms are carried. Round 3's BD-603.09
  question stands.
- BD-028 (5 children): unchanged: the L0 row, the empty `--locked` crate with its safety attributes, the
  `CONTRACT.md` with "all journeys", the empty per-operation table and the seven owned gates, and the seven row
  checks are carried.
- BD-049 (3 children): BD-049.02's G-CLM-100 row now carries §50.1's live cell in full ("M1 (BD-608); the OS arm
  only after OPEN-OWN-100 chooses strong separation"); the rest matches §44.2 row 10, §7.1 and §29.6
- BD-029 (10 children): unchanged: the five types with `RULE_1_1`, the sole `enter`/`run_bounded` constructor,
  `lab::run` seed replay over 64 seeds, the §42.4 mapping with the `meet` properties, the four M0 region kinds, the
  versioned `RuntimeProfile` with its three `FCHEM-SUB-RUNTIME-PROFILE` refusals, the per-operation rows and the
  CG4-01 arms with the 12-oracle limit are carried. Round 3's BD-029.09 question stands.
- BD-602 (9 children): unchanged: the eleven currencies charged separately, the one allocator, the E15 rules with the
  clock-tick oracle and the 11 s / 14 s worked fixture, two-ledger admission with the failed-join test,
  `FCHEM-SUB-CAMPAIGN-UNAPPROVED` with the dry-run report, and the G-SUB-101/-102 arms are carried. Round 3's
  BD-602.08 question stands.
- BD-030 (10 children): unchanged: admission against the remaining envelope, `KernelBudget` at every `Checkpoint`,
  lineage charging with split invariance, `ensure_thread_env`'s one in-place exec beside `enter`'s refusal, the
  `[env]` check, the §42.2 reservations and G-SUB-08's in-process arms with CG4-05 are carried. The cod_f1 edit to
  the G-WEDGE-01 row names BD-030 only in unchanged text (G-SUB-08, both halves). Round 3's BD-030.09 question
  stands.
- BD-031 (5 children): unchanged: the L0 row, the empty `--locked` crate, `CONTRACT.md` with `J0-network`
  stoichiometry, the no-colour boundary and the four owned gates, and the five ancestor checks are carried.
- BD-032 (9 children): unchanged: the pinned CIAAW pack with its second-agent check, the loader with
  `FCHEM-ID-UNKNOWN-ELEMENT`, the fs-ivl enclosure property, the §30.1 codec round trip, `Id<K>` with no
  `From<[u8; 8]>` (81-byte checkpoint form), and the CG3-04, midpoint and PD-47 arms are carried. Round 3's
  BD-032.08 question stands.
- BD-050 (9 children): BD-050.09 carries the archive's direct-dependents list (BD-551, BD-063, BD-065, BD-066,
  BD-067, BD-094, BD-151, BD-500); the L2–L7 codes, ν_e anchor, L12 boundaries and A-1 staging match §7.1–§7.7
- BD-075 (10 children): checked against §37.5 G-WEDGE-00 and §54.2. BD-075.06 adds the two §54.2 acceptance items
  its citation list missed (the G-WK-00 receipt, BD-016; G-RUNG-01's bundle record, BD-063) and keeps the list's
  qualifiers (G-SUB-07 PD-252, G-DATA-06, G-ID-01, G-CLM-04 arms). BD-075.08 names the 29 live G-VV gates and the
  liveness PDs verbatim (PD-15 at M2, BD-153, not counted). BD-075.09's OPEN-OWN-13 (f) default regains "or an explicit
  expiring `ProvisionalGrant`" (OPEN-DATA-90). BD-075.05 states KILL-ID-01 as the plan does (fires if the re-key is
  not invertible) and KILL-SUB-03's per-host-class start. Acceptance: one item each on .06 and .08, one superseding on .05.
  - Question: BD-075.05 item 1 reads "KILL-ID-01 (re-key invertible)", which can be read as the kill condition;
    default used: the superseding item (fires if the re-key is not invertible, §54.2) governs.
- BD-076 (3 children): unchanged: row criteria (a)-(e), the Cx-free elements-plus-FD-01..03 closure (ADR-007), the
  verbatim budget rule, G-WK-04, CGX-07/PD-50, G-WK-100 and INV-WK-08 match §43.1, §43.4, §44.2 row 21 and §50.1
- BD-551 (7 children): BD-551.04 gains a unit test for its conditional rendering helper (every K-VER value printed
  with table version, predicate and input claims; no unconditioned rendering), with an acceptance item; BD-551.06's
  `crate` field named two crates in one value: each line now names the crate whose operation produced it
- BD-051 (3 children): unchanged: row, edges, LOC 5–10k with the 2–4k slice, the NL invariants, DATA error rows and the gate table match §44.2 row 11, §7.4 and §50.1
- BD-033 (5 children): unchanged: the L1 row with its one `fchem-elements` edge and the 2-4k budget row, the empty
  crate, `CONTRACT.md` with the four typed §29.6 refusals and the owned gates, the ancestor checks and the close-out
  are carried. (gap.py's 0.57 hit on the archive's "(c)" line is covered across BD-033.01, .02 and .04.)
- BD-034 (9 children): BD-034.01's unit test called `SO42-` "sulfate 2- per the grammar", but §13.2 writes the charge
  sign first (`charge := ("+" | "-") digits?`, read at the working-tree plan), so a count after a symbol or group is
  its count. The test now writes sulfate(2-) as `SO4-2` and asserts the grammar-literal parses: `SO42-` gives O 42
  with charge -1, `[Cu(NH3)4]2+` gives the group twice with charge +1, and `[Cu(NH3)4]+2` gives charge +2. One
  acceptance item was added. The refusals, canonical order, LCM balance with PD-13, the seeded fuzz and round-trip
  properties, CG3-01 and the e2e are carried. Round 3's BD-034.08 question stands.
  - Question: BD-034.01 acceptance item 1 (and the archive) list `SO42-` as the charged example and `[Cu(NH3)4]2+` as
    a grouped one, both read chemically; under §13.2 they parse as O 42 with charge -1 and as two groups with charge
    +1. Default used: the appended item 5 governs and pins the grammar-literal parses, and sulfate(2-) is `SO4-2`.
- BD-037 (5 children): unchanged: the L1 row with its one `fchem-molgraph` edge (ADR-016.1), the empty crate,
  `CONTRACT.md` with the no-claim and error-model text and the six gate rows, the ancestor checks and the close-out
  with D-009 and the §44.5 slice rule are carried.
- BD-038 (10 children): unchanged: PD-14 refused by type, CG0-12 with PD-21 and `FCHEM-IO-MWD-INVALID`, no
  distribution from moments (INV-ID-91), `PolymerSpecId`, output-only network records, the BigSMILES subset with its
  seeded no-panic property and grammar suite, the gate records and the polyol e2e are carried. Round 3's BD-038.09
  question stands.
- BD-077 (12 children): BD-077.07's acceptance list lacked the converse its design tests (a one-bit scientific
  change alters the digest; the receipt-field list exhaustive against the type): one item added. BD-077.06 declares
  the round-trip case count and fuzz time box before the run, logged with the seed ([U] fail-closed default; a short
  or reseeded run is not evidence), one item. Frames, codes (§29.6 WK row), limits, `RunOutcome` (§22.3), PD-50 and
  the G-WK-04/G-WK-100 codec arms match §43.2, §43.6 and the archive.
- BD-052 (12 children): BD-052.02's "sign" aligned to the rewritten §47.3: a licence-map row is a record the suite
  produces, so under OPEN-OWN-100's cooperative default its attestation is an immutable content-addressed record with
  author, reviewer and rationale, refused without them, integrity without identity (§47.7 rule 4), no signing keys, the
  two-distinct-curator requirement kept (§33.3); the row schema default gains `rationale`, and a unit test and failure
  row cover a same-curator or rationale-less row; one acceptance item
- BD-078 (8 children): unchanged: the gated opening record, workspace and salt, the two patches, G-SUB-02's two
  planted manifests, INV-WK-09, G-WK-04's both-workspace arm and the locked check match §43.1, §43.4 and the archive
- BD-053 (9 children): BD-053.05 gains one failing unit fixture per CG0-09 check its design lists but no test
  exercised (ds/dT = c_p/T, g = h − Ts, the range-boundary jump bound, K_c = k_f/k_r to 1e-12; §48.3), with an
  acceptance item; the NL checks, lineage walk and gate arms match §7.4, §32.8, §32.10
- BD-079 (16 children): BD-079.15 (the `J0-touch`/worker e2e) now names its per-verb `stage` values and the
  stale-seal case, logs the no-runner live process counterpart as `Unavailable` (never PASS or a miss), and has the
  `macos-dev` receipt state the cooperative in-process run (§37.3; §46.6); one acceptance item. The other 15 children's
  tests and failure rows checked one by one (verbs, INV-WK-05 seal arms, INV-WK-02 meet, the five law paths with GF-01
  and GF-03, CG1-01/CG1-03 with PD-04, attestation, fs-la receipt, G-WK-101 and PD-251): each row has its test.
- BD-054 (11 children): BD-054.05 gains a unit test for check (6)'s attribution arm (a derived CC-BY pack without the
  source's attribution fails), which its design and failure row listed but no test exercised; one acceptance item; the
  ten §33.6 checks, hooks, kills and G-DATA-06 arms match §33.1–§33.6 and §51.1
- BD-080 (3 children): unchanged: row 22 (L4, wire and runtime, FD-16, LOC 2-4k, M1, `J0-touch`), the verbatim budget
  rule and the owned-gate table (CG4-03, CG4-04, G-WK-05, G-WK-100, CGX-07, G-SUB-106 pipe arm, G-WK-03) match §44.2
- BD-183 (11 children): BD-183.10 now gives G-SUB-09's production delegation as §42.6 splits it (BD-606: parked-child
  regression and saturation legs before the first worker spawn; BD-607: ledger-finalizer, commit and terminal-intent
  handoff legs once BD-084's store and run intents exist) and records production arms on an unavailable host class
  `Unavailable` (§50.1); one acceptance item. Checked against the current G-WEDGE-01 row (L12990): its BD-183 clauses
  (G-SUB-08 halves, G-SUB-09 lab nightly, the no-runner host-availability record) are unchanged by cod_f1 and carried.
- BD-550 (12 children): BD-550.01's "sign" paragraph restated the old universal §47.3 reading ("none is an
  authenticated signature"); it now follows the rewritten §47.3 (beads R2, Phase C): an in-suite `RightsRecord` is a
  record FrankenChemistry produces, so under OPEN-OWN-100's cooperative default its attestation is an immutable
  content-addressed record with author, reviewer and rationale, refused without them (§30.8), integrity without
  authenticated identity (§47.7 rule 4), no signing keys held; the type keeps its signers (two distinct curators;
  two `ProvisionalGrant` reviewers; counsel). Constructors also refuse a same-curator or rationale-less record, with a
  unit test, a failure row and one acceptance item (no acceptance item stated the old reading). BD-550.07 gains a unit
  test for its "artefact without a record" failure row; one acceptance item. The other signing mentions (.03, .05,
  .08, .09) are plan wording for counsel and curator sign-offs and stand.
  - Question: §33.7's verbatim `RightsRecord` shape lists no rationale field, while §47.3 requires the attestation of
    a record FrankenChemistry produces to carry author, reviewer and rationale, refused without them (§30.8); does the
    shape gain a `rationale` field?; default used: yes, a non-blank `rationale` string beside `signed_by`, a record
    without it refused (BD-550.01 step 2)
- BD-606 (15 children): unchanged: checked against the current G-WEDGE-01 row (G-SUB-08 halves, G-SUB-09 production legs
  before the first worker spawn, G-SUB-100 per host class with PD-250) and §42.6; BD-606.12 already carries the
  saturation numbers, the CGR-05 deadline rule and the BD-607 split; every failure row has its test
- BD-561 (8 children): unchanged: the §34.8 fields, the three DOIs, Palle's V_e `IndirectUnderModel` with E′ and sol
  fraction `IndependentEndpoint`, Serrano's thesis root, the three requests, the OPEN-OWN-06 packet and G-DATA-95's
  two planted arms match §34.7, §34.8 and §50.1
- BD-081 (18 children): BD-081.04 gains unit tests for its control-timeout row (the epoch fenced under §42.5 and §42.8,
  the group kept reserved, redispatch refused until reconciled) and for an unauthenticated or earlier-epoch control
  connection being refused; one acceptance item. The other children's tests and failure rows and the KILL-WK-03 and
  No-runner forms match the plan row (L13882) and §43.6
- BD-055 (7 children): BD-055.01's OPEN-ID-01 refusal was a [U]; the plan registers it, so a query without
  `heating_rate` now refuses `FCHEM-ID-MISSING-AXIS` (§29.6; App. registry: "a query missing a declared axis"), named
  in the unit test and a failure row, one acceptance item. BD-055.03 gains a unit check that all five records target
  the legacy key and row 2 is not promoted to `tg_dma_storage_onset` (OPEN-ID-05); one acceptance item. The five rows
  and canonical axes match §8.5 and §30.6
- BD-056 (6 children): BD-056.04's transitive inputs had dropped the archive's "tiers, quarantine, … MVC manifests,
  `import-upstream`" for BD-052 (restored), and its failure row "`check-corpus-licenses` fails → no seal is written"
  had no test (unit test added; one acceptance item). Upstream lock, NL-03, the §32.2 census and §11.1 baseline, the
  §32.8 seal and the OPEN-OWN-03 record are carried
- BD-082 (11 children): BD-082.07 (G-WK-07 benchmark) now declares its repetition and warm-up counts and the overhead
  baseline (the same 10³ × 5 round through the handler in-process) before the run ([U] fail-closed default), and gains a
  unit test on the median and overhead arithmetic; one acceptance item. The fail-closed arms, state writer, G-WK-01
  component arms, KILL-WK-01 and the three branch forms match the plan row (L13883) and §43.4
- BD-057 (3 children): unchanged: the six normal and four FD dependencies, the 4–8k LOC row, the ten headings, the
  ten owned gates with their planted defects and the receipt exemption match §44.2 row 26 and §56.0 rule 2; "check
  signed by transcriber" (PD-62) is the planted defect's wording, not a §47.3 signature
- BD-058 (8 children): BD-058.05's failure row "fewer than three levels in agreement → not qualified, never a pass"
  had no test; a unit test (orders disagreeing beyond 0.2; too few levels) and one acceptance item added. PD-04's
  ladder (0.66, 1.22, 2.71, 2.00, 2.00; global 1.81), the 0.2 rule, the registry, tolerances and the CGR-06 harness
  match §48.1, §48.2, §48.4 and §48.10
- BD-183 (addendum, after BD-083): BD-183.08 and BD-183.10 named the G-SUB-09 ledger-writer arm's owner as "the ledger
  beads" [U]; the plan's BD-084 row names it ("the lab obligation-leak oracle passes (G-SUB-09's ledger-writer arm under
  lab virtual time)"), so both now say BD-084; one acceptance item on BD-183.10. BD-183 is now 2 children changed.
- BD-083 (3 children): unchanged: row 23 (L4, claim, specimen and runtime, FD-16 and FD-17 at M2, LOC 5-10k, M1, all
  journeys), the budget rule and the owned-gate table, including G-SUB-104's write/recovery (BD-084) and restore
  (BD-675, extended by BD-607 and BD-608) split, match §44.2 and §50.1
- BD-059 (11 children): BD-059.03 gains a unit test for its KILL-VV-01 row freeze (step 10, §49.5), which no test
  exercised; one acceptance item. BD-059.01's Done-when quote had dropped its provenance tag "(PD-253; R3X review,
  consistency corrections)"; restored. The §49.1 fields, the 13 seed rows, rules 1–16 and the CGR-01/-02 arms (PD-52,
  PD-53, PD-253, PD-450's five arms) match §48.10, §48.12 and §49.1–§49.5
- BD-084 (12 children): BD-084.10 (commit benchmark) now declares the number of timed commits beside the batch size
  before the run ([U] fail-closed default) and gains a unit test on the p50 arithmetic and the 5 ms boundary; one
  acceptance item. Checked against the current G-WEDGE-01 row ("G-SUB-104's M1 write/recovery arm (BD-084)") and the
  G-SUB-104 gate row: the family carries the write/recovery arm only and leaves restore to BD-675; no §47.3 signing text
- BD-450 (11 children): BD-450.04 gains a unit test for GR-0 (no grant, a typed refusal, for `NoUsefulBound`,
  out-of-domain and NoClaim inputs; §6.4), its failure row's only rule without a positive fixture; one acceptance
  item. GR-0…GR-8, IR-1…IR-4 (z = 2.2414, 2.29 K, 0.445), the G-CLM-70 and G-CLM-03 arms and the policy reader match
  §6.3, §6.4 and INV-CLM-70/-71. Round 3's BD-450.10 question stands
- BD-060 (8 children): unchanged: the PD-451 binomial values were recomputed exactly here (0.0052080443,
  0.3840378682, 0.81928, 0.7362, 0.0069, 0.9881; all agree), and PD-56, PD-452 (1e-15 against 1e-14; 1e-13 honest),
  PD-58, PD-59, the §48.13 semantics, scope and TARGET rules match §48.10 and §48.13
- BD-061 (7 children): BD-061.02 had dropped the archive's "external MD and thermochemistry codes (OpenMM, LAMMPS,
  GROMACS, Cantera, RDKit) enter only as committed fixtures (CGO-02)"; restored. BD-061.04's step-2 refusal "fewer
  than two independent sources" had no test; unit test and one acceptance item added. CGO-01…04 with PD-60…63, FD-15
  and OPEN-VV-11 match §41.4, §47.4 and §48.11; PD-62's "signed by the transcriber" is planted-defect wording
- BD-675 (10 children): BD-675.09 now quotes the current G-WEDGE-01 row ("restore arm (BD-675, extended by BD-607 and
  BD-608, or BD-675's recorded restore deferral under §29.7 ...) ... outside wedge acceptance"): its deferred-form
  record states it is a §29.7 restore deferral and BD-142 cites it as one, never as a restore `PASS`; a planted
  PASS-marked record fails the record check (new failure row); §54.3 added to its references; one acceptance item.
  .01-.08 match the §29.7 restoration arm (store-level kinds, continuation, withheld blob, stale checkpoint)
- BD-085 (3 children): unchanged: row 18 (L4, specimen, claim and wire, FD-02, LOC 8-15k, M1, `J0-touch`), the budget
  rule and the eleven-row owned-gate table match §44.2 and §50.1
- BD-604 (8 children): BD-604.02's rule 4 (mixed replay scopes compare only under §45.6's coupling design; refused
  until then, step 3) had no test; unit test and one acceptance item added. The five properties with their values
  and composition rules, rule 5 (`FCHEM-CLM-BOUND-UNPROVEN`), PD-483 and the G-VV-103 arms match §45.5 and ADR-107.
  Round 3's BD-604.07 question stands
- BD-086 (11 children): unchanged: the card schema, binding invariance (PD-442), the three virtual-run refusals,
  `StateEffect` with the G-GYM-530 fixture values, §22.2 record symmetry and every `protocol.check` refusal match the
  plan row (L13893), §23.1 and §24.3; coverage rows OPEN-VV-07 (BD-086.07) and §22.2 (BD-086.06) confirmed carried
- BD-087 (11 children): unchanged: the four kernels with injected providers, the ratchet 0 -> 4 under ceiling 7,
  `FCHEM-PROT-KERNEL-CLOSED`, the INV-PROT-01 properties, G-PROT-02's size and name arms and the `J0-touch` stage match
  the plan row (L13894) and §23.3; the stage-set refusal code stays [U] (no plan code exists)
- BD-062 (8 children): BD-062.03's failure rows (a golden differing across ISAs or modes; i128 overflow
  `FCHEM-NUM-OVERFLOW`, §45.2 and §45.4) had no test; a unit test (an overflow golden never frozen; a mismatch names
  the `DeterministicPerIsa` downgrade) and one acceptance item added. CG5-01…03 with PD-39, PD-40, PD-41, the
  single-ISA branch and the deferred cross-ISA arm (OPEN-SUB-102) match §45.4, §48.8 and §54.10
- BD-088 (13 children): unchanged: the cards with both §30.5 compression-set keys, G-GYM-01's worker-free and worker arms
  (9/11 unrounded, GF-02b to 0.1 K, GF-11's swapped point, GF-54 with PD-222 and PD-154), G-GYM-02, G-PROT-01's A-3
  and A-8 split, CG2-01 and the five branch forms match the plan row (L13895)
- BD-089 (12 children): unchanged: the card-boundary refusals, `-TTS-INVALID` with `first-order-in-window`,
  `-CELLGAS` (coverage row confirmed in BD-089.03), through-Tg, CGX-08/PD-51, CG3-05, CG3-10 in its EP-10 form with
  PD-181, the GF-02a e2e and both branch forms match the plan row (L13896)
- BD-063 (9 children): BD-063.01's Done-when says the checker "fails each planted record set" without naming them;
  its unit tests now plant them from its own failure rows (a record from another revision, a mismatched input digest,
  a passing planted arm, a `PENDING` read as `PASS`); one acceptance item. The 29 gates (11 + 5 + 13 across
  .02–.04), the 45 published rows (18/17/10), the G-RUNG-01 bundle and the wedge-1 freeze match §48.14 and §50.0
- BD-090 (3 children): unchanged: row 19 (L4, claim and protocol, FD-02, LOC 5-10k with 2-4k by month 6, M1, `J0-network`
  beside R∅), the budget rule and the owned-gate table match §44.2 and §50.2; sig.py's hit in BD-090.02 is "guessed-sign
  screens" (G-GYM-12's planted defect), not a §47.3 signature
- BD-091 (14 children): unchanged: `TaskId`, the requirement subset, the §25.3 operator table with GF-06, the finite grid
  with GF-09 (margins rechecked: 56/25, 6/25, 6/25; m(1/2) = -1/100), the joint-budget negative control, bounds-only
  thresholds, the two-table scorecard, NULL-0/1 and G-GYM-04 match the plan row (L13898); coverage rows OPEN-GYM-04
  (BD-091.02) and §32.3 (BD-091.09) confirmed carried
- BD-092 (3 children): unchanged: row 20 (L4, protocol, arena and wire, no FD, LOC 6-12k with 2-4k by month 6, M1,
  `J0-touch` and G-WK-03), the opcode ratchet row (ceiling 8, `current` 0 until BD-093) and the owned-gate table match
  §44.2, §26.2 and BD-025's row
- BD-093 (11 children): unchanged: the AST round trip, the eight-opcode set under ceiling 8, `StudyId` stability, the
  five dropped-Explicit fixtures, fs-qty unit refusals, `exposure.apply` refusing `FCHEM-PROT-NO-PHYSICS` [101] at
  lowering, the `worker.call` lowering and the dropped-`seeds` e2e match the plan row (L13900) and §26.2
- BD-064 (9 children): BD-064.01 step 3 read "As in the acceptance item above", so its outcome rules were not in the
  body; the archive's rules are restored (green if allowed or derived by a registered invalidation event, INV-WEDGE-03;
  `Absent` neither; `Failed` and a cancelled run red; outside the allowed set red), with a unit test for the
  invalidation-derived and red cases and one acceptance item. BD-064.07's stage code span lost a stray space. The
  target's six dependencies, `spec_hash`, ADR-118 reachability, INV-WEDGE-02 and the host rule match §37.1–§37.3 and
  §44.4. Round 3's BD-064.08 question stands
- BD-113 (5 children): unchanged: row 13 (L2, molgraph, polymer and claim, FD-02, LOC 4-8k, M1 after G-WEDGE-00, wedge-1A
  Tg coupon), the SeedPrior/Rank-after-G-RUNG-06 ceiling, the owned-gate table and the both-way row checks match §44.2,
  §54.11 and the §14.4 rung table
- BD-065 (7 children): unchanged: the six §39.11 stages with 3–6 `Absent` at M0, §31.5's exact forms (56 105,
  4 201.7, the 3.4-point water shift), K-VER colour, `FCHEM-NUM-OVERFLOW`, the metamorphic test and G-WEDGE-00 row 7
  match §31.5, §37.1–§37.5 and §39.11. Round 3's BD-065.06 question stands
- BD-115 (5 children): unchanged: row 14 (L2, polymer, formulation and claim, FD-01 and FD-02 with FD-18 from M2 only,
  LOC 6-12k with 3-5k by month 6, M1, `J0-network` network stage), the FD-18-at-M1 refusal and the owned-gate table
  match §44.2, §54.11 and ADR-016.3
- BD-066 (8 children): BD-066.03's failure row "a refusal without a `fix` → defect (INV-CLM-12)" had no test; a unit
  test (no `fix` or no `what` rejected at construction) and one acceptance item added. MR47 with
  `FCHEM-DUR-SERVICE-LIFE` [402], the variant (`FCHEM-DUR-BELOW-TESTED-T` also accepted), the six cited ids plus the
  three §39.8 adds, the `Actions` form and DUR0 `Absent` match §7.6, §23.3, §37.4, §39.8 and §39.11. Round 3's
  BD-066.07 question stands
- BD-067 (9 children): BD-067.04's overflow unit test now names `FCHEM-NUM-OVERFLOW` (its acceptance item already
  did). The two profiles, GF-02a (2 kJ/(kg·K), 200 kJ/kg over 26–30 °C), `w_pcm` = 3/10 via K-VER, 60 kJ/kg as a
  Prior, the real-anchor `NoClaim` on the FSRI pack's eight `unstated` rows and stages 5–11 `Absent` match §38.4,
  §38.8 and §40.1. Round 3's BD-067.08 question stands
- BD-069 (4 children): unchanged: the ≤ 60 s TARGET, the > 90 s KILL-WEDGE-01 fallback with ADR-012's amended
  response, the boundary tests (59/60/61/90/91 s), the max-over-edits median-of-5 default and `Unavailable` never
  `PASS` match §37.5 row 5, §51.1 and §54.0 rule 2. Round 3's BD-069.03 question stands
- BD-070 (4 children): unchanged: the OPEN-OWN-02 default (binding; cumulative charging; no chained campaigns,
  `FCHEM-SUB-CAMPAIGN-UNAPPROVED`), the three what-changes branches (8–74 runs, ≥ 234), the month-2 default-governs
  rule and the RULE 1.1-only `AGENTS.md` edit match §46.8, §53.0 and §53.2
- BD-071 (6 children): unchanged: OPEN-OWN-03, -07, -09 (rows 12/22/27/28 vs 11/18/23/24, KILL-PORT-02) and -13
  (c), (d), (e) with their defaults, deadlines and what-changes columns, the merges re-check and the licence-gate
  rule match §53.0, §53.2 and §54.13
- BD-072 (3 children): unchanged: OPEN-RUNG-17 (the off-graph `probes/w7-md-pilot/`, the timing half only until
  confirmed) and OPEN-WEDGE-08 (journey order; the OPEN-OWN-09 half kept with the owner) match §44.3, §44.4, §53.0
  and §53.1
- BD-068 (11 children): taken after `R2_PROPOSALS_FIX_cod_f1.md` ended with its PASS line. cod_f1's BD-068.07
  signing text and its superseding acceptance item 4 are carried as written; the working-tree plan diff does not
  touch BD-068's row. Item 4 requires an invalidation record to be refused without author, reviewer or rationale, and
  no test did that: BD-068.07 gains a unit test for each missing field and a failure row, with one acceptance item.
  Its closure property and BD-068.04's frozen-set property now state a sample size (at least 1 000 cases per run from
  a logged seed, [U] default), one acceptance item each. The freeze over `crates_exercised` with the two exemptions,
  the three G-SUB-06 arms, the census with KILL-PORT-02, `FCHEM-CLM-PROXY-TRANSFER` with KILL-WEDGE-14, the
  `w_pcm` revocation fixture, the PD-453 arms and the merge-block e2e are carried. BD-068.07's one 119-column line
  is in cod_f1's quoted replacement and is left as written. Round 3's BD-068.10 question stands.

## Proposals

1. BD-552 (§30.8 L6797; logged above by lane 2). §30.8 still carries the pre-H1 reading for `equivmap`. Plan text
   "so under OPEN-OWN-100's cooperative default the attestation is a recorded attribution, never an authenticated
   signature, until OPEN-OWN-100's ruling names an external custodian; beads R1, Phase C)" → "so under
   OPEN-OWN-100's cooperative default the attestation follows §47.3 for a record FrankenChemistry produces; beads R1,
   Phase C; beads R2, Phase C)". The old text occurs once (whitespace-normalised). BD-552.02 and .08 already follow
   §47.3 as rewritten.
2. BD-034 (§13.2 L2834). The grammar's charge rule has no worked example, and the archive and BD-034.01's first
   acceptance item read `SO42-` chemically. Append to the line `charge   := ("+" | "-") digits?` a comment aligned
   with the `count` line's: `// sign first: sulfate(2-) is SO4-2; SO42- reads as O 42 with charge -1`. This states
   what the grammar already says; no rule changes.

## Questions for the lead

1. BD-034: BD-034.01 acceptance item 1 (and the archive) give `SO42-` as the charged example and `[Cu(NH3)4]2+` as
   a grouped one, both read chemically; under §13.2 they parse as O 42 with charge -1 and as the group twice with
   charge +1. Default used: the appended item 5 governs and pins the grammar-literal parses; sulfate(2-) is `SO4-2`.
2. BD-550: §33.7's verbatim `RightsRecord` shape lists no rationale field, while §47.3 requires a produced record's
   attestation to carry author, reviewer and rationale, refused without them (§30.8). Default used: the shape gains a
   non-blank `rationale` string beside `signed_by`.
3. BD-075: BD-075.05 acceptance item 1 reads "KILL-ID-01 (re-key invertible)", which can be read as the kill
   condition. Default used: the superseding item (fires if the re-key is not invertible, §54.2) governs.
4. Round 3's questions that stand, 17 children: acceptance item 1 names the parent's ref as the JSON-lines `bead`.
   Default used: each appended superseding item (`bead` = the child's own ref) governs. BD-029.09, BD-030.09,
   BD-032.08, BD-034.08, BD-038.09, BD-041.11, BD-064.08, BD-065.06, BD-066.07, BD-067.08, BD-068.10, BD-069.03,
   BD-450.10, BD-600.12, BD-602.08, BD-603.09, BD-604.07.

## Checks (run after all three lanes finished and BD-068 was written)

- `import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `VERIFY OK: br equals the plan (ids, titles,
  blocks edges); no cycles; ...`. 3052 issues (child 2276, fw 49, fwchild 428, plan 258, wp 41); 689 edges in both
  the plan and br.
- `import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: 258 beads, 258 pass, 0 still skeletons, 0 with
  problems; hierarchy: 2704 children, 0 with problems.
- `br dep cycles --json`: `"count":0`.
- `import_beads.py contain COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md <all 106> --check`: "0 pass; 0 refused".
  It skips a parent that is already a container, so the drop-nothing check is the next line.
- `contain_missing` on each family's archived body and acceptance list against its current children: 106 of 106
  families drop nothing.
- §47.3 residue: no child in the partition carries "never an authenticated", "recorded attribution", "until
  OPEN-OWN-100's ruling names" or "every signed record". The restated glosses (BD-013.01, .04; BD-052.02; BD-550.01;
  BD-552.02, .08; BD-068.07) agree with §47.3 as rewritten. Outside the partition 11 children still carry the old
  phrases (BD-142.13, BD-166.04, .06, BD-400.11, BD-403.10, .12, BD-404.10, .12, BD-455.01, .04, FW-46.03); they
  belong to other partitions and were not touched.
- JSON-lines `bead`: no child body in the partition logs its parent's ref; each of the 17 acceptance items that still
  does has a superseding item (question 4).
- Concurrent writes: the beads D1 proposals pass edited 15 children in 12 families of this partition during the round
  (BD-003.03, .04, BD-005.04, BD-031.04, .05, BD-044.03, BD-046.03, BD-049.03, BD-051.03, BD-056.02, BD-081.18,
  BD-088.01, .06, BD-450.10, BD-605.01). No round-4 write landed on them afterwards (each write compares the body it
  read). Their lines above describe the bodies as read; the D1 text, including its lines over 118 columns, is left
  as written.
- Totals: 106 families logged, 44 changed and 62 unchanged; BD-183 has one addendum line. This round did not edit the
  plan; the working-tree plan diff is cod_f1's. No issue was closed, deleted or reopened, no edge was removed, and
  no file was deleted.

PASS BEADS R4 cc_p5 DONE
