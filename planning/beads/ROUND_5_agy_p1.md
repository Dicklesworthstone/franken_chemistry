# Round 5 (cross-model polishing of the granular set): agy_p1

Partition: `planning/beads/partitions/R5_agy_p1.txt`, 106 families (805 children; Lane 1: `BD-001` through `BD-115`
with `BD-181`, `BD-183`, `BD-192`, `BD-450`, `BD-550`–`BD-553`, `BD-561`, `BD-600`–`BD-606`, `BD-675`), written and
polished in rounds D1b/R3/R4 by Claude agents (`cc_e1`, `cc_p2`, `cc_p5`; prior log `planning/beads/ROUND_4_cc_p5.md`).
Brief: `planning/beads/DECOMPOSE_BRIEF.md` ("Polishing the granular set", read for R5) and `planning/beads/BEADS_BRIEF.md`
("Rounds 2 onward"). Cross-model review by Gemini (`agy_p1`) after R2 Phase C (`cod_f1`) and D1 Phase B (`agy_i1`)
landed on `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`.

## Families

- BD-001 (3 children): unchanged: the §53.2 owner packet (OPEN-OWN-01…14 with OPEN-OWN-LAB inside -06), OPEN-OWN-100
  and OPEN-OWN-101, the three-month-branch questions, the default-governs dates and the BD-002/BD-070/BD-071/BD-072
  splits match §40.4, §53.0 and §53.2
- BD-003 (9 children): BD-003.03 reflowed D1P-011's 203-col line to ≤ 118 chars and added `cache/raw/` (§32.4, §33;
  beads D1) to the `AGENTS.md` grep record check, Done-when and an appended acceptance item; BD-003.04 reflowed
  D1P-011's 122-col line and named `cache/raw/` explicitly in the `.gitignore` record check; BD-003.05 updated §56.1's
  stated edge total from stale `689` (beads R2) to `693` (beads D1, §56.1 FACT L13605). The other 6 children match
  §44.1, §46.1, §46.3, §47.6 and §56.1
- BD-005 (4 children): BD-005.04 reflowed D1P-010's 154-col Evidence line to ≤ 118 chars and aligned its Done-when
  residual `"the BD-020 citation"` to `"the non-blocking downstream hand-off to descendant BD-020 (D1P-010)"` matching
  Design step 4 and Acceptance item 1. The harness manifests, lock, `DEPENDENCY_ADMISSION.md`, source-admission arms
  and OPEN-VV-05 match §41.3–§41.7, §50.1 and §53.1
- BD-006 (6 children): unchanged: `registries/runtime-identity.toml`, the two-mode check (≤ 1 before BD-029, = 1 after),
  ADR-110 per-workspace identities, G-SUB-02 and G-SUB-106 static arm match §42.7 and §50.1
- BD-007 (4 children): unchanged: the X-R1-8 metadata check, FD-08/-09/-10/-18 gate conditions, the `Unavailable` vs
  FAIL split and the §54.1 record match §41.4 and §44.1
- BD-008 (5 children): unchanged: the `probes/r002-tierb/` off-graph probe, G-WK-00 receipt, toolchain record
  (OPEN-SUB-02), and downstream hand-offs (BD-008.05 / `runtime-identity.toml` outside BD-008's Done-when) match §43.1,
  §44.3 and §50.1
- BD-009 (6 children): unchanged: `probes/w7-md-pilot/` declaring `[workspace]`, X-B2-1 std-only reimplementation, C099/
  C100 scope, OPEN-RUNG-05 and post-D1P-002 OPEN-RUNG-17 timing-half default match §21.2, §44.3 (ADR-016.8) and §53.1
- BD-010 (4 children): BD-010.02 replaced the stale `[U]` on the source-hash input set with §41.5's canonical
  `normal_build_inputs_blake3` serialization (crates sorted by name, sorted `src/**` + `build.rs` paths/bytes and
  canonical TOML of `[dependencies]`/`[features]`; DR-X5-6; beads D1), matching BD-004 and BD-605, with one appended
  acceptance item. The other 3 children match §41.4, §41.6 and §50.1
- BD-011 (4 children): unchanged: the §33.3 census of 873 `seed-v1` manifests and 28 licence strings, the OPEN-OWN-14
  packet and the non-destructive read-only checks match §32.2 and §33.3
- BD-012 (8 children): unchanged: the §32.6–§32.7 schema and migration audit, OPEN-OWN-14 packet, NL-03 non-mutation and
  record checks match §32.2, §32.6 and §53.2
- BD-013 (5 children): unchanged: R4's §47.3 cooperative attestation alignment on BD-013.01/.04, the rights register,
  survey and counsel asks match §33.1–§33.4, §47.3 and §47.7
- BD-014 (4 children): unchanged: the two-engineer-day J-A search, six-field hits, CC-BY/T-FACTS counting rule and
  D-003 branch input match §38.2 and §54.1
- BD-015 (4 children): unchanged: the J-B search protocol, CC-BY-only counting, touch/absorption separation (OPEN-OWN-05)
  and freeze-branch statement match §39.2 and §54.1
- BD-181 (7 children): unchanged: sibling revisions, rch xtask build with re-resolve/restore/re-hash, both planted
  controls both ways, external absolute-path compile, `upstream.lock` and OPEN-DATA-10 match §32.5, §41.4 and §53.1
- BD-016 (7 children): unchanged: the week-1 gate record (G-SUB-01…03, G-WK-00), rehearsal transcript, branch manifest
  (5 gated, 4 released, 17 forms), OPEN defaults (with R4's BD-016.06 -> BD-008 edge) and projection plants match §54.1
  and §56.7
- BD-017 (8 children): BD-017.07 aligned OPEN-ID-06 and OPEN-VV-01 to live §53.1 (beads D1: decider `operator`, "atlas
  freeze" explicitly defined as BD-017's `registries/schedule.toml` commit, OPEN-VV-01 closing evidence BD-017's committed
  `registries/schedule.toml`), keeping lead-gated register editing until BD-600, with one appended acceptance item. The
  other 7 children match §44.1–§44.3, §50.1 (G-SUB-05) and §53.1
- BD-018 (7 children): BD-018.02 (`kind:code`, writes `xtask/src/journey_schema.rs`) replaced `### Unit: None` with
  self-contained unit tests covering valid `JourneySpec`, empty `produces` (INV-WEDGE-02), missing explicit allowed
  outcomes (INV-WEDGE-03) and missing nulls/foils allowing `Indeterminate` only (INV-WEDGE-06), updating Done-when,
  Evidence and appending one acceptance item. The other 6 children match §37.2, §56.0 and PD-455
- BD-019 (7 children): unchanged: the singleton port with parity, `Cx`/package/source/shared-tree rules, presence-only
  `check-runtime-identity` (≤ 1 before BD-029, = 1 after) and all nine planted arms both ways match §42.2, §42.7 and
  §50.1 (G-SUB-04, G-SUB-106)
- BD-553 (7 children): BD-553.06 fixed the wrong validator subcommand in Purpose (`xtask journey --check-schema` →
  BD-018.06's §56.0 log-schema validator, default `xtask log --check <file>`), since `journey --check-schema` validates
  `journey.toml`, not §56.0 JSON-lines logs. The other 6 children match §0.6, §50.1 (G-DATA-94) and D05
- BD-021 (7 children): unchanged: the 28-crate + worker + MCP §44.2 rows and slices, `xtask loc`, 80/100%/ceiling rules
  with KILL-SUB-04 never blocking a correctness fix (`DEBT-nnn`), `check-scope` and four PD-252 arms match §44.2, §44.4
  and §50.1 (G-SUB-07)
- BD-022 (6 children): unchanged: the ten pinned `CONTRACT_SECTIONS` strings with span check, INV-SUB-13 dependency
  rules, CGR-07 80% shrink rule, `check-layers` with missing-`layer` refusal and four arms match §44.5 and §48.10
- BD-023 (5 children): unchanged: CGR-03 literal/handle rules, CGR-04 no-promotion lint (empty set passing at M0), rename
  property and PD-54/handle/PD-55 arms match §6.3 and §48.10
- BD-024 (5 children): unchanged: L1–L5 `capability-maturity.json`, level lint with malformed-JSON refusal, ADR-017
  notation lint and both planted/honest arms match §44.3 and §47.5
- BD-025 (4 children): BD-025.02 added two missing unit tests required by Design steps 1 & 3 and Acceptance item 1 (an
  existing crate missing the named enum type fails rather than counting as 0; a ceiling differing from HEAD fails without
  a registered ADR id and passes with one), with one appended acceptance item. The other 3 children match §47.5 and
  INV-SUB-06
- BD-026 (7 children): unchanged: BLAKE3 licence registry with rider, `license_file`/root-`LICENSE` resolution, SPDX over
  three closures with monotone property, §44.5 trusted boundary, clean-room/process-call lint and seven arms match §33.5,
  §44.5 and §47.5
- BD-605 (8 children): BD-605.01 reflowed D1P-014's 119-col line to ≤ 118 chars and added unit tests and failure-row
  coverage for §41.5's D1P-013/014 canonical rules (`deps_clone_blake3` rejects a dirty `.deps/` working tree;
  `normal_build_inputs_blake3` is invariant under `[dependencies]`/`[features]` TOML key reordering), with one appended
  acceptance item. The other 7 children match §41.5–§41.6, §50.1 (G-SUB-105) and ADR-109
- BD-027 (8 children): unchanged: the `cargo xtask ci` aggregator with order-independence property, registry self-check,
  per-merge/nightly/weekly lanes under `timeout 3600` with `sbh` first, `docs/delivery/CI.md` with ISA matrix and no
  GitHub Actions, visible planted/honest arms and candidate runs match §45.4, §46.5, §47.5–§47.6 and AR04
- BD-600 (13 children): unchanged: the 11 `plan/spec/` record kinds, std-only parser, §54.0 rule 7 three-field status
  vocabulary, register/bead population (KILL-WEDGE-03 tombstone), 8 compiler checks + §50.5, phase evaluator (G-VV-100),
  deterministic `render` with render∘parse identity, `--rendered`, first-render diff report, 10 plants (AR05/14/17,
  orphan, PD-456) and M0 exit-form e2e match §37.5, §50.3–§50.5, §54.0, §56.7 and ADR-113/117 (R3/R4 BD-600.12 question
  stands)
- BD-603 (10 children): BD-603.02 added `cache/raw/` alongside `cache/upstream/` in the §32.4/§33 out-of-git stores list
  (beads D1), with one appended acceptance item. The other 9 children (out-of-tree authority, hermetic boundary, writer
  receipt, digest property, DSR hosting with full receipt join, `xtask integrate` CAS swap, 13 G-SUB-103 arms, real
  integration e2e) match §47.6–§47.7, §49.3 and ADR-103 (R3/R4 BD-603.09 question stands)
- BD-028 (5 children): unchanged: L0 row 24, empty `--locked` `fchem-runtime` crate (`kind:row` carries no logic per
  §56.0 rule 2), `CONTRACT.md` (10 headings, "all journeys", empty per-op determinism table, 7 owned gates), all 7 row
  checks (BD-028 directly depends on BD-019, BD-021, BD-022) and close-out match §42.2, §44.2, §44.5 and §56.0 rule 2

- BD-029 (10 children): unchanged: `RULE_1_1`, sole `enter`/`run_bounded` constructor, 64-seed `lab::run` replay, §42.4
  `meet` properties, four M0 region kinds, versioned `RuntimeProfile` with three `FCHEM-SUB-RUNTIME-PROFILE` refusals
  and CG4-01 arms with 12-oracle limit match §42.2–§42.4 and §46.1 (R3/R4 BD-029.09 question stands)
- BD-602 (9 children): unchanged: eleven currencies charged separately, single allocator, E15 clock-tick oracle with
  11 s/14 s worked fixture, two-ledger admission, `FCHEM-SUB-CAMPAIGN-UNAPPROVED` dry-run and G-SUB-101/-102 arms match
  §46.1–§46.8 and ADR-101 (R3/R4 BD-602.08 question stands)
- BD-030 (10 children): unchanged: remaining-envelope admission, `KernelBudget` at `Checkpoint`, lineage split
  invariance, `ensure_thread_env` exec vs `enter` refusal, `[env]` check, §42.2 reservations and G-SUB-08 in-process
  arms with CG4-05 match §42.2 and §46.5–§46.6 (R3/R4 BD-030.09 question stands)
- BD-031 (5 children): BD-031.04 reflowed D1P-012's 189-col Purpose line to ≤ 118 chars and removed the resolved
  `proposal D1b-E1-P04` reference; BD-031.05 reflowed D1P-012's 126-col Evidence line to ≤ 118 chars. The other 3
  children match §44.2 row 1, §44.5 and §56.0 rule 2
- BD-032 (9 children): unchanged: pinned CIAAW pack with second-agent check, `FCHEM-ID-UNKNOWN-ELEMENT`, `fs-ivl`
  enclosure, §30.1 codec, `Id<K>` 81-byte checkpoint without `From<[u8; 8]>` and CG3-04/midpoint/PD-47 arms match §8.2,
  §30.1 and §48.6 (R3/R4 BD-032.08 question stands)
- BD-033 (5 children): missed by D1P-012; BD-033.04 updated Purpose, Done-when and Evidence from stale `"cited when
  BD-019 closes"` (and removed resolved `D1b-E1-P04`) to D1P-012's non-blocking `"run if present at HEAD; enforced at
  BD-019 and CI/M0 exit per §56.0 rule 2"` with one superseding acceptance item; BD-033.05 updated Evidence and appended
  one superseding acceptance item. The other 3 children match §13.2, §44.2 row 2 and §56.0 rule 2
- BD-034 (9 children): unchanged: R4's §13.2 grammar-literal charge fix (`SO4-2`, `SO42-` → O 42/-1, `[Cu(NH3)4]+2`),
  refusals, canonical order, LCM balance with PD-13, seeded fuzz/round-trip properties, CG3-01 and e2e match §13.2 and
  §48.6 (R3/R4 BD-034.01 and BD-034.08 questions stand)
- BD-037 (5 children): missed by D1P-012; BD-037.04 updated Purpose, Done-when and Evidence from stale `"cited when
  BD-019 closes"` (and removed resolved `D1b-E1-P04`) to D1P-012's non-blocking `"run if present at HEAD; enforced at
  BD-019 and CI/M0 exit per §56.0 rule 2"` with one superseding acceptance item; BD-037.05 updated Evidence and appended
  one superseding acceptance item. The other 3 children match §44.2 row 4, ADR-016.1 and §56.0 rule 2
- BD-038 (10 children): unchanged: PD-14 type refusal, CG0-12/PD-21/`FCHEM-IO-MWD-INVALID`, INV-ID-91, `PolymerSpecId`,
  output-only network records, BigSMILES subset with seeded no-panic property and polyol e2e match §8.3, §13.3 and §48.3
  (R3/R4 BD-038.09 question stands)
- BD-040 (5 children): missed by D1P-012; BD-040.04 updated Purpose, Done-when and Evidence from stale `"cited when
  BD-019 closes"` (and removed resolved `D1b-E1-P04`) to D1P-012's non-blocking `"run if present at HEAD; enforced at
  BD-019 and CI/M0 exit per §56.0 rule 2"` with one superseding acceptance item; BD-040.05 updated Evidence and appended
  one superseding acceptance item. The other 3 children match §31.3, §44.2 row 5 and §56.0 rule 2
- BD-041 (12 children): unchanged: exact rational simplex with derived f64 views (CG0-04), routes, candidate designs,
  `FCHEM-NUM-OVERFLOW`, PD-11/PD-12/G-ID-03 arms and e2e match §8.4, §31.3 and §48.3 (R3/R4 BD-041.11 question stands)
- BD-042 (5 children): missed by D1P-012; BD-042.04 updated Purpose, Done-when and Evidence from stale `"cited when
  BD-019 closes"` (and removed resolved `D1b-E1-P04`) to D1P-012's non-blocking `"run if present at HEAD; enforced at
  BD-019 and CI/M0 exit per §56.0 rule 2"` with one superseding acceptance item; BD-042.05 updated Evidence and appended
  one superseding acceptance item. The other 3 children match §8.5, §44.2 row 7 and §56.0 rule 2
- BD-043 (8 children): unchanged: `SpecimenRecord`, `StructureRef`, `MaterialStateId` bijection, G-ID-05, `fs-matdb`
  pack round-trip and `J0-network`/`J0-touch` identity e2e match §8.5, §32.2 and §50.1
- BD-044 (3 children): BD-044.03 removed the leftover contradictory D1P-012 splice in Design step 2 (`"— cannot close
  until it is (lane-2 notes, proposal P-044-1, for the missing edge)"`) and reflowed four D1P-012 prose lines to ≤ 118
  chars. The other 2 children match §44.2 row 8, A-4 and §56.0 rule 2
- BD-045 (8 children): unchanged: `UnitId`/dimensions, `Quantity`, `ConditionAxis`, `Protocol`, `MeasurementRecord`,
  unit conversion refusals and e2e match §8.5, §23.1 and §30.6
- BD-552 (11 children): unchanged: §30.8 equivalence and interpretation identities, G-ID-90, R4's §47.3 attestation
  alignment on BD-552.02/.08, sequence-architecture/tacticity fields and e2e match §30.8, §47.3 and §50.1 (R4's §30.8
  L6797 plan proposal stands)
- BD-046 (3 children): BD-046.03 removed the leftover contradictory D1P-012 splice in Design step 2 (`"— cannot close
  until it is (lane-2 notes, proposal P-046-1, for the missing edge)"`) and reflowed four D1P-012 prose lines to ≤ 118
  chars. The other 2 children match §44.2 row 9, ADR-003 and §56.0 rule 2
- BD-047 (10 children): unchanged: `Interval`/`ExactRational`/`Numeric`, `UncertainValue`, checked `i128` overflow
  refusals (`FCHEM-NUM-OVERFLOW`), `fs-ivl` enclosures, serialization and e2e match §30.1–§30.3 and ADR-003
- BD-048 (7 children): unchanged: deterministic seed derivation, `RngStream`, checkpointed replay, thread-count
  invariance and e2e match §45.1–§45.3 and ADR-003

- BD-049 (3 children): BD-049.03 removed the leftover contradictory D1P-012 splice in Design step 2 (`"— cannot close
  until it is (lane-2 notes, proposal P-049-1, for the missing edge)"`) and reflowed four D1P-012 prose lines to ≤ 118
  chars. The other 2 children (including R4's G-CLM-100 cell on BD-049.02) match §7.1, §29.6 and §44.2 row 10
- BD-050 (9 children): unchanged: `P-FCHEM-ADMIT-1` fingerprint, deny-all K-OBS/K-PROMO, K-VER recomputed enclosures,
  INV-CLM-02 single-verifier check + `check-color` (PD-54), L12 transfer/revocation (G-CLM-04), A-1 (G-GYM-09 M0
  refusal) and A-2 (G-CLM-02), `J0-network`/stoichiometry e2e and R4's direct-dependents list on BD-050.09 match
  §7.1–§7.7, §27.3 and §50.1
- BD-551 (7 children): BD-551.06 appended one superseding acceptance item aligning item 1's `crate fchem-elements/
  fchem-admit` to R4's single-crate-per-line rule in Design step 3 (`fchem-elements` for molar mass, `fchem-admit` for
  admission). The other 6 children (including R4's conditional-rendering unit test on BD-551.04) match §7.1, §13.1,
  §13.5 (G-ID-92) and §56.3
- BD-051 (3 children): BD-051.03 removed the leftover contradictory D1P-012 splice in Design step 2 (`"— cannot close
  until it is (lane-2 notes, proposal P-051-1, for the missing edge)"`) and reflowed four D1P-012 prose lines to ≤ 118
  chars. The other 2 children match §7.4, §44.2 row 11 and §50.1
- BD-052 (12 children): unchanged: four tiers with T-FACTS ≤ 32-claim cap, R4's §47.3 cooperative attestation alignment
  on BD-052.02, quarantine, `CorpusSeal` tamper/re-tier/order properties, MVC manifests, `fchem-pack` CLI and
  `J0-touch`/identity e2e match §32.8–§32.11, §33.3 and §47.3
- BD-053 (9 children): unchanged: G-DATA-01 (NL-01…05, NL-08), G-DATA-02 (A-9 chemdb purity) and R4's four CG0-09
  failing fixtures on BD-053.05 match §7.4, §32.8, §32.10 and §48.3
- BD-054 (11 children): unchanged: `xtask check-corpus-licenses` checks (1)–(8) with R4's check (6) attribution test on
  BD-054.05, checks (9)–(10) non-passing M0 hooks for BD-550, KILL-WEDGE-04/KILL-DATA-05 and G-DATA-06 arms match
  §33.1–§33.6 and §51.1
- BD-550 (12 children): unchanged: R4's §47.3 attestation alignment and `rationale` unit test on BD-550.01, R4's
  recordless-artefact test on BD-550.07, release-specific clearances, `evidence/` store, `fchem-pack rights audit`,
  G-DATA-93 and OPEN-OWN-13 (f)/OPEN-DATA-90 match §33.7, §47.3 and §54.13 (R4's `RightsRecord.rationale` question
  stands)
- BD-561 (8 children): unchanged: §34.8 eligibility-report schema and sealing rule, Palle 2023 (`V_e`
  `IndirectUnderModel`; `E′`/sol fraction `IndependentEndpoint`; one dependence group), Serrano 2021 (thesis root
  `SourceWorkId`), Vevere 2025, author requests, OPEN-OWN-06 lab-packet gaps and G-DATA-95 arms match §34.7, §34.8 and
  §50.1
- BD-055 (7 children): unchanged: §8.2 Tg key family with R4's `FCHEM-ID-MISSING-AXIS` (OPEN-ID-01) and five-row legacy
  re-key checks (OPEN-ID-05) on BD-055.01/.03, byte-identical inverse and G-ID-02 arms match §8.2, §8.5 and §30.6
- BD-056 (6 children): BD-056.02 reflowed three D1P-012 prose lines (Inputs, Design step 4, Evidence) to ≤ 118 chars.
  The other 5 children (including R4's BD-056.04 restored inputs and failing-licence seal test, §32.2 census, §11.1
  baseline and OPEN-OWN-03 seal record) match §32.5, §32.8 and §53.2
- BD-057 (3 children): unchanged: §44.2 row 26 (`fchem-vv` six normal + four FD dependencies, 4–8k LOC), ten-heading
  `CONTRACT.md`, ten owned gates with planted defects and receipt exemption match §44.2 and §56.0 rule 2
- BD-058 (8 children): unchanged: gauntlet data model, planted-fixture registry, `fchem-gate-tolerances.toml`, CGR-06
  liveness harness, asymptotic-range fitter with R4's < 3 levels / > 0.2 disagreement tests on BD-058.05 and CG1-02/CGR-06
  arms match §48.1, §48.2, §48.4 and §48.10
- BD-059 (11 children): unchanged: §49.1 row schema with R4's restored PD-253 provenance tag on BD-059.01, 13 seed rows,
  rules 1–16 with R4's KILL-VV-01 freeze test on BD-059.03, candidate-bound `green` receipts and CGR-01/-02 arms match
  §48.10, §48.12 and §49.1–§49.5
- BD-450 (11 children): BD-450.06 replaced stale `"cited when BD-048 closes"` in Inputs with D1P-023's non-blocking
  hand-off exercised at BD-136 once both BD-048 and BD-450 are ancestors; BD-450.10 aligned its Done-when quote to live
  §56.3 (D1P-023) and reflowed five > 118-col prose lines to ≤ 118 chars. The other 9 children (including R4's GR-0 test
  on BD-450.04) match §6.3, §6.4 and INV-CLM-70/-71 (R3/R4 BD-450.10 question stands)
- BD-060 (8 children): unchanged: CGR-05 tolerance ratchet (PD-56, PD-451 binomial values, PD-452), CGR-07 non-deletion
  (PD-58) and CGR-08 closure evidence (PD-59) match §48.10 and §48.13
- BD-061 (7 children): unchanged: FD-15 dev-dependencies (OPEN-VV-11), R4's CGO-02 fixture rule on BD-061.02 and
  two-independent-source refusal test on BD-061.04, and CGO-01…04 (PD-60…63) match §41.4, §47.4 and §48.11
- BD-604 (8 children): unchanged: five §45.5 property types in `fchem-elements`, R4's rule-4 mixed-replay refusal test
  on BD-604.02, `FCHEM-CLM-BOUND-UNPROVEN`, `check-contracts` per-op table, soundness vs replay tests, G-VV-103/PD-483
  arms and e2e match §45.5 and ADR-107 (R3/R4 BD-604.07 question stands)
- BD-062 (8 children): unchanged: CG5-01 per-op replay scope, single-ISA branch record, CG5-02 goldens with R4's
  cross-ISA mismatch and `FCHEM-NUM-OVERFLOW` tests on BD-062.03, CG5-03 libm/`powi` lints and PD-39/40/41 arms match
  §45.4, §48.8 and §54.10
- BD-063 (9 children): unchanged: record-set checker with R4's four planted record-set arms on BD-063.01, 29 M0 gates
  (11 + 5 + 13), G-RUNG-01 bundle, 45 published rows (18/17/10), G-VV-100 evaluator and `wedge-1-manifest.json` freeze
  match §48.14 and §50.0

- BD-064 (9 children): BD-064.06 removed the pre-D1P-020 conditional `"when the file exists"` from Design step 4 and
  Unit tests (now that BD-059 is a direct ancestor via D1P-020), reflowed its 122-col Evidence line to ≤ 118 chars, and
  appended one superseding acceptance item for item 3. The other 8 children (including R4's restored outcome rules on
  BD-064.01) match §37.1–§37.3 and §44.4 (R3/R4 BD-064.08 question stands)
- BD-065 (7 children): unchanged: the six §39.11 stages (3–6 `Absent` at M0), §31.5 exact forms (56 105, 4 201.7,
  3.4-point water shift), K-VER colour, `FCHEM-NUM-OVERFLOW`, D1P-020's BD-059 alignment on BD-065.06 and G-WEDGE-00
  row 7 match §31.5, §37.1–§37.5 and §39.11 (R3/R4 BD-065.06 question stands)
- BD-066 (8 children): unchanged: MR47 `FCHEM-DUR-SERVICE-LIFE` [402] (`FCHEM-DUR-BELOW-TESTED-T` also accepted), R4's
  `fix`/`what` refusal unit test on BD-066.03, six cited + three §39.8 ids, `Actions` form and DUR0 `Absent` match
  §7.6, §23.3, §37.4 and §39.8 (R3/R4 BD-066.07 question stands)
- BD-067 (9 children): unchanged: GF-02a profile (2 kJ/(kg·K), 200 kJ/kg over 26–30 °C), `w_pcm` = 3/10 K-VER with R4's
  `FCHEM-NUM-OVERFLOW` unit test on BD-067.04, 60 kJ/kg Prior, real-anchor `NoClaim` on the eight `unstated` FSRI rows
  and stages 5–11 `Absent` match §38.4, §38.8 and §40.1 (R3/R4 BD-067.08 question stands)
- BD-068 (11 children): unchanged: 14-day `crates_exercised` freeze with exemptions, three G-SUB-06 arms, crate census
  (KILL-PORT-02), `FCHEM-CLM-PROXY-TRANSFER`/KILL-WEDGE-14, R4's BD-068.07 missing-field attestation tests and 1 000-case
  property sample sizes on .04/.07 (leaving cod_f1's 119-col quoted line verbatim), `w_pcm` revocation fixture and PD-453
  arms match §7.3, §37.2, §39.10 and §47.3 (R3/R4 BD-068.10 question stands)
- BD-069 (4 children): unchanged: ≤ 60 s TARGET, > 90 s KILL-WEDGE-01 with ADR-012 response, boundary tests
  (59/60/61/90/91 s), max-over-edits median-of-5 default and `Unavailable` never `PASS` match §37.5 row 5 and §51.1
  (R3/R4 BD-069.03 question stands)
- BD-070 (4 children): unchanged: OPEN-OWN-02 default (binding, cumulative charging, no chains,
  `FCHEM-SUB-CAMPAIGN-UNAPPROVED`), three what-changes branches (8–74 / ≥ 234 runs), month-2 default-governs rule and
  RULE 1.1-only `AGENTS.md` edit match §46.8, §53.0 and §53.2
- BD-071 (6 children): BD-071.04 reflowed D1P-022's 130-col Inputs line to ≤ 118 chars; BD-071.05 replaced the resolved
  `P-071-2` / `"cited when BD-054 closes"` wording with D1P-022's non-blocking hand-off (BD-071 moves no pack itself;
  BD-054/BD-056 rerun `check-corpus-licenses` before any pack moves) and appended one superseding acceptance item. The
  other 4 children match §53.0, §53.2 and §54.13
- BD-072 (3 children): BD-072.01 aligned OPEN-RUNG-17 to live §53.1 (beads R2/D1: "atlas freeze" defined as BD-017's
  `registries/schedule.toml` commit; an item still unconfirmed at G-RUNG-07's month-6 end records KILL-RUNG-04
  `UNMEASURED-KILLED` with status `OperationallyBlocked` at BD-120), with one appended acceptance item. The other 2
  children match §44.3, §44.4 and §53.1
- BD-073 (6 children): unchanged: J-A/J-B month-2 search reports with R4's per-hit licence-tier check and negative
  controls on BD-073.04, G-DATA-17 record and month-3 branch package match §34.1, §34.2 and §50.1
- BD-074 (6 children): BD-074.02 replaced the resolved `proposal D1b-E1-P05` reference in Design step 3 with D1P-021's
  disposition; BD-074.05 reflowed D1P-021's 150-col Design step 2 line to ≤ 118 chars; BD-074.06 (missed by D1P-021)
  replaced stale `"cited when BD-064 closes"` in Design step 2 with direct ancestor citation of BD-064's executed example
  receipt and appended one superseding acceptance item. The other 3 children (including R4's M0 §47.5 additions on
  BD-074.02/.03) match §0.2, §47.5 and App. J
- BD-192 (4 children): unchanged: week-2 KILL-WEDGE-01 drag check with R4's two untested failure-row unit tests on
  BD-192.02 (undated conflict stays PENDING; rewritten hours-log row caught) matches §37.5 row 5, §51.1 and §52.2
  (R3/R4 RISK-04 questions stand)
- BD-601 (14 children): unchanged: `registries/capacity.toml`, `xtask plan schedule`, R4's §54.16 optimizer unit tests
  on BD-601.04, D1P-009 alignment and G-PORT-102 arms match §50.4, §54.16 and ADR-116
- BD-075 (10 children): unchanged: G-WEDGE-00 rows 1–10, R4's G-WK-00 and G-RUNG-01 citations on BD-075.06, 29 live
  G-VV gates + liveness PDs on BD-075.08, `ProvisionalGrant` default on BD-075.09 and corrected KILL-ID-01 statement on
  BD-075.05 match §37.5 and §54.2 (R4's BD-075.05 question stands)

- BD-076 (3 children): unchanged: row criteria (a)–(e), Cx-free `fchem-elements` + FD-01…03 closure (ADR-007),
  verbatim budget rule, G-WK-04, CGX-07/PD-50, G-WK-100 and INV-WK-08 match §43.1, §43.4, §44.2 row 21 and §50.1
- BD-077 (12 children): added missing intra-family sibling edge `BD-077.08 -> BD-077.05` (since `BD-077.08` walks every
  public wire type including `RunOutcome` and tests `RunOutcome` in CGX-07's honest arm), updated `BD-077.08`'s Inputs
  and Plan references to cite `BD-077.05` directly, and updated `BD-077`'s Decomposition row for `BD-077.08` only
  (leaving container Done-when, acceptance item 1, id, title and plan edges untouched). The other 11 children (including
  R4's BD-077.06/.07 additions) match §22.3, §43.2 and §43.6 (`BD-077.03` L31's 132-col line is an explicit
  one-line code span)
- BD-078 (8 children): unchanged: gated opening record, worker workspace/salt, two patches, G-SUB-02 planted manifests,
  INV-WK-09, G-WK-04 both-workspace arm and `--locked` check match §43.1, §43.4 and §50.1
- BD-079 (16 children): unchanged: seven FCHEMWK v1 verbs, INV-WK-05 seal arms, INV-WK-02 budget meet, five law paths
  (GF-01/GF-03), CG1-01/CG1-03 (PD-04), attestation, `fs-la` depgraph receipt, G-WK-101/PD-251 and R4's `J0-touch`/
  worker e2e additions on BD-079.15 match §41.7, §43.1–§43.6 and §46.6
- BD-080 (3 children): unchanged: §44.2 row 22 (`fchem-fsim-client` L4, wire + runtime, FD-16, 2–4k LOC, M1,
  `J0-touch`), verbatim budget rule and owned-gate table match §44.2 and §50.1
- BD-183 (11 children): BD-183.05 (`kind:code`) added the missing §56.0 15-field JSON-lines logging specification
  (`bead` = `BD-183.05`, `crate` = `fchem-runtime`) and non-zero failing-run print with one appended acceptance item.
  The other 10 children (including R4's BD-183.08/.10 G-SUB-09 split to BD-084/BD-606/BD-607 and `Unavailable` rule)
  match §42.6, §46.3 and §50.1
- BD-606 (15 children): unchanged: `registries/host-classes.toml` (`linux-cgroup2`, `macos-dev`), G-WEDGE-01/G-SUB-08
  halves, G-SUB-09 production legs before first worker spawn (CGR-05 deadlines, BD-607 split) and G-SUB-100/PD-250
  match §42.6, §46.6 and ADR-100
- BD-081 (18 children): BD-081.18 reflowed D1P-010's 151-col Purpose line to ≤ 118 chars and appended one superseding
  acceptance item for item 2's stale `'cited when BD-607 closes'` (BD-607 is a descendant of BD-081 per D1P-010/
  R1P-046, so PD-36's SlotClaim/ledger-tombstone arm and PD-200 are a non-blocking downstream hand-off). The other 17
  children (including R4's control-timeout and auth-refusal tests on BD-081.04, KILL-WK-03 and No-runner forms) match
  §43.3, §43.6 and §56.4
- BD-082 (11 children): unchanged: G-WK-07 benchmark with R4's pre-run repetition/warm-up/baseline declaration and
  arithmetic unit test on BD-082.07, G-WK-01 component arms, KILL-WK-01 and three branch forms match §43.4 and ADR-112
- BD-083 (3 children): unchanged: §44.2 row 23 (`fchem-ledger` L4, claim + specimen + runtime, FD-16, FD-17 at M2,
  5–10k LOC, M1, all journeys), budget rule and G-SUB-104 write/recovery (BD-084) vs restore (BD-675/BD-607/BD-608)
  split match §44.2 and §50.1
- BD-084 (12 children): unchanged: BLAKE3 segments, atomic head publication, `F_FULLFSYNC`/committed-prefix recovery,
  G-SUB-104 write/recovery arm on APFS and rch workers' filesystem, R4's commit-benchmark pre-run count and p50 unit
  test on BD-084.10 match §42.8, §50.1 and ADR-104
- BD-675 (10 children): unchanged: §29.7 store checkpoint/restore, continuation/nonce preservation, withheld-blob and
  stale-checkpoint refusals, and R4's updated G-WEDGE-01 restore-deferral wording and planted PASS-marked record check
  on BD-675.09 match §29.7, §50.1 and §54.3
- BD-085 (3 children): unchanged: §44.2 row 18 (`fchem-protocol` L4, specimen + claim + wire, FD-02, 8–15k LOC, M1,
  `J0-touch`), budget rule and eleven-row owned-gate table match §44.2 and §50.1
- BD-086 (11 children): unchanged: `ProtocolCard` procedure-field hashing, decoupled `ExecutionBinding` (PD-442),
  virtual-run refusals, full §24.3 `StateEffect` (G-GYM-530), §22.2 symmetry and `protocol.check` refusals match §23.1,
  §24.3 and §56.4
- BD-087 (11 children): unchanged: four M1 kernels with injected providers, kernel ratchet 0 → 4 under ceiling 7,
  `FCHEM-PROT-KERNEL-CLOSED`, INV-PROT-01 properties, G-PROT-02 size/name arms and `J0-touch` stage match §23.2, §23.3
  and §56.4
- BD-088 (13 children): BD-088.01 reflowed D1P-003's 170-col Parent/clause line (`PROT-DSC-03`) to ≤ 118 chars;
  BD-088.06 reflowed D1P-019's 245-col Done-when line (§38.1 CGR-05 ledger-closure tolerance) to ≤ 118 chars. The other
  11 children (both §30.5 compression-set keys, G-GYM-01 GF-02b/GF-11/GF-54/PD-222/PD-154, G-GYM-02, G-PROT-01 A-3/A-8,
  CG2-01 and five branch forms) match §23.3, §38.7 and §56.4
- BD-089 (12 children): BD-089.01 updated its BD-088 Inputs card list from `PROT-DSC-01/02` to `PROT-DSC-01/02/03`
  aligning to D1P-003. The other 11 children (card-boundary refusals, `-TTS-INVALID`/`first-order-in-window`,
  `-CELLGAS`, through-Tg, CGX-08/PD-51, CG3-05, CG3-10/EP-10/PD-181, GF-02a e2e and branch forms) match §23.3, §29.6
  and §56.4
- BD-090 (3 children): unchanged: §44.2 row 19 (`fchem-arena` L4, claim + protocol, FD-02, 5–10k LOC with 2–4k month-6
  slice, M1, `J0-network` beside R∅), budget rule and owned-gate table match §44.2 and §50.2
- BD-091 (14 children): unchanged: `TaskId`, requirement subset, §25.3 operator table (GF-06), finite grid (GF-09
  margins 56/25, 6/25, 6/25; m(1/2) = -1/100), joint-budget negative control, bounds-only thresholds, two-table
  scorecard, NULL-0/1 and G-GYM-04 match §25.3–§25.6 and §56.4
- BD-092 (3 children): unchanged: §44.2 row 20 (`fchem-ir` L4, protocol + arena + wire, no FD, 6–12k LOC with 2–4k
  month-6 slice, M1, `J0-touch` + G-WK-03), opcode ratchet row (ceiling 8, current 0 until BD-093) and owned-gate table
  match §26.2 and §44.2
- BD-093 (11 children): unchanged: AST round-trip, eight-opcode set under ceiling 8, `StudyId` stability, five
  dropped-Explicit fixtures (`FCHEM-GYM-EXPLICIT-MISSING`), `fs-qty` unit refusals, `exposure.apply` refusing
  `FCHEM-PROT-NO-PHYSICS` [101], `worker.call` lowering and dropped-`seeds` e2e match §26.2, §29.3 and §56.4
- BD-113 (5 children): unchanged: §44.2 row 13 (`fchem-rung-gc` L2, molgraph + polymer + claim, FD-02, 4–8k LOC, M1
  after G-WEDGE-00, wedge-1A Tg coupon), SeedPrior/Rank-after-G-RUNG-06 ceiling, owned-gate table and both-way row
  checks match §14.4, §44.2 and §54.11
- BD-115 (5 children): unchanged: §44.2 row 14 (`fchem-rung-network` L2, polymer + formulation + claim, FD-01 + FD-02
  with FD-18 from M2 only, 6–12k LOC with 3–5k month-6 slice, M1, `J0-network` network stage), FD-18-at-M1 refusal and
  owned-gate table match §44.2, §54.11 and ADR-016.3


## Proposals

No new plan defects were discovered beyond the two standing Round 4 proposals still unintegrated in
`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:

1. **Standing R4 Proposal 1 (`BD-552`, §30.8 L6799).** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` still carries the
   pre-H1 reading for `equivmap`: `"so under OPEN-OWN-100's cooperative default the attestation is a recorded
   attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian; beads R1,
   Phase C)"` → `"so under OPEN-OWN-100's cooperative default the attestation follows §47.3 for a record
   FrankenChemistry produces; beads R1, Phase C; beads R2, Phase C)"`. `BD-552.02` and `BD-552.08` already follow the
   rewritten §47.3.
2. **Standing R4 Proposal 2 (`BD-034`, §13.2 L2834).** Append clarifying comment
   `// sign first: sulfate(2-) is SO4-2; SO42- reads as O 42 with charge -1` to `charge   := ("+" | "-") digits?` so
   the grammar matches `BD-034.01` acceptance item 5 without altering any rule.

## Questions for the lead

1. **Post-D1P superseding acceptance items (12 children).** Because existing child acceptance items are never rewritten
   in polishing rounds, superseding items were appended where pre-D1P wording remained in item 1/2/3. Default used: each
   appended superseding item governs:
   - `BD-033.04`, `BD-033.05`, `BD-037.04`, `BD-037.05`, `BD-040.04`, `BD-040.05`, `BD-042.04`, `BD-042.05`:
     `check-substrate` (BD-019, not an ancestor) is run if present at HEAD, else enforced at BD-019 and CI/M0 exit per
     §56.0 rule 2 (`D1P-012`, non-blocking), superseding `'cited when BD-019 closes'`.
   - `BD-064.06`: `fchem-claims.json` row refusal is enforced unconditionally against direct ancestor `BD-059`
     (`D1P-020`), superseding item 3's `'when the file exists'`.
   - `BD-071.05`: `check-corpus-licenses` rerun is a non-blocking hand-off enforced by `BD-054`/`BD-056` before any
     pack moves (`D1P-022` rejected `P-071-2`), superseding item 1's `'(cited when BD-054 closes)'`.
   - `BD-074.06`: `BD-064` is a direct ancestor (`D1P-021`), so its executed example receipt is linked and cited
     directly at close-out, superseding item 1's `'cited when BD-064 closes'`.
   - `BD-081.18`: `BD-607` is a descendant of `BD-081` (`D1P-010`, `R1P-046`), so PD-36's `SlotClaim`/ledger-tombstone
     arm and PD-200 are a non-blocking downstream hand-off, superseding item 2's `'cited when BD-607 closes'`.
2. **`BD-551.06` single-crate-per-line acceptance alignment.** Item 1 still reads `crate fchem-elements/fchem-admit`
   after R4's Design step 3 fix. Default used: the appended superseding item governs (each JSON line names the single
   crate whose public operation produced it: `fchem-elements` for a molar mass, `fchem-admit` for an admission).
3. **Standing R4 questions (3 families).** `BD-034.01` (grammar-literal parses; sulfate(2-) is `SO4-2`), `BD-550.01`
   (`RightsRecord` gains non-blank `rationale` beside `signed_by`), `BD-075.05` (`KILL-ID-01` fires if the re-key is not
   invertible, §54.2). Default used: the superseding/appended items govern.
4. **Standing R3/R4 questions (17 children + `BD-192`).** The 17 children whose acceptance item 1 names the parent ref as
   JSON-lines `bead` (`BD-029.09`, `BD-030.09`, `BD-032.08`, `BD-034.08`, `BD-038.09`, `BD-041.11`, `BD-064.08`,
   `BD-065.06`, `BD-066.07`, `BD-067.08`, `BD-068.10`, `BD-069.03`, `BD-450.10`, `BD-600.12`, `BD-602.08`, `BD-603.09`,
   `BD-604.07`; default used: each child's appended superseding item naming its own ref governs), and R3's standing
   `RISK-04` questions on `BD-192`.

## Checks

Verbatim verifier outputs after all Round 5 edits:

- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
  ```text
  issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
  plan: 258 beads, 693 edges; br: 3052 issues, 693 blocks edges between BD issues
  VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
  ```
- `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
  ```text
  lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
  lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems
  ```
- `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --decomposed`:
  ```text
  lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
  lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)
  ```
- `RUST_LOG=error br dep cycles --json`:
  ```text
  {"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
  ```
- `python3 -I planning/tools/bead_coverage.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --list`:
  ```text
  issues read: 3052
  subsections: 359; named by a bead 358; exempt 1; uncovered 0
  Appendix K IDs: 1569; uncovered 0 — by family:
  uncovered subsections:
  uncovered IDs:
  ```
- **Partition-wide drift, wrapping and drop-nothing audits (all 106 families, 805 children):**
  - 0 broken D1P splices (`cannot close until`), 0 stale `cited when BD-* closes` in child bodies, 0 unresolved
    `D1b-*` proposal refs, 0 stale `689` edge counts, 0 pre-H1 §47.3 phrases.
  - Only 5 child prose lines > 118 columns remain across all 805 children: 4 intentional single-line code spans
    (`BD-029.02` L24, `BD-048.03` L6, `BD-048.04` L6, `BD-077.03` L31; never broken inside backticks per
    `DECOMPOSE_BRIEF.md`) and `BD-068.07` L13 (`cod_f1`'s 119-col verbatim quote preserved by R4).
  - `contain_missing` against all 106 archives (`planning/beads/archive/BD-NNN.md`): 104 of 106 drop 0 tokens; the only
    2 remaining archive tokens across all 106 families are deliberate R5 fixes (`src/` → canonical §41.5 `src/**` in
    `BD-010.02`, and wrong `xtask journey --check-schema` → `BD-018.06`'s §56.0 log-schema validator in `BD-553.06`).
- **Totals:** 106 families logged in partition order (`30` changed, `76` unchanged): `42` children updated, `1`
  container Decomposition row updated (`BD-077` for `BD-077.08`), and `1` intra-family sibling dependency added
  (`BD-077.08 -> BD-077.05`). This round did not edit `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, never passed
  `--force`, never closed/deleted/reopened any issue, never changed any plan-to-plan edge, never committed, and never
  deleted any file.

PASS BEADS R5 agy_p1 DONE

