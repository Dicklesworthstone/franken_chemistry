# Append-Only Engineering Hours Log (BD-192.02; KILL-WEDGE-01)

- **Schema:** `fchem.hours-log.v1` (append-only; rows are never rewritten after recording)
- **Window:** Week 1 through Week 2 (`2026-11-28` .. `2026-12-09`)
- **Count method:** Contiguous work sessions (agent-session hours included) derived deterministically from git commit clusters (gap > 45 min starts a new session; duration = `max(0.25 h, commit_span + 0.25 h ramp)`), plus conservative full wall-clock attribution for multi-hour single-commit FrankenSim-consumption sessions (`BD-008` probe `r002-tierb` and `BD-181` FrankenSim `xtask` build/pin). Mixed sessions touching FrankenSim-consumption files (`franken-stack.lock`, `upstream.lock`, `probes/r002-tierb/`, `tests/admission-smoke/`, `docs/delivery/BD-004..011`, `BD-181`, `UPSTREAM_ASKS*`, `DEPENDENCY_ADMISSION*`, `v0_*`, `check_stack_lock/`, `upstream_audit/`, `fchem-packs/src/import*`) are split into explicit `frankensim-consumption` and `other` rows so FrankenSim drag is never understated.
- **Cause tags (closed enum):** `frankensim-consumption` | `other`
- **Formula:** `drag = sum(hours where cause == frankensim-consumption) / sum(all hours)` (KILL-WEDGE-01 threshold: `> 20.0%`).

| Session | Date | Hours | Cause | Commits | Summary |
|---|---|---:|---|---|---|
| S01 | 2026-11-28 | 4.49 | other | `c36ad2f..70e50de` | Plan R3–R6 reviews, integrations, and freezes |
| S02 | 2026-11-28 | 0.25 | other | `d81362f` | Plan R6X external deep review integration |
| S03 | 2026-11-28 | 1.80 | other | `daa9f03..afb6ba4` | Plan R6X freeze, R7 review & fix pass |
| S04 | 2026-11-28 | 0.42 | other | `83fcbcc..c2e2d7b` | Plan R7 freeze & §56 bead import into br |
| S05 | 2026-11-29 | 0.25 | other | `1f83eb7` | Beads round 1 elaboration checkpoint |
| S06 | 2026-11-29 | 1.27 | other | `0f0a83e..0c76fa8` | Beads round 1 completion & R1 Phase A proposals |
| S07 | 2026-11-29 | 4.16 | other | `e995d35..f6f2881` | R1 proposals Phase B/C, round 2 polish, decomposition |
| S08 | 2026-11-29 | 6.74 | other | `0470e8f..d51dc1f` | Granular decomposition D1 & R3–R5 polish rounds |
| S09 | 2026-11-29 | 1.16 | other | `17b9dba..04849fc` | Beads R6 cross-model polish rounds |
| S10 | 2026-11-30 | 3.40 | other | `a97af0b..8b7c3c5` | Beads R7–R10 polish rounds |
| S11 | 2026-11-30 | 0.25 | other | `7819e8c` | Beads R7 lane 1 verification |
| S12 | 2026-11-30 | 1.17 | other | `8f6e4af..86900f3` | ADR-120 & BD-003/BD-017/BD-018 bootstrap |
| S13a | 2026-11-30 | 0.10 | frankensim-consumption | `96be8ae..299281e` | BD-004/BD-005 stack-lock & admission-smoke updates |
| S13b | 2026-11-30 | 2.18 | other | `96be8ae..299281e` | BD-013 licence-map curation, BD-019..025 xtask checks |
| S14a | 2026-11-30 | 0.10 | frankensim-consumption | `8a6921b..36a98f6` | FrankenSim Tier-A pin wiring across M0 crates |
| S14b | 2026-11-30 | 2.56 | other | `8a6921b..36a98f6` | M0 crates elements, formula, molgraph, polymer, registry, specimen, claim, admit, packs, vv, runtime |
| S15a | 2026-11-30 | 0.29 | frankensim-consumption | `e8e861f..4cb2000` | FrankenSim matdb seed-v1 re-key and import wiring |
| S15b | 2026-11-30 | 4.42 | other | `e8e861f..4cb2000` | PolyMetriX parse, M0 crate tests & xtask ratchets |
| S16 | 2026-12-01 | 0.25 | other | `bf05430` | xtask CGR-05/CGR-07/CGR-08 ratchets |
| S17 | 2026-12-01 | 0.25 | other | `d8f8b11` | Review fixes for PubChem ignore check |
| S18a | 2026-12-01 | 0.12 | frankensim-consumption | `b6e3752..ffb2251` | Stack-lock & upstream-import fail-open review fixes |
| S18b | 2026-12-01 | 0.13 | other | `b6e3752..ffb2251` | Slot, licence, and runtime-identity review fixes |
| S19 | 2026-12-01 | 0.25 | other | `2446116` | J0-touch & J0-network journey harnesses |
| S20 | 2026-12-01 | 0.25 | other | `b8eb84a` | Second-pass xtask review fixes |
| S21 | 2026-12-01 | 0.25 | frankensim-consumption | `67c1433` | Sealed data/chemdb, data/chemreg & upstream.lock |
| S22 | 2026-12-01 | 1.53 | other | `38f178d..2f66c09` | Determinism gates CG5-01..03 & single-ISA branch record |
| S23 | 2026-12-02 | 0.25 | other | `cef7068` | J-B-02 coating refusal journey |
| S24 | 2026-12-02 | 0.25 | other | `f7622d1` | ResourceContract allocator & campaign refusal |
| S25 | 2026-12-02 | 0.25 | frankensim-consumption | `7c207f6` | check-color & fs-evidence authority checks |
| S26 | 2026-12-02 | 0.25 | other | `da276ce` | Proxy-transfer refusal & outcome ratchet |
| S27 | 2026-12-02 | 0.27 | other | `0674f28..c9773a4` | cargo xtask ci lanes & journeys on every merge |
| S28a | 2026-12-03 | 0.12 | frankensim-consumption | `0a67f6c..f91d7c6` | Stack-lock evaluation & upstream-lock checks |
| S28b | 2026-12-03 | 0.13 | other | `0a67f6c..f91d7c6` | Merge-lane checks & registry hardening |
| S29 | 2026-12-03 | 0.25 | frankensim-consumption | `2139b2c` | Audit fixes across stack-lock & upstream import |
| S30 | 2026-12-03 | 0.30 | other | `80bb9a1..3542b07` | check-licenses literal scanner hardening |
| S31 | 2026-12-03 | 0.65 | other | `2a00ed2..8c41307` | fchem-molgraph canonicalization optimization |
| S32a | 2026-12-03 | 0.36 | frankensim-consumption | `bdb3ed2..2a9626c` | BD-605 G-SUB-105 pin integrity & upstream-audit |
| S32b | 2026-12-03 | 1.10 | other | `bdb3ed2..2a9626c` | DSR, xtask tooling & verification tests |
| S33 | 2026-12-04 | 0.25 | other | `5f9d14f` | BD-600 plan compiler/evaluator/renderer |
| S34 | 2026-12-04 | 0.25 | other | `0fe3535` | BD-601 capacity layer & plan schedule |
| S35 | 2026-12-04 | 0.25 | other | `f39f14b` | BD-610 G-VV-101 consequence queries |
| S36 | 2026-12-04 | 0.25 | other | `873b852` | Populate all 18 plan/spec registers |
| S37 | 2026-12-06 | 2.04 | other | `caeef17..b9135ba` | Formulation recipe binding & FW-50..55 bead creation |
| S38 | 2026-12-07 | 1.10 | other | `f175947..d7833a0` | Adaptive finite-film meso solvers |
| S39a | 2026-12-07 | 0.10 | frankensim-consumption | `96cab00..b0bd355` | Upstream lock & stack hygiene updates |
| S39b | 2026-12-07 | 0.16 | other | `96cab00..b0bd355` | Rights firewall, Cd valence & parser fixes |
| S40 | 2026-12-07 | 0.25 | other | `832d096` | Harmonize origin/main with M0 governance |
| S41 | 2026-12-07 | 0.61 | other | `6eb73dc..70f057c` | Chronological meso recipe execution |
| S42 | 2026-12-07 | 1.22 | other | `6e0d4dd..60bdb53` | Exact reactive migrant inventories |
| S43 | 2026-12-07 | 1.26 | other | `2e817e0..36dc225` | Network cleavage & damaged-state properties |
| S44 | 2026-12-07 | 1.43 | other | `7d37ad6..5386fb5` | Canonical SMILES stereochemistry & aromaticity |
| S45 | 2026-12-08 | 0.31 | other | `42fbe36..5c0a354` | Bounded BDF/Radau runner & Oregonator |
| S46 | 2026-12-08 | 0.67 | other | `a11b4c8..30e595c` | Tack event evaluation & DSC recharge trajectories |
| S47 | 2026-12-08 | 0.30 | other | `2055c3f..17a5e1a` | Peng-Robinson pressure paths & retrograde dropout |
| S48a | 2026-12-09 | 1.00 | frankensim-consumption | `be79f7a..2af2863` | BD-008 G-WK-00 R002 Tier-B probe build & verification (conservative wall-clock) |
| S48b | 2026-12-09 | 1.03 | other | `c557373..ac46121` | FW-52..55 probes, ADR-124..126, CC-BY chemdb sealing |
| S49a | 2026-12-09 | 1.75 | frankensim-consumption | `3c3c9e4` | BD-181 FrankenSim xtask build, 6 §32.5 sibling pins & ADR-127 (conservative wall-clock) |
| S49b | 2026-12-09 | 1.25 | other | `e13d272` | BD-016 Week-1 gate record, BD-017/018/019/021..025/553/600 M0 governance closures & SM-1 audit |
