# Round 6 (polishing the granular set): agy_p3

Partition: `planning/beads/partitions/R6_agy_p3.txt`, 106 families (Lane 1: `BD-001` through `BD-115` with `BD-181`,
`BD-183`, `BD-192`, `BD-450`, `BD-550`–`BD-553`, `BD-561`, `BD-600`–`BD-606`, `BD-675`). Prior round log:
`planning/beads/ROUND_5_agy_p1.md`. Brief: `planning/beads/DECOMPOSE_BRIEF.md` ("Polishing the granular set", read for
R6) and `planning/beads/BEADS_BRIEF.md` ("Rounds 2 onward").

Order: the 42 families not named in `D1_PROPOSALS_VERIFY_cod_v2.md` or `D1_PROPOSALS_VERIFY_cod_v2b.md` first, in
partition order; the remaining 64 families named by either file last, only after `planning/beads/D1_PROPOSALS_FIX_cc_f5.md`
ends with its PASS line. Each changed family line is marked `wording only` or `substantive`.

Notable plan changes since Round 5 (`ROUND_5_agy_p1.md`, commit `65b1be5`):
- `R2_PROPOSALS_FIX2_cc_v4.md` (commit `ff636e4`) restored §47.3's `"so such a record is a recorded attribution, never
  an authenticated signature, until OPEN-OWN-100's ruling names an external custodian"` scoped to suite-produced records
  (and updated `BD-068.07`).
- `D1_PROPOSALS_FIX_cc_f5.md` (from `cod_v2` and `cod_v2b`) adds §41.5's length-delimited hash input encoding
  (`deps_clone_blake3`, `normal_build_inputs_blake3`), restores `[F]/[M]` + wedge-only in §40.2's month-6 freeze, and
  applies the remaining `cod_v2`/`cod_v2b` findings.

## Families

- BD-006 (6 children): unchanged: `registries/runtime-identity.toml`, the two-mode check (at-most-one before BD-029,
  exactly-one after), ADR-110 per-workspace identities, harness/`tier-a-smoke`/fs-* arms, unit tests and §56.0 logging
  match §41.3, §41.5, §42.7 and §50.1 (G-SUB-02) with 0 dropped archive tokens
- BD-007 (4 children): unchanged: `tests/admission-smoke/a-star-check/`, once-generated lock with BLAKE3, lock-discipline
  and classification arms, FD-08/-09/-10/-18 decisions, OPEN-SUB-03 record and §56.0 logging match §41.2–§41.6, §44.1
  and §53.1 (X-R1-8) with 0 dropped archive tokens
- BD-008 (5 children): unchanged: `probes/r002-tierb/` off-graph layout, §41.7/§46.1 admission arms, G-WK-00 receipt,
  OPEN-SUB-02 toolchain fallback, G-SUB-02 probe arm, KILL-WK-03 forms and §56.0 logging match §41.6–§41.7, §43.1,
  §43.4 and §50.1 with 0 dropped archive tokens
- BD-009 (6 children): unchanged: `probes/w7-md-pilot/` declaring `[workspace]`, `SPEC.md` (with R4 drift timestep and
  start point), std-only X-B2-1 kernel with unit/drift tests, x86-64 reproduction, aarch64 timing or refusal with
  OPEN-RUNG-05/-17 defaults and §56.0 logging match §17, §21.2–§21.3, §44.3 and §53.1 with 0 dropped archive tokens
- BD-010 (4 children) [substantive]: `BD-010.02` aligned `normal_build_inputs_blake3` to live §41.5's length-delimited
  hash input encoding (`fchem-normal-build-inputs-v1`, tags `0x00`/`0x10`/`0x01`/`0x02`/`0x11`, byte-wise UTF-8 sorting
  and canonical TOML of `[dependencies]`/`[features]`), added the `a`/`bc` vs `ab`/`c` boundary-separation and
  TOML-reordering property tests, added `§41.5` to Plan references and appended one acceptance item. The other 3
  children match §41.2–§41.6 and §50.1 (G-SUB-03, G-SUB-105)
- BD-011 (4 children): unchanged: UA-07 and UA-08 ask records via the owner (ADR-019), P1/M2/X-R1-1 and sorption-card
  fallbacks, UA ledger rows, OPEN-OWN-14 citation and §56.0 logging match §16.7, §19.2, §53.2, §54.1 row 9 and App. F
  (note: R5's log line mis-summarized BD-011 as the §33.3 census) with 0 dropped archive tokens
- BD-013 (5 children) [substantive]: `BD-013.01` and `BD-013.04` restored live §47.3's epistemic guard (commit
  `ff636e4`, `R2_PROPOSALS_FIX2_cc_v4.md`: `"so such a record is a recorded attribution, never an authenticated
  signature, until OPEN-OWN-100's ruling names an external custodian"`) on FrankenChemistry-produced licence-map and
  counsel-signed `FactsOnly` records, each with one appended acceptance item. The other 3 children match §33.2–§33.7,
  §34.1 and §53.1 (OPEN-DATA-01/-02) with 0 dropped archive tokens
- BD-014 (4 children): unchanged: two-engineer-day crosslinked-PU search, six-field hit records, CC-BY/T-FACTS counting
  rule, D-003 branch input, G-DATA-17 (a) dated report (including "none") and §56.0 logging match §34.1–§34.8, §50.1
  and §53.1 (OPEN-DATA-11) with 0 dropped archive tokens
- BD-015 (4 children): unchanged: bounded PCM-composite DOI search, CC-BY-only counting, separate initial-touch and
  sustained-absorption observables (OPEN-OWN-05), G-DATA-17 (b) dated DOI table (including "none") and §56.0 logging
  match §34.1, §34.7–§34.8, §38 and §53.1 (OPEN-DATA-12) with 0 dropped archive tokens
- BD-181 (7 children): unchanged: §32.5 sibling revisions with reasons, rch xtask build with re-resolve/restore/re-hash,
  both planted controls, external absolute-path compile, `upstream.lock`, OPEN-DATA-10 ADR/default and §56.0 logging
  match §32.5, §32.10, §41.7 and §53.1 with 0 dropped archive tokens
- BD-021 (7 children): unchanged: 28-crate + worker + MCP §44.2 rows and slices, std-only `xtask loc`, 80/100%/ceiling
  rules (ADR-118 correctness fixes never blocked), `[[debt]]`/`[[amendment]]` validation, `check-scope`, four PD-252
  arms and §56.0 logging match §44.2, §44.4 and §50.1 (G-SUB-07) with 0 dropped archive tokens
- BD-023 (5 children): unchanged: CGR-03 literal and `ClaimAdmissionHandle` handle rules (DR-X1-3), CGR-04 no-promotion
  lint (empty set passing at M0), rename property, PD-54/handle/PD-55 arms and §56.0 logging match §7.1, §7.3, §47.5
  and §48.10 with 0 dropped archive tokens

- BD-024 (5 children): unchanged: L1–L5 `capability-maturity.json`, level lint with malformed-JSON refusal, ADR-017
  notation lint, both planted/honest arms, unit tests and §56.0 logging match §44.3 and §47.5 with 0 dropped archive
  tokens
- BD-025 (4 children): unchanged: `registries/enums.toml` M0 counts and ceilings, `xtask check-enums` with R5's missing-
  enum and unregistered-ADR ceiling tests, both planted/honest arms and §56.0 logging match §47.5 and INV-SUB-06 with 0
  dropped archive tokens
- BD-026 (7 children): unchanged: BLAKE3 licence registry with rider, `license_file`/root-`LICENSE` resolution, SPDX
  over three closures with monotone property, §44.5 trusted boundary, clean-room/process-call lint, seven arms and
  §56.0 logging match §33.5, §44.5, §47.5 and §50.1 (G-SUB-10/-11) with 0 dropped archive tokens
- BD-027 (8 children): unchanged: `cargo xtask ci` aggregator with order-independence property, registry self-check,
  per-merge/nightly/weekly lanes under `timeout 3600` with `sbh` first, `docs/delivery/CI.md` with ISA matrix and no
  GitHub Actions, visible arms, candidate runs and §56.0 logging match §45.4, §46.5, §47.5–§47.6 and AR04 with 0
  dropped archive tokens
- BD-603 (10 children): unchanged: out-of-tree authority, hermetic boundary with R5's `cache/raw/` out-of-git store,
  writer receipt, digest property, DSR hosting with full receipt join, `xtask integrate` CAS swap, 13 G-SUB-103 arms,
  real integration e2e and §56.0 logging match §32.4, §33, §47.6–§47.7, §49.3 and ADR-103 with 0 dropped archive tokens
  (R3/R4/R5 `BD-603.09` question stands)
- BD-028 (5 children): unchanged: L0 row 24, empty `--locked` `fchem-runtime` crate (`kind:row` carries no logic per
  §56.0 rule 2), `CONTRACT.md` (10 headings, "all journeys", empty per-op determinism table, 7 owned gates), all 7 row
  checks and §56.0 logging match §42.2, §44.2, §44.5 and §56.0 rule 2 with 0 dropped archive tokens
- BD-029 (10 children): unchanged: `RULE_1_1`, sole `enter`/`run_bounded` constructor, 64-seed `lab::run` replay, §42.4
  `meet` properties, four M0 region kinds, versioned `RuntimeProfile` with three `FCHEM-SUB-RUNTIME-PROFILE` refusals,
  CG4-01 arms with 12-oracle limit, e2e and §56.0 logging match §42.2–§42.4, §46.1 and §48.7 with 0 dropped archive
  tokens (R3/R4/R5 `BD-029.09` question stands)
- BD-030 (10 children): unchanged: remaining-envelope admission, `KernelBudget` at `Checkpoint`, lineage split
  invariance, `ensure_thread_env` exec vs `enter` refusal, `[env]` check, §42.2 reservations, G-SUB-08 in-process arms
  with CG4-05, e2e and §56.0 logging match §42.2, §46.3, §46.5–§46.7 and §48.7 with 0 dropped archive tokens (R3/R4/R5
  `BD-030.09` question stands)
- BD-031 (5 children): unchanged: L0 row 1, empty `--locked` `fchem-elements` crate (`kind:row` carries no logic per
  §56.0 rule 2), `CONTRACT.md` (10 headings, `J0-network` stoichiometry, empty determinism table, CG3-04 `fchem-elements`
  arm), D1P-012 non-blocking `check-substrate` check (reflowed in R5) and §56.0 logging match §13.1, §44.2 row 1, §44.5
  and §56.0 rule 2 with 0 dropped archive tokens
- BD-032 (9 children): unchanged: pinned CIAAW pack with second-agent check, `FCHEM-ID-UNKNOWN-ELEMENT`, `fs-ivl`
  enclosure, §30.1 std-only codec, `Id<K>` 81-byte checkpoint without `From<[u8; 8]>`, CG3-04/midpoint/PD-47 arms,
  `J0-network`/stoichiometry e2e and §56.0 logging match §13.1, §30.1, §45.5 and §48.6 with 0 dropped archive tokens
  (R3/R4/R5 `BD-032.08` question stands)
- BD-033 (5 children): unchanged: L1 row 2, empty `--locked` `fchem-formula` crate (`kind:row` carries no logic per
  §56.0 rule 2), `CONTRACT.md` (10 headings, `J0-network` stoichiometry, empty determinism table, §29.6 error model,
  CG0-01/CG3-01 gates), R5's D1P-012 non-blocking `check-substrate` wording on `BD-033.04/.05` and §56.0 logging match
  §13.2, §44.2 row 2 and §56.0 rule 2 with 0 dropped archive tokens
- BD-034 (9 children): unchanged: §13.2 grammar with R4's sign-first charge tests (`SO4-2`, `SO42-`, `[Cu(NH3)4]+2`),
  typed refusals (`FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-NUM-OVERFLOW`), canonical order, LCM
  balance (`FCHEM-ID-COMPOSITION-UNCLOSED`, PD-13), seeded fuzz/round-trip properties, CG3-01 (PD-540), e2e and §56.0
  logging match §13.2, §29.6 and §48.3/§48.6 with 0 dropped archive tokens (R3/R4/R5 `BD-034.01` and `BD-034.08`
  questions stand)
- BD-037 (5 children): unchanged: L1 row 5 (ADR-016.1), empty `--locked` `fchem-polymer` crate (`kind:row`),
  `CONTRACT.md` (10 headings, `J0-network`, empty determinism table, `FCHEM-IO-BIGSMILES-DESC`/`-MWD-INVALID`, owned
  gates), R5's D1P-012 non-blocking `check-substrate` wording on `BD-037.04/.05` and §56.0 logging match §13.4–§13.5,
  §44.2 row 5, ADR-016.1 and §56.0 rule 2 with 0 dropped archive tokens
- BD-038 (10 children): unchanged: `PolymerSpec`/`Mwd` (PD-14 compile-fail), MWD validation (CG0-12/PD-21/
  `FCHEM-IO-MWD-INVALID`, INV-ID-91 compile-fail and moments-only refusal), `PolymerSpecId`, output-only
  `NetworkModelId`, BigSMILES subset (`FCHEM-IO-BIGSMILES-DESC`, 10 000-input seeded no-panic property), grammar suite
  under `tests/oracles/`, 2–4k month-2 LOC slice, polyol e2e and §56.0 logging match §13.4–§13.5, §30.2 and §48.3 with
  0 dropped archive tokens (R3/R4/R5 `BD-038.09` question stands)
- BD-040 (5 children): unchanged: L1 row 6, empty `--locked` `fchem-formulation` crate (`kind:row`), `CONTRACT.md` (10
  headings, `J0-network`, empty determinism table, §29.6 error model, 9-row owned-gate table), R5's D1P-012
  non-blocking `check-substrate` wording on `BD-040.04/.05` and §56.0 logging match §13.4–§13.5, §44.2 row 6 and §56.0
  rule 2 with 0 dropped archive tokens
- BD-042 (5 children): unchanged: L1 row 7, empty `--locked` `fchem-registry` crate (`kind:row`), `CONTRACT.md` (10
  headings, `J0-network`, empty determinism table, INV-ID-09 32-byte rule, 7-row owned-gate table), R5's D1P-012
  non-blocking `check-substrate` wording on `BD-042.04/.05` and §56.0 logging match §30.1–§30.8, §44.2 row 7 and §56.0
  rule 2 with 0 dropped archive tokens
- BD-044 (3 children): unchanged: L1 row 8 (ADR-016.2), empty `--locked` `fchem-specimen` crate, `CONTRACT.md` (10
  headings, coating refusal journey J-B-02 and A-4, INV-ID-11/NL-05, owned gates), R5's cleaned D1P-012 `BD-044.03`
  close-out and §56.0 logging match §30.2, §30.7, §44.2 row 8 and §56.0 rule 2 with 0 dropped archive tokens
- BD-046 (3 children): unchanged: L1 row 9, empty `--locked` `fchem-claim` crate, `CONTRACT.md` (10 headings, all
  journeys, ADR-003 charter and tombstone grep, §29.6 CLM rows, corrected CGX-06 gate table), R5's cleaned D1P-012
  `BD-046.03` close-out and §56.0 logging match §6.1, §29.6, §44.2 row 9, ADR-003 and §56.0 rule 2 with 0 dropped
  archive tokens
- BD-049 (3 children): unchanged: L1 row 10, empty `--locked` `fchem-admit` crate, `CONTRACT.md` (10 headings, all
  journeys, INV-CLM-02, ADR-004 amended, OPEN-CLM-03, corrected G-GYM-09 and G-CLM-100 OS-arm qualifier), R5's cleaned
  D1P-012 `BD-049.03` close-out and §56.0 logging match §7.1, §29.6, §44.2 row 10, §50.1 and §56.0 rule 2 with 0
  dropped archive tokens
- BD-051 (3 children): unchanged: L1 row 11, empty `--locked` `fchem-packs` crate + `fchem-pack` bin, `CONTRACT.md`
  (10 headings, all journeys, NL-01..05/-08, §29.6 DATA codes, 8-row gate table), R5's cleaned D1P-012 `BD-051.03`
  close-out and §56.0 logging match §7.4, §29.6, §44.2 row 11, ADR-016.13 and §56.0 rule 2 with 0 dropped archive tokens
- BD-057 (3 children): unchanged: UTIL row 26 (`fchem-vv` six normal + four FD dependencies, 4–8k LOC), `CONTRACT.md`
  (10 headings, M0 journey harness, 10 owned gates including G-VV-CGO-03 and G-VV-103, receipt exemption CGR-06) and
  §56.0 logging match §41.4, §44.2 row 26, ADR-016.7 and §56.0 rule 2 with 0 dropped archive tokens
- BD-076 (3 children): unchanged: L1 row 21 (`fchem-wire`, Cx-free, `elements` + FD-01..03, ADR-007, 1.5–3k LOC),
  `CONTRACT.md` (10 headings, `J0-touch` worker request, INV-WK-08/INV-SUB-06, 4 owned gates, OPEN-SUB-02/-07/-11
  defaults) and §56.0 logging match §43.1, §43.4, §44.2 row 21 and §56.0 rule 2 with 0 dropped archive tokens
- BD-080 (3 children): unchanged: L4 row 22 (`fchem-fsim-client`, `wire` + `runtime` + FD-16, 2–4k LOC, INV-SUB-04),
  `CONTRACT.md` (10 headings, `J0-touch` worker request, 7 owned gates including CG4-03 PD-36/PD-200) and §56.0 logging
  match §43.3–§43.6, §44.2 row 22, §48.7 and §56.0 rule 2 with 0 dropped archive tokens
- BD-083 (3 children): unchanged: L4 row 23 (ADR-016.5 `fchem-ledger`, `claim` + `specimen` + `runtime` + FD-16, no
  FD-17 fsqlite before M2, 5–10k with 1.5–3k month-6 slice), `CONTRACT.md` (10 headings, all journeys, ADR-004/016.5
  boundary, G-SUB-104 write/recovery vs restore split, 5 owned gates) and §56.0 logging match §42.8, §44.2 row 23 and
  §56.0 rule 2 with 0 dropped archive tokens
- BD-085 (3 children): unchanged: L4 row 18 (`fchem-protocol`, `specimen` + `claim` + `wire` + FD-02, 8–15k LOC),
  `CONTRACT.md` (10 headings, `J0-touch` stages 7–8, INV-PROT-01/-02, 11 owned gates including CG3-05 PD-07 and CGX-08
  `FCHEM-PROT-RATE-EXTRAPOLATION`) and §56.0 logging match §23.1–§23.5, §44.2 row 18 and §56.0 rule 2 with 0 dropped
  archive tokens
- BD-090 (3 children): unchanged: L4 row 19 (ADR-016.4 `fchem-arena`, `claim` + `protocol` + FD-02, 5–10k with 2–4k
  month-6 slice), `CONTRACT.md` (10 headings, `J0-network` beside R∅, INV-GYM-01/-03/-04/-16, `UtilityComparison`
  boundary, OPEN-OWN-11 `Unset`, 6 owned + 3 later gates) and §56.0 logging match §25.5, §44.2 row 19 and §56.0 rule 2
  with 0 dropped archive tokens
- BD-092 (3 children): unchanged: L4 row 20 (ADR-016.6 `fchem-ir`, `protocol` + `arena` + `wire`, no FD, no fs-ir/
  fs-session DR-X4-13, 6–12k with 2–4k month-6 slice), opcode ratchet row (ceiling 8, current 0), `CONTRACT.md` (10
  headings, `J0-touch` study + G-WK-03 trace, 4 gate rows) and §56.0 logging match §26.2, §44.2 row 20 and §56.0 rule 2
  with 0 dropped archive tokens
- BD-093 (11 children): unchanged: `fchem.study/1` AST round-trip property, 8-opcode v1 set under ratchet ceiling 8
  with generated catalog (`FCHEM-GYM-OPCODE-UNKNOWN`), `StudyId` key-order stability, Five Explicits admission
  (`FCHEM-GYM-EXPLICIT-MISSING` + `FCHEM-GYM-EXCEEDS-MACHINE-LAW`), `fs-qty` unit checks, total deterministic lowering
  (`exposure.apply` -> `FCHEM-PROT-NO-PHYSICS` [101]), `worker.call` to `EvaluateBatch` (INV-WK-08), `CONTRACT.md` rows,
  planted arms, `J0-touch` + dropped-`seeds` e2e and §56.0 logging match §26.1–§26.2, §29.3–§29.6 and §43.2 with 0
  dropped archive tokens
- BD-113 (5 children): unchanged: L2 row 13 (`fchem-rung-gc`, `molgraph` + `polymer` + `claim` + FD-02, 4–8k LOC),
  `CONTRACT.md` (10 headings, wedge-1A Tg coupon, INV-RUNG-09/-10/-60, SeedPrior/Rank-after-G-RUNG-06, 5 owned gates
  with CG2-06/G-RUNG-14), both-way row checks and §56.0 logging match §14.3–§14.4, §44.2 row 13 and §56.0 rule 2 with 0
  dropped archive tokens
- BD-115 (5 children): unchanged: L2 row 14 (ADR-016.3 `fchem-rung-network`, `polymer` + `formulation` + `claim` +
  FD-01/02, no FD-18 at M1, 6–12k with 3–5k month-6 slice), `CONTRACT.md` (10 headings, `J0-network` network stage,
  INV-RUNG-11, 5 owned gates), both-way row checks with FD-18-at-M1 refusal and §56.0 logging match §15.1–§15.4, §44.2
  row 14, ADR-016.3 and §56.0 rule 2 with 0 dropped archive tokens
