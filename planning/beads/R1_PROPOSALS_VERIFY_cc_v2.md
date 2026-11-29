# Round-1 proposals, Phase C verification: cc_v2 (R1P-053 … R1P-104)

- **Verifier.** cc_v2 (Claude), checking Gemini's work:
  - the register (Phase A, `0c76fa8`);
  - the integration (Phase B, `e995d35`, log `R1_PROPOSALS_INTEGRATION_agy_i1.md`).
- **Range.** R1P-053 … R1P-104, which is 52 entries.
  - 51 are `claude`-family proposals that Gemini cross-verified.
  - One is a Reject (R1P-094).
  - No `gemini-only` entry falls in this range; those are R1P-124 onward.
- **Read-only.**
  - Nothing in the plan or `br` was edited, no `br` write was run, and no file was deleted.
  - One incident: a scratch script of mine first wrote `plan_old.md` into the repo root, as an untracked file. I moved
    it, not deleted it, to my session scratchpad. `git status` was clean again before any other step.

## Verdict

**One High: H1 (R1P-053). Fix it before polishing round 2.** The rest of the range is sound in substance. Eight
Mediums and seventeen Lows follow, each with exact text.

- **H1 (R1P-053, BD-089).** The new e2e runs the GF-02a synthetic PCM card "through `PROT-DSC-01`".
  - `PROT-DSC-01` is the Tg heat–cool–heat card. Its computed run is "refused until a Tg rung" (§38.7, L9154).
  - GF-02a belongs to `PROT-DSC-02` ("PROT-DSC-02 melt segment … `PcmComposite`; GF-02a", §38.6, L8768).
  - So the Done-when cannot be met as written: the stage either refuses or logs the wrong card.
  - Phase B also regressed the body. Before Phase B it read "runs PROT-DSC-02's extraction"; it now reads "runs
    `PROT-DSC-01` extraction".
  - The register's own verification ("evaluated under PROT-DSC-01") carries the same error.
- **Mediums, mostly one pattern.** A Phase B fix moves an e2e or check onto a named downstream bead ("BD-129 reruns …",
  "rerun … by BD-130", "executed … by BD-088 and BD-130", "wired when BD-103 closes"). The named bead is not a
  descendant of the bead that makes the promise, or the promised work sits in no Done-when.
  - The fix is the brief's preference order: reword to a bead that really descends from both (usually BD-136 or BD-142,
    with the clause added to its Done-when). Add an edge only where §55.1 already allows it, or where one draws-on
    entry is added.
  - R1P-085 is the other Medium. It narrows the §17.1 ensemble-admissibility rule to production `fchem-rung-md`.

Severity scale:
- **High:** loosens an epistemic rule, makes a Done-when wrong or impossible, or drops a requirement that a Done-when
  carried before Phase B.
- **Medium:** an incomplete or misdirected fix: a promised check on a bead that cannot reach its input, an obligation
  with no implementing Done-when, or a narrowed rule with no current consumer harmed.
- **Low:** wording, residue, an unnamed code, a stale number or style.

## Checks run (all read-only)

| Check | Result |
|---|---|
| `check_beads_dag.py` | `ALL OK`: beads 258, edges 684, cycles 0, topo-order violations 0; §55.1 draws-on mismatches none |
| `check_plan_ids.py` | only the known `UNDEF UA-*` provenance false positives |
| `import_beads.py verify` / `lint` | `VERIFY OK` (684 edges); lint 258 pass, 0 problems; `git status` unchanged afterwards (no JSONL diff) |
| `br dep cycles --json` | `count 0` |
| Done-when match, all 258 beads (python3) | the body's `## Done when (plan text, verbatim)` equals the post-Phase-B plan cell: 258/258. Acceptance item 1 equals the cell: 258/258. Items 2…n are unchanged from `0c76fa8`: 258/258. `.beads/issues.jsonl` equals the `e995d35` JSONL. 104 cells changed in Phase B |
| R1P notes lines | every bead touched in range carries its `R1P-…` notes line |
| Chains (python3, recomputed) | BD-016 = 7, BD-075 = 27, BD-142 = 42 (was 41), BD-180 = 52 (was 51), BD-300 = 41. BD-093's depth of 33 against BD-081's 32 confirms "one vertex longer" |
| Edge count | 674 → 684; the ten beads-R1 edges are present in plan and `br` |
| KILL-WK-03 / No-runner forms | 17 KILL-WK-03 forms, equal to the row markers; No-runner list 17 |
| Numbers recomputed (python3) | gel point p_c² = 1/2 → 0.70711; r = 1 gives p_c² = 1/4, p_c = 1/2. GF-82: 60.0 and 97.5. G-RUNG-06: win 0.952608, contract 0.001394, α 0.044986, power 0.888109. 26-vs-11 vector: p ≤ 0.010037 at any overlap. 35/37 ≥ 34. All match the plan |
| OPEN register | §53.1 + §53.2 rows: 134 unique (19 owner, 19 Data), equal to App. K's OPEN table (set difference empty). §53.0 says 134 (115 technical, 19 owner); Data 18 → 19 |
| New IDs in range, each with a register row and an App. K row | `FCHEM-GYM-EXPLICIT-MISSING` (L17170), `FCHEM-GYM-DESIGN-INELIGIBLE` (L17171), `FCHEM-CLM-UNIT-SENSITIVITY` (L17175 and the §29.6 CLM row), PD-543 … PD-549 (L16857 onward), OPEN-DATA-750 (§53.1 L12696, App. K L16378). §29.6 count "register 163: 243 canonical codes" |
| Residue sweeps | "OPEN-OWN-11 threshold": 0 hits. "41 and 51 vertices": 1 stale hit (L1). "every refusal fires on its planted input": 1 residue (L6) |

## Entry table

Verdicts:
- **Confirmed:** the plan hunk and the `br` changes do what the entry says.
- **Finding:** the hunk is accepted, with a correction below.
- **Meaning change:** flagged as the brief asks, with whether an OPEN item is needed.

| Entry | Verdict | Evidence |
|---|---|---|
| R1P-053 | **High H1** | The e2e names `PROT-DSC-01` (Tg card; computed refused, L9154). GF-02a is `PROT-DSC-02`'s (L8768). The body regressed at lines 29, 96, 119 and 120 |
| R1P-054 | Confirmed | BD-089's KILL-WK-03 and No-runner forms match §56.7 item 5 and the 17-form count; the worker arms are deferred with BD-079 |
| R1P-055 | Confirmed; **Low L1** | The edge BD-091 → BD-087 is in plan and `br`. §56.1 now says 42 and 52 (verified). §54.16 L13300 still says 41 and 51, and item 2 does not classify the ten beads-R1 edges. The register's claim "chain lengths unchanged" was wrong; Phase B corrected it empirically |
| R1P-056 | Confirmed; **Low L2** | The ratchet `current` moved to BD-093. "current 0 at M0/BD-092" mislabels BD-092, which is `phase:M1` |
| R1P-057 | Confirmed; **Low L3** (meaning change) | `FCHEM-GYM-EXPLICIT-MISSING` minted for four Explicits. A missing `capabilities` Explicit is mapped to `FCHEM-GYM-CAPABILITY`, whose meaning is "Verb called without the session capability it needs" (§29.5, App. K L16960). Small meaning change; no OPEN item needed |
| R1P-058 | Confirmed; **Low L4** | BD-093 now has an e2e. "Refused at lowering with its owner's typed refusal" names no code |
| R1P-059 | Confirmed | §44.2 row 14's `FD-18` is marked M2-only and owned by BD-153, the kinetic-MC bead |
| R1P-060 | Confirmed | PD-543 on G-GYM-15 (§50.2), with its App. K row; carried in BD-100's Done-when |
| R1P-061 | Confirmed | BD-095 keeps the in-process sole writer until BD-109's `fchemd`; the body agrees |
| R1P-062 | Confirmed | CGR-05 and `fchem-gate-tolerances.toml` exist; `StochasticOperatingCharacteristic` exists; BLAKE3 `CouplingId` |
| R1P-063 | Confirmed; **Low L5** | The receipt field list omits the `JourneyReceipt` fields `contexts`, `invalidations` and `passport` (L8294) and has no closing "no other field may differ" |
| R1P-064 | Confirmed (meaning change) | "Unequal source state" is defined as the fail-closed union of both readings. The codes exist (WK-UNSUPPORTED-ASSAY, SEAL-MISMATCH, STACK-MISMATCH, ID-HISTORY-MISMATCH). No OPEN item needed |
| R1P-065 | Confirmed | `eval.census` sits in §27.4's gap-ladder paragraph; owned by BD-098 and exposed by BD-108 |
| R1P-066 | Confirmed (meaning change) | M1 discrimination comes from registered closed-form forward operators; BD-506 replaces them at M2. "Never asserted" is kept, and "resolves" stays fail-closed without an `ObservabilityReport`. No OPEN item needed |
| R1P-067 | Confirmed | `data/journeys/j-b-01-network/` is the `J0-network` directory (§37.2) |
| R1P-068 | **Medium M1** | BD-100 now defaults the guarantee fields to empty "until populated by BD-451". The positive arm of §29.4 (the passport printing a populated `PredictiveGuarantee` scope and covered policies) is in no bead's Done-when. BD-142 is the first bead with BD-100 and BD-451 as ancestors |
| R1P-069 | Confirmed (meaning change); **Low L6** | G-GYM-03 at M1 fires codes whose owning crate exists at M1 and lists the rest deferred, never PASS. Sound, no OPEN item. §28.3 L6125 still says "every refusal fires on its planted input" |
| R1P-070 | Confirmed (meaning change) | §31.8 concerns realized-composition maps; GF-82 is a monotone box bound that certifies via `fs-ivl` at BD-103. Sound |
| R1P-071 | Confirmed | M1 uses fixture-local seal records; BD-156, BD-157, BD-160 and BD-164 all descend from BD-104 |
| R1P-072 | Confirmed (meaning change); **Low L7** | The one-lineage envelope matches OPEN-OWN-02's default and `FCHEM-GYM-CHUNKING`; no OPEN item. The plan cell dropped the proposal's fail-closed tail; the body keeps it (lines 52–53) |
| R1P-073 | **Medium M2** | "`task.audit` wired when BD-103 closes" and "`eval.detect` wired when BD-101 closes" leave the wiring in no Done-when. Before Phase B, BD-108 carried both unconditionally (`task.*`, `eval.verdict/scorecard/detect`). The first bead downstream of BD-108 and BD-103 is BD-142, an exit |
| R1P-074 | Confirmed; **Low L8** | BD-608's reruns are promised to BD-151, BD-168, BD-156 and BD-160, all descendants. Their plan Done-whens do not carry the custody arm, and BD-156's body never mentions custody |
| R1P-075 | Confirmed | `WEDGE-1A` row in §37.4; BD-182's e2e is now its own SMARTS-match stage; reruns by BD-114 and BD-133 |
| R1P-076 | Confirmed | Edge-free: BD-401 already depended on BD-182, and the body now names it |
| R1P-077 | Confirmed | `data/journeys/wedge-1a-tg-coupon/` in §37.2; App. K J-count 14 |
| R1P-078 | Confirmed | `FCHEM-RUNG-OUT-OF-DOMAIN` [301] on networks; ≤ 10 µs is a TARGET (§46.4 L10879) |
| R1P-079 | Confirmed | BD-116 depends on BD-350; the fixture `SlotClaim` e2e, with a rerun by BD-116 (a descendant) |
| R1P-080 | Confirmed (nit) | INV-RUNG-11's code is in the cell; CG0-11's rational fixture is verified (p_c = 1/2). Nit: "below T_use" against §15.3's "below the use-temperature band" |
| R1P-081 | **Medium M3** | "(BD-129 reruns with `fchem-rung-network`, BD-116; beads R1)": BD-117 is not an ancestor of BD-129. An edge BD-129 → BD-117 trips draws-on (WP-33 does not draw on WP-10). BD-136 descends from both |
| R1P-082 | Confirmed (nit) | `FCHEM-GYM-DESIGN-INELIGIBLE` with its App. K row. The GYM owners exclude `fchem-claim`, while BD-117 holds `crate:fchem-arena` and `crate:fchem-claim`; acceptable because `fchem-arena` emits it |
| R1P-083 | Confirmed | G-RUNG-06's M1 arms are fixture-only; NULL-2, NULL-R and the stochastic arms are deferred to BD-505's driver; numbers verified |
| R1P-084 | Confirmed; **Low L9** | G-RUNG-10 names its four receipt owners and PD-544. BD-110 (G-WK-06 replay) is not an ancestor of BD-118, so the honest publish arm cannot run there. The cost stays `Withheld` (fail-closed). `Withheld(missing_receipts)` is a newly named form |
| R1P-085 | **Medium M4** | §17.1 now opens "In production `fchem-rung-md` (M3), an NVT or NPT result is admissible only from …". Before Phase B the rule was universal. The fix should keep it universal and classify the W7 pilot density as a gate receipt |
| R1P-086 | Confirmed (nit) | PD-546 and `probes/w7-md-pilot/w7-reference.toml` (a newly minted path). BD-125 (the MVC-0 seal) is not an ancestor of BD-120, but the card is used as a probe input, never as sealed evidence |
| R1P-087 | **Medium M5** | "(BD-129 reruns on the live network stage; beads R1)": BD-451 is not an ancestor of BD-129 (python3). WP-33 does not draw on WP-05. The first bead with BD-451 and BD-116 as ancestors is BD-142 |
| R1P-088 | Confirmed (code); **Medium M6** (pointer) | `FCHEM-CLM-UNIT-SENSITIVITY` is in §29.6, §6.9, §50.2 and App. K. "(rerun inside `J0-touch` by BD-130; beads R1)": BD-452 is not an ancestor of BD-130 (python3), so the register's "correction" is itself wrong |
| R1P-089 | Confirmed; **Low L10** | OPEN-DATA-750 has a §53.1 row, an App. K row and counts 134 / 19 / 115. The KILL-DATA-02 rows (§34.5, §51.1, App. K) were updated; no OPEN-OWN-11 residue. `crate:fchem-packs` added. BD-121 body line 65 is garbled ("default: Default:") and dropped its `[U]` |
| R1P-090 | Confirmed; **Low L11** | The `JointLaw` wording and the e2e over `data/journeys/recipes/illustrative-visco-pcm-b.toml` are correct; BD-170 descends from BD-554. "By BD-452/BD-142" is wrong for BD-452, which does not descend from BD-554 |
| R1P-091 | Confirmed | The edge BD-555 → BD-039: BD-039 is above BD-555, WP-34 draws on WP-02. BD-122 covered transitively. BD-125 descends from BD-555 (via BD-559), so the rerun pointer holds |
| R1P-092 | Confirmed (meaning change) | PD-547 with its App. K row (L16864). The draw rule is "deterministic seeded sample registered before the audit" (fail-closed; no OPEN item). BD-122 now reaches BD-555's `PhysicalMeasurementEventId`, which PD-547 needs |
| R1P-093 | Confirmed; **Low L12** | G-VV-101's owners are split M1/M3; BD-610's edge kinds and §56.0's non-journey rule (`"journey": null`) are added. §54.0 rule 7 still reads "(the §29.7 graph)" with no M1 qualifier |
| R1P-094 | **Reject confirmed** | BD-123 (`fc-bd-123-9lu`) carries `kind:owner-ruling` (labels: `group:owner-governance`, `kind:owner-ruling`, `phase:M1`, `wp:WP-37`). §56.0 rule 6 (L13528) is the owner-ruling rule. `kind:exit` is for phase exits. No plan defect |
| R1P-095 | Confirmed (meaning change) | PD-548 with its App. K row. "Matched formulation-level evidence item" is now defined as "two admitted measured formulations in one polymer family measured under one protocol key with stated measurement uncertainty". This is a new definition, but it narrows what counts, so the PM-6/RISK-06 tripwire fires sooner (fail-closed); no OPEN item needed. The BD-124 body agrees |
| R1P-096 | Confirmed; **Low L13** | G-ID-03 and G-DATA-13 take `FCHEM-DATA-AXES-MISSING`, with PD-549. The ordering is resolved (the lint reads §8.4 declared fields, and BD-453 keeps the typed model). G-ID-04's lint arm names two codes joined by a slash, which is ambiguous, and the §8.7 and §50.1 G-ID-04 rows still name no lint code |
| R1P-097 | Confirmed; **Low L14** | The bracket arm moved into BD-453 and the e2e names a card. The example "MVC-0 n-octadecane under `data/journeys/j-a-01-touch/`" has no plan source (no such MVC-0 item exists), and MVC-0 (BD-125) is not an ancestor of BD-453 |
| R1P-098 | Confirmed | The edge BD-559 → BD-555 is within WP-34; no cycle; chains unchanged |
| R1P-099 | Confirmed (nit) | "Four shared-node kinds and four target classes" matches §34.7. "Refused as observations" names no code, as in Claude's proposal (nit) |
| R1P-100 | **Medium M7** | "(executed under G-VV-CG2-02 by BD-088 and BD-130; beads R1)": BD-125 is an ancestor of neither BD-088 nor BD-130. BD-136 descends from BD-125 and BD-088 and records CG2-02 at HEAD |
| R1P-101 | Confirmed | The edge BD-557 → BD-453 (WP-08 draws on WP-03); no cycle |
| R1P-102 | Confirmed; **Low L15** | BD-127 now has an e2e. "Round-trip … across all five `Destination` variants" conflicts with BD-557's role-based `place()`: `Inferred` and `ChemdbModels` never admit an observation, and `Chemdb` refuses a synthetic root (§32.7 L7325–7335). The body already lists `FCHEM-DATA-ROLE-DESTINATION` (lines 38, 115) |
| R1P-103 | Confirmed; **Low L16** | The view-record wording is correct. "At BD-100/BD-142" is wrong for BD-100 (BD-100 cannot see BD-556); BD-142 has both |
| R1P-104 | Confirmed (crate, tolerance); **Medium M8** (e2e) | `fchem-protocol` home and the G-DATA-12 (c) tolerance (≤ 1e-9 relative on GF-02a, L8376) are fine. The e2e names "`J-B-03`/DMA". `data/journeys/j-b-03-coating-dma/` is BD-132's (§37.2 L8243), and BD-132 is neither an ancestor nor a descendant of BD-128 (python3) |

## Findings with exact text

Plan locations are line numbers at `e995d35`; `br` ids come from `docs/delivery/bead_map.tsv`. For every plan
Done-when change below, the `br` change is the same:
- the same substitution in the body's `## Done when (plan text, verbatim)` section and in acceptance item 1;
- the body lines named under each finding;
- one `--append-notes` line.

### H1 (R1P-053): BD-089's e2e names the wrong DSC card

- **Plan, §56.4 BD-089 (L13849):**
  - Current: `e2e: the \`J0-touch\`/identity GF-02a synthetic PCM card run through \`PROT-DSC-01\` logs window, tail bound and gain term in JSON-lines (beads R1)`
  - Replacement: `e2e: the \`J0-touch\`/identity GF-02a synthetic PCM card run through \`PROT-DSC-02\`'s melt-segment extraction logs window, tail bound and gain term in JSON-lines (beads R1)`
- **`br`, `fc-bd-089-ysp`:**
  - Done-when section (line 156) and acceptance item 1: the substitution above.
  - Line 29:
    - Current: `- e2e: \`J0-touch\`/identity GF-02a synthetic PCM card run through \`PROT-DSC-01\` logging window, tail bound and gain term (beads R1).`
    - Replacement: `- e2e: \`J0-touch\`/identity GF-02a synthetic PCM card run through \`PROT-DSC-02\`'s melt-segment extraction logging window, tail bound and gain term (beads R1).`
  - Line 96:
    - Current: `` through `PROT-DSC-01`, logging window, tail bound and gain term. ``
    - Replacement: `` through `PROT-DSC-02`'s melt-segment extraction, logging window, tail bound and gain term. ``
  - Line 119:
    - Current: `` (`PROT-DSC-01`, this bead's `e2e:` tag; beads R1) ``
    - Replacement: `` (`PROT-DSC-02` melt segment, this bead's `e2e:` tag; beads R1) ``
  - Line 120:
    - Current: `` runs `PROT-DSC-01` extraction with a declared baseline ``
    - Replacement: `` runs `PROT-DSC-02`'s melt-segment extraction with a declared baseline ``
- **Register.** R1P-053's verification and replacement strings should read `PROT-DSC-02` (melt segment, §38.6 L8768).

### M1 (R1P-068): the populated-passport arm is in no Done-when

- **Plan, §56.4 BD-142 (L13957):**
  - Current: `the M1 gates outside the wedge rows recorded from their owning beads, without becoming wedge rows: G-CLM-71's M1 arm (BD-451), G-CLM-73`
  - Replacement: `the M1 gates outside the wedge rows recorded from their owning beads, without becoming wedge rows: G-CLM-71's M1 arm (BD-451), with BD-100's passport printing BD-451's populated \`PredictiveGuarantee\` scope and covered selection policies (§29.4; beads R1), G-CLM-73`
- **`br`:**
  - `fc-bd-142-vjyv`: Done-when section and acceptance item 1 as above.
    - Line 115:
      - Current: `G-CLM-71's M1 arm (BD-451), G-CLM-73 (BD-452`
      - Replacement: `G-CLM-71's M1 arm (BD-451), with BD-100's passport printing BD-451's populated \`PredictiveGuarantee\` scope and covered selection policies (§29.4; beads R1), G-CLM-73 (BD-452`
  - `fc-bd-100-hqw`, line 80:
    - Current: `until populated by BD-451; OPEN-CLM-70: none registered.`
    - Replacement: `until populated by BD-451, whose populated passport arm is recorded at BD-142 (§29.4; beads R1); OPEN-CLM-70: none registered.`

### M2 (R1P-073): BD-108's deferred verbs have no implementing Done-when

Option A (recommended) adds one edge.
- **Why it is clean.**
  - BD-103 depends on BD-101, so the edge covers both verbs.
  - BD-103 sits above BD-108 (table positions 125 and 130).
  - No cycle: neither bead is an ancestor of the other.
  - Chains unchanged (python3: BD-108 stays at 38, BD-142 at 42, BD-180 at 52).
- **Plan, §56.4 BD-108 (L13884):**
  - Depends on:
    - Current: `| BD-107, BD-100 |`
    - Replacement: `| BD-107, BD-100, BD-103 |`
  - Done-when:
    - Current: `` `task.*` (`task.audit` wired when BD-103 closes), ``
    - Replacement: `` `task.*` (`task.audit` over BD-103's hostile set), ``
    - Current: `` `eval.verdict/scorecard/census` (`eval.detect` wired when BD-101 closes; full M1 verb set verified at BD-142, never stubbed) ``
    - Replacement: `` `eval.verdict/scorecard/census/detect` (`eval.detect` over BD-101's detectors; full M1 verb set verified at BD-142, never stubbed) ``
- **Plan, §55.1 WP-29 (L13457), Draws on:**
  - Current: `| WP-20, WP-21, WP-26, WP-27 |`
  - Replacement: `| WP-20, WP-21, WP-22, WP-26, WP-27 |`
- **Plan, §56.1:** the edge count becomes 685, or 685 plus any other accepted edges. Rerun `check_beads_dag.py`. If the
  WP SCC sentence moves, update it.
- **`br`:**
  - `br dep add fc-bd-108-lhk fc-bd-103-v2k`.
  - `fc-bd-108-lhk`: Done-when section and acceptance item 1 as above.
  - Line 22: the same two substitutions.
  - `## Inputs from dependencies`: add "**BD-103** (and BD-101 through it): the hostile set behind `task.audit` and the
    detectors behind `eval.detect`".

Option B (no edge) is worse. The only bead downstream of BD-108, BD-101 and BD-103 is BD-142, an exit, so the wiring
would have to sit in an exit's Done-when.

### M3 (R1P-081): BD-117's "BD-129 reruns" pointer

- **Plan, §56.4 BD-117 (L13900):**
  - Current: `(BD-129 reruns with \`fchem-rung-network\`, BD-116; beads R1)`
  - Replacement: `(rerun on BD-116's \`fchem-rung-network\` Rank-slot provider when BD-136 records the M1 gates; beads R1)`
- **Plan, §56.4 BD-136 (L13948):**
  - Current: `the G-RUNG-02 bundle record (M1) written from its component gates.`
  - Replacement: `the G-RUNG-02 bundle record (M1) written from its component gates; G-RUNG-06's validity and utility records rerun on BD-116's \`fchem-rung-network\` Rank-slot provider (BD-117; beads R1).`
- **`br`:**
  - `fc-bd-117-r78`: Done-when section and acceptance item 1.
    - Line 141:
      - Current: `BD-129 reruns with \`fchem-rung-network\` (BD-116), alongside`
      - Replacement: `the live \`fchem-rung-network\` (BD-116) rerun is recorded by BD-136, alongside`
  - `fc-bd-136-cez7`: Done-when section and acceptance item 1. Add a `### Gate arms` row for the G-RUNG-06 live rerun.

### M4 (R1P-085): §17.1 narrows the ensemble-admissibility rule

Severity note. This is textually a narrowing of an epistemic rule. It is Medium, not High, because no admitted-result
producer exists outside `fchem-rung-md` today: the W7 probe is off-graph (ADR-016.8), and BD-188 extends that probe.
The lead may raise it to High under the no-loosening rule.

- **Plan, §17.1 (L3640):**
  - Current: `In production \`fchem-rung-md\` (M3), an NVT or NPT result is admissible only from a sampler that passed G-VV-CG2-61 and G-VV-CG3-60 at its convention vector (the M1 W7 pilot density, BD-120, is licensed on BD-402's G-VV-CG2-61 pilot arms alone, §17.3; beads R1); otherwise \`FCHEM-RUNG-ENSEMBLE-UNVERIFIED\``
  - Replacement: `An NVT or NPT result is admissible only from a sampler that passed G-VV-CG2-61 and G-VV-CG3-60 at its convention vector; otherwise \`FCHEM-RUNG-ENSEMBLE-UNVERIFIED\`. The M1 W7 pilot density (BD-120) is a G-RUNG-07 gate receipt, never an admitted result, and its samplers need BD-402's G-VV-CG2-61 pilot arms (§17.3; beads R1)`
- **`br`, `fc-bd-402-oqq`, line 36:**
  - Current: `M3 (§17.1, §48.6; M1 W7 pilot density in BD-120 is licensed on BD-402's G-VV-CG2-61 pilot arms alone; beads R1).`
  - Replacement: `M3 (§17.1, §48.6; the M1 W7 pilot density in BD-120 is a G-RUNG-07 gate receipt, never an admitted result, and its samplers need these G-VV-CG2-61 pilot arms; beads R1).`

### M5 (R1P-087): BD-451's "BD-129 reruns" pointer

- **Plan, §56.4 BD-451 (L13905):**
  - Current: `(BD-129 reruns on the live network stage; beads R1)`
  - Replacement: `(the live-network run is recorded with G-CLM-71's M1 arm at BD-142; beads R1)`
- **Plan, §56.4 BD-142:** with M1 applied, append after `(§29.4; beads R1)` the text `, rerun on BD-129's live
  \`J0-network\` network stage`. That gives one clause covering both.
- **`br`, `fc-bd-451-gpa`:** Done-when section and acceptance item 1.
  - Line 106:
    - Current: `BD-129 reruns on the live network stage.`
    - Replacement: `the live-network run is recorded with G-CLM-71's M1 arm at BD-142 (BD-129 is not a descendant).`
- **`br`, `fc-bd-142-vjyv`:** the matching Done-when change.

### M6 (R1P-088): BD-452's "rerun inside `J0-touch` by BD-130" pointer

- **Plan, §56.4 BD-452 (L13906):**
  - Current: `(rerun inside \`J0-touch\` by BD-130; beads R1)`
  - Replacement: `(the \`J0-touch\` composition is recorded with G-CLM-73 at BD-142; beads R1)`
- BD-142 already records "G-CLM-73 (BD-452, through BD-453 and BD-454)"; no BD-142 change is needed.
- **Alternative.** The edge BD-130 → BD-452: WP-32 already draws on WP-05, and BD-452 sits above BD-130. The edge
  count becomes +1, and chains must be rechecked.
- **`br`, `fc-bd-452-bqw`:** Done-when section and acceptance item 1.
  - Line 100:
    - Current: `rerun inside \`J0-touch\` by BD-130.`
    - Replacement: `the \`J0-touch\` composition is recorded with G-CLM-73 at BD-142 (BD-130 is not a descendant).`
- **Register.** R1P-088's "Accept with correction" note is wrong. Neither BD-067 nor BD-130 descends from BD-452.

### M7 (R1P-100): BD-125's "executed … by BD-088 and BD-130" pointer

- **Plan, §56.4 BD-125 (L13923):**
  - Current: `(executed under G-VV-CG2-02 by BD-088 and BD-130; beads R1)`
  - Replacement: `(executed under G-VV-CG2-02 on these sealed fixtures when BD-136 records the M1 gates at HEAD; beads R1)`
- BD-136 descends from BD-125 and BD-088, and its Done-when already records CG2-01/02 with both arms at HEAD.
- **`br`, `fc-bd-125-6fz`:** Done-when section (line 132) and acceptance item 1.
  - Line 32:
    - Current: `(executed under G-VV-CG2-02 by BD-088 and BD-130; beads R1).`
    - Replacement: `(executed under G-VV-CG2-02 on these sealed fixtures when BD-136 records the M1 gates at HEAD; beads R1).`

### M8 (R1P-104): BD-128's e2e names a non-ancestor journey stage

- **Plan, §56.4 BD-128 (L13927):**
  - Current: `e2e: \`J-B-03\`/DMA fixture Prony recovery and \`J0-touch\`/GF-02a synthetic DSC extraction with \`FitReceipt\` logged in JSON-lines (beads R1)`
  - Replacement: `e2e: G-DATA-12 Prony fixture recovery (classes i–iv) and \`J0-touch\`/GF-02a synthetic DSC extraction, each \`FitReceipt\` logged in JSON-lines (beads R1)`
- Why: `J0-touch` (BD-067) is an ancestor through BD-088; J-B-03 (BD-132) is not.
- **`br`, `fc-bd-128-22d`:** Done-when section (line 126) and acceptance item 1.
  - Line 92:
    - Current: `- Stage: \`J-B-03\`/DMA fixture Prony recovery and \`J0-touch\`/GF-02a synthetic DSC extraction with \`FitReceipt\` logged in JSON-lines (beads R1);`
    - Replacement: `- Stage: G-DATA-12 Prony fixture recovery (classes i–iv) and \`J0-touch\`/GF-02a synthetic DSC extraction, each \`FitReceipt\` logged in JSON-lines (beads R1; J-B-03's DMA stage is BD-132's, not an ancestor);`

### L1 (R1P-055): stale chain lengths and unclassified beads-R1 edges in §54.16

- **Plan, §54.16 (L13300–13301):**
  - Current: `the longest chains are 7, 27, 41 and\n51 vertices (§56.1)`
  - Replacement: `the longest chains are 7, 27, 42 and\n52 vertices (§56.1; beads R1)`
- **Plan, §54.16 item 2 (L13328)**, after `BD-607 → BD-675 is \`science\`: the intent restore extension runs BD-675's restore
  command (R7 review).`, insert:
  `The ten beads R1 edges (BD-091 → BD-087, BD-131 → BD-100, BD-136 → BD-134, BD-300 → BD-452, BD-300 → BD-557, BD-401 → BD-182, BD-555 → BD-039, BD-557 → BD-453, BD-559 → BD-555, BD-600 → BD-018) are \`science\`: each consumes its predecessor's kernel, passport, gate record, type, matcher, parse, identity or schema (beads R1).`
- **`br`:** none.

### L2 (R1P-056): "current 0 at M0/BD-092"

- **Plan, BD-025 Done-when (L13728):**
  - Current: `current 0 at M0/BD-092, raised to the v1 opcode count by BD-093; beads R1`
  - Replacement: `current 0 at M0 and at BD-092's M1 row, raised to the v1 opcode count by BD-093; beads R1`
- **`br`:**
  - `fc-bd-025-m34`: the Done-when section (line 79) and acceptance item 1. Lines 18 and 32: `0 at M0/BD-092` →
    `0 at M0 and at BD-092's M1 row`.
  - `fc-bd-092-qzy`: lines 31 and 76, the same substitution.

### L3 (R1P-057): a missing `capabilities` Explicit mapped to the session-capability code

- **Plan, §29.3 (L6294):**
  - Current: `(\`FCHEM-GYM-EXPLICIT-MISSING\` for units, seeds, budgets or versions; \`FCHEM-GYM-CAPABILITY\` for capabilities; beads R1)`
  - Replacement: `(\`FCHEM-GYM-EXPLICIT-MISSING\`, naming the missing Explicit, for units, seeds, budgets, versions or capabilities; \`FCHEM-GYM-CAPABILITY\` stays §29.5's session-capability refusal; beads R1)`
- **Plan, §29.6 GYM row (L6401):**
  - Current: `` `fchem-ir` (-EXPLICIT-MISSING, -OPCODE-UNKNOWN, -CAPABILITY) ``
  - Replacement: `` `fchem-ir` (-EXPLICIT-MISSING, -OPCODE-UNKNOWN) ``
- **App. K (L17170):**
  - Current: `` Study IR op missing `units`, `seeds`, `budgets` or `versions` ``
  - Replacement: `` Study IR op missing `units`, `seeds`, `budgets`, `versions` or `capabilities` ``
- **Plan, §56.4 BD-093 (L13853):**
  - Current: `an op missing units, seeds, budgets or versions refuses \`FCHEM-GYM-EXPLICIT-MISSING\` and missing capabilities refuses \`FCHEM-GYM-CAPABILITY\``
  - Replacement: `an op missing any of the Five Explicits (units, seeds, budgets, versions, capabilities) refuses \`FCHEM-GYM-EXPLICIT-MISSING\` naming the missing one`
- **`br`, `fc-bd-093-jlb`:** the Done-when section (line 165) and acceptance item 1. Line 104: `` `FCHEM-GYM-EXPLICIT-MISSING`
  / `FCHEM-GYM-CAPABILITY` `` → `` `FCHEM-GYM-EXPLICIT-MISSING` (naming the missing Explicit) ``.
- If the lead prefers to keep Gemini's mapping, change App. K L16960 to "Verb called, or Study IR op admitted, without
  the capability it needs". That keeps the code's meaning honest.

### L4 (R1P-058): BD-093's lowering refusal names no code

- **Plan, §56.4 BD-093 (L13853):**
  - Current: `is admitted by schema and refused at lowering with its owner's typed refusal)`
  - Replacement: `is admitted by schema and refused at lowering with its owner's typed refusal, e.g. \`FCHEM-PROT-NO-PHYSICS\` [101] for \`exposure.apply\` before BD-152's \`isothermal_hold\` kernel)`
- **`br`, `fc-bd-093-jlb`:** the Done-when section and acceptance item 1. Line 72 already gives the example; add the
  code after `isothermal_hold`, BD-152.

### L5 (R1P-063): BD-096's receipt-field list is not closed

- **Plan, §56.4 BD-096 (L13860):**
  - Current: `` `crates_linked` and the harness's own `crates_exercised` entry may differ; beads R1) ``
  - Replacement: `` `crates_linked` and the harness's own `crates_exercised` entry may differ, and no other field may; beads R1) ``
- **`br`, `fc-bd-096-hef`:** the Done-when section (line 130) and acceptance item 1. Line 76: append `; no other field
  (including \`contexts\`, \`invalidations\` and \`passport\`, §37.2) may differ`.

### L6 (R1P-069): G-GYM-03 residue in §28.3

- **Plan, §28.3 (L6125):**
  - Current: `**G-GYM-03:** every refusal fires on its planted input,`
  - Replacement: `**G-GYM-03:** every refusal whose owning crate exists in the phase fires on its planted input (later crates' codes listed deferred with owner and phase, never PASS; §50.2; beads R1),`
  - Rewrap the paragraph.
- **`br`:** none.

### L7 (R1P-072): BD-106's plan cell dropped the fail-closed tail

- **Plan, §56.4 BD-106 (L13877):**
  - Current: `adds a \`ValidityDomain\` axis; report recorded`
  - Replacement: `adds a \`ValidityDomain\` axis; report recorded; a red team needing more than that envelope is recorded as a \`study.estimate\` feasibility report, never run (beads R1)`
- **`br`, `fc-bd-106-st4`:** the Done-when section (line 123) and acceptance item 1. The body already says it (lines
  52–53).

### L8 (R1P-074): BD-608's downstream reruns are not in the downstream Done-whens

Each of the four plan cells below gains a clause. The `br` change for each is its Done-when section and acceptance
item 1.

| Bead (plan line) | Current (end of its cell) | Replacement |
|---|---|---|
| BD-151 (`fc-bd-151-s309`, L14033) | `MCP/forgery refusals logged in JSON-lines (beads R1)` | `MCP/forgery refusals logged in JSON-lines, with BD-608's unauthorised \`ingest:admin\`-class request denied \`FCHEM-SUB-PRINCIPAL-DENIED\` on the live verb (beads R1)` |
| BD-156 (`fc-bd-156-ygmj`, L14041) | `` on a `J0-touch` fixture logged in JSON-lines (beads R1) `` | `` on a `J0-touch` fixture logged in JSON-lines; live confirmation records carry `custody: cooperative` (BD-608; §47.7; beads R1) `` |
| BD-160 (`fc-bd-160-hvtp`, L14049) | `simulation receipt under RULE 1.1` | `` simulation receipt under RULE 1.1; live confirmation records carry `custody: cooperative` (BD-608; §47.7; beads R1) `` |
| BD-168 (`fc-bd-168-ypcv`, L14060) | `admin-verb refusal logged in JSON-lines (beads R1)` | `admin-verb refusal logged in JSON-lines, including BD-608's \`FCHEM-SUB-PRINCIPAL-DENIED\` arm over live \`fchem-mcp\` (beads R1)` |

- **`br`, `fc-bd-156-ygmj`.** Its body never mentions custody. Under `### Gate arms`, add "`custody: cooperative` on
  live confirmation records (BD-608's fixture arm re-run live; §47.7)".

### L9 (R1P-084): BD-118's honest arm cannot run at BD-118

- **Plan:** no change needed. G-RUNG-10 stays fail-closed.
- **`br`, `fc-bd-118-bam`, line 72:**
  - Current: `explicit \`Withheld(missing_receipts)\` when incomplete.`
  - Replacement: `explicit \`Withheld(missing_receipts)\` when incomplete. BD-110 (G-WK-06 replay) is not an ancestor, so this bead closes on \`Withheld(missing_receipts)\` and PD-544; publication with all four receipts is first possible at BD-142, which descends from BD-110 and BD-118 (beads R1).`

### L10 (R1P-089): BD-121 body line 65 is garbled and lost its `[U]`

- **`br`, `fc-bd-121-j4i`, line 65:**
  - Current: `Diff tolerance / record format default: Default:`
  - Replacement: `No OPEN item fixes the diff tolerance or the record format [U]; default:`
  - Line 66, "exact equality after unit normalisation through fs-qty, …", is kept.
- **Plan:** none.

### L11 (R1P-090): BD-554 cites BD-452 as adopting its covariance

- **Plan, §56.4 BD-554 (L13913):**
  - Current: `(adopted into \`fchem-claim::budget\`'s source graph by BD-452/BD-142; beads R1)`
  - Replacement: `(adopted into \`fchem-claim::budget\`'s source graph at BD-142, the first bead downstream of both BD-452 and BD-554; beads R1)`
- **`br`, `fc-bd-554-afx`:** the Done-when section (line 152) and acceptance item 1. Line 72: the same substitution.

### L12 (R1P-093): §54.0 rule 7 keeps an unqualified "(the §29.7 graph)"

- **Plan, §54.0 rule 7 (L12865):**
  - Current: `It propagates only along evidence dependencies (the §29.7 graph), never by phase adjacency.`
  - Replacement: `It propagates only along evidence dependencies (the §29.7 graph; at M1, \`plan/spec/\`'s \`science\` edges and dataset→record links, never \`policy\` or \`resource\` edges, §56.4 BD-610; beads R1), never by phase adjacency.`
- **`br`:** none.

### L13 (R1P-096): G-ID-04's lint arm names two codes joined by a slash

- **Plan, §56.4 BD-126 (L13919):**
  - Current: `(\`FCHEM-DATA-AXES-MISSING\` / \`FCHEM-CLM-UNSTATED-UNCERTAINTY\`; typed \`MeasurementModel\` and scope arms are BD-453's; beads R1)`
  - Replacement: `(\`FCHEM-DATA-AXES-MISSING\` at \`fchem-packs lint\`; an ER-V use of such a card refuses \`FCHEM-CLM-UNSTATED-UNCERTAINTY\` under A6; typed \`MeasurementModel\` and scope arms are BD-453's; beads R1)`
- **Plan, §8.7 G-ID-04 (L1711) and §50.1 G-ID-04 (L12151).** This string is row-scoped: it also occurs in BD-453's cell (L13920), which stays as it is.
  - Current: `an incomplete budget is refused for ER-V`
  - Replacement: `an incomplete budget is refused for ER-V (\`FCHEM-DATA-AXES-MISSING\` at lint, \`FCHEM-CLM-UNSTATED-UNCERTAINTY\` at use; beads R1)`
- **`br`, `fc-bd-126-7ww`:** the Done-when section (line 123) and acceptance item 1. Lines 59, 61, 79 and 100: `` (`FCHEM-DATA-AXES-MISSING` /
  `FCHEM-CLM-UNSTATED-UNCERTAINTY`) `` → `` (`FCHEM-DATA-AXES-MISSING` at lint; `FCHEM-CLM-UNSTATED-UNCERTAINTY` at
  ER-V use) ``.

### L14 (R1P-097): BD-453's e2e example has no plan source

- **Plan, §56.4 BD-453 (L13920):**
  - Current: `(e.g. GF-02a or MVC-0 n-octadecane under \`data/journeys/j-a-01-touch/\`)`
  - Replacement: `(e.g. the GF-02a synthetic PCM card under \`data/journeys/j-a-01-touch/\`, §38.6 stage 2)`
- **`br`, `fc-bd-453-piz`:** the Done-when section (line 141) and acceptance item 1. Line 109: `(e.g. GF-02a or MVC-0
  n-octadecane under` → `(e.g. the GF-02a synthetic PCM card under`.

### L15 (R1P-102): BD-127's e2e reads as a round trip into every destination

- **Plan, §56.4 BD-127 (L13925):**
  - Current: `e2e: emit and round-trip \`J0-touch\`'s PCM/matrix cards across all five \`Destination\` variants, JSON-lines log (beads R1)`
  - Replacement: `e2e: emit \`J0-touch\`'s PCM/matrix cards once and place them under all five \`Destination\` variants, logging per-file BLAKE3 and each role-based refusal (\`FCHEM-DATA-ROLE-DESTINATION\`) in JSON-lines (beads R1)`
- **`br`, `fc-bd-127-p62`:** the Done-when section (line 127) and acceptance item 1. Line 96: the same substitution.

### L16 (R1P-103): BD-556 cites BD-100 as able to check its view

- **Plan, §56.4 BD-556 (L13926):**
  - Current: `(passport rendering checked under G-GYM-15 at BD-100/BD-142; G-DATA-92; beads R1)`
  - Replacement: `(passport rendering checked under G-GYM-15 at BD-142; G-DATA-92; beads R1)`
- **`br`, `fc-bd-556-dha`:** the Done-when section (line 103) and acceptance item 1. Line 77: `at BD-100/BD-142` →
  `at BD-142`.

### L17 (style): appended text left long lines unwrapped

Several Phase B hunks appended prose to wrapped paragraphs without rewrapping. Examples:
- the §7.6 code comment (L1471);
- §12.5 (L2740);
- L9910;
- §28.3 (L6125) after L6.

Table rows are exempt. Rewrap the prose lines to the 118-column rule when the lead next touches each paragraph.

## Meaning changes flagged (none needs a new OPEN item)

- **R1P-057:** `capabilities` refusal code. L3 gives a fix.
- **R1P-064:** "unequal source state" is defined as the fail-closed union.
- **R1P-066:** M1 discrimination from closed-form operators.
- **R1P-069:** M1 scope of G-GYM-03. L6 gives a fix.
- **R1P-070:** GF-82 certifies via box monotonicity before BD-554.
- **R1P-072:** the one-lineage envelope. L7 gives a fix.
- **R1P-085:** the §17.1 scope. M4 gives a fix.
- **R1P-092:** the G-DATA-03 draw rule.
- **R1P-095:** the definition of a matched formulation-level item.

Each fails closed or tightens, except R1P-085, which is handled as M4.

PASS R1P VERIFY cc_v2 DONE

## Re-check after the fix pass

- **What was checked.**
  - The fix pass is `3edf48a` (agy_f1); its log is `R1_PROPOSALS_FIX_agy_f1.md`. The plan diff is
    `git diff 0a13bad 3edf48a`: 64 hunks.
  - The baseline for `br` is `.beads/issues.jsonl` at `0a13bad`, byte-identical to `e995d35`'s. The working tree equals
    `3edf48a` for the plan and the JSONL.
  - Bead ids are resolved through `docs/delivery/bead_map.tsv`.
- **Read-only.** Nothing in the plan or `br` was edited, and no file was deleted. Earlier sections of this file are
  unchanged.
- The lead raised M4 (R1P-085) to High in the fix brief, so it is checked as a High below.

### Verdict

**No High remains.** All 26 findings are fixed in the plan, and 25 of them also in `br`:
- H1;
- M1 … M8, with M4 raised to High;
- L1 … L17.

Each fix is my replacement verbatim or an equally correct variant. Nothing was loosened, and the one new edge is
correct.

The fix pass left three new defects, all in bead bodies outside the lines my findings named:
- **N1, Medium:** BD-093's unit test still assigns `FCHEM-GYM-CAPABILITY` to a missing `capabilities` Explicit. That
  contradicts its new Done-when.
- **N2, Low:** BD-093 still says "M0/BD-092".
- **N3, Low:** BD-160 has no test for its new custody clause.

### Checks (all read-only, rerun at `3edf48a`)

| Check | Result |
|---|---|
| `check_beads_dag.py` | `ALL OK`; §55.1 draws-on mismatches none; largest WP SCC 35 (unchanged) |
| `check_plan_ids.py` | `beads=258 edges=685 unknown_deps=[]`, `cycles=0`, `topo_order_violations=0`, `sinks_not_named_elsewhere=0`; only the known `UNDEF` provenance hits |
| `import_beads.py verify` / `lint` | `VERIFY OK` (258 beads, 685 edges); lint 258 pass, 0 problems; no tracked file changed afterwards |
| `br dep cycles --json`; `br sync --status` | `count 0`; `In sync` |
| Strict Done-when match, all 258 beads (python3, exact strings) | body section equals the plan cell: 258/258. Acceptance item 1 equals the cell: 258/258. Items 2…n equal `0a13bad`'s: 258/258. 41 cells changed; 65 bodies changed |
| Edges (python3) | 674 at `0c76fa8` → 685; none removed. The 11 added edges equal, as a set, the §54.16 item 2 list (L13363): the ten beads-R1 edges plus BD-108 → BD-103. The only Depends-on change in the fix pass is BD-108 gaining BD-103 |
| Chains (python3) | BD-016 = 7, BD-075 = 27, BD-141 = 41, BD-300 = 41, BD-142 = 42, BD-180 = 52; BD-108 stays at 38 (BD-103 at 36). They match §54.16 L13334 and §56.1 |
| Code counts | The FCHEM rows in the plan's tables hold 281 unique codes = 243 canonical + 6 named aliases + 32 numeric, as §29.6 L6407 states; App. K L16928 says 243 canonical |
| Residue sweep, plan | 0 hits for each of the following: `licensed on`, `wired when`, `BD-129 reruns`, `by BD-088 and BD-130`, `n-octadecane under`, `round-trip \`J0-touch\``, `BD-100/BD-142`, `BD-452/BD-142`, `M0/BD-092`, `through \`PROT-DSC-01\``, `inside \`J0-touch\` by BD-130`, `every refusal fires on`, `` `FCHEM-GYM-CAPABILITY` for capabilities ``, and the slash pair in BD-126. `684` survives only in unrelated numbers (L3973, L11419, L14992). `41 and 50` (L13627) is history |
| Residue sweep, `br` | Two hits for a replaced string, both reported below: `M0/BD-092` in BD-093 (N2), and `` `J-B-03`/DMA `` in BD-165. The BD-165 hit is not a defect: BD-132 is an ancestor of BD-165 (python3) |
| Long prose lines | Lines over 122 characters outside tables: 68 at `0c76fa8`, 93 before the fix, 67 after it. 8 tagged lines of 119–122 characters remain, within AGENTS.md's "about 118" |

### Findings re-checked

| Finding | Status | Evidence |
|---|---|---|
| H1 (R1P-053, BD-089) | Fixed, exact | Plan L13890: "run through `PROT-DSC-02`'s melt-segment extraction". `fc-bd-089-ysp`: Done-when, acceptance item 1 and lines 29, 96, 119, 120 all name `PROT-DSC-02`; line 39's card list keeps `PROT-DSC-01/02`, which is correct. The register's R1P-053 text is unchanged under the brief's rule; the fix log records that it reads as `PROT-DSC-02` |
| M1 (R1P-068) | Fixed, exact | BD-142 (L13998) now carries "with BD-100's passport printing BD-451's populated `PredictiveGuarantee` scope and covered selection policies (§29.4 …)". `fc-bd-142-vjyv` lines 116–117 and `fc-bd-100-hqw` line 80 point to it. BD-142 descends from BD-100 (via BD-129) and from BD-451 |
| M2 (R1P-073) | Fixed, Option A | BD-108 (L13925): Depends on "BD-107, BD-100, BD-103"; "`task.audit` over BD-103's hostile set"; "`eval.verdict/scorecard/census/detect` (`eval.detect` over BD-101's detectors …)". WP-29 Draws on gains WP-22 (L13495). §56.1 says 685 (L13584). The edge is in `br` (verify equal). `fc-bd-108-lhk` lines 22, 41 and 153; its "Not ancestors" list no longer names BD-101 or BD-103. No cycle, chains unchanged, SCC 35 unchanged |
| M3 (R1P-081) | Fixed, exact | BD-117 (L13941): "rerun on BD-116's `fchem-rung-network` Rank-slot provider when BD-136 records the M1 gates". BD-136 (L13989) carries the G-RUNG-06 rerun, beside cc_v1's BD-450 rerun. `fc-bd-117-r78` line 141; `fc-bd-136-cez7` lines 133, 134 and 149. BD-136 descends from BD-116, BD-117 and BD-450 (python3) |
| M4 (R1P-085), raised to High | Fixed, exact | §17.1 L3646: "An NVT or NPT result is admissible only from a sampler that passed G-VV-CG2-61 and G-VV-CG3-60 at its convention vector; otherwise `FCHEM-RUNG-ENSEMBLE-UNVERIFIED`. The M1 W7 pilot density (BD-120) is a G-RUNG-07 gate receipt, never an admitted result …". The rule is universal again. `fc-bd-402-oqq` line 36 is aligned |
| M5 (R1P-087) | Fixed, exact | BD-451 (L13946): "the live-network run is recorded with G-CLM-71's M1 arm at BD-142". BD-142 adds "rerun on BD-129's live `J0-network` network stage". `fc-bd-451-gpa` line 106. BD-129 is a direct dependency of BD-142 |
| M6 (R1P-088) | Fixed, exact | BD-452 (L13947): "the `J0-touch` composition is recorded with G-CLM-73 at BD-142"; BD-142 already records G-CLM-73. `fc-bd-452-bqw` line 100 |
| M7 (R1P-100) | Fixed, exact, with an extra correct body fix | BD-125 (L13964): "executed under G-VV-CG2-02 on these sealed fixtures when BD-136 records the M1 gates at HEAD". `fc-bd-125-6fz` lines 32 and 132, and its gate-arms row (line 110) is redirected too. PD-154 and PD-222 in that row are CG2-02's (§48.5 L11546). Line 37's out-of-scope note ("BD-088 runs the GF-11 fixture 'also under G-VV-CG2-02'") is accurate and stays |
| M8 (R1P-104) | Fixed, exact | BD-128 (L13968): "e2e: G-DATA-12 Prony fixture recovery (classes i–iv) and `J0-touch`/GF-02a synthetic DSC extraction, each `FitReceipt` logged in JSON-lines". `fc-bd-128-22d` line 92 |
| L1 (R1P-055) | Fixed, extended correctly | §54.16 L13334 says "42 and 52". Item 2 (L13363) classifies the ten edges plus BD-108 → BD-103 as `science`; the list equals the added-edge set (python3) |
| L2 (R1P-056) | Fixed in the plan and the named lines; body residue **N2** | BD-025 (L13769), `fc-bd-025-m34` lines 18, 32 and 79, and `fc-bd-092-qzy` lines 31 and 76 carry "0 at M0 and at BD-092's M1 row". `fc-bd-093-jlb` line 45 still says "M0/BD-092"; my L2 did not name that line |
| L3 (R1P-057) | Fixed in the plan; body residue **N1** | §29.3 L6307, §29.6 GYM row (`fchem-ir` owns -EXPLICIT-MISSING and -OPCODE-UNKNOWN; -CAPABILITY dropped there), App. K L17210 (all five Explicits) and BD-093 (L13894). App. K L17000 keeps `FCHEM-GYM-CAPABILITY` as the §29.5 session code. `fc-bd-093-jlb` lines 83, 104 and 150 are synced; lines 110–112 and 149 are not (N1) |
| L4 (R1P-058) | Fixed, exact | BD-093 names `FCHEM-PROT-NO-PHYSICS` [101] for `exposure.apply` before BD-152's kernel. `fc-bd-093-jlb` lines 70 and 72. The code means "No admitted `ExecutionBinding` or provider for this specimen" (App. K) and fits |
| L5 (R1P-063) | Fixed, exact | BD-096 (L13901): "may differ, and no other field may". `fc-bd-096-hef` line 76 lists `contexts`, `invalidations` and `passport` |
| L6 (R1P-069) | Fixed, exact | §28.3 L6136: "every refusal whose owning crate exists in the phase fires on its planted input (later crates' codes listed deferred …)", rewrapped |
| L7 (R1P-072) | Fixed, exact | BD-106 (L13918) ends "a red team needing more than that envelope is recorded as a `study.estimate` feasibility report, never run". Body lines 52–53 agree |
| L8 (R1P-074) | Fixed in the plan and the named `br` lines; body gap **N3** | All four cells carry the clauses: BD-151 L14074, BD-156 L14082, BD-160 L14090, BD-168 L14101. `fc-bd-151-s309` lines 53 and 76, `fc-bd-156-ygmj` row 79 and `fc-bd-168-ypcv` line 68 are elaborated. `fc-bd-160-hvtp`'s Tests and Evidence sections have no custody arm (N3) |
| L9 (R1P-084) | Fixed, exact | `fc-bd-118-bam` line 72: BD-110 is not an ancestor, so the bead closes on `Withheld(missing_receipts)` and PD-544; publication is first possible at BD-142. BD-142 descends from BD-110 and BD-118 (python3) |
| L10 (R1P-089) | Fixed, exact | `fc-bd-121-j4i` line 65: "No OPEN item fixes the diff tolerance or the record format [U]; default:". Line 66 keeps the default |
| L11 (R1P-090) | Fixed, exact | BD-554 (L13954) and `fc-bd-554-afx` lines 72 and 152: "at BD-142, the first bead downstream of both BD-452 and BD-554"; the first such bead is BD-142 (python3) |
| L12 (R1P-093) | Fixed, exact | §54.0 rule 7 (L12897) now qualifies "(the §29.7 graph; at M1, `plan/spec/`'s `science` edges and dataset→record links, never `policy` or `resource` edges, §56.4 BD-610 …)" |
| L13 (R1P-096) | Fixed, exact | BD-126 (L13960): "`FCHEM-DATA-AXES-MISSING` at `fchem-packs lint`; an ER-V use of such a card refuses `FCHEM-CLM-UNSTATED-UNCERTAINTY` under A6". The §8.7 (L1712) and §50.1 (L12183) G-ID-04 rows name both codes. BD-453's identical clause is left alone, as asked. `fc-bd-126-7ww` lines 59, 61, 79 and 100 |
| L14 (R1P-097) | Fixed, exact | BD-453 (L13961): "(e.g. the GF-02a synthetic PCM card under `data/journeys/j-a-01-touch/`, §38.6 stage 2)". `fc-bd-453-piz` line 109 |
| L15 (R1P-102) | Fixed, exact | BD-127 (L13966): "emit `J0-touch`'s PCM/matrix cards once and place them under all five `Destination` variants, logging per-file BLAKE3 and each role-based refusal (`FCHEM-DATA-ROLE-DESTINATION`)". `fc-bd-127-p62` line 96 |
| L16 (R1P-103) | Fixed, exact | BD-556 (L13967): "checked under G-GYM-15 at BD-142". `fc-bd-556-dha` line 77 |
| L17 (style) | Fixed | The lines I cited are rewrapped (§7.6 comment L1470–1472, §12.5, L9910's paragraph, §28.3); the counts are in the Checks table. No word changes in the rewrap-only hunks (word diff empty) |

**Other fix-pass hunks touching this range.** None introduces a defect:
- §44.2's M1 journey list adds WEDGE-1A. Its earliest run is M1 (§37.4, BD-133).
- BD-136's BD-450 rerun clause (cc_v1 H2): BD-450 is an ancestor of BD-136.
- BD-142's G-ID-90 (b) and G-ID-70 clauses (cc_v1 M1, cc_v3 M1): BD-552, BD-555 and BD-454 are ancestors of BD-142.
- The §29.6 ID-row and App. K `-UNKNOWN-ELEMENT` edits (cc_v1 L9) leave the GYM row's own edit consistent.

### Defects found in the re-check

#### N1 (Medium; residue of L3): BD-093's unit test and failure table contradict its Done-when

The fix pass applied L3 as written. L3 named only line 104 of the body. Lines 110–112 still assign the old code to the
`capabilities` fixture, so an implementer following the body would assert the wrong refusal, against acceptance
item 1. Row 149 is ambiguous next to row 150.

- **Plan:** none.
- **`br`, `fc-bd-093-jlb`, lines 110–112:**
  - Current:
    ```
    - Missing Explicits: five fixtures, each dropping one of units, seeds, budgets, versions, capabilities from one op;
      each refuses before execution (capabilities with `FCHEM-GYM-CAPABILITY`; the others with their registered code once
      it exists).
    ```
  - Replacement:
    ```
    - Missing Explicits: five fixtures, each dropping one of units, seeds, budgets, versions, capabilities from one op;
      each refuses before execution with `FCHEM-GYM-EXPLICIT-MISSING` naming the dropped Explicit (§29.3; §29.6 GYM
      row; beads R1, Phase C).
    ```
- **`br`, `fc-bd-093-jlb`, line 149:**
  - Current: `` | Missing capability | `FCHEM-GYM-CAPABILITY` | ``
  - Replacement: `` | Session lacks the capability an op needs (§29.5) | `FCHEM-GYM-CAPABILITY` | ``
- Append one notes line.

#### N2 (Low; residue of L2): BD-093 still says "M0/BD-092"

- **Plan:** none.
- **`br`, `fc-bd-093-jlb`, line 45:**
  - Current: `(ceiling 8, \`current\` 0 at M0/BD-092, raised to the v1 opcode count here per BD-025; beads R1)`
  - Replacement: `(ceiling 8, \`current\` 0 at M0 and at BD-092's M1 row, raised to the v1 opcode count here per BD-025; beads R1, Phase C)`

#### N3 (Low; gap left by L8): BD-160's new custody clause has no test or evidence line

Acceptance item 1 carries the clause, but the body's Tests and Evidence sections do not.

- **Plan:** none.
- **`br`, `fc-bd-160-hvtp`.** Insert after line 109, the bullet beginning `  - *Receipt-only & deterministic-grid checks:*`:
  ```
    - *Custody label (§47.7; BD-608; beads R1, Phase C):* a live confirmation record lacking `custody: cooperative`
      under OPEN-OWN-100's default fails; live confirmation records carry `custody: cooperative` (BD-608's fixture arm
      re-run live).
  ```
- **`br`, `fc-bd-160-hvtp`, Evidence (line 123).** After `deterministic-grid guard`, insert `, the custody label`.

PASS R1P RECHECK cc_v2 DONE
