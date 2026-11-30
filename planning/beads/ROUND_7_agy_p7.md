# Round 7 (polishing the granular set): agy_p7

Partition: `planning/beads/partitions/R7_agy_p7.txt`, 60 lane-1 families (554 children at intake) that Claude
(`cc_p10`) polished in round 6 (`planning/beads/ROUND_6_cc_p10.md`). `agy_p7` is the cross-model check (Gemini) on
those 60 families. Brief: `planning/beads/DECOMPOSE_BRIEF.md`, "Polishing the granular set", read for R7, and
`planning/beads/BEADS_BRIEF.md`, "Rounds 2 onward". Plan at HEAD: `dc86cd9` (repo HEAD `bc9d685`, PRP cycle 1
closed). Each family is checked first against its live `br` container, all its children, its archive
(`planning/beads/archive/BD-NNN.md`), and the live plan sections it cites, forming an independent judgment before
reading its round-6 line in `ROUND_6_cc_p10.md` (not reopening settled points unless live plan text says otherwise).
Each changed family's line is marked `wording only` or `substantive`.

Start-of-round state: `verify` OK (258 plan beads, 694 blocks edges, 3052 issues, 0 cycles); `lint` 258 of 258 pass,
0 skeletons, 2704 children, 0 with problems; `bead_coverage.py` 0 uncovered subsections, 0 uncovered Appendix K IDs;
archive drop-nothing check (`contain_missing` over each archive against live children) finds 0 missing tokens in all
60 families.

## Families

- BD-016 (7 children) [substantive]: checked live container, children, archive and §41.5, §43.4, §46.1, §49.1, §50.0,
  §50.1, §53.0–§53.2, §54.1, §54.10, §55.0, §56.0–§56.2, §56.7; R6 producing-child edits on .01/.02/.06 verified.
  BD-016.03 unconditionally required hashing `probes/r002-tierb/Cargo.lock`, contradicting §56.2 BD-008 ("If the probe
  never resolves, commit no lock and record that scope unavailable"); updated Design, Plan references and appended one
  superseding acceptance item covering probe unavailability on KILL-WK-03 and §46.1 build-path `Unavailable`. Wording
  fixes: BD-016.01 (§49.1 registry owner BD-059 `fchem-claims.json` beside BD-600 exit form, non-zero exit note, §54.1
  and BD-059 cites), BD-016.06 (BD-002 OPEN-OWN-01 ADR owner and cited beads in Plan references), BD-016.07 ("live
  affected bead's KILL-WK-03 form", not "gated bead's", ADR-015). .02, .04, .05 unchanged. 0 dropped tokens.
- BD-017 (8 children) [substantive]: checked live container, children, archive and §44.1–§44.5, §46.1, §46.5, §47.1,
  §47.5, §50.1 (G-SUB-05), §53.1–§53.2, §54.1, §56.0–§56.1, §56.3, App. J (ADR-001/-002/-006/-016/-118); R6 and R7
  `cod_p14` edits verified. Resolved descendant-wait deadlock between BD-017.01 and BD-017.02 (BD-017.01 now closes on
  committed crate, alias and static checks without prematurely creating `Cargo.lock`, with one superseding acceptance
  item; BD-017.02 runs `cargo test -p xtask --locked` and `cargo xtask` usage right after `cargo generate-lockfile`
  verifying unchanged `Cargo.lock` BLAKE3, one item). Added missing sibling edge `BD-017.04 -> BD-017.02` (and updated
  BD-017 Decomposition cell + BD-017.04 Inputs) so `cargo test -p xtask --locked` cannot run before intentional lock
  generation (AR05). Wording: BD-017.05 concrete `[U: default 64 permutations per fixture]` and `--locked`, BD-017.03
  missing Plan references, BD-017.08 `--locked` and `cargo xtask` usage check. .06, .07 unchanged. 0 dropped tokens.
- BD-018 (7 children) [substantive]: checked live container, children, archive and §7.2 (A10), §37.1–§37.4, §37.8,
  §47.5, §53.1, §56.0, §56.1, §56.3, App. K (PD-455); R6 StageOutcome/exhaustive-property/BD-553 edits verified.
  BD-018.06 fixes the §56.0 JSON-lines schema for the repo but lacked the beads-PRP `"policy"` contract (L13663–L13665:
  §7.2 A10 admission policy fingerprint `b3:...` or `null` when no admission decision is recorded, decision-function /
  design digests in `inputs`) and nullability of `crate` and `colour`; updated Design, Unit tests, Failure modes, Plan
  references (`§7.2 (A10)`, `BD-553`) and appended one superseding acceptance item. Wording: BD-018.02 lists `id`,
  `flagship`, `tasks` and adds `cargo test -p xtask --locked` to E2E. .01, .03–.05, .07 unchanged. 0 dropped tokens.
- BD-019 (7 children) [substantive]: checked live container, children, archive and §41.3, §41.5, §41.6 rule 4,
  §42.1–§42.2, §42.7, §44.1, §44.5, §47.1, §47.5, §50.1 (G-SUB-02/-04/-106), §56.0 rule 2, §56.3; R6 BD-006 port,
  16-subset exhaustive property and D1P-012 enforcement edits verified. BD-019.02: combined rustdoc JSON with std-only
  source/token scan over `src/**/*.rs` (fn bodies/private imports), added §42.2's four construction APIs
  (`RuntimeBuilder`, `block_on`, `#[asupersync::main]`, `LabRuntime`/`LabConfig`) and `fs_exec::Cx` outside
  `workers/fsim-worker/` (`INV-WK-01`) with unit tests and one item; BD-019.06 adds §50.1 G-SUB-04's `fchem-rung-network`
  `Cx` import plant and main-workspace `fs_exec::Cx` plant (11 plants total, one superseding item). BD-019.03: parses
  `@<workspace>` scoping (`fs-exec@main` in `main` only, §41.5), fails closed on missing/malformed `franken-stack.lock`,
  scopes INV-SUB-14 to normal+build deps (§47.1), one item. BD-019.04: replaces stale `[U]` `registries/` file with
  §44.5's `CONTRACT.md` `## Unsafe boundary` lookup, broadens `unsafe` token scan (`trait`/`impl`/`extern`/`#[unsafe]`),
  scopes shared-tree check to `path`+`git`, one superseding item. BD-019.05: adds unclaimed `main` workspace row to
  `registries/runtime-identity.toml` (FD-16 pin from BD-004) and §42.7 unapproved-version/source unit tests, one item.
  Wording: `--locked` on `cargo test` in .02–.05/.07 and `§56.0 rules 1 and 2` in .07. .01 unchanged. 0 dropped tokens.
- BD-553 (7 children) [substantive]: checked live container, children, archive and §0.6, §6.8, §32.5, §33.3, §33.7,
  §34.3, §41.7, §46.5, §47.5, §50.1 (G-DATA-94), §56.0, §56.2 (BD-004), §56.3, App. J (ADR-098); R5/R6 log-validator
  and isolation-check edits verified. BD-553.01: resolved index-scope contradiction with BD-553.02 by indexing the four
  named G-DATA-94 cases in a distinct `INDEX.toml` section alongside §1/Appendix I `E###`/`C###` items (one superseding
  item). BD-553.02, .03, .06: wired ancestor BD-004.01's digest-verified authorized `git bundle` (§41.7, §56.2 BD-004)
  for local-only FrankenSim commits `93cb0d8678` (Case 2) and `fc82b4ab2e` (Case 4) so isolated clean-clone runs
  reproduce without the author's home directory, plus explicit commit/tree/blob mismatch refusal in .03 (one item each
  on .03 and .06). Wording: .04 deterministic digest-stability clarification, .05 literal-HEAD + blob-mismatch clarity,
  .03/.07 `--locked` and isolation-check log in .07 Evidence. 0 dropped tokens.
- BD-022 (6 children) [substantive]: checked live container, children, archive and §0.2, §37.2 (INV-WEDGE-01),
  §44.1–§44.3, §44.5, §45.5, §47.5, §48.10 (CGR-06/-07/-08), §53.1 (OPEN-SUB-07), §56.0 rules 1–3, §56.3 (BD-022,
  BD-064, BD-604), App. K (INV-SUB-13, PD-58, PD-483); R6 BD-022.03 file-level CGR-07 shrink edit verified. BD-022.01:
  expanded template `## Determinism class` to all five §45.5 per-operation columns and vocabularies plus §56.0 rule
  2(c)'s empty-until-first-op / no-crate-level-class rule (one item). BD-022.02: added §56.0 rule 3 seeded
  Fisher-Yates shuffle generator (`[U: default 200 cases]`, seed in `inputs`, failing seed/permutation print) to
  section-reordering property and aligned checks/unit tests with BD-022.01's journey-step-served line (§56.0 rule 2(b))
  and non-empty `## No-claim boundaries` (one item). BD-022.04: added §44.2's full layer set `{L0..L6, UTIL, CI}`,
  accepting downward and same-layer acyclic edges (`L1->L1`, `L4->L4`), rejecting `L0..L6 -> UTIL/CI`, allowing `UTIL`
  (`fchem-vv`) only row-26 normal deps and `CI` (`xtask`) zero `fchem-*` deps, with unit tests and property reason (one
  item). Wording: BD-022.03 failure-log message updated for file-level preamble cuts. .05, .06 unchanged. 0 dropped
  tokens.
- BD-605 (8 children) [substantive]: checked live container, children, archive, BD-020.02 and §4.2 (NONGOAL-05), §7.4
  (NL-03), §32.4–§32.5, §33.7, §41.5–§41.6, §44.3 (ADR-016.8), §46.5, §47.2 item 5, §47.3 (KILL-DATA-90), §47.5, §50.0,
  §50.1 (G-SUB-02/-03/-105), §56.0 rules 1/3, §56.2 (BD-010), §56.3 (BD-605), App. J (ADR-109); R6 .01 canonical-TOML
  edit mostly verified. BD-605.01: restored §41.5's elided `upstream.lock` sibling-clone clause verbatim inside the
  quoted spec and integrity arm, and added concrete `[U: default 200 cases]` counts to both seeded properties (one
  item). BD-605.02: corrected probe-retirement source to expiry/archival records (G-WK-01/BD-082 and month-12 K2, not
  BD-016's G-WK-00 manifest) and scoped shared-rev per `[[foundation]]` row's declared `workspaces` so `adapters/mcp/`
  (`FD-28` `asupersync =0.6.2`, ADR-008) does not trip `FD-16` `[main, worker]` (unit tested, one item). BD-605.03:
  added §56.0 rule 3 seeded git-history generator (`[U: default 50 cases]`), restated BD-010's `cargo rustdoc --locked`
  through rch, and set `docs/delivery/upstream-audit/` output path (one item). BD-605.04: added scratch-clone git/blob
  diff to Inputs (needed for `numerical`/`licence`/`performance`), fixed stale `six` to seven unit tests, added
  property reason. BD-605.07: moved e2e audit log default out of out-of-git rights-restricted `evidence/`
  (KILL-DATA-90, §47.3) to `docs/delivery/upstream-audit/` (one item). Wording: .05 classes in step 1; .08
  `docs/delivery/` path. .06 unchanged. 0 dropped tokens.
- BD-600 (13 children) [substantive]: checked live container, children, archive and Part 0, §29.6, §37.5, §41.4,
  §44.1–§44.3, §46.6, §48, §50.0, §50.3–§50.5, §51.0–§51.1, §53, §54.0 rules 2/3/5/7, §54.9, §54.11, §54.16, §55.1,
  §56.0–§56.1, §56.3, §56.7 item 6, App. J (ADR-113/-117), App. K (PD-456); R6 .03/.04/.08/.12 edits verified (.12 R3
  settlement preserved). BD-600.01 & .04: extended `plan/spec/` schema, transcription and census to cover all §56.7
  item 6 repeated-register sources (operations, all 264 §50/§48 gates, §29.6 refusals/aliases, §41.4 FD ledger,
  §44/§54.11 crate rows, §46.6 host classes, §54 phase tables, §55.1 work packages) and closed §54.16 edge enum
  `{science, policy, resource}` (one superseding item on .01, one item on .04). BD-600.05: classified all 258 beads
  and 694 edges (§56.1) across `{science, policy, resource}` without removing edges, preserving §54.16 item 2
  classifications (one item). BD-600.03: restated §54.0 rule 7 `scientific_conclusion` conditions and beads-PRP
  fallback-as-policy rule for kills with unit test (one item). BD-600.06 & .08: resolved parallel sibling DAG
  contradiction by running against fixture specs (committed-spec runs stay in .10/.11/.13), noted BD-060 non-ancestor
  boundary on CGR-05 in .06, added `[U: default 200 generated specs]` in .08 (one item on .08). BD-600.07: added §54.0
  rule 2 §50-over-§54 unit test and §56.0 rule 3 seeded generator (`[U: default 200 cases]`) on evaluator metamorphic
  (one item). BD-600.11: added missing `NotApplicable -> CriterionMet` plant (12 plants across 9 planted rows) and
  aligned M0 gate_evidence with §50.0 registry form for `fchem-claims.json` (BD-059/BD-063, not M1 `docs/delivery/`;
  one superseding item). BD-600.13: added direct non-test LOC fallback when non-ancestor BD-021 is open (plus
  `--locked`). .02, .09, .10, .12 unchanged. 0 dropped tokens.
- BD-602 (9 children) [substantive]: checked live container, children, archive and §29.6 (`SUB` row), §42.2, §42.4,
  §44.2 row 24, §45.5, §46.6–§46.8, §48.2, §48.8 (CG5-01), §49.3 rule 2, §50.0, §50.1 (G-SUB-101/-102), §53.2
  (OPEN-OWN-02), §56.0, §56.3 (BD-602, BD-028), App. J (ADR-101/-102); R6 .06 §45.5 rewrite and .08 Inputs verified.
  BD-602.05: added beads-D1 `ResumableStudy` requirements (§46.8, §29.6 `SUB` row: declared restart-equivalence
  reference kind before first attempt and `FCHEM-SUB-CHECKPOINT-MISMATCH` on hash mismatch, with unit tests and failure
  row), fixed §56.0 log line to `policy = null` (OPEN-OWN-02 digest in `inputs`), and fixed R6's misquoted §29.6 cause
  to verbatim `"a chained campaign before OPEN-OWN-02 admits one"` (one item). BD-602.03: added `[U: default 500
  interval sets]` and explicit E15 overrun/retry/restart-gap unit tests (one item). BD-602.07: added §48.2
  `crates/fchem-runtime/CONTRACT.md` `## Conformance tests` entries for G-SUB-101/G-SUB-102 pre-ruling (never
  re-declaring BD-505's `GateKind`) with read-back check and aligned M0 `gate_evidence` to §50.0 registry form for
  `fchem-claims.json` (BD-059/BD-063, not M1 `docs/delivery/`; one item). Wording: .04 stale `three` -> four cases and
  property reason; .09 cite .07 conformance entries. .01, .02, .06, .08 unchanged. 0 dropped tokens.
- BD-041 (12 children) [substantive]: checked live container, children, archive and §13.4–§13.5, §29.6 (`ID`/`NUM`),
  §30.2, §31.1–§31.8, §44.2 row 6, §45.2, §45.4–§45.5, §46.4, §48.2, §48.3 (CG0-03/-04), §48.6 (CG3-01/-07), §48.8
  (CG5-01), §49.3 rule 2, §50.0, §50.1 (G-DATA-15), §56.0, §56.3 (BD-041, BD-062, BD-604), §56.4 (BD-554), App. K
  (PD-483, PD-542); R6 .03 and .06 seeded-generator edits verified. BD-041.07: replaced pre-AR10 `Exact (C0), cross-isa`
  with full §45.5 five-property per-operation rows (`ExactValue` for exact rational ops, `CertifiedEnclosure` +
  `VerifiedInterval` for `MixRatio` by volume and interval conversions avoiding `PD-483`, `same-isa`/`DeterministicPerIsa`
  on `OPEN-SUB-102` single-ISA branch until BD-062 CG5-02 goldens) plus two-way read-back unit test (one superseding
  item). BD-041.01: added `fchem.recipe.v1` `target_index`, `amount = "from_index"` and `PcmSubassembly` fields
  (§31.5–§31.6) with unit test (one item). BD-041.06: fixed `CG3-01` cite (`§48.3 -> §48.6`), added `FormulationId`
  hash invariance to `CG3-01` 1,000-permutation property, and specified negative-amount injection in `CG0-03` generator
  (one item). BD-041.08 & .09: added §48.2 `crates/fchem-formulation/CONTRACT.md` `## Conformance tests` entries with
  read-back checks and aligned M0 `gate_evidence` to §50.0 registry form for `fchem-claims.json` (BD-059/BD-063); .09
  inlines §31.5–§31.6 exact rational reference values and M0 vs M1 (`BD-554`) boundary; .08 fixes swapped Overflow
  honest-control cell and Failure modes (one item each). Wording: .04 §31.2 `normal terrestrial materials (§13.1)`
  predicate; .10 §46.4 `fs-obs` fields/host-topology hash and M0 bench record path; .12 cite .08/.09 conformance
  entries. .02, .03, .05, .11 unchanged. 0 dropped tokens.
- BD-043 (8 children) [substantive]: checked live container, children, archive and §13, §29.6 (`ID`), §30.1–§30.3,
  §30.7 (`INV-ID-08/-09/-11/-12`, `G-ID-05/-06`), §32.5, §32.10 (`OPEN-DATA-10`), §37.5 (`G-WEDGE-00` row 3),
  §44.1–§44.5, §45.1, §45.4 (`OPEN-SUB-102`), §45.5, §48.2, §48.9–§48.10, §49.3 rule 2, §50.0–§50.1, §54.2, §56.0,
  §56.3; R6 .01/.02/.06 §56.0 rule 3 seeded-generator edits verified. BD-043.05 & .06: added §48.2
  `crates/fchem-registry/CONTRACT.md` `## Conformance tests` entries (G-ID-05 and G-WEDGE-00 row 3, never re-declaring
  BD-505's `GateKind`) with read-back checks and aligned M0 `gate_evidence` to §50.0/§49.3 rule 2 registry form for
  `fchem-claims.json` (BD-059/BD-063/BD-075; one item each). BD-043.08: added BD-043.03 `chemreg` vocabulary check to
  step 1, extended step 2 to check `## Conformance tests` entries and §45.5 five-property rows (`OPEN-SUB-102`
  single-ISA branch), included G-ID-05 `gate_evidence` in Evidence, and added ADR-118's `DEBT-nnn` exception to Failure
  modes (one item). .01–.04, .07 unchanged. 0 dropped tokens.
- BD-045 (8 children) [substantive]: checked live container, children, archive and §8.6–§8.7, §24.1–§24.2, §29.6
  (`ID`/`PROT`), §30.1–§30.3, §30.7 (`INV-ID-11`, `G-ID-01/-06`), §32.7 item 4, §37.5, §39.4, §39.8, §39.11, §43.1,
  §44.2–§44.5, §45.4–§45.5, §48.2, §49.3 rule 2, §50.0–§50.1, §54.2, §56.0, §56.3; R6 .01/.02/.04/.05/.06 edits
  verified. Added missing sibling edge `BD-045.06 -> BD-045.02` (`ExposureHistoryId` needed for G-ID-06 exposure
  permutations) and updated container `BD-045` Decomposition table and `.06` Inputs/Plan references. BD-045.05 & .06:
  added §48.2 `crates/fchem-specimen/CONTRACT.md` `## Conformance tests` entries (G-ID-01 and G-ID-06, never
  re-declaring `GateKind`) with read-back checks and §50.0/§49.3 rule 2 M0 registry `gate_evidence` (one item each).
  BD-045.08: fixed Failure modes LOC cite `§44.5 -> §44.4` with ADR-118 `DEBT-nnn` exception, and extended step 3 to
  check `## Conformance tests` and §45.5/`OPEN-SUB-102` determinism rows (one item). Wording: .02 clarified distinct
  segments reordered vs identical adjacent segments swapped. .01, .03, .04, .07 unchanged. 0 dropped tokens.
- BD-552 (11 children) [substantive]: checked live container, children, archive and §13.3–§13.4, §29.6 (`ID`),
  §30.1–§30.2, §30.7–§30.8, §44.2, §45.4–§45.5, §47.3, §47.7 rule 4, §48.2, §49.3 rule 2, §50.0–§50.1, §56.0, §56.3,
  App. J (ADR-095), App. K (PD-444/-445); R6 §47.3 recorded-attribution and seeded-generator edits verified. Added two
  missing sibling edges `BD-552.03 -> BD-552.02` (`EquivalenceMapping` in lineage records) and `BD-552.06 -> BD-552.04`
  (`InterpretationRevisionId` in INV-ID-90 compile-fail check) with container Decomposition and child Inputs updated.
  BD-552.03: replaced non-§30.1 domain tag `fchem-formulation-concept-v1` with `org.franken-chemistry.formulation-concept.v1`
  `[U]` (one superseding item). BD-552.05: fixed `PolymerSpec` sequence-architecture variants to live §13.4's
  `block, alternating, gradient, statistical` (replacing invented `random`; one item). BD-552.07–.09: added §48.2
  `CONTRACT.md` `## Conformance tests` entries (G-ID-90 (a)–(c), plus `fchem-polymer/CONTRACT.md` if used in .07) with
  read-back checks and §50.0/§49.3 rule 2 M0 registry `gate_evidence`; .09 explicitly asserts
  `refusal = FCHEM-ID-EQUIVALENCE-TRANSPORT` in `## Tests` (one item each). BD-552.11: step 3 checks `## Conformance
  tests` and §45.5/`OPEN-SUB-102` rows, Failure modes adds `DEBT-nnn` exception (one item). .01, .02, .04, .10
  unchanged. 0 dropped tokens.
- BD-047 (10 children) [substantive]: checked live container, children, archive and §4.3 item 9, §6.1–§6.5, §6.7–§6.9,
  §7.3–§7.4, §29.6 (`CLM`), §38.8 stage 4, §44.2 row 9, §45.4–§45.5, §48.2, §48.10 (`CGR-03`, `PD-54`), §49.3 rule 2,
  §50.0, §50.2 (`G-CLM-02/-03`), §52.1–§52.2 (`RISK-02`), §53.1 (`OPEN-GYM-05`), §54.0 rule 2, §54.2, §56.0, §56.3; R6
  .01/.04/.06/.08 edits verified. BD-047.04: fixed `ChemClaim.rung` from bare `EvidenceRung` to `Option<EvidenceRung>`
  (§6.3, `None` only for definitional quantities §6.8 #1) and replaced broken M0 `ER-N`-only default with live §6.5 M0
  derivation (`None`, `Some(ER-N)` on GR-0, `Some(ER-E0)` without scoring record; `ER-E1`/`ER-V` unreachable at M0)
  with unit tests (one superseding item). BD-047.07: fixed §56.0 rule 3 failure missed by R6 (added failing-case seed
  print to ≥ 10⁵ DAG arm and full seeded generator/seed/failing-seed spec for ≥ 10⁵ `INV-CLM-05` property), added §48.2
  `fchem-claim/CONTRACT.md` conformance entry and §50.0/§49.3 rule 2 M0 registry `gate_evidence` listing `NL-70`
  deferred to BD-459 (§54.0 rule 2), fixed `§50.1 -> §50.2` (two items). BD-047.02: removed circular BD-047.04 forward
  ref by defining `ClaimSubject` from ancestor BD-045/BD-041 (added edge `BD-047.02 -> BD-045` and container
  Decomposition update) and clarified step 3 production vs unit-test fixture receipt (one item). BD-047.06: added §48.2
  conformance entry, M0 registry `gate_evidence`, explicit `FCHEM-CLM-RAW-COLOR` assertion in `## Tests`, and fixed
  `§50.1 -> §50.2` / `§48.12 -> §48.10` (one item). BD-047.10: fixed `§50.1 -> §50.2`, added conformance-entry and
  §45.5/`OPEN-SUB-102` checks in step 3 and `DEBT-nnn` exception (one item). Wording: container Plan refs fixed; .03
  `§48.12 -> §48.10`. .01, .05, .08, .09 unchanged. 0 dropped tokens.
- BD-048 (7 children) [substantive]: checked live container, children, archive and §6.3, §8.6, §12.2–§12.4, §12.7,
  §29.6 (`ID`/`RUNG`/alias), §44.2 row 9, §45.4–§45.5, §48.2, §48.9 (`CGX-06`, `PD-49`), §49.3 rule 2, §50.0, §50.2
  (`G-RUNG-06/-09`), §54.0 rule 7, §56.0, §56.3; R6 .01–.06 edits verified. BD-048.01–.04: added required `CONTRACT.md`
  determinism row (and registry location in .03) to `## Evidence required to close`, and fixed `§50.1 -> §50.2` for
  G-RUNG-06 in .01. BD-048.05: fixed 3× `§50.1 -> §50.2` for G-RUNG-09, clarified CI file as one-command `xtask`/DSR
  entrypoint (BD-003/BD-603, never GH Actions), and aligned M0 `gate_evidence` to §50.0/§49.3 rule 2 registry form
  (`xtask` has no `CONTRACT.md`; one item). BD-048.06: added §48.2 `fchem-claim/CONTRACT.md` conformance entry for
  CGX-06 PD-49 arm 1 with read-back check, M0 registry `gate_evidence`, and explicit `FCHEM-ID-STATE-REQUIRED`
  assertion in `## Tests` (one item). BD-048.07: scoped step 3 `CONTRACT.md` checks to `fchem-claim/CONTRACT.md`
  (`xtask` has none), checking §45.5/`OPEN-SUB-102` rows, registry location and .06's conformance entry, plus `DEBT-nnn`
  exception (one item). 0 dropped tokens.

- BD-050 (9 children) [substantive]: checked live container, children, archive and §7.1–§7.7, §27.3, §29.6 (`CLM`/`ID`),
  §37.5 (`G-WEDGE-00` row 6), §44.2 row 10, §45.1 (`INV-SUB-12`, `PD-483`), §45.5, §48.2, §48.8 (`CG5-01`), §48.10
  (`CGR-03/-06/-08`), §48.12, §50.0, §50.2 (`G-CLM-02/-04`, `G-GYM-09`), §56.0, §56.3, App. J (`ADR-004/-107/-118`); R6
  §56.0 rule 5 and producing-child edits verified, incomplete R6 property case counts and `.03` refusal naming fixed.
  BD-050.09: fixed wrong A-9 (`G-DATA-02`) owner `BD-052 -> BD-053` (Purpose, Plan refs, superseding item) and added
  step 3 `fchem-admit/CONTRACT.md` checks. Added two missing sibling edges `BD-050.04 -> BD-050.02` (`ClaimAdmissionHandle`)
  and `BD-050.07 -> BD-050.03` (K-VER honest control) with container Decomposition and child Inputs updated.
  BD-050.01–.03: replaced legacy `(C0, cross-isa)` rows with §45.5 five-property rows (`ExactValue`/`Proof`, and on .03
  `CertifiedEnclosure`/`VerifiedInterval` for outward-rounded intervals, never `ExactValue`, `PD-483`, §45.5 rule 5,
  `OPEN-SUB-102` single-ISA branch); added concrete `[U: default at least 256 cases]` counts on .01–.03/.06; added
  revocation/scope unit tests (.02) and explicit `FCHEM-CLM-VERIFIER-DENY` + all five K-VER family tests (.03).
  BD-050.05–.07: added §48.2 `fchem-admit/CONTRACT.md` conformance entries, M0 registry `gate_evidence`, and explicit
  `FCHEM-*` names in `## Tests`, plus fixed `§50.1 -> §50.2` / `§48.12 -> §48.10` (also on container and .04). .08
  unchanged. 0 dropped tokens.
- BD-551 (7 children) [substantive]: checked live container, children, archive and §8.7, §13.1, §13.3, §29.6 (`ID`),
  §30.8, §44.2 rows 4/5, §45.1 (`INV-SUB-12`, `PD-483`), §45.4–§45.5, §48.2, §49.3 rule 2, §50.0–§50.1 (`G-ID-91`),
  §56.0, §56.3, App. J (`ADR-107/-118`); R6 seeded-generator and producing-child edits verified. BD-551.01–.04: replaced
  legacy `(C0, cross-isa)` rows with §45.5 five-property rows (`ExactValue`/`Proof` on .01/.03/.04; `CertifiedEnclosure`
  + `VerifiedInterval` on .02's outward-rounded molar-mass intervals, never `ExactValue`, `PD-483`, `OPEN-SUB-102`
  single-ISA branch; one item each). BD-551.05: added §48.2 `CONTRACT.md` conformance entries in both `fchem-elements`
  and `fchem-formulation` (G-ID-91 (a)–(e)), explicit `FCHEM-ID-ISOTOPE-CONVENTION` assertion in `## Tests`, and M0
  registry `gate_evidence` (one item). BD-551.07: restored §56.0 rule 5 / ADR-118 `DEBT-nnn` exception and added step 3
  checks for both crates' §45.5/`PD-483` rows and §48.2 conformance entries (one superseding item). .06 unchanged. 0
  dropped tokens.
- BD-052 (12 children) [substantive]: checked live container, children, archive and §7.4, §30.2, §30.4, §32.1–§32.11,
  §33.2–§33.3, §44.2 row 11, §45.4–§45.5, §47.3, §47.7 rule 4, §48.2, §49.3 rule 2, §50.0–§50.1 (`G-DATA-03/-04`),
  §53.1 (`OPEN-DATA-10`), §56.0, §56.3; R6 §47.3 recorded-attribution and seeded-generator edits verified where complete.
  BD-052.01–.04, .06–.08: replaced legacy `(C0, cross-isa)` rows with §45.5 five-property rows (`ExactValue`/`Proof`,
  `OPEN-SUB-102` single-ISA branch) in `fchem-packs/CONTRACT.md`, and replaced non-numeric property defaults with
  `[U: default at least 256 cases]` on .01/.02/.04/.06/.09/.10 (one item each). BD-052.02: replaced remaining stale
  `curator signature` wording with §47.3 recorded attribution and fixed R6's commit-hash superseding scope. BD-052.05:
  fixed §56.0 JSON-lines logging (`budget` carries `{wall_s, rss_mib, cores}` compared against ≤ 1 s TARGET; `inputs`
  carries BLAKE3 hashes). BD-052.07: added unit tests for pinned-binary BLAKE3 digest mismatch and `INV-DATA-05` refusal
  (one item). BD-052.09 & .10: added §48.2 `fchem-packs/CONTRACT.md` conformance entries (G-DATA-03/-04) and M0 registry
  `gate_evidence` (one item each). BD-052.12: extended step 3 to check §45.5 rows and §48.2 conformance entries (one
  item). .11 unchanged. 0 dropped tokens.
- BD-053 (9 children) [substantive]: checked live container, children, archive and §7.4 (`NL-01..08`), §29.6 (`DATA`),
  §31.2, §32.8, §33.4, §44.2 row 11, §45.1, §45.4–§45.5, §48.2, §48.3 (`CG0-09`, `PD-18`), §49.3 rule 2, §50.0–§50.1
  (`G-DATA-01/-02`), §56.0, §56.3; R6 seeded-generator and §56.0 rule 5 edits verified where complete. BD-053.05:
  replaced wrong `C0` (`Exact`) on IEEE-754 binary64 floating-point NASA-7/Shomate/`K_c` lint with §45.5
  `BoundedApproximation` (`EmpiricalBenchmark`/`DifferentialHighPrecision`, `same-isa` unless `fs_math::det` admitted,
  `OPEN-SUB-102` single-ISA branch; one superseding item). BD-053.01 & .04: replaced legacy `(C0, cross-isa)` rows with
  §45.5 five-property rows (`ExactValue`/`Proof`). BD-053.01–.06: added concrete `[U: default at least 256 cases]`
  property counts (and full §56.0 rule 3 generator/seed/failing-seed spec missing on .06). BD-053.06–.08: added §48.2
  `fchem-packs/CONTRACT.md` conformance entries (G-DATA-01, G-DATA-02/A-9, G-VV-CG0-09/PD-18) and M0 registry
  `gate_evidence`; .07 explicitly covers `FCHEM-DATA-ROLE-DESTINATION` in `## Tests` and `## Failure modes` (one item
  each). BD-053.09: step 3 verifies §45.5 rows (including .05's `BoundedApproximation`) and §48.2 conformance entries
  (one item). 0 dropped tokens.
- BD-054 (11 children) [substantive]: checked live container, children, archive and §32.4, §33.2–§33.6, §44.2 (`xtask`,
  row 11), §47.3, §47.7 rule 4, §49.3 rule 2, §50.0–§50.1 (`G-DATA-06`), §51.1 (`KILL-WEDGE-04`, `KILL-DATA-05`), §53.1
  (`OPEN-DATA-01/-05/-07`), §56.0, §56.3; R6 verbatim kill-text and §47.3 edits verified. BD-054.09: added missing
  `crate:fchem-packs` label (also on container `BD-054`), `crates/fchem-packs/src/` in `## Files` and `BD-052`/`BD-052.04`
  in `## Inputs` for `cod_v2b #3`'s seal-guard edit; added sibling edge `BD-054.09 -> BD-054.05` (with container
  Decomposition update) wiring check (6) unattributed data to `KILL-WEDGE-04` (§51.1, matching .10); fixed §56.0
  `refusal = null` (recording kill ids in structured CI record payload, never in `refusal`, §29.6; one item).
  BD-054.01–.04, .08: replaced non-std `property-test crate's default` in std-only `xtask` (`BD-017`) with a std-only
  deterministic seeded PRNG loop (`[U: default at least 256 cases]`, seed in `inputs`, failing seed printed; one item
  each). BD-054.04: resolved Design (per-pack) vs Property (per-corpus) contradiction to §33.2's corpus-wide `T-FACTS`
  cap (`OPEN-DATA-07`, one superseding item). BD-054.11: extended step 3 `xtask loc` to verify `fchem-packs` (2–4k M0
  slice of 5–10k TARGET, §44.2 row 11) alongside `xtask` under §56.0 rule 5 (one item). Wording: .10 added `§47.3; §47.7
  (rule 4)` to Plan references. .05–.07 unchanged. 0 dropped tokens.
- BD-550 (12 children) [substantive]: checked live container, children, archive and §7.5, §29.6 (`DATA`), §32.4,
  §33.2–§33.7, §44.2, §44.4, §45.1, §45.5, §47.3, §47.7 rules 4–5, §48.2, §50.0–§50.1 (`G-DATA-93`), §51.1
  (`KILL-DATA-90`), §53.2 (`OPEN-OWN-13 (f)`, `OPEN-OWN-100`), §54.13, §56.0, §56.3, App. K (`PD-446`); R6 §47.3
  recorded-attribution, D1 residue and `KILL-DATA-90` edits verified where complete. BD-550.01: aligned step 1–2 with
  live §33.7 verbatim shape (`rationale: String` + full field types; PRP-049) and fixed acceptance item 7's off-by-one
  target (`item 6`, not `item 5`, holds the attestation wording; one superseding item). BD-550.01–.04, .06–.07:
  replaced legacy `(C0, cross-isa)` or missing rows with §45.5 five-property rows (`ExactValue`/`Proof`, `OPEN-SUB-102`
  single-ISA branch) in `fchem-packs/CONTRACT.md`, and replaced non-numeric property counts with `[U: default at least
  256 cases]` (std-only seeded PRNG loop in .08 for std-only `xtask`). BD-550.04: fixed `tier_of` `[U]` default that
  admitted `no-derivatives` (`ND`) into `T-OPEN` — `ND` and `NonCommercialOnly` compute `T-QUARANTINE` (§33.2) with unit
  test and failure row. BD-550.06: aligned `evidence/` access control with §47.3/§47.7 (`OPEN-OWN-100` Unix-user
  accidental-misuse barrier, never claiming same-user custody). BD-550.07: defaulted missing-record audit refusal to
  `FCHEM-DATA-RIGHTS-PURPOSE`. BD-550.08: added `crate:fchem-packs` label + `crates/fchem-packs/src/rights/eval.rs`
  freeze-latch `Files`/`Inputs`/`Failure` row (`FCHEM-DATA-RIGHTS-PURPOSE` while frozen). BD-550.09: aligned arms (g)
  and (h) with live §33.7 (`FCHEM-DATA-RIGHTS-PURPOSE`; `fetch-at-test or T-FACTS extraction`) and added §48.2
  `fchem-packs/CONTRACT.md` conformance entries (`PD-446` on (e), none on (c)). Wording: .12 clarified pre-BD-059 §50.0
  `gate_evidence` fields and `CONTRACT.md` checks. .05, .10, .11 unchanged. 0 dropped tokens.
- BD-561 (8 children) [substantive]: checked live container, children, archive and §8.3–§8.4, §30.9, §31, §33.7,
  §34–§34.1, §34.7–§34.8, §48.10 (`CGR-06`), §50.0–§50.1 (`G-DATA-95`), §53.2 (`OPEN-OWN-06`), §55.1, §56.0, §56.3; R6
  non-journey JSON-lines logging edits on .07/.08 verified. BD-561.05: resolved step 3 contradiction with BD-561.01's
  sealed-report immutability rule — any post-seal reply or month-2 absence issues a new dated report revision and
  updates its BD-013 register digest rather than editing a sealed report in place (one item). BD-561.08: expanded
  close-out steps 1–3 and E2E stages to verify BD-561.05's request log, BD-561.06's failed-report retention and
  `OPEN-OWN-06` lab-packet entries, and rerun BD-561.07's `G-DATA-95` arms emitting §50.0 `(value, evidence artefact,
  commit, date)` fields ready for `fchem-claims.json` `gate_evidence` (one item). .01–.04, .06, .07 unchanged. 0
  dropped tokens.
- BD-055 (7 children) [substantive]: checked live container, children, archive and §8–§8.2, §8.5, §8.7, §29.6 (`ID`),
  §30.4–§30.7, §32.4, §32.10, §44.2 rows 7/11, §44.4, §45.1, §45.5, §48.2, §50.0–§50.1 (`G-ID-02`), §51.1
  (`KILL-ID-01`), §54.0 rule 7, §54.2, §56.0, §56.3; R6 dual-spelling, axis-check, seeded-generator and §54.0 rule 7
  edits verified. BD-055.01: qualified the mandatory-axis property's `heating_rate` check to the six §8.2 method-named
  keys (legacy `glass_transition_temperature` declares no `heating_rate` axis, §8.2 `—`). BD-055.01, .02, .04: replaced
  legacy `(C0, cross-isa)` rows with §45.5 five-property rows (`ExactValue`/`Proof`, `OPEN-SUB-102` single-ISA branch)
  in `fchem-registry/CONTRACT.md` and `fchem-packs/CONTRACT.md` (one item each). BD-055.07: fixed step 3, Failure modes
  and Done when to quote §56.0 rule 5 verbatim (`DEBT-nnn` only for correctness, security or data-integrity fixes, never
  a general alternative to `BUDGET-AMEND-nnn`) and verify §45.5/§48.2 `CONTRACT.md` rows (one superseding item). .03,
  .05, .06 unchanged. 0 dropped tokens.
- BD-056 (6 children) [substantive]: checked live container, children, archive and §7.4, §11.1, §11.3, §32.2, §32.4–§32.5,
  §32.8, §32.10–§32.11, §33.6, §50.0, §53.2 (`OPEN-OWN-03`), §54.13, §56.0, §56.3; R6 seal-record digest check and
  producing-child Inputs verified. BD-056.04: added concrete `[U: default at least 256 cases]` case count and generator
  details to the seeded seal property (§56.0 rule 3) and clarified §56.0 `budget` (`{wall_s, rss_mib, cores}`, compared
  against ≤ 1 s TARGET; one item). Wording: BD-056.03 dropped drifted §11.1/§11.3 line numbers (`L2406–2413`, `L2445`).
  .01, .02, .05, .06 unchanged. 0 dropped tokens.
- BD-058 (8 children) [substantive]: checked live container, children, archive and §44.2 row 26, §44.4, §45.1, §45.5,
  §48.1–§48.2, §48.4 (`CG1-02`), §48.10 (`CGR-06`, `PD-57`), §48.13, §48.15, §50.0, §51.1 (`KILL-VV-02`), §52.0, §52.2
  (`RISK-18`), §53.1 (`OPEN-VV-02/-08`), §56.0, §56.3, App. J (`ADR-009`); R6 §56.0 rule 5 edit on .08 verified,
  incomplete R6 bare `[U]` property counts and .03 schema mismatch fixed. BD-058.01: fixed `ChemAudit` to live §48.2's
  trait `pub trait ChemAudit { fn audit(&self, s: &StateView) -> AuditVerdict; }`, added full §48.2
  `StochasticOperatingCharacteristic` fields and `BD-505` `GateKind` declaration ownership (gate beads read, never
  re-declare), replaced legacy `(C0, cross-isa)` with §45.5 row, and set concrete `[U]` defaults (`1..=32`, `at least
  256 cases`; one superseding item). BD-058.02: added §45.5 row in `fchem-vv/CONTRACT.md` and `[U: default at least 256
  cases]`. BD-058.03: aligned tolerance schema and property generator to live §48.13 (per-arm `[gate."<id>".arm."<arm>"]`,
  `exact` `bound = 0`, `numerical` `quantity`/`error_enclosure`, `statistical` `accept_max_honest_failures`/`oc_record`),
  removed cyclic forward ref to downstream BD-058.06 in step 1, added §45.5 row and `[U: default at least 256 cases]`
  (one superseding item). BD-058.04: concrete `[U]` defaults (`1..=16`, `at least 256 cases`) and dropped drifted line
  numbers. BD-058.05: fixed §45.1/§45.5 error labelling IEEE-754 binary64 local-order fitter `(C0, cross-isa)` — now
  `BoundedApproximation` (`EmpiricalBenchmark`/`DifferentialHighPrecision`, `same-isa` with libm `f64::ln`, `cross-isa`
  only via `fs_math::det` on an admitted edge) with concrete `[U]` ranges and `at least 256 cases` (one superseding item).
  BD-058.06 & .07: added §48.2 `fchem-vv/CONTRACT.md` conformance entries (`G-VV-CG1-02`/`PD-04`, `G-VV-CGR-06`/`PD-57`),
  listed `fchem-gate-tolerances.toml` calibration in .06 `Files` and `[U: default at least 256 cases]` on .06 property
  rerun (one item each). Wording: .08 clarified pre-BD-059 §50.0 `gate_evidence` fields and `CONTRACT.md` checks. 0
  dropped tokens.

- BD-059 (11 children) [substantive]: checked live container, children, archive and §6.3, §6.9, §27, §40.3, §44.2,
  §44.4, §45.5, §48.2, §48.10, §48.12, §49.0–§49.5, §50.0, §51.1, §53.1, §54.10, §56.0, §56.3, App. K; R6
  month-6 freeze, keyed-tally, 65-sequence permutation and §56.0 rule 5 LOC edits verified (R6's `KILL-WEDGE-06`
  proposal stands). BD-059.01, .03, .04, .05, .07, .08: replaced bare `[U]` property case counts with concrete
  std-only deterministic seeded PRNG loops (`xtask` std-only, BD-017; `[U: default at least 256 cases]`, and `.03`
  owner-set size `[U: default 1..=8 owners]` including `none` replay scope; superseding acceptance items). Restored
  omitted normative live §49.1/§49.3 clauses: .01 closed field value sets and subfields; .03 rule 14
  `ConditionalPrognosis` (`dur_rung: null`, sealed bank from registry, no qualification) and `DUR4` CR-07 fields,
  rule 4 `none`/`fast-mode`, rule 13 `NULL-R`/§25.5 `DR-X2-08`; .04 rule 2 environment constraints (host class, ISA);
  .05 rule 6 `provider_scope` null vs receipt-conditioned gates and R7 supersede-never-delete plus `OPEN-VV-10` bound;
  .06 rule 8 `EndpointValidation` scope fields, raw `tg_md_descriptor` absolute ban, composed-row `NL-07` check,
  `OPEN-VV-10` ceiling and rule 11 `ErrorControlTarget` (`Fwer`/justified `PerClaim`, `INV-CLM-80`). Added sibling edge
  `BD-059.09 -> BD-059.07` (rule 10 `corpus_refs`, container Decomposition updated), added `crate:fchem-vv` to
  BD-059.10, and added §48.2 `crates/fchem-vv/CONTRACT.md` conformance entries and registry `Files` to .09 and .10.
  Wording: fixed stale line numbers and `§6.1` -> `§6.3` in .03/.05/.07. .02, .11 unchanged. 0 dropped tokens.
- BD-450 (11 children) [substantive]: checked live container, children, archive and §0.4, §1.5, §6.0–§6.9, §7.2–§7.6,
  §25.5, §25.8, §29.6, §44.2, §44.3, §48.2, §48.9, §49.1–§49.3, §50.0, §50.2, §55.1, §56.0, §56.3, App. J (ADR-070),
  App. K; R6 LOC and property-generator edits verified where complete. BD-450.07: resolved step 1 contradiction
  refusing any JSON array for `permitted_uses` against live §49.2 (`"permitted_uses": ["Rank"]`) and .07's 65-sequence
  permutation test — duplicate-free JSON arrays are accepted as unordered sets while ordering-implying forms are
  refused (one superseding item). BD-450.02: named/asserted `FCHEM-CLM-PERMISSION-EXCEEDED` in Unit tests/Failure modes
  and set `[U: default at least 256 permutations]`. BD-450.04: added live §6.4 GR-3 ordinal/magnitude (§25.8) and
  mandatory `UtilityComparison` (§25.5) clauses. BD-450.05: set `[U: default at least 1,000 interval pairs / requests /
  prediction sets]`. BD-450.08 & .09: added §48.2 `crates/fchem-claim/CONTRACT.md` conformance entries (never
  re-declaring `GateKind`), clarified .08's L1/UTIL boundary (`LivenessPair` metadata activated at BD-063, no
  `fchem-claim -> fchem-vv` dep), and added §56.0 rule 3 seeded generator/seed/failing-seed spec to .09's `>= 10^5` DAG
  property. BD-450.11: extended §56.0 rule 5 `xtask loc` to cover `xtask` (`3–6k`) beside `fchem-claim` (`4–8k`) and
  verified `CONTRACT.md` entries. Wording: dropped stale plan line numbers in .01 and .06. .03, .10 unchanged. 0
  dropped tokens.
- BD-060 (8 children) [substantive]: checked live container, children, archive and §44.2, §48.2, §48.10 (`CGR-05/-07/-08`,
  `PD-56/-58/-59/-451/-452`), §48.13, §50.0, §51.1 (`KILL-VV-02/-05`), §52.1–§52.2 (`F5`, `RISK-19`), §53.1
  (`OPEN-VV-08`), §54.2, §55.1, §56.0, §56.3; R6 .08 LOC edit verified. BD-060.02, .03, .04: replaced bare `[U]`
  property case counts with concrete defaults (`[U: default at least 256 edits/trees/fixture logs]`, std-only
  deterministic seeded PRNG loops on `xtask` children .03 and .04; superseding items). BD-060.05, .06, .07: added
  `crate:fchem-vv` to .06 and .07, listed `crates/fchem-vv/src/registry.rs` and `crates/fchem-vv/CONTRACT.md` in
  `Files`, and added §48.2 conformance entries for `G-VV-CGR-05` (`PD-56/-451/-452`), `G-VV-CGR-07` (`PD-58`) and
  `G-VV-CGR-08` (`PD-59`; never re-declaring `GateKind`). Wording: dropped stale line numbers in .01 and .03. .08
  unchanged. 0 dropped tokens.
- BD-061 (7 children) [substantive]: checked live container, children, archive and §29.6, §30.8, §33, §33.4, §44.2,
  §47.3, §47.4, §47.6 rule 1, §47.7 rule 4, §48.1, §48.2, §48.11 (`CGO-01..04`, `PD-60..63`), §48.16, §50.0, §52.2
  (`RISK-20`), §54.2, §55.1, §56.0, §56.3; R6 .03 DSR CI scan, .04 §47.3 attribution-only step 4 and .07 LOC edits
  verified. BD-061.03: kept §56.0 `refusal` strictly `null` on header failures (printing missing field names in
  diagnostics instead of free text in `refusal`, §29.6) and dropped stale line numbers. BD-061.04: aligned steps 1–2
  and Unit tests with step 4's §47.3/§30.8 rule (content-addressed transcription record requiring author, reviewer and
  non-blank `rationale`). BD-061.06: listed `crates/fchem-vv/` registry registration in `Files` and added §48.2
  `crates/fchem-vv/CONTRACT.md` conformance entries for `G-VV-CGO-01..04` (`PD-60..63`; never re-declaring `GateKind`).
  BD-061.07: clarified pre-BD-059 §50.0 `gate_evidence` emission form ready for peer BD-059/BD-063 ingestion (never
  blocking on non-ancestor BD-059 or inventing `docs/delivery/`) and verified `CONTRACT.md` entries. .01, .02, .05
  unchanged. 0 dropped tokens.
- BD-604 (8 children) [substantive]: checked live container, children, archive and §6, §7, §44.2, §44.5, §45.1, §45.5,
  §48.2, §48.8 (`CG5-01`), §50.0, §50.3 (`G-VV-103`), §53.1 (`OPEN-SUB-07/-102`), §55.1, §56.0, §56.3, App. J
  (ADR-107), App. K (`INV-SUB-12`, `PD-483`); R6 .01 table/mapping and .08 LOC edits verified. BD-604.01, .02, .03,
  .04: replaced bare `[U]` property case counts with concrete defaults (`[U: default at least 256]` on .01/.02/.03 with
  std-only seeded PRNG loop on `xtask` .03; `[U: default at least 1,000 inputs]` over all six §45.5 domain classes on
  .04; superseding items). BD-604.02 & .03: added and unit-tested §45.5 rule 3 / `PD-483` validation rejecting
  `VerifiedInterval` paired with `ExactValue` (`CertifiedEnclosure` passes); added `crate:fchem-elements` and
  `crates/fchem-elements/tests/` mirror-parity test to .03. BD-604.06: added §48.2 `crates/fchem-vv/CONTRACT.md`
  conformance entries (`G-VV-103`, `CG5-01` map arms, `PD-483`; never re-declaring `GateKind`). BD-604.07: added
  sibling edges `BD-604.07 -> BD-604.04, BD-604.05` (container Decomposition updated) and wrote §48.2 `G-VV-103`
  conformance entry in `crates/fchem-elements/CONTRACT.md`. BD-604.08: extended §56.0 rule 5 `xtask loc` to cover
  `fchem-elements` (`1–3k`), `fchem-vv` (`4–8k`) and `xtask` (`3–6k`), verified `CONTRACT.md` entries, and clarified
  pre-BD-059 §50.0 `gate_evidence` emission form. Wording: .05 bounded thread sweep `{1, 2, 4, 8}` within RULE 1.1. 0
  dropped tokens.

- BD-062 (8 children) [substantive]: checked live container, children, archive, COVERAGE_CLOSURE and §21.4, §29.6,
  §44.2, §45.1, §45.4–§45.6, §48.2, §48.8 (`CG5-01..03`, `PD-39..41`), §48.10 (`CGR-05`), §49.2, §50.0, §50.3, §53.1
  (`OPEN-SUB-06/-102`), §54.0 rules 2/7, §54.2, §54.10, §55.1, §56.0, §56.3, ADR-107, ADR-113, App. F (`UA-24`), App. K;
  R6 .01 `none` ceiling and .08 LOC edits verified. BD-062.01, .02, .04: replaced bare `[U]` property case counts with
  `[U: default 200 cases]` (std-only deterministic seeded PRNG loop on `xtask` .04; superseding items). BD-062.03 & .04:
  fixed `BD-018.06` JSON-lines schema (.03 `outcome` `PASS`/`FAIL` with digests in `inputs` and ISA/mode in `stage`; .04
  `refusal` strictly `null` per §29.6 with file/line in failure diagnostics). BD-062.02 & .06: aligned
  `DeterministicPerIsa` with §45.5 per-operation `CONTRACT.md` rows (`same-isa` + single-ISA portability, never a
  crate-level single class) and aligned the deferred cross-ISA arm with §54.0 rule 7 (`NotApplicable`/`Pending`, never
  coercing to `CriterionMet`/`PASS`). Added direct input edges `BD-062.06 -> BD-058.02` and `BD-062.07 -> BD-058.02`
  (container Decomposition updated), added `crate:fchem-vv` to BD-062.07, and added §48.2 `crates/fchem-vv/CONTRACT.md`
  conformance entries and registry `Files` to .05, .06 and .07. BD-062.08: clarified pre-BD-059 §50.0 `gate_evidence`
  emission form ready for peer BD-059/BD-063 ingestion (never blocking on non-ancestor BD-059 or inventing
  `docs/delivery/` gate-record files; Proposal `P7-01`) and verified `CONTRACT.md` entries. Wording: dropped stale line
  numbers and clarified `inputs` hashes / `policy: null`. 0 dropped tokens.
- BD-063 (9 children) [substantive]: checked live container, children, archive and §13.5, §37.5, §40.3, §45.4,
  §48.3–§48.11, §48.14 (`D-013`), §49.1, §49.3 rule 2, §50.0, §50.2 (`G-RUNG-01`), §50.3 (`G-VV-100`), §51.1
  (`KILL-VV-01/-WEDGE-06`), §53.1–§53.2, §54.0 rules 2/7, §54.2, §54.10, §56.0, §56.3; R6 .01 table and .08
  `KILL-VV-01`/month-6 freeze edits verified. BD-063.01–.05: added ancestor edge `BD-063.01 -> BD-059` (in ancestry via
  `BD-060`) and replaced invented `docs/delivery/gate_evidence/<gate>.json` paths with M0 registry `gate_evidence` in
  `fchem-claims.json` (§50.0, §50.3, §49.1, per-row + top-level `GateId` map `[U]`; kept plan-named
  `docs/delivery/wedge-1-manifest.json` in .08; Proposal `P7-02`, Question `Q7-01`; superseding items on .02–.05). Added
  missing sibling edge `BD-063.07 -> BD-063.05` (`G-RUNG-01` bundle record; container Decomposition updated). BD-063.01
  & .02: fixed `CG3-01` planted defects from `PD-27` (which belongs to `CG3-02`) to live §48.6 `PD-09 / PD-11; PD-540`
  (plus full owners and `CG0-03` M0 `PD-542` note); BD-063.01 & .04: added `PD-253` beside `PD-52; PD-450` on `CGR-01`
  and fixed .04 Plan references `§48.5 -> §48.4` (`CG1-02`). BD-063.01, .03, .07: aligned `G-VV-100` status vocabulary
  with §54.0 rule 7 (`CriterionMet`, `Pending`, `NotApplicable`, `Unavailable`). BD-063.06: added `crate:fchem-vv` and
  fixed `inputs` hash; BD-063.08 (and container): added `crate:xtask`, concrete `[U]` file path
  (`xtask/src/chem_claims/wedge_manifest.rs`), and fixed `BD-018.06` log fields (`crate: xtask`, hash `inputs`, `outcome`
  `PASS`/`FAIL`, `policy: null`). Wording: reflowed container L42 and clarified `policy: null` on .09. 0 dropped tokens.
- BD-064 (9 children) [substantive]: checked live container, children, archive and §30.1, §37.1–§37.3 (`INV-WEDGE-01..06`),
  §44.2 row 26, §44.3 (`ADR-016.4/.5/.7`), §44.4 (`ADR-118`), §45.5, §46.6, §48.2, §49.3 rule 2, §53.1–§53.2, §55.1,
  §56.0, §56.3, §56.7; R6 D1P-020 `BD-059.02` edge and .08 byte-identical tree check verified. BD-064.01, .02, .04, .05:
  specified .01 as exhaustive over finite `StageOutcome x AllowedOutcome`, set concrete `[U: default 200]` case counts
  on .02 and .04, and added §56.0 rule 3 seeded generator (`[U: default 200 cases]`) to .05 (superseding items on
  .02/.04). BD-064.02: fixed stale `INV-WEDGE-04` check from `check-maturity` to live §37.2 exit-record checks
  (`BD-075`/`BD-142`/`BD-180`) and `fchem doctor` (`BD-111`) with §49.3 rule 2 freshness (`BD-024` checks L1–L5/M-phase
  only); noted `BD-032` is outside ancestry (local §30.1 BLAKE3 encoder or `cited when BD-032 closes`; Proposal
  `P7-03`); added `crates/fchem-vv/CONTRACT.md` (domain tag + §45.5 rows) to `Files`; fixed `BD-018.06` `outcome`
  (`Evaluated`/`PASS`/`FAIL`, digests in `inputs`). BD-064.06: added `crates/fchem-vv/src/journey/runner.rs` `[U]` to
  `Files` (keeping `xtask` std-only while `fchem-vv` enters `fchem-runtime`) and kept `refusal: null` on missing
  registry row. BD-064.07: added §48.2 `crates/fchem-vv/CONTRACT.md` conformance entries and registry `Files`. BD-064.08:
  swapped wrong `crate:fchem-vv` label to `crate:xtask` matching `Files`. BD-064.09: added verbatim §56.0 rule 5 `xtask
  loc` for `fchem-vv` (`4–8k`) and `xtask` (`3–6k`) with failure row and `CONTRACT.md` check (one superseding item).
  Wording: reflowed three 119-char container lines and aligned .03/.04 `inputs`/`policy: null`. 0 dropped tokens.
- BD-065 (7 children) [substantive]: checked live container, children, archive, COVERAGE_CLOSURE and §13.5, §31.5,
  §37.1–§37.5, §39.4 rows 1/8, §39.11, §44.3 (`ADR-016.3`), §45.4–§45.5, §48.2, §49.4, §55.1, §56.0, §56.3, §56.7, App. K
  (`PD-483`); R6 D1P-020 registry-row check and .07 window check verified. BD-065.05: fixed `INV-WEDGE-01` violation in
  default Rust test path (`tests/journey_j_b_01_arms.rs` -> `tests/journey_stoichiometry_arms.rs`) and added §48.2
  `crates/fchem-vv/CONTRACT.md` conformance entries and registry `Files`. BD-065.04: added §56.0 rule 3 seeded generators
  (positive exact rationals avoiding overflow, `[U: default 200 scale factors]`; row permutations, `[U: default 200 row
  permutations]`), seed in `inputs`, counterexample seed print, and row-reordering failure row. BD-065.03 (and
  container): carried `COVERAGE_CLOSURE` §39.4 row 1 (`Computed, exact · Absolute · Verified equivalents and index
  (enclosure)`), separated `ExactValue` (`Proof`) for nominal exact rationals from `CertifiedEnclosure`
  (`VerifiedInterval`, never `ExactValue`, `PD-483`) for datasheet-range intervals (§45.5 rule 3), and added §13.5
  `Unstated -> NoClaim` guard and unit tests. BD-065.01: fixed `owner_crate` on M1 stages 5–6 (`fchem-arena`,
  `fchem-gym`/`fchem-ledger` per §39.11/§39.4 row 8; superseding item). Wording: .06 stage 1/2 `policy` (`null` vs
  `b3:...` A10 fingerprint) and .07 window `inputs` array (`[<hash>]/[]`) + `outcome` (`PASS`/`PENDING`, `policy: null`).
  .02 unchanged. 0 dropped tokens.
- BD-066 (8 children) [substantive]: checked live container, children, archive and §5 (`NS-02`), §6 spine, §7.6–§7.7,
  §9.7, §23.3, §27.4, §29.6, §37.1–§37.5, §39.7–§39.8, §39.10–§39.11, §44.2 row 9, §44.4 (`ADR-118`), §45.5, §48.2,
  §50.2, §54.2, §55.1, §56.0, §56.3, §56.5, §56.7; R6 .04 `"resolves"` unit test and .08 gate-window start fix verified.
  BD-066.06: fixed `INV-WEDGE-01` violation in default Rust test path (`tests/journey_j_b_02_arms.rs` ->
  `tests/journey_refusal_arms.rs`) and added §48.2 `crates/fchem-vv/CONTRACT.md` conformance entries and registry `Files`.
  BD-066.03, .04, .05: replaced non-numeric `[U]` defaults with `[U: default 200 requirements/subsets/variants]` (§56.0
  rule 3; superseding items). BD-066.03 & .07: reconciled mutual contradiction on `fchem-admit` in `crates_exercised`
  (ADR-118; Question `Q7-02`) by calling `fchem-admit`'s public deny-all check and consuming its denial into stage
  provenance (zero positive colour), added generic stage-wiring file `crates/fchem-vv/tests/journeys/durability_refusal.rs`
  `[U]` (`INV-WEDGE-01`) to .07 `Files`, and fixed .07 `colour = none` -> `colour = null` (`BD-018.06`, `policy` contract).
  BD-066.03 & .04: replaced single `(Deterministic)` with full §45.5 five-property rows in `crates/fchem-claim/CONTRACT.md`
  (`ExactValue`/`Proof`, listed in `Files`); .03 also fixed wrong §37.5 cite (`G-WEDGE-02 row 2` -> `G-WEDGE-05 row 2` /
  `G-WEDGE-02 row 4`), added a dedicated `FCHEM-DUR-BELOW-TESTED-T` unit test, and dropped non-ancestor `BD-048` from
  Plan references. BD-066.08: added §56.0 rule 5 verbatim `xtask loc` for `fchem-claim` (`4–8k`) with failure row,
  `CONTRACT.md` verification, and `BD-018.06` window `inputs`/`outcome` (`PASS`/`PENDING`). Wording: reflowed two
  container lines, fixed .02 M1 superseding ref (`BD-086.07`/`BD-088.01`), and aligned .04 E2E `inputs`/`policy`. .01
  unchanged. 0 dropped tokens.

- BD-067 (9 children) [substantive]: checked live container, children, archive, COVERAGE_CLOSURE and §1.4, §6.2, §6.7,
  §32.4–§32.5, §33.2, §37.2 (`INV-WEDGE-01`), §37.3–§37.5, §38.4, §38.8–§38.9, §40.1, §44.3 (`ADR-016.10`), §48.2,
  §55.1, §56.0, §56.3; R6 .02/.08/.09 edits verified, incomplete R6 non-numeric `.06` count fixed. BD-067.06 & .07:
  fixed `INV-WEDGE-01` violations in default Rust integration-test filenames (`tests/journey_j_a_01_metamorphic.rs` ->
  `tests/journey_pcm_recipe_metamorphic.rs`; `tests/journey_j_a_01_arms.rs` -> `tests/journey_pcm_recipe_arms.rs`);
  .06 specifies exact-rational generator domain (`[1, 10^9]` avoiding `i128` overflow) and `[U: default at least 1,000
  rescaling factors]` (§56.0 rule 3; superseding item); .07 adds §48.2 `crates/fchem-vv/CONTRACT.md` conformance entries
  and registry `Files` (never re-declaring `GateKind`). BD-067.09: fixed `BD-018.06` JSON-lines schema on window and
  `Absent`-set checks (`journey: null`, `inputs: ["b3:..."]` or `[]` never `null`, `outcome: PASS/PENDING/FAIL` never
  lowercase `met`/`pending`, `refusal/policy: null`) and tightened §37.3/§40.1 cadence wording. Wording: reflowed two
  >118-char container lines, added transitive ancestor `BD-043` to .03 Inputs/Plan refs, and clarified Stage 3 A10
  `policy` fingerprint vs `null` in .08. .01, .02, .04, .05 unchanged. 0 dropped tokens.
- BD-068 (11 children) [substantive]: checked live container, children, archive and §7.3, §29.6 (`CLM`), §37.0,
  §37.2–§37.5 (`INV-WEDGE-03/-05`), §39.10, §40.5, §44.4 (`ADR-118`), §45.5, §47.3, §47.7 rule 4, §48.2, §50.0, §50.2,
  §51.1, §54.0 rule 7, §55.1, §56.0, §56.3, App. K (`PD-453`); R6 edits verified (pre-scan `BD-068.07` `old_signed_phrase`
  confirmed false positive — verbatim §47.3 attribution-only rule + two-way test intact). BD-068.02: corrected
  §44.4/ADR-118 `DEBT-nnn` scope (test fixes merge without `DEBT-nnn`, correctness/security/data-integrity fixes require
  `DEBT-nnn`, both unit-tested plus missing-`DEBT`/positive-LOC failures) and emitted all three §54.0 rule 7 fields on
  unfired `KILL-WEDGE-10` (`CriterionMet`, `Inconclusive`, `Continue`; superseding item). BD-068.06: explicitly named
  and asserted `FCHEM-CLM-PROXY-TRANSFER` in Unit tests and Done when, added §45.5 five-property per-operation row to
  `crates/fchem-claim/CONTRACT.md`, emitted all three §54.0 rule 7 fields on unfired `KILL-WEDGE-14`, and aligned
  Purpose scope wording (one item). BD-068.08 & .09: added explicit `FCHEM-CLM-NO-ADMISSION` revocation, four-arm
  `PD-453` and `crates/fchem-vv/CONTRACT.md` conformance assertions inside `## Tests` and tightened `None` headings.
  Wording: .11 named `fchem-claims.json` (ancestor `BD-059`) + §49.3 rule 2 candidate-binding and step 2 E2E coverage.
  .01, .03, .04, .05, .07, .10 unchanged. 0 dropped tokens.
- BD-069 (4 children) [substantive]: checked live container, children, archive and §37.5 (`G-WEDGE-00` row 5), §49.3
  rule 2, §50.0, §51.0–§51.1 (`KILL-WEDGE-01`), §54.0 rules 2/7, §54.2, §55.1, §56.0, §56.3, `ADR-012`, `DR-X2-01`; R6
  .02 generator checked (bare `case count is [U]` reopened). BD-069.03: replaced invented M0 `docs/delivery/gate_evidence/`
  path with candidate-bound M0 registry `gate_evidence` in `fchem-claims.json` (ancestor `BD-059`; §50.0, §49.3 rule 2)
  carrying all three §54.0 rule 7 status fields (one item). BD-069.02: replaced bare `the case count is [U]` with a
  std-only deterministic seeded PRNG loop (`xtask` std-only, `BD-017`) of `[U: default at least 1,000 generated timing
  sets per run]` (§56.0 rule 3; superseding item). BD-069.01 & .04: added §54.0 rule 7 three-field outcomes and
  fallback-as-policy (`≤ 60 s` `CriterionMet/Inconclusive/Continue`, `60–90 s` `CriterionNotMet/Inconclusive/Continue`,
  `> 90 s` `CriterionNotMet/Inconclusive/Stop` + verbatim amended §51.1 fallback, `Unavailable`/`Pending` never `PASS`,
  merged status rejected), fixed inverted CGR-06 liveness table cell in .01, and added §50.0 + three-field close-out
  checks and failure rows in .04. Wording: reflowed two 119-char container lines and clarified `journey/policy: null` on
  .01–.04. 0 dropped tokens.
- BD-070 (4 children) [substantive]: checked live container, children, archive and §4.4, §29.6
  (`FCHEM-SUB-CAMPAIGN-UNAPPROVED`), §46.6, §46.8, §53.0 rules 2–5, §53.2 (`OPEN-OWN-02`), §54.13, §55.1, §56.0, §56.3,
  §56.6, `ADR-100`, `ADR-102`, `D-001`; R6 .01 per-run envelope and .01/.03 Inputs edits verified. BD-070.01: added a
  row-content check in `## Tests` verifying the written `OPEN-OWN-02` register row states
  `FCHEM-SUB-CAMPAIGN-UNAPPROVED`, dry-run feasibility only, all default/answer clauses, `OPEN-VV-12`, deadline and
  `BD-001` packet hash, and cross-referencing `BD-602` (`G-SUB-102`) for runtime enforcement (one item). BD-070.02:
  aligned E2E JSON-lines schema with `BD-018.06` (`stage` `ruling/adr` or `ruling/default-governs`, `outcome` `PASS` or
  `PENDING` instead of non-schema `adr`/`default-governs`, `journey/crate/colour/policy: null`) and cited §56.6 in step
  3 (one item). Wording: reflowed three >118-char container lines; .04 noted non-build record readers `BD-142.13` and
  `BD-174.05` and `journey/crate/policy: null`. .03 unchanged. 0 dropped tokens.
- BD-071 (6 children) [substantive]: checked live container, children, archive and §33.2, §44.3, §48.14, §51.1
  (`KILL-PORT-02`), §53.0 rules 2–4, §53.2 (`OPEN-OWN-03/-07/-09/-13 (c)(d)(e)`), §54.0 rule 7, §54.10, §54.13, §55.1,
  §56.0, §56.3, `ADR-016`, `D1P-022`; R6 container Corrections, validity tests, `KILL-PORT-02` order test and split
  licence row verified. BD-071.05: resolved `## Done when` and `## Evidence` contradiction with `D1P-022` and acceptance
  items 4 and 6 — a ruled tier move either cites passing `check-corpus-licenses` output or is recorded pending
  `BD-054`/`BD-056`'s rerun with the fail-closed default still governing (non-blocking hand-off, never blocking on
  non-ancestor `BD-054`; one item). BD-071.03: aligned `KILL-PORT-02` order-check result with §54.0 rule 7's three
  separate status fields matching `BD-068.05` (`CriterionNotMet/Inconclusive/Shelve` on out-of-order crate;
  `CriterionMet/Inconclusive/Continue` on honest order; one item), plus `BD-018.06` log fields (`journey/crate/colour/policy:
  null`, `outcome` in `{PASS, PENDING, FAIL}`) on .03 and .05. .01, .02, .04, .06 unchanged. 0 dropped tokens.


- BD-072 (3 children) [substantive]: checked live container, children, archive and §37.4, §44.3–§44.4, §50.1–§50.2,
  §51.1, §53.0–§53.1 (`OPEN-RUNG-17`, `OPEN-WEDGE-08`), §54.0 rule 7, §56.0 rule 6, §56.3–§56.4 (`BD-119`); R6 wording
  edits verified. BD-072.03: resolved Step 2 self-contradiction against live plan edge `BD-119 -> BD-072` (`BD-119` is
  an M1 build bead allowed by `OPEN-RUNG-17`'s default) — verifies §56.0 rule 6 instead (no M0 build bead depends on
  BD-072, and closing by month 2 on ADRs or dated default records leaves BD-119 unblocked to read which pilot half may
  run; one item). Wording: container atlas-freeze gloss, .01 complete Plan references, .02 BD-001.02 Input and `[U]`
  ADR number, and `journey/crate/refusal/policy: null` on .01–.03. 0 dropped tokens.
- BD-073 (6 children) [substantive]: checked live container, children, archive and §33.2–§33.3, §33.6 (`INV-DATA-08`),
  §34.1–§34.2, §34.4–§34.7 (`OPEN-DATA-11/-12`, `OPEN-OWN-06`), §37.5 (`G-WEDGE-00` row 9), §49.1, §49.3 rule 2,
  §50.0–§50.1 (`G-DATA-17`), §53.2 (`OPEN-OWN-05/-06`), §54.1, §55.1, §56.0, §56.3–§56.4; R6 .04/.05 edits verified.
  BD-073.03 & .04: replaced invented M0 `gate registry under docs/delivery/` with §50.0/§49.1/§49.3 rule 2
  candidate-bound registry `gate_evidence` (`fchem-claims.json` if BD-059 is closed or `[U: staged]` since BD-059 is
  outside ancestry per §54.1), added candidate-revision/execution-input-digest staleness checking (`PENDING`) with 8th
  negative control `record-commit-stale`, and updated .04's stale title (and container Decomposition row 4) removing
  `licence-map.toml hash` (one superseding item on .03, one item on .04). BD-073.01, .02, .04: added BD-013.03
  (surveyed flagship-observable source register) beside BD-013.02. BD-073.06: updated condensed `OPEN-OWN-06: no lab`
  to live §34.5 R6X ED-16 default (wet-lab spend zero; `Estimated` ceiling until a prospective lab batch or qualified
  `BlindedArchive` partner passes §34.6; one superseding item). Wording: .02 CC-BY-only `≥ 6`, separate
  touch/absorption (`OPEN-OWN-05`) and unmapped-licence row; .05 `§34.6`; `crate/refusal/policy: null` on .01–.06. 0
  dropped tokens.
- BD-074 (6 children) [substantive]: checked live container, children, archive, COVERAGE_CLOSURE (`NONGOAL-02`) and
  §0.2, §4.2 (`NONGOAL-02`), §37.5, §47.5, §48.8 (`CG5-03`), §48.10 (`CGR-05/-06/-07`), §48.13, §49.3 rule 2,
  §50.0–§50.1, §54.2, §56.0, §56.3, App. J; R6 .01/.02/.04/.05 edits verified. BD-074.02: added planned five-field
  `CHECKS.md` entries for unordered M0 `xtask` peers BD-060 (`CGR-05` tolerance ratchet `PD-56/-451/-452`; `CGR-07`
  non-deletion `PD-58`) and BD-062 (`CG5-03` libm/`powi` lint `PD-41`) so .03 subcommand enumeration stays green
  regardless of merge order (one item). BD-074.01: noted ancestor BD-059 (`fchem-claims.json` via BD-064) owns M0
  claim-row `gate_evidence` (§50.0) without replacement by `docs/delivery/records/`, and added 3rd planted control
  `stale-revision` (`PENDING`, §50.0/§49.3 rule 2; one item). Added five missing ancestor-input edges
  `BD-074.02 -> BD-064.06, BD-064.07` and `BD-074.05 -> BD-064.01, BD-064.02, BD-064.08` (updating container
  Decomposition table) and added `crate:xtask` to container BD-074 matching .03. Wording: .03 BD-064.06 Input, .05
  BD-024 Input/Plan ref, .06 rerun `check-maturity`, and `crate/refusal/policy: null` on .01–.03/.05/.06. .04
  unchanged. 0 dropped tokens.
- BD-192 (4 children) [substantive]: checked live container, children, archive, COVERAGE_CLOSURE (`RISK-04`) and §37.5
  (`G-WEDGE-00` row 5), §42.7 (`G-SUB-02`), §49.3 rule 2, §50.0–§50.1 (`G-SUB-02`), §51.1 (`KILL-WEDGE-01`,
  `KILL-SUB-01`), §52.1 (`F4`), §52.2 (`RISK-04`), §54.0 rules 3/7, §54.1, §54.9, §55.1, §56.0, §56.3, `ADR-012`,
  `DR-X2-01/-02`, `E036`, `D-004`; R6 `UNMEASURED-KILLED` edits checked (reopened R6's portfolio-action target against
  live §51.1/`ADR-012`). BD-192.03 & .04: superseded R6 item 8's `Stop on in-process consumption of Cx-bearing crates`
  (already barred by `ADR-012`) with `Stop` on direct `fs-qty` consumption from FrankenSim (activating `KILL-SUB-01`'s
  lift of `fs-qty`; L3 in worker; never in-process `Cx`-bearing crates), added mandatory §54.0 rule 7 six-field `scope`
  tuple (rejected if missing), added §50.0/§49.3 rule 2 candidate-revision and artefact-digest staleness (`PENDING`)
  checks on the staged M0 record, and clarified append-only post-week-2 measurement rows beside an immutable week-2
  `UNMEASURED-KILLED` record (one superseding item on .03, one item on .04). BD-192.02 & .01: fixed pre-BD-017
  memberless-main `PENDING` deadlock per §50.1 `G-SUB-02` (record 0-member main `NotApplicable`, measure
  `tests/admission-smoke/` and present membered workspaces, unit-tested; .01 clarifies pre-BD-017 rebuild target; one
  superseding item on .02). Wording: container `RISK-04` Coverage closure/Decomposition note, .03 BD-192.02 RISK-04
  Inputs, and `crate/refusal/policy: null` on .01–.04. 0 dropped tokens.
- BD-601 (14 children) [substantive]: checked live container, children, archive and §46.1, §46.6–§46.7, §48.2
  (`CGR-06`), §49.1, §49.3 rule 2, §50.0, §50.4 (`G-PORT-102`), §53.1–§53.2, §54.0 rules 7–8, §54.15–§54.16, §55.1,
  §56.0–§56.1, §56.3, §56.7, `ADR-116`, `ADR-117`, `R6X E16`; R6 .01/.13 edits verified (reopened R6's .04 bare `case
  count is [U]`). BD-601.04, .01, .02, .03, .05: replaced bare `case count is [U]` in .04 with a std-only deterministic
  seeded PRNG loop (`xtask` std-only, BD-017) over `[U: default 256 cases]` within enumerator cap `[U: default ≤ 10
  operations]` (§56.0 rule 3; one superseding item), moved .02's descendant-wait `science -> resource` metamorphic
  check into .04 and .03's schedule-date OPEN-monotonicity check into .05 (keeping deterministic input-set monotonicity
  in .03), and gave .01 a std-only seeded Fisher-Yates permutation loop `[U: default 64 permutations]` (one item each
  on .01/.05). BD-601.14: wrote the candidate-bound M0 `G-PORT-102` gate record in BD-600's `plan/spec/` schema
  (carrying §49.1/§50.0 `gate_evidence` fields for BD-075/`fchem-claims.json`, §49.3 rule 2 candidate-binding, §54.0
  rule 7 six-field `scope` + three status fields, and planted+honest outcomes across .04, .06, .08–.12, .13; one item).
  BD-601.08, .09, .12: made CGR-06 two-directional liveness explicit with failing planted defective schedules/outputs
  alongside passing honest controls (fixing .12's zero-failing-plant gap; one item each on .08/.09, one superseding
  item on .12). Wording: reflowed 2 container lines, completed .01 §54.16 resource-class bead lists, and clarified
  `refusal/policy: null` on .01–.05, .08, .09, .12, .14. .06, .07, .10, .11, .13 unchanged. 0 dropped tokens.

- BD-075 (10 children) [substantive]: checked live container, children, archive and §7.2 (A10), §37.5 (`G-WEDGE-00`),
  §49.1, §49.3 rule 2, §50.0, §50.1–§50.3, §51.1 (`KILL-WEDGE-05`), §54.0 rules 2/5/7, §54.2, §56.0, §56.3; R6
  .01/.03/.05/.06/.09/.10 edits checked. BD-075.06: added all nine omitted §50 M0-due ancestor gates per §54.0 rule 2
  (`G-SUB-100` build `BD-003`, `G-SUB-101/-102` pre-ruling `BD-602`, `G-SUB-103` direct blocker `BD-603`, `G-SUB-105`
  `BD-605`, `G-SUB-106` static `BD-019`, `G-VV-102` `BD-600`, `G-VV-103` `BD-604`, `G-GYM-09` M0 A-1 `BD-050`),
  checked complete against `BD-600.12` with planted-omission unit check (one item). BD-075.10: fixed blanket
  `journey/policy: null` contradicting .07 (`journey = J-B-01` on check-3 rerun, `policy` = §7.2 A10 fingerprint on
  check-2 rerun over live `fchem-admit` K-VER handles, `null` elsewhere; one superseding item). BD-075.09: added
  planted-omission checks for the four remaining §54.0 rule 5 lists (`gates green/red/pending`, `G-SUB-06` crates
  on/off receipts, `G-SUB-07` LOC vs budget, `KILL-VV-06` root causes; one item). BD-075.01: bound M0 `gate_evidence`
  entry in `registries/fchem-claims.json` (checked by `check-chem-claims`, ancestor `BD-059`; §49.3 rule 2, §50.0)
  beside `docs/delivery/G-WEDGE-00.md` (one item). BD-075.05: used exact §54.0 rule 7 `NotApplicable` for
  `KILL-WEDGE-05`'s M2-only `G-DUR-80 (e)` arm, never `CriterionMet` (one item). Wording: `crate = null` (or `xtask`)
  and `BD-018.06` `LOG_SCHEMA.md` outcome tokens on .01/.03/.05/.06/.09/.10. .02, .04, .07, .08 unchanged. 0 dropped
  tokens.
- BD-077 (12 children) [substantive]: checked live container, children, archive and §22.3–§22.4, §29.6, §37.2
  (`INV-WEDGE-01`), §42.5, §43.2, §43.6, §44.2, §44.4 (`G-SUB-07`), §44.5, §45.1, §45.5, §48.2, §48.9 (`G-VV-CGX-07`,
  `PD-50`), §49.3 rule 2, §50.0–§50.1 (`G-WK-04`, `G-WK-100`), §53.1 (`OPEN-SUB-102`), §56.0 rules 3/5, §56.4, App. K
  (`INV-WK-04`, `INV-WK-08`, `PD-483`); R6 .01/.04/.05/.07/.08/.09/.12 edits verified. Container, .08, .09, .12:
  aligned `gate_evidence` with §50.0 L12188 (outside `BD-084` descendants → candidate-bound `docs/delivery/` `BD-063`
  form via `BD-059.04`, ingested by `BD-142`, stale-revision `PENDING` checks; one superseding item on .08/.09, one
  item on .12). BD-077.08 & .09: appended §48.2 `crates/fchem-wire/CONTRACT.md` `## Conformance tests` rows
  (`G-VV-CGX-07`/`PD-50`, `INV-WK-08`, `G-WK-04`/`G-WK-100` codec arms; never re-declaring `BD-505`'s `GateKind`),
  verified by `check-contracts`. BD-077.10: expanded `## Determinism class` to all five §45.5 properties (`ExactValue`
  on framing/BLAKE3 only, never binary64 payloads per `PD-483`; `Proof`; `same-isa` under `OPEN-SUB-102`; `None`;
  tested ISAs only) and recorded §45.1 `ExecutionReceipt` exclusion from replay contracts (one item). BD-077.05:
  relaxed step 3 so `RunOutcome::Refused { code }` accepts any canonical §29.6 `FCHEM-<AREA>-<CODE>` (`FCHEM-WK-*` on
  wire/worker per `INV-WK-04`; `FCHEM-PROT-*`/`FCHEM-SUB-*`/etc. per §22.3–§22.4; unit-tested on `FCHEM-WK-BUDGET` and
  `FCHEM-PROT-OUT-OF-BAND`; one superseding item). BD-077.02/.03/.06/.07: added concrete numeric `[U: default 1,000
  cases]` (and `60 s` per fuzz target + `G-SUB-10`/`G-WK-04` dev-dep note on .06), BLAKE3 seed-config hash in `inputs`,
  and verbatim `FCHEM-WK-FRAME-MALFORMED` in .02 Tests/Done when (one item each). BD-077.11: renamed `[U]` Rust test
  filename from `e2e_j0_touch_request.rs` to neutral `crates/fchem-wire/tests/e2e_thermal_worker_request.rs`
  (`INV-WEDGE-01`; one item). BD-077.12: reruns all four seeded properties (.02/.03/.06/.07) and restricts LOC
  `DEBT-nnn` strictly to correctness/security/data-integrity (`1.15 × target_high` ceiling). Wording: `crate/policy =
  null` on .02/.03/.05–.12 and .10 `stage = doc/check-contracts`. .01, .04 unchanged. 0 dropped tokens.
- BD-078 (8 children) [substantive]: checked live container, children, archive and §41.4–§41.7, §42.7 (`G-SUB-02`),
  §43.1, §43.4, §44.5, §47.5, §48.2, §49.3 rule 2, §50.0–§50.1 (`G-SUB-02`, `G-WK-04`), §54.3, §56.4, App. K
  (`INV-WK-09`, `DR-X5-10`); R6 .02/.04/.05/.06/.08 edits verified. BD-078.03: wired M1 §43.1 Tier B path deps
  (`fs-material`, `fs-thermal`, `fs-system`, `fs-matdb` L1 `[U default]`), path `asupersync` (`../../.deps/asupersync`)
  and `fchem-wire` (`../../crates/fchem-wire`) via `[workspace.dependencies]` inherited with `workspace = true` in
  `workers/fsim-worker/fchem-fsim-worker/Cargo.toml` (added to `Files`) so `cargo metadata --locked` resolves 1
  `asupersync`, 0 duplicate `fs-*` and compiles `fs-la` (one item). Container, .04, .05, .06, .08: aligned
  `gate_evidence` with §50.0 L12188 (`docs/delivery/` `BD-063` form, `BD-059.04`, `BD-142` ingest, stale-revision
  `PENDING` checks; one superseding item on .04/.05, one item on .06/.08) and required `cargo tree --locked` asserting
  unchanged `Cargo.lock` BLAKE3 (§47.5) on .04/.05. BD-078.06 & container: added `crate:fchem-wire` label and appended
  `G-WK-04`'s both-workspace §48.2 `## Conformance tests` row to `crates/fchem-wire/CONTRACT.md` (checked by
  `check-contracts` in .06/.08). BD-078.01: distinguished no-runner branch after `G-WK-00 PASS` (opens and builds on
  `BD-003`'s build path, `built 1, admitted 0`, §54.3) from `KILL-WK-03` gate (one item). Wording: .07
  `FRANKENSIM_DEPGRAPH_SALT` note; `crate/policy = null` and `LOG_SCHEMA.md` tokens. .02 unchanged. 0 dropped tokens.
- BD-079 (16 children) [substantive]: checked live container, children, archive and §29.6, §37.2 (`INV-WEDGE-01`),
  §41.7, §43.1–§43.2, §44.2, §44.4 (`G-SUB-07`), §45.5, §47.6, §48.10 (`CGR-06`), §49.3 rule 2, §50.0–§50.1
  (`G-WK-101`, `PD-251`), §56.0 rules 3/5, §56.4; R6 .01/.03/.05/.12/.14/.16 edits verified. BD-079.01, .06–.09, .16:
  resolved .01's build-order impossibility (`Describe` unit test checks registered-so-far paths + test-registered stub
  with five capability fields; .06–.09 register/unit-test their own paths matching .05; .16 verifies all five M1
  law-path families; one superseding item on .01, one item on .06–.09/.16). BD-079.16: superseded worker-only LOC check
  to enforce §44.4 `G-SUB-07` (`BUDGET-AMEND-nnn` / correctness-security-data-integrity `DEBT-nnn`, `1.15 × target_high`
  ceiling) on both `fchem-fsim-worker` (`4–8k`) and `xtask` (`3–6k`, §44.2). BD-079.04, .14, .01, .13, .15: closed all
  five pre-scan `FCHEM-*` Failure-modes-vs-Tests gaps (.04 verbatim `FCHEM-WK-DETERMINISM-UNMET/-BUDGET/-UNSUPPORTED-ASSAY`;
  .14 verbatim `PD-251`/`§47.6`/`FCHEM-WK-ATTESTATION` arms + fixed binary-crate `xtask` library-dep hazard so `BD-081`
  invokes `xtask worker-attest --verify` as subprocess or shared `fchem-wire` helper; .01/.13/.15 parity notes; one
  item each on .04/.13/.14). BD-079.15: renamed `[U]` Rust test filename from `tests/e2e_j0_touch_worker.rs` to neutral
  `workers/fsim-worker/fchem-fsim-worker/tests/e2e_thermal_worker.rs` (`INV-WEDGE-01`), placing bead-owned fixture
  under `tests/fixtures/thermal_worker/` (one item). Wording: container Evidence reconciled with R6 Corrections
  (`docs/delivery/` `BD-063` form); .02/.04/.06/.08 BLAKE3 seed-config hash in `inputs`; .10/.11 main-side `fchem-vv`
  fitter invocation clarity and `crate/policy = null`. .03, .05, .12 unchanged. 0 dropped tokens.
- BD-183 (11 children) [substantive]: checked live container, children, archive and §42.6, §44.2 row 24, §44.4
  (`G-SUB-07`), §44.5, §45.1, §45.5, §46.1, §46.3, §46.6, §48.2, §49.3 rule 2, §50.0–§50.1 (`G-SUB-08/-09/-100`),
  §51.1 (`KILL-SUB-03`), §53.1 (`OPEN-SUB-102`), §54.0 rule 7, §56.0 rules 3/5, §56.4; R6 .01–.09/.11 edits verified.
  Container, .01–.08, .11: added missing `crates/fchem-runtime/CONTRACT.md` updates — .01–.05 (and .07 planner) add
  five-property §45.5 `## Determinism class` rows (`same-isa` under `OPEN-SUB-102`; .03/.05 mark OS RSS/CPU/wall
  diagnostics outside replay contracts per §45.1, never `ExactValue`, with ADR-100 `## No-claim boundaries`), .06–.08
  append §48.2 `## Conformance tests` rows (never re-declaring `BD-505`'s `GateKind`) plus `BD-059.04`/`BD-063` inputs
  and stale-revision `PENDING` checks (.07 adds `docs/delivery/` `gate_evidence` to `Files`), .11 reruns `xtask
  check-contracts` and `check-scope`, and container Evidence lists .06–.08 `docs/delivery/` records + `CONTRACT.md`
  (one item each on .01–.08/.11). BD-183.08: replaced bare `N seeds` with concrete `[U: default N = 256 seeds per
  nightly sweep]` (§56.0 rule 3) and kept `inputs` strictly BLAKE3 hashes (`b3:...` of seed-list/config record; literal
  seeds in extra field/failure print; .01–.05 aligned). BD-183.09: added §54.0 rule 7 scope + three separate status
  fields to `KILL-SUB-03` for `macos-dev` (`CriterionNotMet` hard memory / `Unavailable` unrun arms; `Inconclusive`,
  never `Disproven`; `Stop` unbounded `macos-dev` jobs + `Shelve`/re-entry `G-SUB-100 PASS` for live arms) with planted
  checks (one item). BD-183.11: added explicit §44.4 `G-SUB-07` LOC step/failure row (`2–5k`, `BUDGET-AMEND-nnn` /
  correctness-security-data-integrity `DEBT-nnn`, `1.15 × target_high` ceiling) and `crate = null` (.09/.11). .10
  unchanged. 0 dropped tokens.

- BD-606 (15 children) [substantive]: checked live container, children, archive and §42.8, §44.2 row 24, §44.4
  (`G-SUB-07`), §44.5, §45.1, §45.5, §46.1–§46.8, §48.2, §49.3 rule 2, §50.0–§50.1 (`G-SUB-09`, `G-SUB-100/-105/-106`,
  `G-SUB-112`), §53.1 (`OPEN-SUB-102`), §56.0 rules 3/5, §56.4; R6 .01–.15 edits verified. BD-606.01, .02, .03, .06,
  .08, .12: replaced bare `[U: default a named constant]` with concrete numeric defaults (`256 cases` on .01/.02/.03/
  .06/.08; `64 cases` on .12) and hashed the canonical seed/config record (`b3:...`) into `inputs` (`BD-018.06`;
  literal seed printed on failure, §56.0 rule 3; one item each). BD-606.01, .02, .03, .05, .06: added five-property
  §45.5 `## Determinism class` rows in `crates/fchem-runtime/CONTRACT.md` (`same-isa` fail-closed default under
  `OPEN-SUB-102`; .05/.06 mark OS-sampled RSS/CPU/wall and cooperative counters outside replay contracts per §45.1,
  never `ExactValue`). BD-606.08–.12: appended §48.2 `## Conformance tests` rows to `crates/fchem-runtime/CONTRACT.md`
  (never re-declaring `BD-505`'s `GateKind`) with `BD-059.04` candidate binding and both-ways stale-revision `PENDING`
  checks (one item each). BD-606.11, .12: closed Failure-modes-vs-Tests gaps (`FCHEM-SUB-HOST-UNQUALIFIED` and
  `FCHEM-SUB-CAMPAIGN-UNAPPROVED` verbatim on .11; `FCHEM-SUB-RUNTIME-PROFILE` verbatim on .12). BD-606.13: resolved
  forward-dependency impossibility against non-ancestor `BD-108` (`fchem-cli`) by driving a bead-owned fixture child
  binary inside `fchem-runtime` (matching §56.4 `BD-183`; `fchem` internal exec mode binds once `BD-108` lands; one
  superseding item). BD-606.15: superseded LOC item with §56.0 rule 5 / §44.4 verbatim (`BUDGET-AMEND-nnn` first past
  100 % `target_high`, `DEBT-nnn` only for correctness/security/data-integrity fixes, `1.15 × target_high` ceiling),
  added `cargo xtask check-contracts`, and set `crate = null`. Container, .04, .07, .14 unchanged. 0 dropped tokens.
- BD-081 (18 children) [substantive]: checked live container, children, archive and §43.2–§43.4, §44.2 row 21, §44.4
  (`G-SUB-07`), §44.5, §45.1, §45.5, §46.6–§46.7, §47.3, §47.7 rule 4, §48.2, §48.7 (`CG4-03/-04`, `PD-37`), §49.3
  rule 2, §50.0–§50.1 (`G-WK-05`, `G-WK-100`, `G-SUB-09`, `G-SUB-106`, `CGX-07`), §51.1 (`KILL-WK-03`), §53.1
  (`OPEN-SUB-102`), §54.0 rule 7, §56.0 rules 3/5, §56.4; R6 container and .01–.18 edits verified. Container & .12:
  added missing sibling build-order edge `BD-081.12 -> BD-081.09` (live killed-worker fault and live CG4-03 arm need
  attested worker spawn/process transport). BD-081.01–.08, .10, .13, .14: replaced bare `[U]` property case counts with
  concrete numeric defaults (`256 cases`; `64 seeds` on .13) and hashed canonical seed-config/seed-list records
  (`b3:...`) into `inputs` (`BD-018.06`; §56.0 rule 3). BD-081.01, .02, .04, .05, .06, .08, .09, .10 (plus conditional
  .07): added five-property §45.5 `## Determinism class` rows to `crates/fchem-fsim-client/CONTRACT.md` (`same-isa`
  under `OPEN-SUB-102` / `one-host` for OS transport; never `ExactValue` on live timings/RSS per §45.1). BD-081.11–.16:
  appended §48.2 `## Conformance tests` rows (`G-WK-05`, `CG4-03`/`CG4-04`/`PD-37`, `G-SUB-09`, `G-WK-100`,
  `G-SUB-106` pipe, `CGX-07` re-import; never re-declaring `BD-505`'s `GateKind`). BD-081.04: replaced `"per-session
  secret"` with ephemeral per-session epoch token/nonce (never persisted/logged; `0600` local Unix socket; §47.3 /
  §47.7 rule 4 cooperative binding) and echoed .03's `KILL-WK-03` deferral (.04/.05). BD-081.14, .15, .16: closed
  Failure-modes-vs-Tests gaps (`FCHEM-WK-FRAME-LIMIT/-SESSION-STALE/-VERSION-MISMATCH/-FRAME-MALFORMED` on .14;
  `FCHEM-WK-VERSION-MISMATCH` on .15; `FCHEM-SUB-HOST-UNQUALIFIED` + `Unavailable` deferral on .16). BD-081.16:
  superseded literal `RunOutcome::Cancelled { reason, completed }` to match .08's `BD-077.05` `RunOutcome`, noted
  bead-owned fixture before `BD-130`, and kept runtime deps strictly `wire, runtime` (`BD-053.02` NL-08 via
  dev-dep/CLI). BD-081.17 (& .11/.12/.14/.15/.16): required §54.0 rule 7 three separate status fields (`Unavailable` /
  `NotApplicable`, `Inconclusive`, `Shelve`/`Stop`) with planted checks and `crate = null`. BD-081.18: reran `xtask
  check-contracts`, echoed §50.0 `docs/delivery/` `BD-063` form (including `CGX-07`) in Evidence, and set `crate =
  null`. 0 dropped tokens.
- BD-082 (11 children) [substantive]: checked live container, children, archive and §43.1, §43.4, §44.2 (`xtask` row),
  §44.4 (`G-SUB-07`), §46.7, §49.3 rule 2, §50.0–§50.1 (`G-WK-01`, `G-WK-05`, `G-WK-07`, `G-SUB-106`), §56.0 rules 3/5,
  §56.4, ADR-112; R6 container and .01/.03–.11 edits verified. BD-082.02 (missed by R6): aligned `gate_evidence` with
  §50.0 (`docs/delivery/` `BD-063` form, `BD-059.04`, ingested by `BD-142` at M1 exit, stale-revision `PENDING` check),
  fixed step 2 `[U]` default to drive verdict/score refusal via `BD-081.02` + `BD-048`/`BD-059`/`BD-082.01` fixtures
  without waiting on non-ancestors `BD-090`/`091`/`094`/`095`, and enumerated all four §43.4 blockers plus both planted
  diagnostic rows in Unit tests (one item). BD-082.05: restored omitted `ts, run, git_rev, inputs` and `policy = null`
  in step 3 and decoupled from parallel sibling .07 (.09/.11 pair `G-WK-07` timings beside .05's science receipt,
  preserving ADR-112 separation; one item). BD-082.01, .03: specified std-only seeded PRNG loop in std-only `xtask`
  (§44.4) with canonical seed-config BLAKE3 hash in `inputs` (.04/.08 also). BD-082.08: populated blank Design row 2
  Planted cell and added violated hard-`ResourceContract` negative test matching Acc #2 (one item). BD-082.11:
  superseded LOC item to run `xtask loc` on `xtask` (`3–6k`, §44.2, covering .01 & .03) under §56.0 rule 5 / §44.4
  verbatim (`BUDGET-AMEND-nnn` first, `DEBT-nnn` only for correctness/security/data-integrity fixes, `1.15 ×
  target_high` ceiling) and set `crate = null` (.09/.10/.11). Wording: container Plan refs add `BD-300`; .06 echoes
  `G-SUB-106` pipe and `G-WK-05`; all .01–.11 clarify `policy = null` (digests in `inputs`). 0 dropped tokens.
- BD-084 (12 children) [substantive]: checked live container, children, archive and §42.3, §44.2 row 23, §44.4
  (`G-SUB-07`), §44.5, §45.5, §48.2, §49.3 rule 2, §50.0 (`L12188`), §50.1 (`G-SUB-103`, `G-SUB-104`, `G-SUB-107`,
  `PD-482`, `PD-484`), §53.1 (`OPEN-SUB-101`, `OPEN-SUB-102`), §56.0 rules 3/5, §56.4; R6 edits verified except
  reopened on §50.0 `L12188`. Container, .06, .08, .12: **reopened R6 on §50.0 `L12188`** — `BD-084` itself is outside
  `BD-084`'s descendants (and .06/.08 cannot write into `fchem-ledger` before store qualification), so both close on
  candidate-bound `docs/delivery/` `BD-063` records (`BD-059.04`) ingested by `BD-142` at M1 exit, with both-ways
  stale-revision `PENDING` checks; container and .12 Evidence list both .06 and .08 (one superseding item on .06/.08,
  one item on .12). Container & .09/.10/.11: added four missing sibling build-order edges (`BD-084.09 -> BD-084.04`,
  `BD-084.09 -> BD-084.06`, `BD-084.10 -> BD-084.06`, `BD-084.11 -> BD-084.06`). BD-084.01–.05, .07, .09: added
  five-property §45.5 `## Determinism class` rows to `crates/fchem-ledger/CONTRACT.md` (`ExactValue`, `Proof`,
  `same-isa` under `OPEN-SUB-102` / `one-host` for OS `sync_all`, `None`, APFS + qualified rch Linux FS). BD-084.06,
  .08: appended §48.2 `## Conformance tests` rows (never re-declaring `BD-505`'s `GateKind`). BD-084.06, .11: closed
  `FCHEM-SUB-STORE-UNQUALIFIED` Failure-modes-vs-Tests gaps; .06 wired nightly per-FS sweep in `docs/delivery/CI.md`
  (§50.1) and distinguished exhaustive vs seeded bounds. BD-084.08: replaced bare seed count with concrete `[U: default
  64 seeds]` + seeded schedule/stall generator + BLAKE3 seed-list hash in `inputs` + both-ways lab-report check
  rejecting `"all interleavings"`. BD-084.12: reran `xtask check-contracts`, superseded LOC item with §56.0 rule 5 /
  §44.4 verbatim, and set `crate = null`. All .01–.12 clarify `policy = null` (and BLAKE3 seed-config hash in `inputs`
  on .01–.04/.07/.09). 0 dropped tokens.
- BD-675 (10 children) [substantive]: checked live container, children, archive and §42.3, §44.2 row 23, §44.4
  (`G-SUB-07`), §44.5, §45.5, §48.2, §49.3 rule 2, §50.0 (`L12188`, confirmed direct `BD-084` descendant ->
  `fchem-ledger` gate record), §50.1 (`G-SUB-104`, `PD-485`, `PD-486`), §53.1 (`OPEN-SUB-102`), §54.0 rule 7, §56.0
  rules 3/5, §56.4, ADR-104; R6 container and .01–.10 edits verified. BD-675.01, .05, .06: set concrete `[U: default 256
  cases]` property counts and hashed canonical seed-config records (`b3:...`) into `inputs` (`BD-018.06`; §56.0 rule
  3). BD-675.01, .03: added full five-property §45.5 `## Determinism class` rows in `crates/fchem-ledger/CONTRACT.md`
  (`OPEN-SUB-102` `same-isa`), fixed .03's bare `CONTRACT.md` path + Design step, and carried archive token `ADR-104`
  in .01. BD-675.07: appended §48.2 `## Conformance tests` rows (`G-SUB-104` restoration arm; noting `PD-485`/`PD-486`
  belong to `BD-607`/`BD-608`; never re-declaring `GateKind`), closed `FCHEM-SUB-STORE-RESTORE-INCOMPLETE` and
  `FCHEM-SUB-CAMPAIGN-UNAPPROVED` Unit-test gaps, and added both-ways stale-revision `PENDING` check on the
  `fchem-ledger` gate record (one item). BD-675.03, .08: closed `FCHEM-SUB-STORE-RESTORE-INCOMPLETE`
  Failure-modes-vs-Tests gaps (.08 also clarified `BD-018.06` extra digest fields). BD-675.09: required §54.0 rule 7
  three separate status fields (`Unavailable`/`OperationallyBlocked`, `Inconclusive`, `Shelve` with reopen conditions)
  with planted checks and `crate = null`. BD-675.10: reran `xtask check-contracts`, verified .07's candidate-bound
  `fchem-ledger` gate record at closing revision, and set `crate = null`. Container, .02, .04 unchanged. 0 dropped
  tokens.

- BD-086 (11 children) [substantive]: checked live container, children, archive and §6.3 (`RunReceiptRef`), §22.2
  (L4659–4690), §23.1–§23.3, §24.3, §29.6, §37.1–§37.2 (`INV-WEDGE-01/-02`), §44.2 row 18, §44.4–§44.5, §45.1, §45.4,
  §45.5, §48.2, §50.0 (`L12188`, outside `BD-084` -> `docs/delivery/` `BD-063` form verified), §50.2 (`G-PROT-03`),
  §53.1 (`OPEN-SUB-102`, `OPEN-VV-07` L12746), §56.0 rules 1–5, §56.4, App. K (`PD-442`, `PD-483`); R6 edits verified.
  Container & .09: added sibling serialization edge `BD-086.09 -> BD-086.08` for `crates/fchem-protocol/CONTRACT.md`.
  BD-086.01–.07: replaced bare `[U: case count]` with concrete numeric default `[U: default 256]` and hashed canonical
  seed-config record (`b3:...`) into `inputs` (`BD-018.06`; raw failing seed printed, §56.0 rule 3); .01 added explicit
  Unit bullet for missing-parameter `Stage` decode rejection + honest twin; .02 & container fixed `§44.5 table` ->
  `§45.1`/`§45.5`; .06 updated moved line cite (`L4659-4690`) and added fail-closed L4 layering default
  (`RunReceiptRef` §6.3 + opaque refs from allowed L0/L1 deps, no L4->L5 edge; Proposal `P-086-1`); .07 updated moved
  line cite (`OPEN-VV-07` L12746). BD-086.08: populated all five §45.5 `## Determinism class` columns (adding `Bound
  provenance`), removed stale `unfilled until CG5-01` deferral (`BD-062`/`BD-604` are M0 ancestors), separated exact
  structural/hash ops (`ExactValue`+`Proof`/`ExhaustiveDomain`) from binary64 extraction (`BoundedApproximation`, or
  `CertifiedEnclosure`+`VerifiedInterval` for `fs-ivl`, never `ExactValue`, `PD-483`), and applied `OPEN-SUB-102`
  single-ISA fail-closed cap (`same-isa`/`DeterministicPerIsa`). BD-086.09: appended §48.2 `## Conformance tests` rows
  (`G-PROT-03`, `PD-442`, test names; never re-declaring `GateKind`) to `crates/fchem-protocol/CONTRACT.md` + `xtask
  check-contracts`, asserted `FCHEM-PROT-CONFORMANCE-UNPINNED`, `-NO-PHYSICS`, `-KERNEL-CLOSED`, `-STATE-EFFECT`, and
  `-MUTATED` verbatim in `## Tests -> Unit`, and added `G-PROT-02`/`INV-WEDGE-01` fixture-only rule. BD-086.10:
  resolved `inputs` BLAKE3-hash clash (`BD-018.06`; source path in metadata/close reason), asserted
  `FCHEM-PROT-NO-ADHESION-LAW` and failing-card `FCHEM-PROT-*` in `## Tests`, and added `INV-WEDGE-01` filename rule.
  BD-086.11: added `cargo xtask check-contracts` to closing-revision rerun and set `crate = null`. 0 dropped tokens.
- BD-087 (11 children) [substantive]: checked live container, children, archive and §23.2, §29.6, §37.1–§37.2, §43.4,
  §44.2 (row 18 `fchem-protocol`; `xtask` row 3–6k), §44.4–§44.5, §45.0, §45.4, §45.5, §48.2, §48.14, §50.0, §50.2
  (`G-PROT-02`), §53.1 (`OPEN-SUB-102`), §56.0 rules 1–5, §56.4 (`BD-087`, `BD-136`); R6 edits verified. Container &
  .08: added sibling serialization edge `BD-087.08 -> BD-087.09` for `crates/fchem-protocol/CONTRACT.md`. BD-087.01:
  named `FCHEM-PROT-OUT-OF-BAND` verbatim in `## Tests -> Unit`. BD-087.02: named canonical
  `registries/fchem-enumeration-ratchet.json` in `## Files` and stated fail-closed stage-outside-set dispatch refusal
  default (`D1P-036`). BD-087.07: clarified canonical `{seed, case_count}` BLAKE3 hash in `inputs` (`BD-018.06`).
  BD-087.08: appended §48.2 `## Conformance tests` rows (`G-PROT-02`, `INV-PROT-01`; never re-declaring `GateKind`) to
  `crates/fchem-protocol/CONTRACT.md` (reconciling `crate:fchem-protocol`) + `xtask check-contracts`, and superseded
  unsupported `"BD-136 records it at HEAD"` (`G-PROT-02` is §50.2, not §48.14's 17 CG gates; `.08` binds closing
  revision, `BD-142` ingests at M1 exit). BD-087.09: populated all five §45.5 columns for all four kernels with exact
  per-property composition rules (numerical = weakest input, `PD-483`; bound provenance = weakest step; replay scope =
  weakest owner `INV-SUB-12`; stochastic estimand = declared per provider/op; portability = intersection), dropped
  stale `unfilled until CG5-01` deferral, and applied `OPEN-SUB-102` single-ISA fail-closed cap (`same-isa` /
  `DeterministicPerIsa`). BD-087.10: resolved `inputs` BLAKE3-hash clash, fixed tautological `INV-WEDGE-02` assertion
  to check stage input card/provider parameters, and added `INV-WEDGE-01` filename rule. BD-087.11: superseded LOC item
  to run `xtask loc` on both `fchem-protocol` (`8–15k`) and `xtask` (`3–6k`, §44.2) plus `cargo xtask check-contracts`
  under §56.0 rule 5 / §44.4 verbatim (`BUDGET-AMEND-nnn` first, `DEBT-nnn` only for correctness/security/data-integrity
  fixes, `1.15 × target_high` ceiling) with Design step, Failure row, and `crate = null`. .03–.06 unchanged. 0 dropped
  tokens.
- BD-088 (13 children) [substantive]: checked live container, children, archive and §16.8, §23.3–§23.5, §29.6, §30.5,
  §36, §38.1, §38.6–§38.8, §43.4, §44.2 (row 18 `fchem-protocol`, row 26 `fchem-vv`), §44.4, §45.5, §48.2, §48.5
  (`G-VV-CG2-01`, `PD-26†`), §48.14, §50.0, §50.2, §54.0 rule 7, §56.0 rules 1–5, §56.4, App. E.12; R6 edits verified
  except reopened on `.10`'s `PD-26†`. Container: rewrapped 164-char Clause coverage line 82 to `<= 118` chars and
  updated Plan refs. BD-088.01: added Unit test verifying authored `PROT-TACK-01` has zero admitted virtual bindings
  and refuses `FCHEM-PROT-NO-ADHESION-LAW` via `BD-086.05` gating, and updated 4 moved line cites (L4890, L4956, L3500,
  L13987). BD-088.02: replaced bare `"Refused"` with canonical §29.6 `FCHEM-ID-POOLED-METHOD` and
  `FCHEM-ID-MISSING-AXIS`, clarified §30.5 registry path/crate ownership (`Q-088-1`), and clarified seed-config hash in
  `inputs`. BD-088.03–.10: appended §48.2 `## Conformance tests` rows (`crates/fchem-protocol/CONTRACT.md` for
  .03/.06/.07/.08/.10; `crates/fchem-vv/CONTRACT.md` for worker arms .04/.05/.06/.07/.09/.10; never re-declaring
  `GateKind`) + `cargo xtask check-contracts`, added `fchem-gate-tolerances.toml` (`BD-058.03`, `INV-VV-02`) lookup on
  .03/.04/.05/.10, added §45.5 five-property `## Determinism class` rows (`OPEN-SUB-102` `same-isa`) on .06 and .08,
  and clarified seed-config hash in `inputs` on .07/.08/.09. BD-088.06: added App. E.12 unrounded 6-decimal GF-54
  reference (`21,798.024312 = 2,913.582865 + 3,054.153814 + 11,664.809840 + 4,165.477793 J/m²`) and 100 mm
  similarity-solution rear-face BC. BD-088.09: asserted `FCHEM-PROT-OUT-OF-BAND` verbatim on both GF-01's and Hongda's
  `2π–40π rad/s` bands via `LoweredModel::modulus_checked` in Unit tests. BD-088.10: **reopened R6 against live §48.5
  L11622–11623** — replaced `"no PD id [U]"` with **`PD-26†`** (moving one input past tolerance must fail, alongside
  .03/.04 plants), added label `crate:fchem-vv`, and split worker-backed GF-02b CG2-01 arm wiring into `fchem-vv` tests
  (keeping `fchem-protocol` free of `fchem-fsim-client`). BD-088.11: resolved `inputs` BLAKE3-hash clash (`BD-018.06`)
  and added `INV-WEDGE-01` filename rule. BD-088.12: added planted check for §43.4 `FCHEM-WK-NOT-ADMITTED` omission in
  `## Tests`, required §54.0 rule 7 three separate status fields, and set `crate = null`. BD-088.13: superseded LOC item
  to check both `fchem-protocol` (`8–15k`) and `fchem-vv` (`4–8k`, §44.2 row 26) plus `cargo xtask check-contracts`
  under §56.0 rule 5 / §44.4 verbatim, qualified `BD-136` to §48.14 `CG2-01`/`CG2-02`, and set `crate = null`. 0
  dropped tokens.
- BD-089 (12 children) [substantive]: checked live container, children, archive and §23.3–§23.5, §29.6, §36.1–§36.7,
  §37.5, §38.7, §43.4, §44.2 (row 18 `fchem-protocol`, row 26 `fchem-vv`), §45.5, §48.2, §48.6 (`CG3-05`/`PD-07`,
  `CG3-10`/`PD-32`/`PD-181`), §48.9 (`CGX-08`/`PD-51`), §48.14, §50.0, §54.0 rule 7, §56.0 rules 1–5, §56.4; R6 edits
  verified. BD-089.01, .02, .03, .05, .07: added five-property §45.5 `## Determinism class` rows in
  `crates/fchem-protocol/CONTRACT.md` (`OPEN-SUB-102` `same-isa`; .07 binary64 quadrature/tail-bound/onset ops declare
  `BoundedApproximation` or `CertifiedEnclosure`+`VerifiedInterval` per `PD-483`, never `ExactValue`) + `cargo xtask
  check-contracts`, and clarified seed-config BLAKE3 hash in `inputs` (.01/.02/.04/.05/.06/.07). BD-089.02, .04, .05,
  .06, .08, .09: appended §48.2 `## Conformance tests` rows (`fchem-protocol` for .02/.05/.08/.09 tack half; `fchem-vv`
  for worker arms .04/.06/.09 through-Tg half; naming `PD-51`/`PD-07`/`PD-32`/`PD-181`; never re-declaring `GateKind`)
  + `cargo xtask check-contracts`. BD-089.04: added unadmitted-worker `FCHEM-WK-NOT-ADMITTED` Unit test (naming
  blocker, no modulus, no `PASS`) and explicit §50.0 candidate-bound `docs/delivery/` `BD-063` arm record form checked
  stale both ways when `G-WK-01` passes. BD-089.05: named `PD-51` and canonical `FCHEM-PROT-RATE-EXTRAPOLATION` (never
  alias `FCHEM-REF-303`) verbatim in `## Tests -> Unit`. BD-089.06: added unadmitted-worker `FCHEM-WK-NOT-ADMITTED`
  Unit test, named `PD-07` and canonical `FCHEM-PROT-WLF-POLE` (replacing bare `"Refused"` in Failure modes & Tests),
  and read `1e-13` `log₁₀ a_T` tolerance from `fchem-gate-tolerances.toml` (`BD-058.03`, `INV-VV-02`). BD-089.08: named
  `PD-32`, `PD-181`, and `FCHEM-PROT-TAIL-UNBOUNDED` verbatim in `## Tests -> Unit`. BD-089.09: added label
  `crate:fchem-vv`, split `## Files` into `fchem-protocol` tack arm and `fchem-vv` worker through-Tg arm, and named
  `FCHEM-PROT-NO-ADHESION-LAW` and `FCHEM-PROT-THROUGH-TG` verbatim in `## Tests -> Unit`. BD-089.10: added
  `INV-WEDGE-01` filename rule and `BD-018.06` extension-field clarity. BD-089.11: added planted check for §43.4
  `FCHEM-WK-NOT-ADMITTED` omission in `## Tests`, required §54.0 rule 7 three separate status fields, and set `crate =
  null`. BD-089.12: superseded LOC item to check both `fchem-protocol` (`8–15k`) and `fchem-vv` (`4–8k`, §44.2 row 26)
  plus `cargo xtask check-contracts` and `1.15 × target_high` ceiling (§44.4), and set `crate = null`. 0 dropped
  tokens.
- BD-091 (14 children) [substantive]: checked live container, children, archive and §22.3, §25.1–§25.6, §25.8, §29.6,
  §32.3, §32.10, §38.5, §38.8, §44.2 row 19, §44.4–§44.5, §45.0–§45.1, §45.4–§45.5, §48.2, §50.0, §50.2 (`G-GYM-04`),
  §53.1 (`OPEN-SUB-102`), §53.2 (`OPEN-OWN-11`), §56.0 rules 1–5, §56.4, App. K (`PD-483`); R6 edits verified.
  Container & .12: added sibling serialization edge `BD-091.12 -> BD-091.11` for `crates/fchem-arena/CONTRACT.md`.
  BD-091.07: closed R6 Acceptance-vs-Tests gap by adding the missing 6th Unit bullet proving weight zero in a fit
  removes no run from run-outcome counts or controlled-comparison totals/denominators (§25.6), plus seed-config hash in
  `inputs`. BD-091.08: clarified `BD-087` kernel provider impl path in `## Inputs` and seed-config hash in `inputs`.
  BD-091.11: populated all five §45.5 `## Determinism class` columns per public op of `.01`–`.10` (superseding shorthand
  `"verdicts Deterministic"`), separating exact ops (`ExactValue`+`Proof`/`ExhaustiveDomain`), `fs-ivl` enclosures
  (`CertifiedEnclosure`+`VerifiedInterval`, never `ExactValue`, `PD-483`), binary64 ops (`BoundedApproximation` +
  `DifferentialHighPrecision`/`EmpiricalBenchmark`), and `NULL-0` kernel replay (§45.5 four composition rules), capped
  by `OPEN-SUB-102` single-ISA fail-closed default (`same-isa`/`DeterministicPerIsa`), with Failure-mode rows for
  `PD-483` and `OPEN-SUB-102`. BD-091.12: appended §48.2 `## Conformance tests` rows (`G-GYM-04`, `GF-06`, `GF-09`; no
  `PD-nn` in §50.2; never re-declaring `GateKind`) to `crates/fchem-arena/CONTRACT.md` + `cargo xtask check-contracts`,
  asserted `FCHEM-GYM-GRID-INFINITE`, `-JOINT-UNBUDGETED`, `-GRID-SCOPE`, and `-NULL-MISSING` verbatim in `## Tests ->
  Unit`, and clarified seed-list hash in `inputs`. BD-091.13: asserted all three codes verbatim in `## Tests`
  (`FCHEM-GYM-GRID-INFINITE`, `FCHEM-GYM-THRESHOLD-UNSET`, and pre-G-WK-01 worker stage `Refused(FCHEM-WK-NOT-ADMITTED)`
  with cell reason `refused`, verdict `Indeterminate`, journey green, §38.8 step 5), plus `INV-WEDGE-01` filename rule
  and `BD-018.06` extension-field clarity. BD-091.14: added `cargo xtask check-contracts` to closing-revision rerun and
  set `crate = null`. .01–.06, .09, .10 unchanged. 0 dropped tokens.


## Concurrent edits
None. A snapshot comparison (`start_snapshot.json` vs live `.beads/issues.jsonl` across all 3,052 issues, 614 in
partition) recorded zero concurrent edits by other agents inside or outside `R7_agy_p7.txt` during this session.
(Two untracked stray files `BD-111.05` and `BD-119.02` and a modified `docs/delivery/beads_graph.json` outside this
partition were already present in the working tree and were left untouched per RULE 1.)

## Questions
Every question below carries an explicit fail-closed default applied in the beads:

1. **Q-B1-01 (`BD-553.06` clean-clone isolation vs `OPEN-SUB-12` owner-host `rch` path restriction, C059):** Under
   `OPEN-SUB-12`'s default (§53.1), CI runs on the owner's host through `rch`, which refuses consumers outside
   `~/projects` (C059, §46.5), while same-user Unix permissions on the owner's host still allow reading the author's
   home directory even with a fresh `$HOME` (§47.3). **Fail-closed default:** Run `BD-553.06`'s clean-clone job on an
   isolated runner, container, or separate unprivileged Unix user where the author's home is genuinely unreadable
   (building `xtask --locked` through `rch` as required, and executing the clean-clone verification in the isolated
   environment); if no isolated environment exists, record `G-DATA-94` as `Unavailable` / red rather than weakening the
   isolation check.
2. **Q-B1-02 (Ownership of the `main` workspace row in `registries/runtime-identity.toml`, `BD-019.05` vs `BD-017`):**
   `BD-006.02` writes only the harness row and points to `BD-017`/`BD-029`, while `BD-019.05` is the first check that
   parses `registries/runtime-identity.toml` against the live `main` workspace. **Fail-closed default:** Assign adding
   the `main` workspace row (`0.7.0`, FD-16 pinned git rev, `at-most-one` until `BD-029`, `exactly-one` after) to
   `BD-019.05` (`BD-004`, `BD-006`, `BD-017` are all ancestors).
3. **Q-B2-01 (`BD-041.09` M0 `G-DATA-15` vs `BD-554` M1 `RealizedComposition` / `final-after-co2`):** `G-DATA-15`
   (§31.7, `BD-041` M0) requires bit-identical reproduction of §31.6 (including the final-after-CO2 capsule and PCM-core
   fraction rows), while §31.1 defers `RealizedComposition` and joint sampling (`G-DATA-90`) to `BD-554` (M1).
   **Fail-closed default:** At M0, `BD-041.09` reproduces all §31.6 exact-rational derivation rows (including the
   stated-assumption CO2-loss interval `[3.5724, 4.3972]` pphp and endpoint intervals `[0.0933090, 0.0937903]` and
   `[0.0746472, 0.0844113]`) without conflating `feed` with `final-after-co2`, keeping `RealizedComposition`,
   `NormalizationMap`, `ExpressionClassCertificate`, and `G-DATA-90` strictly in `BD-554`.
4. **Q-B2-02 (`BD-605.01` vs `BD-020.04` ownership of §32.5 sibling-clone `upstream.lock` hashes):** §41.5 specifies
   that §32.5 sibling clones' hashes in `upstream.lock` use the same `fchem-deps-clone-v1` typed-record stream as
   `deps_clone_blake3`. **Fail-closed default:** `BD-605.01` recomputes both `franken-stack.lock`'s `deps_clone_blake3`
   and `upstream.lock`'s sibling-clone hashes in `check-stack-lock`'s integrity arm.
5. **Q-B3-01 (`BD-043.04` `phase = unstated` / unknown `chemreg` tag refusal code):** Live §29.6 names no dedicated code
   for `phase = unstated` or an unknown tag outside `data/chemreg/`. **Fail-closed default:** Retain
   `FCHEM-ID-STATE-REQUIRED` (nearest registered `ID` code) without minting an unregistered code (`D1P-036`).
6. **Q-B4-01 (Numeric default for `[U]` property-test case counts under §56.0 rule 3):** Earlier beads used
   `[U: default the property-test crate's default]` or bare `[U: case count]`, and std-only `xtask` has no property
   crate. **Fail-closed default:** Explicit numeric defaults (`default 256` minimum, `1,000` where already established,
   `64` for heavy fault/schedule sweeps) and a std-only seeded PRNG loop inside `#[cfg(test)]` for `xtask` crates,
   hashing the canonical seed/config record (`b3:...`) into `inputs` (`BD-018.06`) while printing the literal seed on
   failure.
7. **Q-B5-01 (`BD-550.01` distinct reviewers on `ProvisionalGrant`):** Should `ProvisionalGrant.reviewers:
   [CuratorId; 2]` also reject identical reviewer IDs (mirroring `RightsRecord.signed_by: [CuratorId; 2]`)?
   **Fail-closed default:** Yes — reject identical reviewer IDs on both `ProvisionalGrant` and `RightsRecord` (§33.7,
   §47.3).
8. **Q-B5-02 (`BD-058.05` `fchem-vv` binary64 logarithms in asymptotic-range fitter):** Should `BD-058.05` declare
   `same-isa` using std `f64::ln` or `cross-isa` via `fs_math::det`? **Fail-closed default:** Declare `Numerical
   semantics = BoundedApproximation`, `Bound provenance = EmpiricalBenchmark`, `Replay scope = same-isa` (under
   `OPEN-SUB-102` and platform libm `f64::ln`), upgrading `Replay scope` only if `fs_math::det` is wired under an
   admitted edge and a second-ISA host qualifies under `CG5-02`.
9. **Q-B7-01 (`BD-063.01`–`.05` top-level `gate_evidence` map inside `fchem-claims.json`):** Several M0 live gates
   (`CGR-01`–`08`, `CGO-01`–`04`, `CG4-01`, `CG4-05`, `CG5-03`, `G-RUNG-01`) do not appear in every M0 seed row's
   `gate_battery`. **Fail-closed default:** Carry a top-level `gate_evidence` map keyed by `GateId` inside
   `fchem-claims.json` (checked by `BD-063.01` and `check-chem-claims`, bound per §49.3 rule 2; per-row `gate_evidence`
   mirrors/references those entries), never inventing `docs/delivery/gate_evidence/<gate>.json` files for M0 gates.
10. **Q-B7-02 (`BD-066.03` vs `BD-066.07` `fchem-admit` in `J-B-02` `crates_exercised`):** §37.4 states J-B-02's
    refusal comes from `fchem-claim` and `fchem-admit` while `BD-066.03` barred reaching `fchem-admit` as an admission.
    **Fail-closed default:** Invoke `fchem-admit`'s public deny-all check in the J-B-02 stage and consume its typed
    denial into refusal provenance (zero positive colour minted), satisfying both §37.4 and ADR-118 simultaneously.
11. **Q-B8-01 (`BD-069.01` fired `KILL-WEDGE-01` portfolio action under §54.0 rule 7):** No decision policy names
    `Stop` vs `Shelve` when incremental builds exceed `90 s`. **Fail-closed default:** `Stop` for direct in-process
    `fs-qty` consumption (applying §51.1's amended permanent-lift fallback, DR-X2-01/ADR-012), with `Continue` when
    `<= 90 s` (`CriterionMet` at `<= 60 s`; `CriterionNotMet` at `60–90 s`), and emit all three separate §54.0 rule 7
    status fields on every kill check (fired and unfired).
12. **Q-B9-01 (`BD-601.04` exhaustive enumerator cap and seeded property count):** **Fail-closed default:** Exhaustive
    exact-mode cap `<= 10` operations (any larger graph refused for exact mode and labelled heuristic) and `256` seeded
    cases via std-only PRNG loop in `#[cfg(test)]`.
13. **Q-B10-01 (`BD-078.03` exact Tier B dependency set in `fchem-fsim-worker/Cargo.toml`):** **Fail-closed default:**
    Wire M1 §43.1 law-set deps (`fs-material`, `fs-thermal`, `fs-system`, `fs-matdb` L1), `fchem-wire`, and path
    `asupersync` (`../../.deps/asupersync`) via `[workspace.dependencies]` inherited with `workspace = true`, so
    `cargo metadata --locked` resolves 1 `asupersync`, 0 duplicate `fs-*`, and compiles `fs-la`.
14. **Q-B10-02 (`BD-078`/`BD-079` `workers/fsim-worker/fchem-fsim-worker/CONTRACT.md`):** Does binary crate
    `fchem-fsim-worker` carry a ten-heading `CONTRACT.md` with §45.5 five-property rows and §48.2 conformance entries?
    **Fail-closed default:** Yes (see Proposal P-B10-02 below) — create it in `BD-078.02` (or `BD-079.01`) with
    FrankenSim's ten headings, populate `## Determinism class` (`OPEN-SUB-102` single-ISA default), and append §48.2
    `## Conformance tests` rows in `BD-079.03`, `.10`, and `.11`.
15. **Q-B11-01 (`BD-084` §50.0 `L12188` boundary — `BD-084.06`, `.08`, `.12`):** Should `BD-084.06` and `BD-084.08`
    close solely on candidate-bound `docs/delivery/` `BD-063` records ingested by `BD-142` at M1 exit, or also
    self-ingest into `fchem-ledger` at `BD-084.12`? **Fail-closed default:** Strictly follow §50.0 L12188 — `BD-084.06`
    and `BD-084.08` close on candidate-bound `docs/delivery/` `BD-063` records ingested by `BD-142` at M1 exit; native
    `fchem-ledger` gate records begin cleanly at `BD-084`'s descendants (`BD-675+`).
16. **Q-B11-02 (`BD-082.05` vs `BD-082.07` decoupling):** **Fail-closed default:** Keep `.05` parallel to `.07`
    (preserving ADR-112 separation of scientific admission from service-level timing) with `.09`/`.11` pairing `.07`'s
    `G-WK-07` timings beside `.05`'s `G-WK-01` science receipt.
17. **Q-B11-03 (`BD-084.09` lossless M0 import write path):** **Fail-closed default:** Added `BD-084.09 -> BD-084.04,
    BD-084.06` so M0 import executes on the real `G-SUB-104`-qualified store and reads back via `.04`'s recovery reader.
18. **Q-B12-01 (`BD-087.02` stage-outside-kernel-set refusal code):** No §29.6 code exists for a card stage outside a
    kernel's §23.2 stage set. **Fail-closed default:** Refuse at dispatch before any provider call with a typed dispatch
    error naming the unsupported stage (or `FCHEM-PROT-CONFORMANCE-UNPINNED` at binding check), minting no new §29.6
    code without a plan edit (`D1P-036`).
19. **Q-B12-02 (`BD-088.02` / `.13` §30.5 compression-set key registry file vs crate ownership):** Do `the §30.5 key
    registry entries` edit `crates/fchem-registry/` or a non-crate `registries/`/`data/` file? **Fail-closed default:**
    If `crates/fchem-registry/` is modified, add `crate:fchem-registry` to `BD-088.02` and `BD-088` and add
    `fchem-registry` (`2–4k`, §44.2 row 7) to `BD-088.13`'s `xtask loc` check; otherwise name the exact `registries/` or
    `data/` file path in `BD-088.02` `## Files`.

## Proposals
Plan-text and plan-graph proposals raised during this round (the plan was NOT edited):

1. **P-B2-01 (Optional plan edge `BD-600 -> BD-021`, §56.3):** `BD-600.13` checks `xtask` LOC (`3–6k`) without `BD-021`
   in its ancestry. Fail-closed bead default: `BD-600.13` counts non-test lines in `xtask/src/` directly when `BD-021`
   is open; optional plan edit adds `policy` edge `BD-600 -> BD-021`.
2. **P-B2-02 (Optional §29.6 `SUB` refusal code for over-grant thread/core requests, L6429):** `BD-602.02` refuses 9
   runnable threads on an 8-core grant with a typed Rust error (no unregistered `FCHEM-*` minted); optional plan edit
   mints `FCHEM-SUB-GRANT-EXCEEDED` in §29.6 `SUB` row (`fchem-runtime`, §46.7).
3. **P-B3-01 (§29.6 `PROT` row owning crates, L6425):** Append `; fchem-specimen (-NO-CONDITIONING, §24.1)` to `PROT`'s
   owning crates so §29.6 matches §24.1 (L4973–4974) and `BD-045`.
4. **P-B3-02 (§29.6 `ID` row owning crates, L6421):** Append `; fchem-claim (-STATE-REQUIRED, §8.6, §12.7)` to `ID`'s
   owning crates so §29.6 matches §8.6, §12.7 `INV-RUNG-02`, §48.9 `CGX-06`, and `BD-048`.
5. **P-B3-03 (§30.2 Identity table, L6611/L6622):** Register `FormulationConceptId`'s `<kind>` tag (`formulation-concept`
   or `concept`, owner `fchem-registry`) in §30.2 so `BD-552.03` uses a canonical §30.1 domain/display tag.
6. **P-B4-01 (§33.6 L7584 vs §51.1 L12500 `KILL-WEDGE-04` trigger):** Amend §33.6 L7584 from `A breach of (2)–(4) is
   KILL-WEDGE-04` to `A breach of (2)–(4) or (6)'s unattributed-data check (§51.1) is KILL-WEDGE-04`. (`BD-054.09`
   already enforces the stricter §51.1 union fail-closed.)
7. **P-B6-01 (Confirming R6 on §51.1 L12502 `KILL-WEDGE-06` action):** Align §51.1 L12502 (`Freeze new crates and all
   [M] lanes`) with §40.3 L9385 and §54.10 L13210 (`Freeze new crates, new rows and all [F]/[M] lanes; work only wedge
   rows until the ratio holds`).
8. **P-B7-01 (Add acyclic M0 plan edge `BD-062 -> BD-059`, §56.3 L13939):** Allows `BD-062.08` to write M0 registry
   `gate_evidence` into `fchem-claims.json` (`BD-059`) directly (note: same pattern on `BD-061` and `BD-604`).
9. **P-B7-02 (Harmonize §50.0 L12188, §56.0 rule 1 L13634, and §49.1 across M0 / M1 / `BD-084` boundary):** Amend
   §56.0 rule 1 L13634 from unconditional `"exists in docs/delivery/"` to match §50.0 L12188 (`registry gate_evidence`
   in `fchem-claims.json` before M1; candidate-bound `docs/delivery/` `gate_evidence` for M1 gate beads outside
   `BD-084`'s descendants, including `BD-084`'s own bootstrap gates; `fchem-ledger` for `BD-084`'s descendants from M1),
   clarify `(BD-063 form)` as the §49.1 schema, and add a top-level `gate_evidence` map keyed by `GateId` to §49.1 for
   M0 gates outside seed rows' `gate_battery`.
10. **P-B7-03 (Add acyclic M0 plan edge `BD-064 -> BD-032`, §56.3 L13946):** Either add `BD-032` to `BD-064`'s
    `Depends on` cell so `BD-064.02` consumes `fchem-elements`' §30.1 canonical encoder, or clarify local BLAKE3
    canonicalization inside `fchem-vv` (§44.2 row 26 omits `fchem-elements` from `fchem-vv`'s direct deps).
11. **P-B9-01 (Concurring with R6 on `BD-192` §56.3 L13957):** Add the unmeasured week-2 form to `BD-192`'s Done-when so
    an `Unavailable` week-2 build path does not permanently deadlock `BD-192` and `BD-075`.
12. **P-B9-02 (Optional plan hygiene, §54.16 item 2 L13444–13457):** Append the 9 post-R1 plan edges added in §56.1
    (`BD-132->BD-128`, `BD-172->BD-506`, `BD-185->BD-089`, `BD-553->BD-018`, `BD-064->BD-059`, `BD-074->BD-064`,
    `BD-071->BD-017`, `BD-106->BD-102`, `BD-167->BD-152`) to §54.16 item 2 as `science` edges.
13. **P-B10-01 (`G-DATA-99` phase vs owner mismatch, §50.1 L12259):** Clarify in §50.1 / §54.2 that `G-DATA-99`
    (`Month 2 audit; M1 code (BD-560)`) is not an M0-exit blocker on `BD-075` (sole owner `BD-560` is M1 and outside
    `BD-075`'s ancestors), or assign an M0 audit owner bead.
14. **P-B10-02 (`workers/fsim-worker/fchem-fsim-worker/CONTRACT.md`, §44.5 / §48.2 / §56.4):** Clarify whether binary
    crate `fchem-fsim-worker` carries a ten-heading `CONTRACT.md` with §45.5 five-property rows and §48.2 conformance
    entries populated by `BD-079.03`, `.10`, `.11`.
15. **P-B10-03 (Confirming open R6 Proposal on `RunOutcome::Cancelled`, §22.3 L4705 vs §42.5 L9956):** Reconcile
    `Cancelled { drained: bool }` (§22.3) vs `Cancelled { reason, completed }` (§42.5). (`BD-077.05` and `BD-081.16`
    fail closed on §22.3.)
16. **P-B10-04 (Confirming open R6 Proposal on §41.7 item 3 `ReceiptStore` / `BD-079.16` `BD-084` wait):** Resolve the
    non-ancestor `BD-084` wait in `BD-079.16` (§56.7 rule 3 `br ready` stall risk) either by adopting the §50.0
    `BD-063`/`BD-142` ingestion pattern at `BD-082`/`BD-142` or by adding plan edge `BD-079 -> BD-084` (and WP-21 in
    WP-26 Draws-on).
17. **P-B12-01 (§22.2 L4668–4683 L4->L5 dependency cycle in `fchem-protocol`):** §22.2 puts `VirtualObservation`
    (holding L5 `fchem-gym::RunReceipt`, `fchem-vv::AuditVerdict`, non-ancestor `fchem-wire::DetectorFlags`) and
    `MeasuredObservation` (holding `fchem-packs::LicenceTier`) in L4 `fchem-protocol` (§44.2 row 18 deps: `specimen,
    claim, wire` only). Amend §22.2 to carry `RunReceiptRef` (§6.3 L1062) and L0/L1 leaf/ref types in `fchem-protocol`,
    or move full-`RunReceipt` `VirtualObservation`/`Record` assembly into `fchem-gym`. (`BD-086.06` fails closed on
    `RunReceiptRef` + opaque typed refs with zero upward L4->L5 edges.)

## Checks at close
All checks run after the final `br` write (`2026-11-30T10:18:22Z`):

- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
  `plan: 258 beads, 694 edges; br: 3052 issues, 694 blocks edges between BD issues`
  `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md` (exit 0)
- `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
  `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems`
  `lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems` (exit 0)
- `RUST_LOG=error br dep cycles --json`:
  `{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}` (exit 0)
- `RUST_LOG=error br sync --status --json`:
  `dirty_count: 0`, `workspace_health: "healthy"`, `anomaly_count: 0`, `coverage_drift: false`, `db_exportable_issues: 3052`, `jsonl_unique_ids: 3052` (exit 0)
- `python3 -I planning/tools/bead_coverage.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --list`:
  `issues read: 3052`; `subsections: 359; named by a bead 358; exempt 1; uncovered 0`; `Appendix K IDs: 1584; uncovered 0` (exit 0)
- Snapshot verification (`close_audit.py`): `60/60` partition families logged in exact order; `0` status changes; `0`
  missing `R7 agy_p7:` notes; `0` newly edited lines > 118 chars; `0` unintended archive drops (3 intentionally
  superseded pre-D1/pre-PRP shorthand tokens replaced by live verbatim plan schema in `BD-550.01` and `BD-059`).

## Totals
- Partition: 60 families, 614 issues (60 containers, 554 children).
- Families: 60 changed (60 `substantive`, 0 `wording only`), 0 `unchanged`.
- Issues edited: 463 (33 containers, 430 children); 151 issues unchanged (27 containers, 124 children).
- Dependency edges added: 28 `blocks` edges across 23 child issues (19 within-family sibling edges, 9 child-to-existing-ancestor edges); 0 plan-to-plan edges changed; 0 cycles.
- Label updates: 17 issues (17 `crate:*` labels added, 1 replaced on `BD-064.08`).
- Title updates: 1 child (`BD-073.04`, `BD-073.04 ` prefix preserved).
- Reopened R6 settlements (live plan contradicted R6): 6 (`BD-063.01`–`.05` M0 `fchem-claims.json` vs invented `docs/delivery/gate_evidence/<gate>.json`; `BD-062.08` M0 `fchem-claims.json` vs `docs/delivery/`; `BD-084.06/.08/.12` §50.0 L12188 `BD-084` outside its own descendants -> `docs/delivery/` `BD-063` form; `BD-088.10` §48.5 `PD-26†` applies to `G-VV-CG2-01`; `BD-550.01` live §33.7 `RightsKind` + `rationale: String` shape; `BD-075.04` `G-DATA-99` M1 owner `BD-560`).
- Questions logged (all with fail-closed defaults): 19.
- Proposals logged (plan untouched): 17.
PASS BEADS R7 agy_p7 DONE