# Beads round 2 (polishing): agy_p1

**Partition.** `planning/beads/partitions/R2_agy_p1.txt`: 89 beads, week 1 (17) and M0 (72), BD-001 … BD-075 in §56.2–§56.3 table order (written in round 1 by `cc_b1`). Plan: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` at `e46bff4` (post-R1 proposal integration and Phase C fix pass `3edf48a`). Pending fixes checked: `planning/beads/R2_PENDING_FIXES.md` (BD-551 R1 in this partition).

## Bead log (table order; appended as each bead completes)
- BD-001 (`fc-bd-001-t7y`): unchanged: verified against §53.0–§53.3, §54.1, §54.13, §17.4 and §56.2; all 19 OPEN-OWN rulings, deadlines, defaults, D-001/D-002/D-015 arithmetic, recorders and 8 acceptance items match the current plan (filed Proposal P1 for §53.2 OPEN-OWN-13 deadline cell omitting `(f) month 1`).
- BD-002 (`fc-bd-002-ynu`): unchanged: verified against §53.2 OPEN-OWN-01, §46.1 bootstrap build exception, §54.13 and §56.2; outcomes, scope/limits/expiry/label, default record and 5 acceptance items match the current plan.
- BD-003 (`fc-bd-003-1sz`): updated stale pre-R1 edge counts (`674` → `685`) in Design to match post-R1 §56.1; fleshed out G-SUB-100 build-arm scaled build-script fixtures (aggregate allocation, process and CPU fan-out) and §46.1 bound receipt fields in Tests; added 1 acceptance item (now 15).
- BD-004 (`fc-bd-004-vhh`): unchanged: verified against §41.4–§41.7, §32.5, §42.7, §44.1 and §56.2; all FD rows, lock fields, 10 local-only bundle commits, sibling revisions, source-admission controls and 11 acceptance items match the current plan.
- BD-005 (`fc-bd-005-x6b`): unchanged: verified against §41.3–§41.7, §42.7, §44.1, §46.1, §50.1 G-SUB-01, §51.1 KILL-SUB-01 and §56.2; harness members, lock discipline, binding and 9 acceptance items match the current plan.
- BD-006 (`fc-bd-006-j04`): resolved stale `[U]` for MCP adapter bead (`BD-168`, WP-30, §56.5) and named G-SUB-106 arm owners (`BD-019` static, `BD-081` worker pipe, `BD-168` MCP socket) in Out of scope and Plan references.
- BD-007 (`fc-bd-007-5jk`): fixed FD-18 consumer phase phrasing (kinetic MC is M2 `BD-153` while FD-18 opens M1 for `fchem-gym` seeding) and clarified BD-005/BD-007 parallel ordering independence under BD-004.
- BD-008 (`fc-bd-008-7ly`): unchanged: verified against §41.2, §41.6–§41.7, §43.1, §43.4, §50.1 G-WK-00 and §56.2; salt, patches, source/build admission, G-SUB-02 probe arm, lock lifecycle, KILL-WK-03 record and 9 acceptance items match the current plan.
- BD-009 (`fc-bd-009-1rr`): unchanged: verified against §21.2–§21.3, §53.1 OPEN-RUNG-05/-17 and §56.2; SPEC.md fields, X-B2-1 reproduction band, aarch64/refusal branches, build admission and 9 acceptance items match the current plan.
- BD-010 (`fc-bd-010-ls2`): unchanged: verified against §41.2–§41.6, §50.1 G-SUB-03/G-SUB-105 and §56.2; harness lock scope, V0 closure, source hashes, double rustdoc-JSON digest, no-tripwire rule and 7 acceptance items match the current plan.
- BD-011 (`fc-bd-011-5bq`): unchanged: verified against Appendix F UA-07/UA-08, §16.7, §19 X-R1-1, §53.2 OPEN-OWN-14 and §56.2; ask fields, fallbacks, citation and 5 acceptance items match the current plan.
- BD-012 (`fc-bd-012-k8t`): fixed Phase C L1 residue in Scope table and Design (`UA-26` Needed `M1` → `M0`, non-provisional Appendix F rows `M0`/`M2`/`M1`); resolved `[U]` in Out of scope for UA-100 (`BD-079`, §41.7) and UA-50..62 (unminted §56.6 M3/M4 rows); added 1 acceptance item (now 6).
- BD-013 (`fc-bd-013-a51`): unchanged: verified against §33.2–§33.3, §33.7, §34.1, §53.1 OPEN-DATA-01/-02 and §56.2; tier profiles, 28 `seed-v1` strings, source register, hard rejects, OPEN-DATA asks and 6 acceptance items match the current plan.
- BD-014 (`fc-bd-014-u18`): resolved stale `[U]` in Out of scope naming `BD-121`/`BD-122`/`BD-555` (curation/lineage) and `BD-559`/`BD-560` (§34.7 uncertainty and measurement-model audit), updated Plan references.
- BD-015 (`fc-bd-015-8zz`): resolved stale `[U]` in Out of scope naming `BD-121`/`BD-122`/`BD-555` (curation/lineage) and `BD-559`/`BD-560` (§34.7 uncertainty and measurement-model audit), updated Plan references.
- BD-181 (`fc-bd-181-cvn`): unchanged: verified against §30.6, §32.5, §32.10, §41.7, §53.1 OPEN-DATA-10 and §56.2; build/re-resolve/restore flow, `upstream.lock` sibling reasons, two planted controls, OPEN-DATA-10 default and 8 acceptance items match the current plan.
- BD-016 (`fc-bd-016-i6s`): added post-R1 KILL-WK-03 form beads `BD-089` and `BD-300` to Plan references and added 1 acceptance item (now 9) confirming all 17 post-R1 KILL-WK-03 forms in the branch manifest (superseding item 5's pre-R1 count of 15).
- BD-017 (`fc-bd-017-npz`): resolved stale `[U]` for `xtask` LOC budget (`3–6k` non-test Rust lines per §44.2).
- BD-018 (`fc-bd-018-wo7`): added post-R1 direct dependent `BD-600`, documented nullable `"journey": null` non-journey §56.0 log rule + unit test, and replaced `[U: not read]` with §37.8 `OPEN-WEDGE-01`/`-06` and §53.1 `OPEN-WEDGE-08`.
- BD-019 (`fc-bd-019-bnx`): unchanged: verified against §41.3, §41.5, §42, §42.7 ADR-110, §44.5, §47.1, §47.5, §50.1 G-SUB-02/G-SUB-04/G-SUB-106 and §56.3; all 7 G-SUB-04 planted defects, honest fixture, `check-runtime-identity` workspace rules, G-SUB-106 arm owners and 7 acceptance items match the current plan.
- BD-553 (`fc-bd-553-bmg`): corrected §41.7 source-admission owners in Out of scope (`BD-004`/`BD-005`/`BD-008`, §46.1 in `BD-003`) and made e2e non-journey §56.0 logging (`"journey": null`) honest about `BD-018` not being an ancestor (filed Proposal P2 for `BD-553 -> BD-018`).
- BD-020 (`fc-bd-020-dio`): unchanged: verified against §32.5, §41.4–§41.6, §47.5, §50.1 G-SUB-03/G-SUB-10 and §56.3; all 9 planted defects, 3 honest controls, direct-only confinement, lock immutability, sibling re-hash and 9 acceptance items match the current plan.
- BD-021 (`fc-bd-021-8js`): restated exact §44.2 per-crate LOC targets and row slices inline in Design for all 28 crates, `xtask`, worker and MCP so implementers do not need to open the plan.
- BD-022 (`fc-bd-022-xbs`): fixed layer-table citation (`§44.1` → `§44.2`) and added INV-WEDGE-01 core→journeys/gym arm to Gate arms table.
- BD-023 (`fc-bd-023-nxe`): unchanged: verified against §7.1, §7.3, §47.5, §48.10 CGR-03/04, ADR-004, DR-X1-3 and §56.3; PD-54/PD-55, handle rule, honest controls and 6 acceptance items match the current plan.
- BD-024 (`fc-bd-024-5ew`): corrected `capability-maturity.json` file path from repository root to `registries/capability-maturity.json` per §44.1 tree and BD-003; added 1 acceptance item (now 6).
- BD-025 (`fc-bd-025-m34`): corrected `fchem-enumeration-ratchet.json` file path from repository root to `registries/fchem-enumeration-ratchet.json` per §44.1 tree and BD-003; added `BD-093` to Plan references; added 1 acceptance item (now 6).
- BD-026 (`fc-bd-026-aly`): unchanged: verified against §41.3, §44.5, §47.1–§47.2, §47.5, §50.1 G-SUB-10/11 and §56.3; all 7 planted defects, honest closures, `registries/trusted-boundary.toml` entries, Phase C L12 fix and 7 acceptance items match the current plan.
- BD-605 (`fc-bd-605-yne`): resolved stale `[U]` for `normal_build_inputs_blake3` (`src/`, `build.rs`, `[dependencies]`, `[features]` per §41.5 DR-X5-6) and aligned e2e logging to §56.0 `"journey": null` without assuming non-ancestor `BD-018`.
- BD-027 (`fc-bd-027-gjk`): explicitly listed transitive ancestor `BD-018` (`journey --check-schema`, INV-WEDGE-01 lints, via `BD-022`) in Scope and Inputs for `cargo xtask ci`.
- BD-600 (`fc-bd-600-898`): resolved stale `[U]` in e2e log fields using post-R1 §56.0 non-journey rule (`"journey": null`, `"stage"` naming the M0 exit-form fixture).
- BD-603 (`fc-bd-603-vnl`): resolved stale `[U]`s for §47.7 strong-separation owner (`BD-608`, OPEN-OWN-100) and e2e non-journey log fields (`"journey": null`, §56.0); fixed transitive Inputs attribution for `BD-003`/`BD-004`/`BD-181`/`BD-018`.
- BD-028 (`fc-bd-028-cg7`): unchanged: verified against §44.2 row 24, §44.5, §56.0 rule 2, §42.2, §46.3, §50.1 and §56.3; all 5 row criteria, first owned gates table and 7 acceptance items match the current plan.
- BD-029 (`fc-bd-029-pwv`): asserted exact `FCHEM-SUB-RUNTIME-PROFILE` refusal code in Unit tests and Gate arms table for ambient-default, inline-fallback `(0, 0)` and effective-config-mismatch `RuntimeProfile` checks.
- BD-602 (`fc-bd-602-zfo`): resolved stale `[U]` for BD-601/BD-602 runner-slot reconciliation (`BD-075` per Phase C H1), named `BD-153` for CG5-04 in Out of scope, removed internal R1 proposal note `P31-3`, added `BD-075` and `BD-153` to Plan references.
- BD-030 (`fc-bd-030-fve`): removed internal R1 proposal note `P31-3` in OPEN items and Failure modes, added `BD-075` (named in post-Phase-C Done-when) to Plan references.
- BD-031 (`fc-bd-031-jb8`): updated CG3-04 gate row to post-R1 §48.6 owners (including `fchem-elements` g/mol vs kg/mol arm) and removed internal R1 proposal note `P31-6`.
- BD-032 (`fc-bd-032-2k9`): resolved stale `[U]` for fs-ivl §45.5 properties (`CertifiedEnclosure` + `VerifiedInterval`, never `ExactValue` per PD-483) and asserted `FCHEM-ID-UNKNOWN-ELEMENT` in Unit tests.
- BD-033 (`fc-bd-033-09t`): resolved stale pre-R1 `[U]` in Design Error model naming `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-ID-COMPOSITION-UNCLOSED` and `FCHEM-NUM-OVERFLOW`.
- BD-034 (`fc-bd-034-00x`): asserted exact `FCHEM-ID-FORMULA-SYNTAX` and `FCHEM-ID-UNKNOWN-ELEMENT` codes in Unit tests and added `PD-540` to Plan references.
- BD-035 (`fc-bd-035-vuc`): added post-R1 `FCHEM-IO-GRAPH-SIZE-CAP` to Design Error model and updated CG3-01 owner list to include `fchem-formula` per §48.6.
- BD-036 (`fc-bd-036-om8`): resolved contradiction between stale `[U]` on aromatic vs Kekulé `MoleculeId` and post-R1 CG3-11 `PD-541`; made size-cap unit test exact (200/201 heavy atoms, `FCHEM-IO-GRAPH-SIZE-CAP`); updated App. K refs and added 1 acceptance item (now 18).

- BD-037 (`fc-bd-037-q1w`): added post-R1 `FCHEM-IO-MWD-INVALID` to Design Error model and updated CG0-01 (`fchem-polymer`, PD-14) and CG3-11 (`fchem-molgraph`, PD-541) gate owners per §48.3 and §48.6.
- BD-038 (`fc-bd-038-qd8`): removed internal R1 proposal note `P31-10` from Out of scope and asserted exact `FCHEM-IO-MWD-INVALID` code for PD-21 in Unit tests.
- BD-039 (`fc-bd-039-mxu`): added post-R1 direct dependent `BD-555` to Purpose and Plan references, resolved `[U]` on non-journey §56.0 log fields (`journey: null`), and added `FCHEM-IO-GRAPH-SIZE-CAP` to Failure modes.
- BD-040 (`fc-bd-040-dwm`): updated CG3-11 owners in Gate arms table to include `fchem-molgraph` (`PD-541`) per §48.6 and added `PD-540`, `PD-541` and `PD-542` to Plan references.
- BD-041 (`fc-bd-041-dxy`): resolved stale `[U]` for `MaterialArchitecture`/`Layer`/`Interface` (ADR-043) to `BD-308` (M2, WP-40; §30.2, §56.5) and added `PD-542` and `BD-308` to Plan references.
- BD-042 (`fc-bd-042-kly`): updated `BD-043` e2e reference to post-R1 `J0-network`/identity (and `J0-touch`/identity), updated CGX-04 owners per §48.9 (`fchem-molgraph`, `fchem-registry`, `fchem-gym`), and named `BD-454` for M1 `G-ID-70`.
- BD-043 (`fc-bd-043-nzq`): updated CGX-04 owners per §48.9, named `BD-454` for M1 `G-ID-70`, and added 1 acceptance item (now 9) confirming post-R1 `J0-network`/identity (and `J0-touch`/identity) bead-owned fixture check and §56.0 JSON-lines log.
- BD-044 (`fc-bd-044-nrw`): named `BD-453` for M1 `G-ID-04` (`PD-175`) in Out of scope, Gate arms and Plan references, and replaced `[U]` on `FCHEM-ID-HISTORY-MISMATCH` with §7.6/§29.6 and §24.3 G-GYM-530 citations.
- BD-045 (`fc-bd-045-knt`): named `BD-453` for M1 `G-ID-04` and removed spurious `[U]` on `SlotClaim.subject` (§30.2 explicitly defines it in `fchem-claim`).
- BD-552 (`fc-bd-552-dak`): added `crate:fchem-polymer` label (edits `PolymerSpec` fields), noted branch-length distributions alongside sequence-architecture and tacticity per §30.2/§30.8, added unit tests for unattributed `EquivalenceMapping` refusal and `TautomerFamilyRetrieval` transport refusal, and added `§47.7`, `OPEN-OWN-100` and `BD-142` to Plan references.

- BD-046 (`fc-bd-046-h06`): completed missing PD IDs and owning beads in Gate arms (`CGX-06` M0/M1 split, `G-CLM-06` PD-187/`BD-502`, `G-CLM-73` `BD-452`, `G-CLM-71` PD-170/PD-121/`BD-451`, `G-CLM-72` `BD-459`, `G-CLM-80` `BD-500`) and added post-R1 CLM-use codes (`-UNIT-SENSITIVITY`, `-AMBIGUITY-UNDECLARED`) to Design.
- BD-047 (`fc-bd-047-h76`): unchanged: verified against §6.1–§6.3, §6.7, §6.9, §7.3–§7.4, §38.8 stage 4 and §56.3; origin/form/declaration types, ordered composition axes, ≥ 10⁵-DAG G-CLM-03 test, G-CLM-02 boundary checks, post-R1 §56.0 rule 3 e2e fixture and 8 acceptance items match the current plan.
- BD-048 (`fc-bd-048-cl2`): added `crate:xtask` label (implements G-RUNG-09 slot-registry lint), removed internal R1 note `(P31-17)`, named `BD-117`/`BD-350`/`BD-136`, and resolved stale `[U]` on §56.0 non-journey `journey: null` field.
- BD-049 (`fc-bd-049-ats`): aligned `G-GYM-09` staging in Gate arms with post-R1 §50.2/`BD-050` (M0 `BD-050` A-1 fixture, M1 `BD-104`, M2 `BD-157`) and named `BD-151` (M2 K-OBS) and `BD-459` (M2 G-CLM-72).
- BD-050 (`fc-bd-050-96l`): used canonical `FCHEM-CLM-POLICY-MISMATCH` and `FCHEM-CLM-VERIFIER-DENY` codes in Unit tests, removed internal R1 note `P31-16 pattern`, clarified §56.0 rule 3 bead-owned fixture schema in e2e (`BD-065` reruns once `J0-network` lands), and added `BD-104`/`BD-151`/`BD-157` to Plan references.
- BD-551 (`fc-bd-551-h69`): pending fix applied (R1: verified against §13.1, updated `Failure modes` isotope refusal to `FCHEM-ID-UNKNOWN-ELEMENT` and resolved `OPEN items` isotope-mass source, appended `beads R1 Phase C re-check (cc_v1): R1` to notes); then polished: added `crate:fchem-admit` label (co-owns G-ID-92 and K-VER receipts), removed internal R1 notes `P31-19`/`P31-16`, resolved stale `[U] passport arm before BD-100` per R1P-027, added `FCHEM-ID-UNKNOWN-ELEMENT` unit test and clarified §56.0 rule 3 fixture schema in e2e.
- BD-051 (`fc-bd-051-84z`): resolved `[U]` in Design Error model with §29.6 `fchem-packs` DATA codes (`-AXES-MISSING`, `-EXTENSION-MISSING`, `-RIGHTS-PURPOSE`, `-ROLE-DESTINATION`), updated CG3-04 owners per §48.6 (`fchem-elements` `BD-032`), added `G-DATA-06`/`G-DATA-93` and owning bead IDs (`BD-052`, `BD-053`, `BD-054`, `BD-061`, `BD-126`, `BD-550`, `BD-555`, `BD-557`) to Gate arms and Plan references.
- BD-052 (`fc-bd-052-68v`): removed internal R1 notes `P31-20`/`P31-16`, named `BD-079`/`BD-148` (`G-DATA-07`) and `BD-127` (M1 emitters), clarified §56.0 rule 3 bead-owned fixture schema in e2e, added `§48.6 (CG3-04; PD-29)` and bead refs, and added 1 acceptance item (now 11) covering post-R1 `G-VV-CG3-04` (`PD-29`) from Done-when.
- BD-053 (`fc-bd-053-3k8`): unchanged: verified against §7.4–§7.5, §32.8, §32.10, §48.3 (CG0-05/CG0-09, PD-18/PD-412), §50.1 and §56.3; NL-01..05/NL-08 checks, G-DATA-02 (A-9) M0 arms, CG0-09 lint, property tests and 12 acceptance items match the current plan.
- BD-054 (`fc-bd-054-d78`): resolved stale `[U]`s for `G-DATA-03` lineage-audit owner (`BD-122`, M1 WP-34) and `xtask` LOC budget (`3–6k` non-test Rust lines per §44.2), added `§44.2` and `BD-122` to Plan references.
- BD-550 (`fc-bd-550-i6r`): resolved stale `[U]`s for Claim Passport bead (`BD-100`, M1 WP-20) and §56.0 non-journey e2e log fields (`journey: null`), added `BD-100` to Plan references.
- BD-561 (`fc-bd-561-pma`): resolved misleading `[U]` on `DependenceGroupId` M0 owner (`§30.9` M1 type owned by `BD-555`; recorded as §34.8 report field in these M0 reports).
- BD-055 (`fc-bd-055-74o`): named `BD-453` (`G-ID-04`), `BD-126` (`G-ID-03`), `BD-050` (L5) and `BD-067` (e2e rerun); stated exact `2–4k` `fchem-registry` LOC target (§44.2 row 7); clarified §56.0 rule 3 fixture schema in e2e; added 1 acceptance item (now 11) superseding stale pre-R1 item 4 (`pending P61-2`, resolved by R1P-030) and item 9 (confirming `J0-touch`/identity stage tag per R1P-031).
- BD-056 (`fc-bd-056-6no`): resolved stale `[U]` for `G-DATA-07` worker seal check (`BD-079` M1; re-run M2 `BD-148`) and named `BD-127` for M1 emitters in Out of scope and Plan references.

- BD-057 (`fc-bd-057-exm`): added post-R1 `G-VV-CGO-03` (`fchem-vv` driver M0 fixture, `PD-62`, `BD-061`, §48.11) and `G-VV-103` (`PD-483` / `FCHEM-CLM-BOUND-UNPROVEN`, `BD-604`, §50.3) to First owned gates and Plan references.
- BD-058 (`fc-bd-058-f90`): unchanged: verified against §48.1, §48.2, §48.4 (post-R1 CG1-02 three-level/two-order wording), §48.10 (CGR-06, PD-57), §48.13 and §56.3; registry, liveness harness, tolerances, fitter and 10 acceptance items match the current plan.
- BD-059 (`fc-bd-059-14t`): unchanged: verified against §48.10 (CGR-01, CGR-02), §48.12, §49.0–§49.4 and §56.3; all 16 rules, 13 seed rows, PD-52/53/253/450 (all 5 arms), publish-and-recheck fixture and 12 acceptance items match the current plan.
- BD-450 (`fc-bd-450-bes`): added `crate:xtask` label (`check-chem-claims` rule 8 live grant refusals), named `BD-459` (`G-CLM-72`) and `BD-452` (`G-CLM-73`), added `§48.9 (CGX-06; PD-49)`/`BD-048`/`BD-136` to Plan references, and added 1 acceptance item (now 15) superseding stale pre-R1 item 12 (`P61-5`, resolved by R1P-033/Phase C H2) and covering CGX-06 PD-49 arm 2 (R1P-025) and the crate-internal K-VER fixture verified against live `BD-050` handles at `BD-075` (R1P-034).
- BD-060 (`fc-bd-060-qlc`): resolved stale `[U]` for `KILL-VV-05` month-6 review owner (`BD-137`, M1 WP-28) in Out of scope and Plan references.
- BD-061 (`fc-bd-061-qny`): unchanged: verified against §33.4, §41.4, §48.2, §48.11 (post-R1 CGO-03 driver/fixture split), §53.1 (OPEN-VV-11) and §56.3; FD-15 dev-dependencies, CGO-01…04, PD-60…63 and 8 acceptance items match the current plan.
- BD-604 (`fc-bd-604-e1i`): unchanged: verified against §44.5, §45.5, §48.8, §50.3 (G-VV-103), ADR-107, PD-483 and §56.3; all five properties, composition rules, `FCHEM-CLM-BOUND-UNPROVEN`, double-double adversarial test, separate replay/soundness tests and 10 acceptance items match the current plan.
- BD-062 (`fc-bd-062-05p`): unchanged: verified against §45.4, §45.5, §48.8 (CG5-01…03, PD-39…41), §53.1 (OPEN-SUB-102), §54.10, ADR-113 and §56.3; single-ISA branch, deferred cross-ISA arm, goldens, libm/powi lints and 8 acceptance items match the current plan.
- BD-063 (`fc-bd-063-msb`): moved `docs/delivery/wedge-1-manifest.json` from `Out of scope` to `In scope` and added it to `Evidence required to close` plus 1 acceptance item (now 9); updated `CGX-04` and `CGO-03` owners per post-R1 §48.9/§48.11; added `BD-052`/`BD-136`/`BD-138` to Inputs and Plan references.
- BD-064 (`fc-bd-064-qy5`): unchanged: verified against §37.1–§37.3, §44.2 row 26, §44.3 ADR-016.7, §44.4 ADR-118, §46.6 and §56.3; runner, 6 normal deps, `spec_hash`, `crates_exercised`, `Absent` handling, INV-WEDGE-02 no-stub check and 10 acceptance items match the current plan.
- BD-065 (`fc-bd-065-5t6`): removed spurious `[U]` on `BD-450` grants in Out of scope and e2e (`grants = []` at M0; live K-VER interop verified at `BD-075`), added `BD-075` to Plan references.
- BD-066 (`fc-bd-066-0dn`): named `BD-502` for M1 `G-CLM-06` in Out of scope and Plan references and added 1 acceptance item (now 9) aligning pre-Phase-C item 6 with Phase C M6 resolvable-fix scope (registered `PROT-*` ids + well-formed `EvidenceActionPlan::Actions`, leaving `PD-187` to `BD-502`).
- BD-067 (`fc-bd-067-d4f`): unchanged: verified against §37.4–§37.5, §38.8–§38.9, §32.4, §33.2 and §56.3; both profiles (known-answer and real-anchor FSRI `unstated` → `NoClaim`), exact `w_pcm = 3/10` K-VER `Verified`, 60 kJ/kg Prior, stages 5–11 `Absent` and 8 acceptance items match the current plan.
- BD-068 (`fc-bd-068-lyv`): replaced `[U]` signing-key default in Design (which conflicted with §47.3 "the system holds no signing keys") with §47.3/§47.7 rule 4 / `OPEN-OWN-100` cooperative attributed-and-review-attested immutable record semantics, added plan refs, and filed Proposal P3 for §37.2 `INV-WEDGE-03` / §56.3 `BD-068`.
- BD-069 (`fc-bd-069-aum`): unchanged: verified against §37.5 row 5, §50.0, §51.1 KILL-WEDGE-01, §54.2 and §56.3; measurement design, 60/90 s thresholds, amended fallback DR-X2-01/ADR-012, classifier tests and 6 acceptance items match the current plan.
- BD-070 (`fc-bd-070-rsa`): unchanged: verified against §46.6, §46.8, §53.0 rules 2–5, §53.2 OPEN-OWN-02, §56.0 rule 6 and §56.3; three sub-questions, defaults, `AGENTS.md` RULE 1.1 update, `FCHEM-SUB-CAMPAIGN-UNAPPROVED` and 5 acceptance items match the current plan.
- BD-071 (`fc-bd-071-05q`): unchanged: verified against §44.3, §48.14, §53.0, §53.2 (OPEN-OWN-03, -07, -09, -13), §54.13 and §56.3; all six rulings, deadlines, defaults, X-R1-6 row counts 11/18/23/24 and 7 acceptance items match the current plan.
- BD-072 (`fc-bd-072-1iv`): unchanged: verified against §44.3, §53.0, §53.1 (post-R1 OPEN-RUNG-17 timing-half split for BD-119/BD-402 vs BD-120; OPEN-WEDGE-08), §53.2 and §56.3; defaults, probe rules and 4 acceptance items match the current plan.
- BD-073 (`fc-bd-073-kxo`): resolved stale `[U]` on `BD-560` placement (`M1, WP-34` depending on `BD-555` and `BD-559` per §56.4).
- BD-074 (`fc-bd-074-sfc`): added missing M0 §47.5/§56.3 `xtask` checks to Scope (`check-runtime-identity`, `check-closures`, `xtask` slot-registry lint, `bundle-check`, `dsr-qualify`/`integrate`, `plan schedule`) and their owning beads (`BD-019`, `BD-048`, `BD-060`, `BD-553`, `BD-601`, `BD-603`) to Plan references.
- BD-192 (`fc-bd-192-f65`): unchanged: verified against §37.5 row 5, §50.0, §51.1 KILL-WEDGE-01 and §56.3; three week-2 measurements (>90 s, >20 %, >10 working days), planted 91 s kill, honest non-ancestor note on BD-018 and 7 acceptance items match the current plan.
- BD-601 (`fc-bd-601-bsd`): removed internal R1 note `(proposal P61-12)` from Out of scope and added 1 acceptance item (now 11) superseding pre-R1 items 6 (contradicted R1P-040 by blocking on non-ancestor `BD-602`) and 7 (clarifying available M0 actuals at G-WEDGE-00 with calibration from M1).
- BD-075 (`fc-bd-075-p0b`): credited `BD-043` alongside `BD-052` in §37.5 Row 3 (`Evidence from`), added `§46.7`, `§46.8`, `§54.16` and `BD-602` to Plan references, and added 1 acceptance item (now 10) covering the three Phase C H1 live interop checks deferred here (`BD-601`/`BD-602`, `BD-450`/`BD-050`, and `J0-network` receipt `BD-602`/`BD-030` charges).


## Summary
- **Partition size:** 89 beads (17 week-1, 72 M0), all checked against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` at `e46bff4` (post-R1 proposal integration and Phase C fix pass `3edf48a`).
- **Pending fixes (`planning/beads/R2_PENDING_FIXES.md`):** 1 in partition — `BD-551` (`fc-bd-551-h69`, R1 from `R1_PROPOSALS_VERIFY_cc_v1.md` L615–635), verified against §13.1, applied first with note `beads R1 Phase C re-check (cc_v1): R1`, then polished.
- **Counts:** 60 beads updated (including `BD-551`); 29 beads unchanged.
- **Recurring defect classes fixed:** post-R1 / Phase C residue (stale `[U]` markers resolved by R1/Phase C, outdated gate owner columns in §48.3/§48.6/§48.9/§48.11, missing or contradictory pre-R1 acceptance items superseded cleanly by appended items), leftover internal R1 proposal references (`P31-*`, `P61-*` — now zero across all 89 bead descriptions), wrong `registries/` paths (`BD-024`/`BD-025`), missing `crate:` labels (`BD-552` `crate:fchem-polymer`, `BD-048` `crate:xtask`, `BD-551` `crate:fchem-admit`, `BD-450` `crate:xtask`), misplaced `wedge-1-manifest.json` bullet in `BD-063`, missing M0 `xtask` checks in `BD-074`, and an invented signing-key default in `BD-068` conflicting with §47.3 ("the system holds no signing keys").
- **Steady-state assessment:** Not steady state — substantive plan-fidelity, acceptance-item, label, path and §47.3 security fixes were required across the partition.

## Proposals

### P1. Plan defect — §53.2 `OPEN-OWN-13` Deadline cell omits `(f) month 1`
- **Reason:** §53.2's `OPEN-OWN-13` Question and Default columns include sub-item `(f)` (`OPEN-DATA-90`, §33.7 purpose-specific rights for NIST SRD, ThermoML and CC BY-NC-ND 4.0), §53.1 `OPEN-DATA-90` gives deadline `Month 1`, and §54.13's owner-ruling calendar (L13218) gives `(c), (d), (e), (f) month 1; (b) month 6; (a) before W7 parameters leave dev-only, recorded at month 12 in any case`. However, §53.2's `OPEN-OWN-13` Deadline cell (L12754) omits `(f)`.
- **Exact plan text (§53.2 L12754, Deadline cell):**
  `(c), (d), (e) month 1 (MVC-0 freeze; (d) added, R1 review); (b) month 6, before any external sharing; (a) before the W7 parameters leave dev-only, and recorded at the month-12 K2 decision in any case`
- **Proposed fix:** Change `(c), (d), (e) month 1` to `(c), (d), (e), (f) month 1` (noting `(f)` = `OPEN-DATA-90`, owner bead `BD-550`) to match §54.13 L13218.

### P2. Edge proposal — add `BD-553 -> BD-018` (`depends_on`)
- **Reason:** `BD-553` (WP-39, §56.3 L13763) emits a §56.0 JSON-lines log per case for its four G-DATA-94 e2e cases, and `BD-018` (WP-31, §56.3 L13761) fixes the §56.0 JSON-lines log schema and sits above `BD-553` in §56.3 table order. §55.1 WP-39 (L13505) already lists WP-31 in its `Draws on` column. This is the exact same dependency pattern as R1P-077 (`BD-600 -> BD-018`). Adding `BD-553 -> BD-018` introduces no cycle and preserves topological table order.
- **Exact plan text (§56.3 L13763):**
  `| BD-553 | Portable evidence bundle v1 and \`xtask bundle-check\` (§0.6; R3X review, D05) | WP-39 | BD-003, BD-017 | ... e2e: a clean-clone CI job without the author's home directory reruns the four G-DATA-94 cases with a JSON-lines log per case (G-DATA-94) |`
- **Proposed fix:** Add `BD-018` to `BD-553`'s `Depends on` column (`BD-003, BD-017, BD-018`), and update `BD-553`'s bead body once the edge lands. (Note: `BD-605` at L13772 also writes non-journey JSON-lines logs without `BD-018` as an ancestor; if the lead prefers a single convention across non-journey M0 `xtask` beads, `BD-605 -> BD-018` may be evaluated alongside `BD-553 -> BD-018`.)

### P3. Plan defect — §37.2 `INV-WEDGE-03` and §56.3 `BD-068` "signed, versioned revocation" wording lacks the §47.3 / §47.7 rule 4 / `OPEN-OWN-100` clarification
- **Reason:** Phase C M1 (`R1P-024`) clarified "signed `EquivalenceMapping`" in §30.8 because §47.3 states that the system holds no signing keys and §47.7 rule 4 states that a content address gives integrity, not identity, so under `OPEN-OWN-100`'s cooperative default a "signed" record is an attributed and review-attested immutable content-addressed record carrying author, reviewer and rationale, never an authenticated cryptographic signature. §37.2 `INV-WEDGE-03` (L8304) and §56.3 `BD-068` (L13852) still use the bare phrase "signed and versioned revocation" / "a signed, versioned record", which caused the round-1 body of `BD-068` to invent a fixture signing-key scheme conflicting with §47.3.
- **Exact plan text (§37.2 L8304):**
  `A **registered invalidation event**, a signed and versioned revocation, supersession, source-defect or scope-change record or a checked scope delta, never a free-text "evidence changed" label, changes the expected outcome of every stage in its dependency closure to the refusal or downgrade the event derives`
- **Exact plan text (§56.3 L13852):**
  `a registered revocation of that K-VER receipt (a signed, versioned record naming the superseded ingredient card) makes the stage refuse \`FCHEM-CLM-NO-ADMISSION\` naming the event`
- **Proposed fix:** Add the same §47.3 / §47.7 rule 4 / `OPEN-OWN-100` parenthetical to §37.2 `INV-WEDGE-03` (attributed and review-attested immutable content-addressed record; no signing keys held until `OPEN-OWN-100` names an external custodian) as Phase C M1 applied to §30.8 `EquivalenceMapping`.

## Questions for the lead
1. **Non-journey §56.0 log dependency on `BD-018` (`BD-553`, `BD-605`, `BD-192`):** Several M0 beads emit §56.0 JSON-lines logs without `BD-018` as an ancestor. Should `BD-553 -> BD-018` (and optionally `BD-605 -> BD-018`) be added as edges (Proposal P2), or should non-ancestor M0 beads continue using the §56.0 field list verbatim? **Fail-closed default used:** Kept edges untouched; made `BD-553` and `BD-605` honest that `BD-018` is not an ancestor while conforming verbatim to §56.0's field list and `"journey": null` rule.
2. **Pre-R1 acceptance items superseded by post-R1 / Phase C changes (`BD-016`, `BD-024`, `BD-025`, `BD-043`, `BD-055`, `BD-450`, `BD-066`, `BD-601`):** Because `--add-acceptance` is append-only (and `--acceptance-criteria` is disallowed by `BEADS_BRIEF.md`), superseded pre-R1 checklist items remain in the list alongside the newly appended post-R1 items that explicitly supersede/clarify them. Should a future lead pass prune superseded pre-R1 items cleanly, or keep append-only history? **Fail-closed default used:** Followed `BEADS_BRIEF.md` strictly using only `--add-acceptance`, wording each appended item explicitly as `Superseding/Clarifying item N ...` so no implementer is misled.

## Check outputs

### `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
```text
plan: 258 beads, 685 edges; br: 258 issues, 685 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id
```

### `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
```text
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
```

### `br dep cycles --json`
```json
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

PASS BEADS R2 agy_p1 DONE
