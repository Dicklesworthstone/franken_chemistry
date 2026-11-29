# R1 proposals, Phase C: cross-family verification `cc_v3` (R1P-105 … R1P-154)

- **Verifier:** `cc_v3` (Claude), checking Gemini's Phase A register (`planning/beads/R1_PROPOSALS.md`) and Phase B
  integration (`planning/beads/R1_PROPOSALS_INTEGRATION_agy_i1.md`).
- **Range:** register entries R1P-105 to R1P-154 (50 entries), including all 17 `gemini-only` entries (R1P-124…130,
  -133, -134, -137…144), the `SlotSpec` sub-item of R1P-136, and two of the three rejections (R1P-106, R1P-128).
- **Baseline:** plan diff `git diff 0c76fa8 e995d35 -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`; `br` at e995d35.
- **Method:** every bead resolved through `docs/delivery/bead_map.tsv`; `br show <id> --json` for all 57 touched
  beads; old and new §56 cells parsed with `planning/tools/plan_beads_parse.py` and word-diffed; every cited quote,
  ancestry claim and number rechecked against the plan with python3. Nothing in the plan or `br` was edited.

## Verdict

**Two Highs.** Both are Done-when clauses that Phase B dropped while rewording:

- **H1 (R1P-124, BD-504).** The rewrite removed "sealed … before any scoring data", the bead's pre-registration
  timing rule.
- **H2 (R1P-132, BD-189).** The rewrite removed both measurement outputs: "gives production ns per run" and
  "gives BET-18's throughput ratio". BD-174 consumes both.

Each needs a one-clause restoration (exact text below). There are also seven Mediums and nine Lows. The other
entries in the range are right as integrated.

**Mechanical checks (all pass):**

- **Bead bodies.** All 57 touched beads:
  - the `## Done when (plan text, verbatim)` section equals the new plan cell byte for byte;
  - acceptance item 1 equals the new Done-when;
  - items 2 onward are unchanged, in the same order and count;
  - each carries its `beads R1 proposals: R1P-NNN` notes line;
  - `br show` equals the e995d35 JSONL.
- **Graph and lint.**
  - `import_beads.py verify` gives `VERIFY OK` (258 beads, 684 edges), and `lint` gives 258 pass, 0 problems.
  - `br dep cycles` returns count 0.
  - `check_beads_dag.py` gives ALL OK, with chains BD-016 = 7, BD-075 = 27, BD-142 = 42 and BD-180 = 52.
  - The worker form counts are WK0 17, WK1 10 and NR 21, as §56.1 and §56.7 now state.
  - `check_plan_ids.py`: cycles 0, topo violations 0.
- **Recounts.**
  - §29.6 recounted with python3: table 80 plus register 163 gives 243 canonical codes, up from 229. The 14 new codes
    are the ones the register lists.
  - Appendix K total: 1,529 + 14 FCHEM + 11 PD + 1 OPEN + 1 J = 1,556, as printed.

## Entry table

| Entry | Family | Verdict | Evidence |
|---|---|---|---|
| R1P-105 | claude | **M1** | Layering claim holds (§44.2 row 7: `fchem-registry` is L1; row 18: `fchem-protocol` is L4; BD-086 is not an ancestor of BD-454). The fix hands the card-side check to BD-142, the only M1 bead with both BD-086 and BD-454 as ancestors, but BD-142's Done-when does not carry it, and no M1 code bead implements the card field. |
| R1P-106 | claude | Reject holds | BD-129: "`PriorUse` plus at most one family-scoped `RankGrant`". Zero grants satisfies it, and §40.2 month 6 holds only `PriorUse`. BD-117 is not an ancestor (checked). No defect. |
| R1P-107 | claude | PASS | G-WK-06's owner is `fchem-cli` (`fchem replay`, BD-110, not an ancestor). BD-096's Done-when makes the `fchem-vv` target the replay check (ADR-106). CGR-05 and `fchem-gate-tolerances.toml` exist (§48.13). |
| R1P-108 | claude | PASS | BD-131 → BD-100 is in the plan and in `br`. WP-33 already draws on WP-20, so there is no draws-on drift. The "contract" definition matches cc_b3's default. |
| R1P-109 | claude | PASS | §37.2 tree gains the six directories. §37.4 J-B-03 says "M1 protocol, M2 data", so a committed single-Tg fixture at M1 is no scope loss; MVC-1 curves stay in M2 (BD-165's e2e). |
| R1P-110 | claude | PASS | `FCHEM-GYM-CLUSTER-REUSE` [844] ("cluster or point reuse") fits §25.7's retired-holdout rule (L5364). Joback does estimate T_m. G-WEDGE-01 row 7 and BD-133 already score T_m/ΔH_f. |
| R1P-111 | claude | PASS | §41.3 FD-19 allows Consume only in `fchem-rung-md` (M3), plus dev oracles. So `fsci-linalg` in M1 `fchem-rung-gc` would break `check-stack-lock`. The pre-split freeze of loss, margin and rule tightens the gate. BD-134's Done-when never named `fsci-linalg`. |
| R1P-112 | claude | **M3** | The e2e reword is right: BD-186 creates `j-a-04/` and is a dependent of BD-351. But the new §36.4 "closed enum" (`UniaxialCompression`, `UniaxialTension`, `SimpleShear`, `OscillatoryShear`) contradicts the existing `MechanicalMeasure.mode: DeformationMode // shear, tension, compression, torsion, flexure` (§12.2, L2593). |
| R1P-113 | claude | PASS | §37.4 J-A-04 now matches BD-186 (M1 `-NO-ADMITTED-RUNG`), BD-187 (M2 `-CHEMICAL-SET`, widest-D-003 fallback) and §38.6 (`PROT-CS-04`, with -01/-02 as foils). |
| R1P-114 | claude | PASS | BD-133 has no `PROT-*` card. BD-130, BD-132 and BD-186 supply PROT-TOUCH-01/-02, PROT-DMA-01 and PROT-CS-04. INV-WEDGE-04 defines "fresh". |
| R1P-115 | claude | PASS | BD-136 → BD-134 edge present. WP-28 already draws on WP-11. CG1-01 and CG1-03 owner and phase cells now split M1 (worker) from M2 (meso, durability). |
| R1P-116 | claude | PASS | Fail-closed tightening: a mutant counts as non-equivalent without a written proof, and each audit job runs inside one RULE 1.1 envelope. No OPEN item needed. |
| R1P-117 | claude | PASS | BD-063 is an ancestor of BD-138 (checked) and publishes the M0 claim rows. The manifest path is new but has a single producer. |
| R1P-118 | claude | PASS | `FCHEM-DUR-OUT-OF-HORIZON` already refuses a cohort that cannot reach H (§9.8). A roster entering after month 36 − H cannot reach it. |
| R1P-119 | claude | PASS | "Accepted" is defined fail-closed (silence is not acceptance), and checkpoints after month 6 are recorded `Pending (<date>)`. No OPEN needed. |
| R1P-120 | claude | **L2** | The PASS rule is the correct De Morgan negation of the trigger. But the new unconditional "`UNMEASURED-KILLED` if MVC-0 holds no ≥ 2-scan-rate raw DSC traces" ignores the second PASS arm (a rate refusal on real traffic). |
| R1P-121 | claude | PASS | `fchem-arena` owns cohorts and pre-analysis plans (§44.2 row 19) and is built by BD-117, a dependency. |
| R1P-122 | claude | PASS, **L8** | Both edges sit above BD-300. The WP-40 draws-on additions (WP-05, WP-08) are supported by the row's "worked end-to-end trace fixture (M1)" scope, the edges add no cycle, and the SCC is unchanged. BD-016/082/183/056/550 are ancestors (checked). The new forms are counted and the checker passes. Low: "measured/reference" widens the original "measured" trace. |
| R1P-123 | claude | **L1** | The fail-closed reading is right (§37.5: a row with fallback "none" blocks the exit). But the edit deletes the row's **TARGET** label, which the plan defines as "a measurable goal … not a measurement until a gate records" it (Part 0 L36). BD-133 still says "(TARGETs)". |
| R1P-124 | gemini-only | **H1, M2, L3** | Layering defect confirmed: §9.7 L1932/L1948 has L3 `fchem-durability` carrying `ForecastRegistration`, which lives in `fchem-gym`'s registry (L5; L2083). The rejected backward edge BD-504 → BD-156 is correctly refused. BD-156 and BD-504 are both ancestors of BD-172 (checked). The rewrite dropped "before any scoring data" (H1), and BD-172's Done-when lacks the live-seal check it is handed (M2). |
| R1P-125 | gemini-only | PASS, **L9** | All 11 beads (BD-156 included) are `kind:code` with no `e2e:` tag before; each now has one. Inputs checked: BD-132 is an ancestor of BD-165; BD-130 of BD-154, BD-156 and BD-158. But BD-147's "J-B-05 forecast fixture" is owned downstream (BD-172), and BD-152's tag names no journey stage (§56.0 rule 3: "The row's `e2e:` tag names the stage"). |
| R1P-126 | gemini-only | PASS, **L4** | §44.3 confirms "26 without io". BD-180 depends directly on BD-149, so the D-009 unopened-row form prevents a deadlock. The `fchem-io` dependency direction is right: io depends on molgraph and polymer. Low: the "L0 `fchem-elements`" option names a crate §29.6 does not list as an IO owner. |
| R1P-127 | gemini-only | PASS, **L5** | INV-RUNG-63 and G-RUNG-65 already bind all four arms to `-BARRIER-STATE-MISMATCH`. Recomputed: V_m = RT/P = 24.465 L/mol and RT ln V_m = 1.8943 kcal/mol. `-SOURCE-UNRESOLVED` fits an underidentified migrant source. No existing code fits `-AMBIGUITY-UNDECLARED`. Appendix K's *Defined in* cell is wrong (L5). |
| R1P-128 | gemini-only | Reject holds | §56.5 (now L13999–L14000): "On either worker projection BD-148, BD-161 and BD-169 are gated", and the released edge BD-178 → BD-161 carries the form. `check_beads_dag.py` L215 has `WK_COMMON_GATED = B(148, 161, 169)`. A form on BD-161 would conflict with this. |
| R1P-129 | gemini-only | PASS | BD-104 already uses [850] at the fixture level. INV-CLM-12 ("every refusal carries a code, a cause and a fix") supplies the cause field the edit relies on. Both layers stay fail-closed. This is a meaning addition (precedence), consistent with the plan; no OPEN needed. |
| R1P-130 | gemini-only | **M4** | FACT confirmed (fastmcp pins `nightly-2026-08-25`; ADR-013 names only the main toolchain and the worker's rule). The edit grants an "isolated override if required" with no decider, gate or ADR. That is a policy decision, not a wording fix. |
| R1P-131 | claude | PASS | BD-189 needs C1 and C2 from BD-188's engine. The constraint clause matches §17.1's "SHAKE/RATTLE for X–H bonds at 2 fs [U]" as an optional declared choice. |
| R1P-132 | claude | **H2** | The charging rule and PD-550 are sound: PD-550 has its G-RUNG-15 Evidence cell and its Appendix K row, and the PD count went 194 → 205. But the rewrite drops "gives production ns per run" and "gives BET-18's throughput ratio". BD-174 classifies that receipt and records BET-18, and BD-189's own body still cites both as "(Done-when; BET-18)". |
| R1P-133 | gemini-only | PASS | `fchem-rung-md` opens at M3 (§44.2 row 16). §56.6's M3 row folds the probe, and L3627 says the probe expires at K2. BD-174's §17.7 bands keep rung-md gated if KILL-RUNG-04 fired. |
| R1P-134 | gemini-only | PASS | BD-400, BD-403 and BD-404 are not ancestors of BD-175 (checked), and all three sit in the widest D-003 closure. BD-143 is an ancestor. BD-180 cites all three after R1P-143. |
| R1P-135 | both | PASS | Matches §54.9 (L13041: `CAP-QUEUED` means "never entered because the portfolio was full") and §56.7 item 5 (L14221). G-PORT-101 bars reporting gated or unfunded lanes as active. `design (unfunded/gated)` is a status held before a lane is shelved, and it resolves to a §54.9 state at the kill date. A meaning clarification; no OPEN needed. |
| R1P-136 | both | PASS | The `j-b-film-cure/` path is fine. `SlotSpec` sub-item: `fchem-process` and `fchem-durability` are both L3, and WP-40 does not draw on WP-17, so rejecting the edge is right. On every branch where BD-304 runs, BD-146 also opens in M2 (widest D-003 gates BD-302…305 too), so the registered consumer exists by the M2 exit. |
| R1P-137 | gemini-only | PASS | The DUR row's owning crates include `fchem-claim` (L1), and BD-045 is an ancestor of BD-187 (checked). BD-146 is a widest-D-003 seed, so the rejected edge would gate BD-187. |
| R1P-138 | gemini-only | PASS | BD-145 and BD-190 are not ancestors of BD-184 (checked), and both are in the widest D-003 closure. A level-1 data-only sketch honestly refusing absent rungs matches NS-09 and §37.6. |
| R1P-139 | gemini-only | **M5** | The tension is real: the generic emitter must exist. But "zero flagship-specific Rust" weakens NS-09's TARGET "zero lines of Rust outside `data/`" (L930–931) and §37.6 ("a new directory, not new code"). It also names `fchem-cli`, which is not an owner of `-EXTENSION-GAP` (§29.6: `fchem-vv` with `fchem-gym`). |
| R1P-140 | gemini-only | **M6** | BD-148 is not an ancestor and is gated on both worker projections (checked). But §12.4 (INV-RUNG-01) requires the consumer to resolve "to a law id in the worker catalogue, in `fchem-laws`, or in a FrankenChemistry kernel". Registering the id in `fchem-claim` so G-RUNG-09 "resolves … under KILL-WK-03" passes the lint where no consumer law exists. BD-303's own shelved-input form shows the honest pattern: "a labelled prior that no admitted kernel consumes". |
| R1P-141 | gemini-only | PASS | WP-41 does not draw on WP-22, and BD-458 is not an ancestor of BD-309 (checked). BD-458 is an ancestor of BD-180, so M3 arm (r) work has it. |
| R1P-142 | gemini-only | PASS | None of the eight siblings is an ancestor of BD-311 (checked). `xtask scorecards` is already G-PORT-100's owner (§50.4 L12308). The §47.5 row's PD-149 and PD-265 exist. |
| R1P-143 | gemini-only | PASS | §54.4's acceptance names G-DUR-60 (a) (BD-404) and G-DUR-61 (a), (b), (d), (e) (BD-403). The checker shows record edges BD-400 ['BD-180'], BD-403 [] and BD-404 []. The exact "BD-400's §54.9 shelving record" phrase is kept. |
| R1P-144 | gemini-only | PASS, **L5** | No GYM code covers it (`-UNOBSERVABLE` concerns forward-operator separability and `-CENSORED-SCOPE` concerns withdrawal). §54.15 L13242 now cites it. Appendix K's *Defined in* cell is wrong (L5). |
| R1P-145 | claude | PASS | BD-145 is a widest-D-003 seed, and BD-308 stays live. No scope is lost: G-RUNG-42 (M3) already carries "GF-45 … passes" (L12233). PD-231 recomputed: 2.500 against 4.000. |
| R1P-146 | claude | PASS | `CandidateDesign` identity now matches BD-308's `Option<MaterialArchitecture>` digest rule, and `j-a-01-touch/` exists. |
| R1P-147 | claude | PASS | Recomputed: P(X≤145) = 0.006567, P(X≤146) = 0.010285, giving the 146 bound; 0.987911 and 0.994176 (18); 0.973048 and 0.992978 (5); 1.284e-35; 0.8⁴⁰ = 1.329e-4. `-SPLIT-CUTS-GROUP` and `-CIRCULAR-TARGET` fit. `-BASELINE-INPUT-LEAK` is new, has its Appendix K row, and its *Defined in* §20A.6 is right. |
| R1P-148 | claude | PASS | G-RUNG-40's owners are `fchem-process` and `fchem-arena`. BD-154 (`fchem-arena`) is a dependency of BD-306, and `fchem-process` does not yet exist then. |
| R1P-149 | claude | PASS | The 146-of-200 instance is recomputed above. BD-561 is an ancestor of BD-306 (checked). A missing verdict counts as a shortfall, which is fail-closed. |
| R1P-150 | claude | PASS, **L6** | The path and default trigger are fail-closed, but the default requires "a free capped slot", which cannot apply to A01 and A03 (§28A L6167: "outside the cap"). |
| R1P-151 | claude | **M7** | `ClusterAccessLog` in `fchem-ledger` is fine, and BD-150 is an ancestor (checked). But the rewrite drops "earliest recorded access", the point each seal is compared against. BD-307's body still uses it four times. |
| R1P-152 | claude | PASS | BD-153 is not an ancestor of BD-302, and SR1b `Tg(p)` waits for D-003 (§44.2 row 14, ADR-016.3). `SlotClaim` consumption plus `-NO-ADMITTED-RUNG` is the plan's pattern. |
| R1P-153 | claude | PASS | Recomputed: t_peak = 240.18 s, T_peak = 323.826 K, 227.357 K and 395.852 K. The balance scope matches the §20A.2 table and the GF-76 fixture form. |
| R1P-154 | claude | PASS, **L7** | Removes the gap. Low: the sentence reads as if the READMEs come from the §29.6 tables. |

## Findings, with exact text

Each plan edit is an exact substring of the live plan, which equals e995d35. For every Done-when change, the `br`
change is the same replacement in the bead's `## Done when (plan text, verbatim)` section and in acceptance item 1
(items 2 onward unchanged), plus a notes line `beads R1 proposals: R1P-NNN (Phase C cc_v3)`. Body lines that restate
the text are listed where they exist.

### H1 — R1P-124: BD-504 lost its "sealed before any scoring data" rule

**Plan.** In the §56.5 BD-504 row (L14027):

- Current: ``The §9.7 type in `fchem-durability`, carrying L1 `ForecastRegistrationRef` and `MechanismBankRef` (`fchem-claim`/`fchem-registry`), tested against an L1 seal-trait fixture here and verified against BD-156's live §10.1 hash-chained seal in BD-172 (beads R1);``
- Replacement: ``The §9.7 type in `fchem-durability`, sealed through the §10.1 registration before any scoring data and carrying L1 `ForecastRegistrationRef` and `MechanismBankRef` (`fchem-claim`/`fchem-registry`), tested against an L1 seal-trait fixture here and verified against BD-156's live §10.1 hash-chained seal in BD-172 (beads R1);``

**br** (BD-504, `fc-bd-504-9l7w`). Apply the same replacement in the Done-when section and in acceptance item 1. The
body's Design, and acceptance item 2 ("sealed before scoring data"), already carry the rule, so nothing else changes.

### H2 — R1P-132: BD-189 no longer produces production ns per run or BET-18's ratio

**Plan.** In the §56.5 BD-189 row (L14075):

- Current: ``Each timed configuration (C2 fixed worker partition, whose production-ns receipt serves as C2's denominator when run on the identical frozen BLAKE3, and C1 thread-count-independent decomposition) is its own capped RULE 1.1 run (`timeout 3600`, ≤ 8 threads, ≤ 16 GiB) with scope and resource receipts;``
- Replacement: ``One capped RULE 1.1 run (`timeout 3600`, ≤ 8 threads, ≤ 16 GiB) gives production ns per run with scope and resource receipts; the same case at a fixed worker partition (C2) and with a thread-count-independent decomposition (C1) gives BET-18's throughput ratio, each timed configuration its own capped RULE 1.1 run with its own receipts (the production run serves as C2's only when it ran at the fixed worker partition from the identical frozen BLAKE3);``

The rest of the clause ("a run stopped by the cap … (PD-550; beads R1).") stays as it is.

**br** (BD-189, `fc-bd-189-ryba`):

- Apply the same replacement in the Done-when section and in acceptance item 1.
- In the Design paragraph, replace ``each timed configuration (C2, whose production-ns receipt serves as C2's denominator when run on the identical frozen BLAKE3, and C1) is its own capped RULE 1.1 run with scope and resource receipts.`` with ``each timed configuration (C2 and C1) is its own capped RULE 1.1 run with scope and resource receipts, and the production run serves as C2's only when it ran at the fixed worker partition from the identical frozen BLAKE3.``

### M1 — R1P-105: the check that `ProtocolCard`s carry the estimand digest has no owner

BD-454 now says the digest is "verified on cards at BD-142". BD-142's Done-when does not say so; only its body does.
No M1 code bead has both BD-086 and BD-454 as ancestors, so the card-side field also has no implementer.

The smallest fix makes the moved clause checkable where it was moved, and lets BD-142 own the card-schema field:

**Plan.** In the §56.4 BD-142 row (L13957):

- Current: ``G-ID-70 (BD-454),``
- Replacement: ``G-ID-70 (BD-454, with every M1 `ProtocolCard` carrying its key's canonical estimand digest from BD-454's export; beads R1),``

**br** (BD-142, `fc-bd-142-vjyv`). Apply the same replacement in the Done-when section and in acceptance item 1. The
Evidence line "plus `ProtocolCard` estimand digests (BD-454, R1P-105)" already matches.

**Lead's choice.** If an exit-record bead should not own a schema field, the alternative is to move the card-side
clause to BD-152, the first M2 `fchem-protocol` code bead, which has both ancestors. That changes the phase, so it
needs an OPEN item, not a rewording.

### M2 — R1P-124: BD-172 is handed the live-seal check but does not carry it

**Plan.** In the §56.5 BD-172 row (L14072):

- Current: ``it comes only as BD-504's conforming `ConditionalPrognosis` (§9.7), never a bare time (R3X review, EP-18)``
- Replacement: ``it comes only as BD-504's conforming `ConditionalPrognosis` (§9.7), never a bare time (R3X review, EP-18), its L1 `ForecastRegistrationRef` verified against BD-156's live §10.1 hash-chained seal (beads R1)``

**br** (BD-172, `fc-bd-172-ecl2`). Apply the same replacement in the Done-when section and in acceptance item 1. The
Evidence line ("live hash-chain seal binding against `BD-156`") already matches.

### M3 — R1P-112: the new `DeformationMode` enum contradicts §12.2

**Plan.** §36.4 (L8049–L8050), current:

```
declares `admitted_max_strain` and its `DeformationMode` (a closed enum: `UniaxialCompression`, `UniaxialTension`,
`SimpleShear`, `OscillatoryShear`; linear Prony recovery's M1 `admitted_max_strain` is its validated small-strain GF-03
```

Replacement:

```
declares `admitted_max_strain` and its `DeformationMode` (§12.2's `MechanicalMeasure.mode`: shear, tension, compression,
torsion or flexure; linear Prony recovery's M1 `admitted_max_strain` is its validated small-strain GF-03
```

**br** (BD-351, `fc-bd-351-g315`). In the Design line, replace ``and its `DeformationMode` (closed enum: `UniaxialCompression`, `UniaxialTension`, `SimpleShear`, `OscillatoryShear`).`` with ``and its `DeformationMode` (§12.2's `MechanicalMeasure.mode`: shear, tension, compression, torsion or flexure).`` The Done-when does not change.

### M4 — R1P-130: the MCP toolchain override is an unruled policy choice

ADR-013 governs the main toolchain and conditions the worker's (X-R1-4). It is silent on `adapters/mcp/`. An
"isolated override if required" is a decision, so it should go through the ADR route the worker already uses.

**Plan, §42.7 (L9927):**

- Current: ``(`adapters/mcp/rust-toolchain.toml` uses ADR-013's `nightly-2026-08-31`, or an isolated `nightly-2026-08-25` override recorded in `registries/runtime-identity.toml` if `fastmcp_rust 83e918637` requires it; beads R1)``
- Replacement: ``(`adapters/mcp/rust-toolchain.toml` uses ADR-013's `nightly-2026-08-31`; any other toolchain for that workspace needs an ADR-013 amendment, as the worker's X-R1-4 clause has, recorded beside its row in `registries/runtime-identity.toml`, and until one exists a failed build on `nightly-2026-08-31` leaves BD-168 open as blocked; beads R1)``

**Plan, §56.5 BD-168 row (L14060):**

- Current: ```nightly-2026-08-31` per ADR-013, or an isolated `nightly-2026-08-25` override if `fastmcp_rust 83e918637` requires it, §42.7; beads R1)``
- Replacement: ``` `nightly-2026-08-31` per ADR-013, any other toolchain only by an ADR-013 amendment, §42.7; beads R1)``

**br** (BD-168, `fc-bd-168-ypcv`):

- Apply the same replacement in the Done-when section and in acceptance item 1.
- In the Design line, replace ``**Dual-toolchain policy (§42.7, beads R1):** `adapters/mcp/` builds on `nightly-2026-08-31` per ADR-013, or carries an isolated `nightly-2026-08-25` `adapters/mcp/rust-toolchain.toml` override if `fastmcp_rust 83e918637` requires it, recorded in `registries/runtime-identity.toml` and checked by `G-SUB-02`.`` with ``**Toolchain (§42.7, beads R1):** `adapters/mcp/` builds on `nightly-2026-08-31` per ADR-013; any other toolchain needs an ADR-013 amendment recorded beside its row in `registries/runtime-identity.toml` and checked by `G-SUB-02`; until then a failed build leaves this bead open as blocked.``

**Alternative.** If the lead wants a dated decision instead of the ADR route, mint `OPEN-SUB-751` (next free in the
750–799 block; grep confirms it is unused). Its row would be:

- **Question:** toolchain for `adapters/mcp/`.
- **Decider:** operator.
- **Default:** ADR-013's `nightly-2026-08-31`; BD-168 blocked on a failed build.
- **Deciding step:** a G-SUB-02 build receipt on `nightly-2026-08-31`.
- **Deadline:** M2 entry.

It would also need the §53.1 Substrate row and total (134 → 135, 115 → 116 technical) and Appendix K's OPEN count and
grand total (1,556 → 1,557).

### M5 — R1P-139: BD-184 weakens NS-09's "zero lines of Rust outside `data/`"

**Plan.** In the §56.5 BD-184 row (L14080):

- Current: ``run with zero new crates and zero flagship-specific Rust outside `data/` (INV-WEDGE-01; generic, flagship-blind 6-part `FCHEM-GYM-EXTENSION-GAP` emission lives in `fchem-gym`/`fchem-cli`; beads R1);``
- Replacement: ``run with zero new crates and zero lines of Rust outside `data/` in the J-C addition (NS-09; INV-WEDGE-01), the generic, flagship-blind 6-part `FCHEM-GYM-EXTENSION-GAP` emitter (§29.6: `fchem-vv` with `fchem-gym`) landing in its own change before the sketch is added (beads R1);``

**br** (BD-184, `fc-bd-184-4zq5`):

- Apply the same replacement in the Done-when section and in acceptance item 1.
- In Scope, replace ``**zero flagship-specific Rust outside `data/`** (`INV-WEDGE-01`; generic, flagship-blind 6-part `FCHEM-GYM-EXTENSION-GAP` emission lives in `fchem-gym`/`fchem-cli`; beads R1).`` with ``**zero lines of Rust outside `data/` in the J-C addition** (NS-09, `INV-WEDGE-01`; the generic 6-part `FCHEM-GYM-EXTENSION-GAP` emitter lands in `fchem-vv` with `fchem-gym`, §29.6, in its own change before the sketch; beads R1).``
- In Design, replace ``*Generic emitter scope (beads R1):* "zero flagship-specific Rust outside `data/`" (`INV-WEDGE-01`) binds the J-C flagship addition itself, while the generic, flagship-blind 6-part `FCHEM-GYM-EXTENSION-GAP` emitter lives in `fchem-gym`/`fchem-cli` and passes`` with ``*Generic emitter scope (beads R1):* "zero lines of Rust outside `data/`" (NS-09, `INV-WEDGE-01`) binds the J-C flagship addition itself, while the generic, flagship-blind 6-part `FCHEM-GYM-EXTENSION-GAP` emitter lands earlier in `fchem-vv` with `fchem-gym` (§29.6) and passes``.
- In Failure modes, replace ``| New crate or flagship-specific Rust added for J-C |`` with ``| New crate or any Rust outside `data/` added with the J-C sketch |``.

### M6 — R1P-140: G-RUNG-09 made to "resolve" a consumer that does not exist under KILL-WK-03

**Plan.** In the §56.5 BD-303 row (L14087):

- Current: ``open-cell fraction and relative density emitted as SeedPrior with their labels in every passport (`fchem-laws::fchem-cellular-<model>::*` consumer `SlotSpec` IDs registered in L1 `fchem-claim` so G-RUNG-09 resolves without a worker dependency and under KILL-WK-03; beads R1);``
- Replacement: ``open-cell fraction and relative density emitted as SeedPrior with their labels in every passport (consumers `fchem-laws::fchem-cellular-<model>::*`, BD-148; while BD-148 is gated, as on both worker projections, G-RUNG-09 records each link as deferred to that gated consumer and the values stay labelled priors that no admitted law consumes, never a resolved consumer; beads R1);``

The replacement deliberately avoids the bold `**KILL-WK-03 form**` token, so `check_beads_dag.py`'s form counts are
unchanged.

**br** (BD-303, `fc-bd-303-akup`):

- Apply the same replacement in the Done-when section and in acceptance item 1.
- In Design, replace ``Consumer slot registration (resolved, §56.5 BD-303; beads R1): `fchem-laws::fchem-cellular-<model>::*` consumer `SlotSpec` IDs (`open_cell_fraction`, `relative_density`) are registered in L1 `fchem-claim` so `G-RUNG-09` resolves without a worker dependency and under `KILL-WK-03`.`` with ``Consumer links (§56.5 BD-303; beads R1): the consumers are `fchem-laws::fchem-cellular-<model>::*` (`open_cell_fraction`, `relative_density`; BD-148). While BD-148 is gated, `G-RUNG-09` records each link as deferred to the gated consumer, and the values stay labelled priors that no admitted law consumes (§12.4, INV-RUNG-01).``

### M7 — R1P-151: BD-307 dropped "earliest recorded access"

**Plan.** In the §56.5 BD-307 row (L14090):

- Current: ``§20A.6's joint seal checked against each cluster's `ClusterAccessLog` in `fchem-ledger` (missing history counts as opened/ineligible, fail-closed)``
- Replacement: ``§20A.6's joint seal checked against the earliest recorded access in each cluster's `ClusterAccessLog` in `fchem-ledger` (missing history counts as opened/ineligible, fail-closed)``

**br** (BD-307, `fc-bd-307-kj58`). Apply the same replacement in the Done-when section and in acceptance item 1. The
body already says "earliest recorded access".

### L1 — R1P-123: restore the TARGET label on G-WEDGE-01 row 7

**Plan.** §37.5 (L8381):

- Current: ``PCM T_m/ΔH_f ranking ρ ≥ 0.85 (hard correctness-gate thresholds — a miss blocks G-WEDGE-01 per fallback `none`; beads R1).``
- Replacement: ``PCM T_m/ΔH_f ranking ρ ≥ 0.85 (**TARGETs**; as correctness gates with fallback `none`, a miss blocks G-WEDGE-01; beads R1).``

**br:** none. BD-133 already says "(TARGETs)".

### L2 — R1P-120: the KILL-GYM-04 shortfall clause ignores the rate-refusal arm

**Plan.** §51.1 KILL-GYM-04 Trigger cell (L12394):

- Current: ``; `UNMEASURED-KILLED` if MVC-0 holds no ≥ 2-scan-rate raw DSC traces; beads R1)``
- Replacement: ``; `UNMEASURED-KILLED` if MVC-0 holds no ≥ 2-scan-rate raw DSC traces and no rate refusal has fired on real traffic by the date; beads R1)``

**Plan.** §34.3 MVC-0 row (L7682):

- Current: ``shortfall records KILL-GYM-04 `UNMEASURED-KILLED`; beads R1)``
- Replacement: ``shortfall records KILL-GYM-04 `UNMEASURED-KILLED` unless its rate-refusal arm has passed; beads R1)``

**br** (BD-185, `fc-bd-185-kj94`). In Design, replace ``; `UNMEASURED-KILLED` if MVC-0 holds no ≥ 2-scan-rate raw DSC traces.`` with ``; `UNMEASURED-KILLED` if MVC-0 holds no ≥ 2-scan-rate raw DSC traces and no rate refusal has fired on real traffic.``

### L3 — R1P-124: §9.7 struct fields still use the L5 type

**Plan, L1932:**

- Current: ``    pub registration: ForecastRegistration,      // §10.1, bound to an acquisition commitment``
- Replacement: ``    pub registration: ForecastRegistrationRef,   // §10.1, bound to an acquisition commitment (L1 ref; beads R1)``

**Plan, L1948:**

- Current: ``    pub seal: ForecastRegistration,              // sealed before any data that could score it (§10.1)``
- Replacement: ``    pub seal: ForecastRegistrationRef,           // sealed before any data that could score it (§10.1; L1 ref)``

**br:** none.

### L4 — R1P-126: drop the `fchem-elements` option, which §29.6 does not list as an IO owner

**Plan, §44.2 row 4 (L10433):**

- Current: ``reside in L0 `fchem-elements` or stay defined in their parser crates and are re-exported by `fchem-io` so §44.2 stays acyclic; beads R1)``
- Replacement: ``stay defined in their parser crates (§29.6's IO owners) and are re-exported by `fchem-io` so §44.2 stays acyclic; beads R1)``

**Plan, §56.5 BD-149 (L14029):**

- Current: ``shared M0 `FCHEM-IO-*` constants remain acyclic via L0 `fchem-elements` or re-export from molgraph and polymer unchanged``
- Replacement: ``shared M0 `FCHEM-IO-*` constants stay in molgraph and polymer unchanged and are re-exported by `fchem-io` (acyclic, §44.2)``

**br** (BD-149, `fc-bd-149-jn56`):

- Apply the same replacement in the Done-when section and in acceptance item 1.
- In Design, replace ``shared M0 `FCHEM-IO-*` code constants reside in L0 (`fchem-elements`) or stay defined in `fchem-molgraph`/`fchem-polymer` and are re-exported by `fchem-io` so §44.2 stays acyclic.`` with ``shared M0 `FCHEM-IO-*` code constants stay defined in `fchem-molgraph`/`fchem-polymer` and are re-exported by `fchem-io` so §44.2 stays acyclic.``

### L5 — R1P-127, -144, -147: Appendix K residue

The FCHEM group states "*Defined in* is the first use in plan order". `-AMBIGUITY-UNDECLARED` is never used in §11.3,
and §29.6 precedes §54.15.

**Plan, L17172:**

- Current: ``| §11.3 (also §29.6, G-CLM-74; BD-460; beads R1) |``
- Replacement: ``| §29.6 (also §11.3, G-CLM-74; BD-460; beads R1) |``

**Plan, L17173:**

- Current: ``| §54.15 (also §29.6, G-GYM-40; BD-309; beads R1) |``
- Replacement: ``| §29.6 (also §54.15, G-GYM-40; BD-309; beads R1) |``

**Plan, FCHEM group prose (L16888).** The header says (281), but the prose was not recounted:

- Current: ``one row per canonical code (229,``
- Replacement: ``one row per canonical code (243,``

**br:** none.

### L6 — R1P-150: the default re-open trigger needs a cap exception for A01 and A03

**Plan.** In the §56.5 BD-310 row (L14093):

- Current: ``(default: lane entry gate passed plus a free capped slot in §28A's order, and any governing OPEN-OWN-41…43/OPEN-SUB-40 ruling; beads R1)``
- Replacement: ``(default: lane entry gate passed plus, for a capped lane, a free capped slot in §28A's order (A01 and A03 sit outside the cap), and any governing OPEN-OWN-41…43/OPEN-SUB-40 ruling; beads R1)``

**br** (BD-310, `fc-bd-310-v5sh`):

- Apply the same replacement in the Done-when section and in acceptance item 1.
- In the two body lines that restate it, replace ``lane entry gate passed plus a free capped slot in §28A's order`` with ``lane entry gate passed plus, for a capped lane, a free capped slot in §28A's order``.

### L7 — R1P-154: BD-141's sentence misplaces the README source

**Plan.** In the §56.4 BD-141 row (L13953):

- Current: ``One `xtask` generator emits the journey READMEs and the refusal catalogue from the §29.6 tables (both registers and the alias table) into checked-in files diffed in CI``
- Replacement: ``One `xtask` generator emits the journey READMEs (from each `journey.toml`) and the refusal catalogue (from the §29.6 tables: both registers and the alias table) into checked-in files diffed in CI``

**br** (BD-141, `fc-bd-141-r7lw`). Apply the same replacement in the Done-when section and in acceptance item 1.

### L8 — R1P-122: "measured/reference" widens BD-300's measured trace

**Plan.** In the §56.4 BD-300 row (L13956):

- Current: ``a committed `seed-v1` measured/reference DMA or DSC trace card``
- Replacement: ``a committed `seed-v1` measured DMA or DSC trace card``

If `seed-v1` holds no measured trace, the lead should name that as a fallback rather than widen the input.

**br** (BD-300, `fc-bd-300-1dys`):

- Apply the same replacement in the Done-when section and in acceptance item 1.
- In Design, replace ``uses a committed `seed-v1` measured/reference DMA or DSC trace card`` with ``uses a committed `seed-v1` measured DMA or DSC trace card``.

### L9 — R1P-125: two new `e2e:` tags do not meet §56.0 rule 3

**Plan, §56.5 BD-147 (L14026).** The tag names a journey that BD-172 owns downstream:

- Current: ``e2e: J-B-05 forecast fixture exercises G-DUR-02/03/04/510 arms and logs JSON-lines (beads R1)``
- Replacement: ``e2e: a bead-owned fixture in J-B-05's schema (rerun inside J-B-05 by BD-172, §56.0 rule 3) exercises G-DUR-02/03/04/510 arms and logs JSON-lines (beads R1)``

**Plan, §56.5 BD-152 (L14035).** The tag names no stage:

- Current: ``e2e: PROT-DSC-02 isothermal-hold and PROT-AGE-01…07 cards pass `protocol.check` and log JSON-lines (beads R1)``
- Replacement: ``e2e: bead-owned fixtures in the J-A-02 (PROT-DSC-02) and J-B-05 (PROT-AGE-01…07) journey schemas pass `protocol.check` and log JSON-lines (beads R1)``

**br** (BD-147, `fc-bd-147-9kt9`; BD-152, `fc-bd-152-ukt7`). Apply the same replacements in the Done-when sections and
in acceptance item 1.

**Not fixed here.** The tags for BD-151, BD-161, BD-167 and BD-168 are integration tests that name no journey stage.
They pass lint because lint checks only the heading. Round 2 or the lead should name each bead's stage, or say in
§56.0 rule 3 that infrastructure crates may tag a fixture stage. I propose no text for them because the plan does not
pin which journey each serves.

## Changes of meaning (item 5)

| Entry | Change of meaning | Needs an OPEN item? |
|---|---|---|
| R1P-111 | Fixes G-RUNG-14's loss (MAE on K) and freezes λ, margin and rule before the split. A tightening. | No. This is a design freeze in BD-134's pre-analysis plan. |
| R1P-112 | Defines `DeformationMode` as a new closed enum. | No, but it must reuse §12.2's type (M3). |
| R1P-116, R1P-119 | Fail-closed definitions ("non-equivalent unless proven"; "accepted"). | No. |
| R1P-120 | Explicit PASS rule, and a new `UNMEASURED-KILLED` condition. | No, but fix the condition (L2). |
| R1P-123 | Drops the TARGET label. | No. Restore the label (L1). |
| R1P-124 | A new L1 ref and trait split for the forecast registry. | No. The edits still need H1, M2 and L3. |
| R1P-129 | Refusal precedence at `predict.score`. | No. INV-CLM-12's `cause` carries the clause code. |
| R1P-130 | Permits a second toolchain. | **Yes**: ADR route or OPEN-SUB-751 (M4). |
| R1P-132 | Per-configuration charging, a cap-stopped rule and PD-550. Sound. | No, but restore the dropped outputs (H2). |
| R1P-135 | Adds a pre-shelving status `design (unfunded/gated)`. | No. G-PORT-101 already requires it. |
| R1P-136 (`SlotSpec`) | Pre-registers a consumer that lands later in the same phase. | No. The consumer exists by the M2 exit on every branch where BD-304 runs. |
| R1P-139 | "Zero Rust" becomes "zero flagship-specific Rust". | No OPEN, but it is a scope loosening: revert (M5). |
| R1P-140 | G-RUNG-09 "resolves" without a consumer law. | No OPEN, but it loosens INV-RUNG-01: use the deferred-link wording (M6). |
| R1P-145 | GF-45 split between M2 (closed form) and M3 (full conduction). | No. G-RUNG-42 already carries GF-45, so no scope is lost. |
| R1P-150 | A default re-open trigger. | No. Fix the capped-slot wording for A01 and A03 (L6). |
| R1P-151 | Missing access history counts as opened. Fail-closed. | No. Restore "earliest" (M7). |

## Observations (no edit proposed)

- **Line length.** Several Phase B lines exceed the ~118-character prose wrap, for example §20A.6 L4387–L4388, §27.3
  L5803, §42.7 L9927, §56.0 rule 3 and §56.1. Rewrap them in polishing.
- **Stale register ids.** The register quotes `fc-bd-141-c9y8`, which does not exist. Phase B correctly used
  `fc-bd-141-r7lw` from `bead_map.tsv`.
- **Commands run.** `import_beads.py verify` rewrote `docs/delivery/beads_graph.json` with identical bytes, and
  `git status` is clean. No file was edited apart from this log.

PASS R1P VERIFY cc_v3 DONE

## Re-check after the fix pass

- **Scope:** my 18 findings (H1–H2, M1–M7, L1–L9) against agy_f1's fix pass, commit 3edf48a (log
  `planning/beads/R1_PROPOSALS_FIX_agy_f1.md`). Plan diff: `git diff 0a13bad 3edf48a`. The live plan equals 3edf48a.
- **Also checked:** every other fix-pass hunk that lands in a section or bead of my range (R1P-105…154).
- **Method:** `br show --json` for all 65 beads whose JSONL changed between 0a13bad and 3edf48a, resolved through
  `docs/delivery/bead_map.tsv`. Old and new §56 cells were parsed with `plan_beads_parse.py` and word-diffed. Each of
  my replacement strings was searched in the plan and in `br`, both exactly and with the `, Phase C` provenance tag
  removed. Nothing in the plan or `br` was edited.

### Verdict

**No High.** All 18 findings are applied, in the plan and in `br`. Each carries my replacement text or the same text
plus the `beads R1, Phase C` provenance tag.

The fix-pass hunks in my range add no defect. One nit (N1) is a 129-character code-comment line that my own L3
replacement produced once the tag was added.

My M4 replacement for the BD-168 cell began with a stray backtick (``` ` `nightly…``). The fixer applied the intended
text, `` `nightly-2026-08-31` per ADR-013, any other toolchain only by an ADR-013 amendment, ``.

### Mechanical checks (all pass)

**Strict bead audit (python3)** over the 65 changed beads:

- `br show` equals the 3edf48a JSONL.
- The `## Done when (plan text, verbatim)` section equals the new plan cell, and acceptance item 1 equals it.
- Items 2 onward match 0a13bad's, with no item lost or reordered.
- Every plan Done-when the fix pass changed reached its bead; there are no plan-only changes.
- Each of my 16 beads carries a `Phase C cc_v3` notes line (BD-142 and BD-168 in combined lines).

**Graph and lint:**

- `import_beads.py verify`: `VERIFY OK`, 258 beads and 685 edges. `lint`: 258 pass, 0 problems.
- `br dep cycles --json`: count 0.
- `check_plan_ids.py`: edges 685, cycles 0, topo violations 0. The 21 undefined ids are the known provenance false
  positives.
- `check_beads_dag.py`: ALL OK.
  - Chains: BD-016 = 7, BD-075 = 27, BD-142 = 42 (BD-141 and BD-300 tied at depth 41) and BD-180 = 52, matching §56.1
    and §54.16.
  - Forms: WK0 17, WK1 10, NR 21, as §56.1 and §56.7 state. M6's wording did not add a KILL-WK-03 form token.
  - No draws-on mismatches.

**Recounts:** Appendix K has 1,556 rows, the printed total. FCHEM has 281 rows under its "(281)" header, and the prose
now reads "(243,". No ID was minted in the fix pass.

### Findings

| Finding | Status | Evidence |
|---|---|---|
| H1 (R1P-124, BD-504) | Fixed | Plan L14068: "The §9.7 type in `fchem-durability`, sealed through the §10.1 registration before any scoring data and carrying L1 `ForecastRegistrationRef` …", my text plus the Phase C tag. `fc-bd-504-9l7w`: Done-when section and acceptance item 1 verbatim; item 2 ("sealed before scoring data") kept. |
| H2 (R1P-132, BD-189) | Fixed | Plan L14116 restores "One capped RULE 1.1 run … gives production ns per run with scope and resource receipts; the same case at … (C2) and … (C1) gives BET-18's throughput ratio, each timed configuration its own capped RULE 1.1 run with its own receipts (the production run serves as C2's only when …)". PD-550's clause, the no-runner form and BD-174's `UNMEASURED-KILLED` are unchanged. `fc-bd-189-ryba`: Done-when and acceptance item 1 verbatim; the Design line now reads "each timed configuration (C2 and C1) is its own capped RULE 1.1 run …, and the production run serves as C2's only when it ran at the fixed worker partition …". |
| M1 (R1P-105, BD-142) | Fixed | Plan L13998: "G-ID-70 (BD-454, with every M1 `ProtocolCard` carrying its key's canonical estimand digest from BD-454's export; beads R1, Phase C)". BD-454 and BD-086 are both ancestors of BD-142. `fc-bd-142-vjyv`: Done-when and acceptance item 1 verbatim. The lead's alternative (BD-152, with an OPEN item) was not needed. |
| M2 (R1P-124, BD-172) | Fixed | Plan L14113 ends "… never a bare time (R3X review, EP-18), its L1 `ForecastRegistrationRef` verified against BD-156's live §10.1 hash-chained seal (beads R1, Phase C)". BD-156 and BD-504 are ancestors. `fc-bd-172-ecl2`: Done-when and acceptance item 1 verbatim. |
| M3 (R1P-112, §36.4, BD-351) | Fixed | Plan L8069–L8070: "`DeformationMode` (§12.2's `MechanicalMeasure.mode`: shear, tension, compression, torsion or flexure; …", matching §12.2 L2594. `fc-bd-351-g315`: the Declaration bullet carries the same list, and no "closed enum" remains. |
| M4 (R1P-130, §42.7, BD-168) | Fixed | §42.7 L9951–L9953: ADR-013's `nightly-2026-08-31`; any other toolchain needs an ADR-013 amendment like the worker's X-R1-4; until then a failed build leaves BD-168 open as blocked. BD-168's cell (L14101): "… any other toolchain only by an ADR-013 amendment, §42.7 …". `fc-bd-168-ypcv`: Done-when and acceptance item 1 verbatim; the Design bullet is "**Toolchain (§42.7, beads R1, Phase C):** …". The only `nightly-2026-08-25` left is the FACT that fastmcp pins it. No permission remains, so no OPEN item is needed. |
| M5 (R1P-139, BD-184) | Fixed | Plan L14121: "zero lines of Rust outside `data/` in the J-C addition (NS-09; INV-WEDGE-01), the generic, flagship-blind 6-part `FCHEM-GYM-EXTENSION-GAP` emitter (§29.6: `fchem-vv` with `fchem-gym`) landing in its own change before the sketch is added". `fc-bd-184-4zq5`: Done-when and acceptance item 1 verbatim; the Scope, Design and Failure-modes lines carry my text. `fchem-cli` no longer appears as an owner. |
| M6 (R1P-140, BD-303) | Fixed | Plan L14128: "(consumers `fchem-laws::fchem-cellular-<model>::*`, BD-148; while BD-148 is gated, …, G-RUNG-09 records each link as deferred to that gated consumer and the values stay labelled priors that no admitted law consumes, never a resolved consumer; …)". `fc-bd-303-akup`: Done-when and acceptance item 1 verbatim; the Design "Consumer links" bullet cites §12.4 and INV-RUNG-01. No `fchem-claim` registration remains. |
| M7 (R1P-151, BD-307) | Fixed | Plan L14131: "checked against the earliest recorded access in each cluster's `ClusterAccessLog` in `fchem-ledger` (missing history counts as opened/ineligible, fail-closed; …)". `fc-bd-307-kj58`: Done-when and acceptance item 1 verbatim. |
| L1 (R1P-123, §37.5 row 7) | Fixed | L8401: "(**TARGETs**; as correctness gates with fallback `none`, a miss blocks G-WEDGE-01; beads R1, Phase C)". BD-133 still says "(TARGETs)". |
| L2 (R1P-120, §51.1, §34.3) | Fixed | KILL-GYM-04 (L12426): "… and no rate refusal has fired on real traffic by the date". MVC-0 (L7702): "… `UNMEASURED-KILLED` unless its rate-refusal arm has passed". `fc-bd-185-kj94` Design: "… and no rate refusal has fired on real traffic". |
| L3 (R1P-124, §9.7) | Fixed (nit N1) | L1933 and L1949 are now `ForecastRegistrationRef`. `fc-bd-504-9l7w`: the Scope list (`seal: ForecastRegistrationRef`) and the Design struct were synced. The remaining `ForecastRegistration` mentions cite §10.1's L5 type correctly. L1949 is 129 characters (N1). |
| L4 (R1P-126, §44.2, BD-149) | Fixed | §44.2 row 4 (L10462): "stay defined in their parser crates (§29.6's IO owners) and are re-exported by `fchem-io`". BD-149 (L14070): "… constants stay in molgraph and polymer unchanged and are re-exported by `fchem-io` (acyclic, §44.2 …)". `fc-bd-149-jn56`: Done-when and acceptance item 1 verbatim; the Design bullet no longer names `fchem-elements`. |
| L5 (R1P-127, -144, -147, App. K) | Fixed | L17212 `-AMBIGUITY-UNDECLARED` and L17213 `-PANEL-INCOMPLETE` now read "§29.6 (also §11.3 …)" and "§29.6 (also §54.15 …)". L16928 reads "(243,". |
| L6 (R1P-150, BD-310) | Fixed | Plan L14134: "plus, for a capped lane, a free capped slot in §28A's order (A01 and A03 sit outside the cap)", consistent with §28A L6179. `fc-bd-310-v5sh`: Done-when, acceptance item 1 and both body lines. |
| L7 (R1P-154, BD-141) | Fixed | Plan L13994: "the journey READMEs (from each `journey.toml`) and the refusal catalogue (from the §29.6 tables: both registers and the alias table)". `fc-bd-141-r7lw`: Done-when and acceptance item 1 verbatim. |
| L8 (R1P-122, BD-300) | Fixed | Plan L13997: "a committed `seed-v1` measured DMA or DSC trace card". `fc-bd-300-1dys`: Done-when, acceptance item 1 and the Design line. "measured/reference" appears nowhere. |
| L9 (R1P-125, BD-147, BD-152) | Fixed | BD-147 (L14067) e2e: "a bead-owned fixture in J-B-05's schema (rerun inside J-B-05 by BD-172, §56.0 rule 3)". BD-152 (L14076): "bead-owned fixtures in the J-A-02 (PROT-DSC-02) and J-B-05 (PROT-AGE-01…07) journey schemas". Both beads verbatim, with matching Stage lines. The untagged BD-151, BD-161, BD-167 and BD-168 cases stay open for round 2, as the original finding said. |

### Fix-pass hunks touching my range: no new defect

| Hunk | Check |
|---|---|
| §20A.6 L4393–L4396 (R1P-147), §27.3 L5815–L5817 (R1P-129), §54.15 L13276–L13277 (R1P-144) | Whitespace-only rewraps; the text is identical after normalisation. |
| §56.0 rule 3 L13556–L13557 (R1P-125) | "so the crate appears …" became "and the crate must appear in `crates_exercised` within 14 days of crate creation". This restores the obligation the pre-R1 text had, so it tightens the rule. The e2e-log DESIGN line is a whitespace-only rewrap. |
| §56.1 L13581–L13588 and L13655–L13660 (R1P-122) | Edge count 684 → 685, with "Phase C added BD-108 → BD-103". The FACT block is otherwise a rewrap. The checker confirms 685 edges and unchanged chains and forms. |
| §54.16 L13334–L13337 and L13362–L13366 (R1P-108, -115, -122) | The chain lengths are corrected to 7, 27, 42 and 52, which the checker confirms. The ten beads-R1 edges and BD-108 → BD-103 are classified `science`. That fits §54.16's definition ("the dependent needs the predecessor's result") for my range's BD-131 → BD-100 (passport), BD-136 → BD-134 (G-RUNG-14 result), BD-300 → BD-452 (uncertainty source graph) and BD-300 → BD-557 (transformation roles). This fixes the residue left after Phase B, when the ten edges had no class. |
| §56.7 items 1 and 5 L14209–L14226 (R1P-122) | Whitespace-only rewraps. |
| BD-151, BD-156 and BD-160 cells (R1P-125's beads; additions from cc_v1/cc_v2) | BD-151 adds BD-608's `FCHEM-SUB-PRINCIPAL-DENIED` arm. BD-156 and BD-160 add `custody: cooperative` on live confirmation records. BD-608 is an ancestor of all three (checked). The label matches §47.7 L11345/L11354 and OPEN-OWN-100's default (L13224). The R1P-125 `e2e:` tags are kept. |
| BD-168 cell (cc_v2 L8) | Adds BD-608's `FCHEM-SUB-PRINCIPAL-DENIED` arm over live `fchem-mcp`. BD-608 is an ancestor of BD-168, and the code exists (§47.7 L11334). |
| BD-142 cell (cc_v1/cc_v2 additions beside M1) | The G-CLM-71 passport and `J0-network` rerun, and the G-ID-90 (b) `PhysicalMeasurementEventId` arm. BD-100, BD-129, BD-451, BD-552 and BD-555 are all ancestors of BD-142 (checked). |

### N1 (nit) — R1P-124: §9.7 struct comment exceeds the block's width

L1949 is 129 characters; the next widest lines in the code block (L1923–L1965) are 121. Shortening the comment keeps its meaning,
matches BD-504's "before any scoring data" and fits in 117 characters.

**Plan, L1949:**

- Current: ``    pub seal: ForecastRegistrationRef,           // sealed before any data that could score it (§10.1; L1 ref; beads R1, Phase C)``
- Replacement: ``    pub seal: ForecastRegistrationRef,           // sealed before any scoring data (§10.1; L1 ref; beads R1, Phase C)``

**br:** none. BD-504's body quotes the field without the comment.

PASS R1P RECHECK cc_v3 DONE
