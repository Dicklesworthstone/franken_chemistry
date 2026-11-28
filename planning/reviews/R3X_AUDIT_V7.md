# R3X second-pass audit — V7 (A01–A10, Part VI, executive judgment, preservation list, priority map)

Auditor V7. Read-only. Plan: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, byte-identical to `snapshots/PLAN_R3.md`
(checked with `cmp`), 14,476 lines; every line number below is a PLAN_R3 line. Review entries are cited by their R3X
ids. Integrator log: `R3X_I-A_INTEGRATION.md`. Known defects R4-cc_4-01…10 are not re-reported; where an entry is
affected they are cited.

New-ID block used (each grepped unused first): BET-180, BET-181; PD-260…PD-268. One new refusal code is proposed,
`FCHEM-GYM-SOURCING-UNRESOLVED`. No bead IDs are minted, because BD-180…BD-189 already exist. Every new gate obligation
is written as an arm of an existing gate (G-GYM-40 (r)/(p), G-GYM-43 (a)/(b), and others), so no G-ID is minted.

Repositories, inspected read-only with `git show <rev>:<path>`:
- franken_manim at `81001ba65b` (HEAD is now `95c7dde4eb`);
- franken_threed at `49387e1bee`.

Helper scripts are in `$TMPDIR/V7/` (`beads.py`, `chain.py`).

## 1. Verdict table

| Entry | Verdict | Where it landed (§ and IDs) | Acceptance test ID(s) | Findings |
|---|---|---|---|---|
| A01 coupled inference/decision graph | SUBOPTIMAL | §28A.1 A01; GOAL-42; BET-42; §26.6 cross-ref; §54.5/§54.6; §56.6 M3, M4 | G-GYM-43 (M4 only) | V7-07, V7-05 |
| A02 certified feasibility/impossibility | GAP | §28A.1 A02; NS-41; INV-GYM-41; GOAL-43; BET-43; §26.6 | G-GYM-41 (one-directional) | V7-08 |
| A03 process-to-microstructure and transfer | SUBOPTIMAL | §20A (SRP); §28A.1 A03; GOAL-40; BET-40; §54.4–§54.7 | G-RUNG-40 (+ transfer arm), G-RUNG-41 | V7-16, V7-14 |
| A04 synthesis-aware creation | RESIDUE | §28A.1 A04; GOAL-44; BET-44; OPEN-OWN-42 | G-ID-40 | V7-09 |
| A05 disagreement and partial identification | RESIDUE | §28A.1 A05; GOAL-45; BET-45; §26.6 G-GYM-62 | G-GYM-42 | V7-10, V7-06 |
| A06 qualified perception | SUBOPTIMAL | §28A.1 A06; NONGOAL-07 amended; INV-CLM-40; OPEN-OWN-41; BET-46 | G-CLM-40 | V7-15 |
| A07 visual workbench | WRONG | §28A.1 A07; GOAL-15, NONGOAL-09 amended; FD-34, FD-35; OPEN-SUB-40; ADR-042; INV-IO-40 | G-IO-40, PD-148 | V7-11, V7-17 |
| A08 decision economics and yield | SUBOPTIMAL | §28A.1 A08; INV-GYM-40; OPEN-OWN-43; BET-47; NONGOAL-09 | G-GYM-46, PD-147 | V7-18 |
| A09 transferable learning | FULLY REFLECTED | §28A.1 A09; GOAL-48; BET-48; `FCHEM-CLM-PROXY-TRANSFER` | G-GYM-44 | — |
| A10 discovery benchmark | GAP | §28A.1 A10; GOAL-49; G-GYM-45; custodian | G-GYM-45 (no failure condition) | V7-12 |
| Part VI.1 contracts first; worked trace | SUBOPTIMAL | §54.15; BD-300 (`trace-0`); PD-146 | BD-300 Done when | V7-03 |
| Part VI.2 first positive result = coupled decision | SUBOPTIMAL (High) | §1.3 s.6; §1.6; §54.15; BD-309; NS-40 | G-GYM-40 (M4 only); KILL-GYM-40; BET-49 | V7-02, V7-13 |
| Part VI.3 parallel de-risking | FULLY REFLECTED | §54.15 stage table; §54.16 resource edges; §54.0 rule 7; G-VV-101 | G-VV-101, G-PORT-102 | — (wholesale-freeze residue is R4-cc_4-03) |
| Part VI.4 three scorecards | RESIDUE (High) | §1.7; §54.15; §54.0 rule 6; BD-311; RISK-42; PD-149 | G-PORT-100, KILL-PORT-100 | V7-01 |
| Part VI.5 earned extension path | FULLY REFLECTED | §28A.3; §1.7; AR20 / G-GYM-102 | G-GYM-102 | — |
| Executive judgment | RESIDUE | §1.3 s.6; §1.2 | — | V7-04 |
| What should be preserved | RESIDUE | §28.3 diagnostic exception; the other items are intact (§3 below) | — | V7-06 |
| Highest-priority revision map | SUBOPTIMAL | §28A preamble; ADR-041; BD-310 | — | V7-05 |

**Counts:** 3 FULLY REFLECTED, 2 GAP, 5 RESIDUE, 1 WRONG, 7 SUBOPTIMAL (18 rows).

**Findings:** 2 High, 13 Medium, 3 Low.

### 1.1 The owner's ten ambitions, checked against the plan

| # | Ambition | Where it lives | Status |
|---|---|---|---|
| 1 | Coupled forward and inverse graph over the study and handoff machinery, not a competing ledger | §28A.1 A01 ("not a second ledger or claim system"); §12.3; §26.2 | Designed. The inverse-coverage test, the obligation test and the no-second-ledger test are missing, and the A01 graph is a capped lane rather than first-workstream work (V7-07, V7-05). "Measurement operators" is implicit in "observations" (§27.4 owns them). |
| 2 | Conditional feasibility and impossibility with binding limitation, witness and smallest restoring change | §28A.1 A02; NS-41 ("the bound that fails and by how much"); §26.6 `study.envelope` | Designed. G-GYM-41 tests only one direction and never tests the restoring change (V7-08). |
| 3 | Joint chemistry, process and architecture design; thin enriched layers made executable | §26.3 action rows; §31.1 `MaterialArchitecture`; §31.3 (GF-45); G-RUNG-42 | Designed. §26.5's J-A and J-B knob lists still omit the route and architecture actions (V7-14). |
| 4 | Synthesis-aware creation; a sourcing record can describe a route to a new material | §28A.1 A04; G-ID-40; OPEN-OWN-42 | Stated only in prose. No type carries it, and §26.3, §31.4 and §4.3 item 8 are unchanged (V7-09). |
| 5 | Physical aging, multiphase rheology, evolving surfaces | §20.4 (S11), §56.6 M3 rows (S10 G-DUR-60, S15 G-DUR-61) | Present (owned by other auditors' entries) |
| 6 | Stochastic capsule recharge | §16.8 (S12), G-RUNG-61 | Present (other auditor) |
| 7 | Adhesion and debonding lane | §16.9 (S14), G-RUNG-62 | Present (other auditor) |
| 8 | Sequential experiment design with real campaign state | §26.5 `CampaignState`, INV-GYM-81, G-GYM-81; §56.6 M3 sequential-design row | Present (EP-16) |
| 9 | Complete capsules with incremental requalification | §29.7 (ADR-119), `fchem explain --stale`, G-GYM-103 | Present (AR24). The graph includes policies; G-GYM-103 exercises a calibration change only. |
| 10 | Visual workbench (franken_manim, franken_threed); qualified perception via blinded randomized comparisons | §28A.1 A06, A07; FD-34, FD-35; G-IO-40; G-CLM-40 | Both lanes exist. The default franken_manim path is not viable at the pin (V7-11), and G-CLM-40 lacks its randomization, repeatability-design and prospective-transfer arms (V7-15). |

### 1.2 Further checks the owner asked for

**Scorecards.** The three scorecards exist (§1.7, §54.15, BD-311) and are kept separate, and RISK-42 and PD-149 bar
citing engineering gates as discovery.

- **Can a milestone pass on refusals alone?** A wedge exit can, in its freeze or fallback forms (§37.5). It is then
  recorded as a tooling exit, and G-PORT-100 and KILL-PORT-100 ensure that a refuse-everything build fails the value
  scorecard. A product exit cannot pass on refusals alone, and that is the correct design.
- **The defect.** Every source the value scorecard lists is scheduled at M3 or later, and the engineering scorecard
  absorbs "wedge rows" wholesale. Consequences:
  - G-WEDGE-02's held-out decision rows (1, 3 and 7) can never count as value.
  - KILL-PORT-100 therefore fires at month 12 whatever the results.
  - M2 and M3 are tooling exits by construction (V7-01, High).

**Revision order.** The review's order is definite errors → contracts → one joined positive path → experiment design
and acquisition → expand. §54.15's stage table matches it as dependency priorities (M0–M1, M1–M2, M2–M4, M3–M5,
M3–M6). Three deviations:
- **The worked trace comes after the gates.** BD-300 does not precede the gates that encode the contracts, although
  §54.15 says it does (V7-03).
- **The first joined positive path is decided only at M4.** Its decisive gate is G-GYM-40, recorded at the M4 exit,
  after active-learning lanes open at M3 (V7-02).
- **No lane order.** No priority order puts the decision lanes before the platform-expansion lanes when the
  three-lane cap binds (V7-05).

**Novelty.** §1.2 states the right claim: measurable improvement from complete integration, at equal data and
compute, over the same pieces used separately. Its falsifiers are named as BET-42 and BET-49.
- **BET-42 does test integration**, but only on J-B at M4 (G-GYM-43).
- **BET-49 does not test integration.** Its baseline is unspecified (BD-309), and it is not the A10 benchmark.
- **G-GYM-45 has no baseline and no failure condition.**

So the novelty claim has one narrow falsifier (V7-12, V7-02).

**Maturity.** Each lane was checked for an owner crate, a phase, an entry gate, an acceptance gate, a BET with a
falsifier, and §56.6 rows.

| Lane | Owner | Phase | Entry | Acceptance | BET | §56.6 rows |
|---|---|---|---|---|---|---|
| A01 | ✓ | ✓ | ✓ | thin (V7-07) | BET-42 ✓ | M3, M4 ✓ |
| A02 | ✓ | ✓ | ✓ | partial (V7-08) | BET-43 ✓ | M3 ✓ |
| A03 | ✓ | ✓ | ✓ | ✓ | BET-40 ✓ (transfer arm missing from "Tested at"; V7-16) | M3, M4 ✓ |
| A04 | ✓ | ✓ | ✓ | partial (V7-09) | BET-44 ✓ | M4 ✓ |
| A05 | ✓ | ✓ | ✓ | partial (V7-10) | BET-45 ✓ | M3, M4–M6 ✓ |
| A06 | ✓ | ✓ | ✓ | partial (V7-15) | BET-46 ✓ | M4–M6 ✓ |
| A07 | ✓ | ✓ | ✓ | ✓ (but V7-11) | **none** (V7-17) | M3, M4–M6 ✓ |
| A08 | ✓ | ✓ | ✓ | ✓ | BET-47 ✓ | M3 inputs only; no closing row for G-GYM-46 (V7-18) |
| A09 | ✓ | ✓ | ✓ | ✓ | BET-48 ✓ | M4–M6 ✓ |
| A10 | ✓ | ✓ | ✓ | no failure condition (V7-12) | **shares BET-49, whose falsifier is G-GYM-40** (V7-12) | M4, M4–M6 ✓ |

None of the ten is a vague roadmap mention. The integrator's statement that "every lane also has a GOAL, a BET with a
falsifier" is false for A07 and A10.

**Repositories (A07).** Inspected read-only.

franken_manim at `81001ba65b`:

| Claim checked | Result |
|---|---|
| Version 0.5.0 | Confirmed |
| 24 crates (`crates/fmn-*`) plus 2 spikes | Confirmed |
| README written in the 1.0 target tense ("note on tense", `README.md:25`) | Confirmed |
| `--reproducible` covers png, png_sequence and wav with a sidecar manifest | Confirmed |
| asupersync pinned by git rev `a5d23e8dd2c8…` (the plan's own FD-16 rev is a placeholder; 9c64d5d89 was only observed) | Confirmed |
| Bit-certified on three platforms | **Not established.** This is target-tense README text. At v0.5.0 "single-host identity holds … the cross-platform matrix has not been re-verified since the 2026-09-24 CI run" (`README.md:719-721`). |
| The standalone CLI renders a scene file that `fchem view export` writes | **False.** "Standalone `fmn` renders built-in scenes and compiled FMTL/1 bundles; your own scenes reach it through the Rust library (or the Python portal)" (`README.md:514`). FMTL/1 is written only by `fmn`'s exporter, which "PROVES reconstructibility … through the engine" (`docs/FMNT1_TIMELINE_BUNDLE.md`; `docs/NATIVE_SCENE_BUNDLES.md`: `fmn::export_bundle`). |

franken_threed at `49387e1bee`:

| Claim checked | Result |
|---|---|
| "Phase 0/1 work is in progress … no speedup has been measured" (`README.md:29`) | Confirmed |
| A Three.js-application specializer driven by a JS CLI (`node tools/ingest/cli.mjs`) | Confirmed |
| Pixel parity on 10 scenes, SwiftShader only (`README.md:40`) | Confirmed |
| asupersync `=0.5.0` (`crates/f3d-runtime/Cargo.toml:28`) | Confirmed |
| Later consumer only, at M4 or after | Correct |

R4_agy_1 (line 444) confirmed only manim's crate count and pin. It did not check what the CLI accepts.

**A coupled decision by M2/M3?** No complete recipe/process → achieved state → measured behaviour → independently
assessed decision path is scored before the M4 exit. The plan is not refusal-only through M3, but it is close to
"positive results that cannot be counted".

- **What M2 has (positive, measured-data claims):**
  - SRP state predictions, with G-RUNG-40 scored against measured state at month 12 if OPEN-DATA-40 finds data.
  - Separate state→behaviour decision rows: the held-out foam ranking, the J-B-04 screen, K1.
- **These two halves are never joined into a scored decision.** G-RUNG-42 (M3) compares predicted trade-offs, not
  independently measured behaviour.
- **G-GYM-40 is the only coupled gate.** It sits at month 24.
- **Under OPEN-OWN-06's fail-closed default (wet-lab spend zero, line 705), G-GYM-40 is probably unmeasurable.** Its
  pass terms ("a measured design improvement", "a measured reduction in the number or cost of assays") need new
  measurements.
- **The fix.** A retrospective arm at the M3 exit on sealed, held-out, rights-cleared measured candidates, against
  the same components used separately (V7-02), plus value-scorecard sources that count M2's measured decision rows
  (V7-01). Together they give one complete, independently assessed path at M3 without loosening any claim.

## 2. Findings

| ID | Sev | Entry | Plan line(s) | One-line problem |
|---|---|---|---|---|
| R3XA-V7-01 | **High** | Part VI.4; AR18 interface | 11017, 11019, BD-311 (11719) | Value scorecard has no source before M3, while the engineering scorecard swallows the wedge decision rows. M2 and M3 are tooling exits by construction, and KILL-PORT-100 fires at month 12 regardless. |
| R3XA-V7-02 | **High** | Part VI.2; novelty | 10101, 10271, 601, 539–541, 10994–10992, 11717, 857, 10789, 11753 | The only coupled-decision gate is at M4, with an unspecified baseline. Under the no-lab default it is unmeasurable. There is no M3 arm, contrary to "rather than waiting for every rung". |
| R3XA-V7-03 | Medium | Part VI.1 | 10978–10979 | "Before more gates encode the contracts" is false in the bead graph: BD-300 and BD-136 (47 M1 gates) are unordered, and BD-450 precedes BD-300. |
| R3XA-V7-04 | Medium | Executive judgment | 343, 189 (§0.4) | The central product promise and the joined chain are absent from §0.4 and from Part I's summary table. |
| R3XA-V7-05 | Medium | Priority map; A01 | 4967–4968, 12905, 10775, 11752, 11718, 10367 | A01 is in the review's first workstream but is a capped lane that can be `CAP-QUEUED`. Five lanes are scheduled at M3 against a cap of three, with no entry order. |
| R3XA-V7-06 | Medium | Preserve; A05 | 817–818, 14300 | NS-07 and App. K still state the broad "can neither be promoted nor spend lab budget", without §28.3's diagnostic exception. |
| R3XA-V7-07 | Medium | A01 | 10104, 594 | G-GYM-43 is one line at M4. It has no M3 synthetic arm, no inverse-coverage test, no factor-obligation test, no no-second-ledger test and no named baseline. |
| R3XA-V7-08 | Medium | A02 | 10102, 595, 4975 | Soundness is checked in one direction only. There is no usefulness (restoring-change) arm and no edit metric. |
| R3XA-V7-09 | Medium | A04 | 5521, 5610–5611, 4502–4503, 693–694, 10109 | "A sourcing record may describe a synthesis route" is prose. No `SourcingRecord` type or refusal exists, and three summaries still read catalogue-only. |
| R3XA-V7-10 | Medium | A05 | 10103 | There is no missing-state-variable arm and no combined-parameter reporting arm in G-GYM-42. |
| R3XA-V7-11 | Medium | A07 | 7796, 10519, 10110, 12906, 4980 | The default franken_manim path (an offline CLI on fchem-written files) does not exist at the pin, and cross-platform bit-identity is quoted as FACT from target-tense README text. |
| R3XA-V7-12 | Medium | A10; novelty | 4983, 10106, 386, 458, 12874 | A10 has no falsifier of its own. G-GYM-45 has no baseline and cannot fail. §1.2's integration claim cites BET-49, which does not test integration. |
| R3XA-V7-13 | Medium | Part VI.2; lanes | 10630–10632 (§54.0), 10928–10930 (§54.12) | Dated kills KILL-GYM-40, KILL-RUNG-40 and KILL-RUNG-41, and the M3–M5 lane gates, are missing from §54.0's kill column and §54.12's calendar. |
| R3XA-V7-14 | Medium | A03; S13 interface (owner item 3) | 4590–4593 | §26.5's J-A and J-B knob lists omit route and architecture actions. |
| R3XA-V7-15 | Low | A06 | 10108 | G-CLM-40 is "above chance with stated repeatability" only. There is no randomization record, no participant or environment effects, no power, and no prospective-transfer arm. |
| R3XA-V7-16 | Low | A03 | 10098, 4976, 10800, 432, 592 | Transfer omits "mixing". Coupon-scale admission has no explicit transfer refusal, and BET-40's "Tested at" omits the transfer arm. |
| R3XA-V7-17 | Low | A07; §1.7 | 4980, 549 | A07 has no BET, and §1.7's "(GOAL-40…49, BET-40…49)" mis-maps the lanes. |
| R3XA-V7-18 | Low | A08 | 10107 | G-GYM-46 has no supplier-substitution or batch robustness arm, and no §56.6 closing row (the latter is fixed in V7-02's M4 row). |

Several findings edit the same row. To keep the replacements compatible:
- V7-02 owns the §56.6 M4 row and the §54.6 M4 process row;
- V7-05 owns §54.5's M3 process row and §56.6's M3 lanes row;
- V7-13's calendar rows use the arm names V7-02, V7-07 and V7-12 introduce.

If an integrator rejects one of those findings, drop its arm names from the dependent rows.

---

### R3XA-V7-01 — High — Part VI.4: the value scorecard cannot register any M2 or M3 result

**Lines:**
- §54.15 scorecard table: 11017 (engineering integrity) and 11019 (research and product value);
- BD-311: 11719;
- interaction with §54.0 rule 6 (lines 10670–10686), G-PORT-100 (10160) and KILL-PORT-100 (10222).

**Problem.** §54.0 rule 6 requires every product exit from M2 to show "at least one positive, independently scored
decision task or experiment-selection gain on the value scorecard", and KILL-PORT-100 fires "from month 12" when there
is none. But §54.15's value-scorecard sources are G-GYM-40 (M4), G-GYM-43…46 (M3–M5), G-GYM-45 (M4+) and reuse counts.
None of these exists at M2. Meanwhile the engineering-integrity row takes "wedge rows" as a source and is "never
evidence for any materials claim". That files G-WEDGE-02's held-out decision rows under engineering:
- row 1, held-out foam ranking beside NULL-0/1/2;
- row 3, the J-B-04 screen against the predictive baseline and NULL-R;
- row 7, K1 (G-RUNG-13) against R∅.

BD-311 generates the scorecards from these sources. As written, then:
- every M2 and M3 exit is a tooling exit by construction;
- KILL-PORT-100 fires at month 12 whatever the science shows;
- Part VI.4's purpose, keeping positive science visible and separate, is inverted for exactly the phases the owner
  asked about.

This is a surviving contradiction an implementer would follow.

R4-cc_4-04 already proposes adding G-CLM-01's data-only `UtilityComparison` to this cell. The replacement below
includes that addition and is compatible with it.

**Old (line 11017, source cell):**
```
| G-SUB, G-WK, G-VV and wedge rows; journey receipts |
```
**New:**
```
| G-SUB, G-WK and G-VV gates; the wedge rows that are not decision rows (decision rows are scored under research and product value); journey receipts |
```

**Old (line 11019, source cell):**
```
| G-GYM-40, G-GYM-43…46, the discovery benchmark (G-GYM-45), extension reuse counts (§28A.3) |
```
**New:**
```
| From M2, every gate record that scores a decision task on held-out measured data against its named cheaper baseline (§54.0 rule 6): G-WEDGE-02 rows 1 (held-out foam ranking beside NULL-0/1/2), 3 (the J-B-04 screen) and 7 (K1, G-RUNG-13), G-WEDGE-04 row 1, and G-CLM-01's data-only `UtilityComparison` (R4-cc_4-04); G-GYM-40 (arm (r) at M3, arm (p) at M4), G-GYM-43…46, the discovery benchmark (G-GYM-45; BET-180) and extension reuse counts (§28A.3). Synthetic-world gains (G-GYM-05, -08, -42 and -45 on synthetic worlds) are reported here labelled synthetic and satisfy rule 6 only through a held-out measured counterpart (R3X review, Part VI.4) |
```

**Old (line 11719, inside BD-311's Done when):**
```
a planted report citing an engineering gate as materials evidence fails (PD-149; KILL-WEDGE-14).
```
**New:**
```
a planted report citing an engineering gate as materials evidence fails (PD-149; KILL-WEDGE-14), and so does one that files a wedge decision row under engineering integrity or counts a synthetic-only gain toward a product exit (PD-265).
```

Also add `PD-265 | a wedge decision row filed under engineering integrity, or a synthetic-only gain counted toward a
product exit | §54.15 (BD-311)` to App. K's PD table and regenerate its count.

---

### R3XA-V7-02 — High — Part VI.2: the first coupled decision needs an M3 arm, a named baseline, and a path under the no-lab default

**Lines:**

| Line(s) | Item |
|---|---|
| 10101 | G-GYM-40 |
| 10271 | KILL-GYM-40 |
| 601 | BET-49 |
| 539–541 | §1.6 |
| 10986–10993 | §54.15 paragraph |
| 11008 | §54.15 stage row |
| 11717 | BD-309 |
| 857 | NS-40 |
| 10789 | §54.6 M4 process row |
| 11753 | §56.6 M4 row |
| 10222 | KILL-PORT-100 |

**Problem.**
- **Part VI.2 asks for something early.** It says to "choose one tractable formulation/process family with actual
  evidence, rather than waiting for every rung to mature". The stage-3 evidence is "a held-out route/formulation
  changes a real decision at a stated risk and cost".
- **The plan records its only coupled decision late.** G-GYM-40 is recorded at the M4 exit (month 24), twelve months
  after its design is frozen (BD-309, month 12). Nothing at M3 scores a joined recipe/process → state → behaviour
  decision.
- **The default branch probably cannot measure it.** OPEN-OWN-06's fail-closed default is "wet-lab spend zero"
  (line 705, 10943). G-GYM-40's pass terms, "a measured design improvement" and "a measured reduction in the number or
  cost of assays", need new measurements, so on that branch G-GYM-40 is likely `UNMEASURED-KILLED`.
- **The baseline is unspecified.** BD-309 seals "the baseline decision procedure" without naming it. §1.2 cites BET-49
  as a falsifier of "composed … over the same pieces used separately", which only holds if that is the baseline.
- **BET-49 conflates two things.** It is titled "(Part VI.2, A10)" and says "the discovery benchmark scores it", but
  G-GYM-40 is not a benchmark episode.

**Fix.** Split G-GYM-40 into two arms with the same frozen family and design:
- **(r), retrospective, at the M3 exit.** On held-out, rights-cleared measured candidates sealed or custodian-held
  before outcome access, with route clusters disjoint from calibration and screened for contamination (EP-24). It
  needs no lab spend.
- **(p), prospective, at the M4 exit.** As written today.

The baseline of both arms is the same components used separately. This tightens nothing away, because the
retrospective arm cannot claim a design improvement.

**Old (line 10101, whole row):**
```
| G-GYM-40† | First coupled decision (§54.15; R3X review, Part VI.2) | `fchem-gym` | M4 exit (month 24); design frozen at month 12 (BD-309) | For one formulation-and-process family with actual evidence: J-A, recipes and processing windows compared at fixed mass and cost under a declared load, contact and recharge history, with achieved state predicted or carried as an uncertainty set; or J-B, reversible sorption, physical aging, scission and surface residue discriminated with jointly designed mass, mechanical, chemical and tack measurements. Pass: a measured design improvement, or a measured reduction in the number or cost of assays to reach the correct decision, each against a frozen baseline | Sealed decision record | KILL-GYM-40; the M4 report states the engineering milestone only |
```
**New:**
```
| G-GYM-40† | First coupled decision (§54.15; R3X review, Part VI.2) | `fchem-gym` | Arm (r): M3 exit (month 18); arm (p): M4 exit (month 24); design frozen at month 12 (BD-309) | For one formulation-and-process family with actual evidence: J-A, recipes and processing windows compared at fixed mass and cost under a declared load, contact and recharge history, with achieved state predicted or carried as an uncertainty set; or J-B, reversible sorption, physical aging, scission and surface residue discriminated with jointly designed mass, mechanical, chemical and tack measurements. The frozen baseline is the same components used separately: the formulation-only model, independently fitted per-property models and the gap ladder, with no SRP coupling and no shared uncertainty graph. **Arm (r), retrospective:** on a rights-cleared route-and-formulation set whose measured behaviour is held out under seal or custodian before outcome access (§27.3; OPEN-DATA-40, MVC-1), with route clusters disjoint from every calibration cluster and public-data contamination screened (EP-24), the joined chain's frozen selection among the held-out candidates has lower decision regret, or reaches the correct decision with fewer assays, than the baseline at the declared risk and cost; it needs no wet-lab spend (OPEN-OWN-06 default) and is reported as a retrospective decision, never as a design improvement. **Arm (p), prospective:** a measured design improvement, or a measured reduction in the number or cost of assays to reach the correct decision, against the same baseline | Sealed decision record per arm | KILL-GYM-40 per arm; the report for a failed arm states the engineering milestone only |
```

**Old (line 10271, whole row):**
```
| KILL-GYM-40† | — | G-GYM-40 fails at its frozen analysis, or no family with actual evidence is eligible at the M4 exit (BET-49; Part VI.2) | G-GYM-40 record (§56.6) | Month 24 (M4 exit) | The M4 report states the engineering milestone only; the family is re-scoped through the evidence-dependency rule (R3X review, AR19), not renamed; the lanes keep their own gates |
```
**New:**
```
| KILL-GYM-40† | — | Per arm: G-GYM-40 fails at its frozen analysis, or no family with actual evidence is eligible at that arm's date (BET-49; Part VI.2) | G-GYM-40 records (§56.6) | Arm (r): month 18 (M3 exit); arm (p): month 24 (M4 exit) | That arm's report states the engineering milestone only; the family is re-scoped through the evidence-dependency rule (R3X review, AR19), not renamed; the lanes keep their own gates |
```

**Old (line 601, whole row):**
```
| BET-49 | **The first coupled decision is real** (Part VI.2, A10): for one formulation-and-process family with actual evidence, the joined chain yields either a measured design improvement at fixed mass and cost or a measured reduction in assays needed to reach the correct decision, and the discovery benchmark scores it beside the engineering scorecard. | G-GYM-40 fails at its frozen analysis, or no eligible family exists by its date (`UNMEASURED-KILLED`). | M4 exit (month 24) | KILL-GYM-40: the M4 report states the engineering milestone only; the family is re-scoped through AR19's evidence-dependency rule, never silently renamed. |
```
**New:**
```
| BET-49 | **The first coupled decision is real** (Part VI.2): for one formulation-and-process family with actual evidence, the joined chain beats the same components used separately, first retrospectively on held-out measured candidates (lower decision regret, or fewer assays to the correct decision), then prospectively with a measured design improvement at fixed mass and cost or a measured reduction in assays; both arms are reported on the research-value scorecard, beside and never merged into the engineering scorecard. | Either arm of G-GYM-40 fails at its frozen analysis, or no eligible family exists by that arm's date (`UNMEASURED-KILLED`). | Arm (r): M3 exit (month 18); arm (p): M4 exit (month 24) | KILL-GYM-40 per arm: that arm's report states the engineering milestone only; the family is re-scoped through AR19's evidence-dependency rule, never silently renamed. |
```

**Old (lines 539–541):**
```
(OPEN-DATA-40). M3–M4: the first positive scientific result, a coupled recipe-and-process decision for one family
with actual evidence (G-GYM-40, §54.15), stated as either a design improvement confirmed by measurement or a measured
reduction in the assays needed to reach the correct decision.
```
**New:**
```
(OPEN-DATA-40). M3: the first positive scientific result, a coupled recipe-and-process decision for one family with
actual evidence, scored retrospectively on held-out measured candidates against the same components used separately
(G-GYM-40 arm (r), §54.15). M4: its prospective arm, a design improvement confirmed by measurement or a measured
reduction in the assays needed to reach the correct decision (arm (p)).
```

**Old (§54.15, lines 10991–10993):**
```
and surface residue discriminated by jointly designed mass, mechanical, chemical and tack measurements. A pass is a
measured design improvement or a measured reduction in the number or cost of assays needed to reach the correct
decision. A green refusal journey is an engineering milestone and is reported only as one.
```
**New:**
```
and surface residue discriminated by jointly designed mass, mechanical, chemical and tack measurements. The baseline
is the same components used separately. A retrospective arm at the M3 exit scores the joined chain's frozen selection
on sealed, held-out measured candidates and needs no wet-lab spend; the prospective arm at the M4 exit passes on a
measured design improvement or a measured reduction in the number or cost of assays needed to reach the correct
decision (G-GYM-40 arms (r) and (p)). A green refusal journey is an engineering milestone and is reported only as one.
```

**Old (line 11008, evidence cell):**
```
(G-RUNG-40, then G-GYM-40)
```
**New:**
```
(G-RUNG-40, then G-GYM-40 arm (r) at M3 and arm (p) at M4)
```

**Old (line 11717, Done when cell):**
```
| One family with actual evidence chosen and recorded (J-A recipes and processing windows, or J-B mechanism discrimination); the baseline decision procedure, decision loss, fixed mass and cost or the assay-count measure, and the analysis date sealed; if no family is eligible, the record names the missing evidence and when it could arrive |
```
**New:**
```
| One family with actual evidence chosen and recorded (J-A recipes and processing windows, or J-B mechanism discrimination); the baseline decision procedure (the same components used separately), decision loss, fixed mass and cost or the assay-count measure, and both arms' analysis dates sealed; for arm (r), the held-out measured set identified, its route clusters checked disjoint from calibration, and sealed or custodian-held before any outcome access; if no family is eligible, the record names the missing evidence and when it could arrive |
```

**Old (line 857):**
```
coupled recipe-and-processing-window decision of G-GYM-40 by the M4 exit.
```
**New:**
```
coupled recipe-and-processing-window decision of G-GYM-40, its retrospective arm by the M3 exit and its prospective arm
by the M4 exit.
```

**Old (line 10789, fragment):**
```
G-GYM-40, the first coupled decision, recorded at the exit (KILL-GYM-40),
```
**New:**
```
G-GYM-40's prospective arm (p) recorded at the exit (KILL-GYM-40; arm (r) closed at the M3 exit),
```

**Old (line 11753, whole row; this replacement also carries V7-16's "mixing" and V7-18's A08 row):**
```
| M4 | G-GYM-40, the first coupled decision, on BD-309's sealed design; A01's J-B demonstration; A04 route programs; A03's transfer arm across thickness, mould and scale; A10's synthetic discovery benchmark | WP-40, WP-41 | BD-309; the relevant lane entries | G-GYM-40 (KILL-GYM-40); G-GYM-43; G-ID-40; G-RUNG-40 transfer arm; G-GYM-45 (synthetic) |
```
**New:**
```
| M4 | G-GYM-40 arm (p), the prospective coupled decision, on BD-309's sealed design; A01's J-B demonstration; A04 route programs; A03's transfer arm across thickness, mould, mixing and scale; A08's decision-economics comparison; A10's synthetic discovery benchmark with its ablation arm | WP-40, WP-41 | BD-309; the relevant lane entries | G-GYM-40 (p) (KILL-GYM-40); G-GYM-43 (b); G-ID-40; G-RUNG-40 transfer arm; G-GYM-46; G-GYM-45 (synthetic; BET-180) |
```

**Insert in §56.6** after the M3 lanes row (V7-05's replacement, or the current row at line 11752):
```
| M3 | G-GYM-40 arm (r), the retrospective coupled decision on BD-309's sealed held-out set, against the same components used separately (R3X review, Part VI.2) | WP-40, WP-41 | BD-309; BD-307 | G-GYM-40 (r) record; KILL-GYM-40 (r) |
```

**Old (line 10222, fragment):**
```
KILL-GYM-40 still governs the M4 coupled decision itself
```
**New:**
```
KILL-GYM-40 still governs the M3 and M4 arms of the coupled decision itself
```

---

### R3XA-V7-03 — Medium — Part VI.1: the worked trace does not precede the gates that encode the contracts

**Line:** 10978–10979 (§54.15).

**Problem.** §54.15 says "Before more gates encode the contracts, one worked end-to-end trace is the design test
(BD-300, M1)". In the bead graph (python3, `$TMPDIR/V7/beads.py`):
- BD-300 depends on BD-112, BD-116, BD-117 and BD-132;
- BD-450, the grant layer, is an ancestor of BD-300;
- BD-136, which activates the 47 M1 gates, is neither an ancestor nor a descendant of BD-300;
- the M0 gates (BD-075) are all upstream.

So the contracts are encoded in about 76 live gates before or alongside the trace, and only BD-142 (the M1 exit), the
M2 beads BD-302 and BD-309 wait for it. Part VI.1's reason, "writing more local assertions before correcting their
semantics would multiply the cost of changing them", is met only if a contract change the trace forces reopens the
gates that encode that contract.

Adding the edge BD-136 ← BD-300 creates no cycle, but it lengthens the BD-142 and BD-180 longest chains from 41 and
50 to 43 and 52 (`chain.py`). The cheaper honest fix below states the real ordering and adds the requalification
rule.

**Old (lines 10978–10979):**
```
**DESIGN. The worked trace first (Part VI.1).** Before more gates encode the contracts, one worked end-to-end trace is
the design test (BD-300, M1): a weighed recipe and route; uncertain conversion and morphology; a named specimen and
```
**New:**
```
**DESIGN. The worked trace first (Part VI.1).** One worked end-to-end trace is the contracts' design test (BD-300,
M1). The M0 gates and the grant layer (BD-047, BD-450) exist before it, so it binds in this form: it must pass before
the M1 exit (BD-142) and before any R3X M2 bead builds on the contracts (BD-302, BD-309), and a contract change it
forces reopens every gate that encodes that contract, rerun through the evidence dependency graph (§29.7), never
patched around inside the trace. Making BD-136 wait for it is the stricter option (no cycle; the M1 and M2 longest
chains grow from 41 and 50 to 43 and 52, and §56.1 is rerun). The trace holds: a weighed recipe and route; uncertain
conversion and morphology; a named specimen and
```

---

### R3XA-V7-04 — Medium — Executive judgment: the central product promise is not in the plan's summaries

**Lines:**
- §0.4, after item 16 (line 189);
- Part I summary table, "The answer" (line 343).

**Problem.** The review's executive judgment asks that the central product promise be adopted: an objective, choices,
partial knowledge and an experimental budget → defensible designs, predicted test observations, decision-relevant
uncertainties, informative experiments and updated designs, with provenance. §1.3 sentence 6 carries the joined
chain, but not the promise.

§0.4 ("the most important sentences") has none of the following:
- the joined chain;
- the coupled-decision first result;
- the scorecards.

Part I's "The answer" row still describes only identity, authority and the gym. This is residue in summaries: a reader
of Part 0 sees a refusal-and-provenance system, not the process-to-decision product.

**Old (line 189):**
```
16. **Every OPEN has a fail-closed default,** so the plan runs from week 1 without any owner answer (§53).
```
**New:**
```
16. **Every OPEN has a fail-closed default,** so the plan runs from week 1 without any owner answer (§53).
17. **The product is a joined chain and the decision it improves** (R3X review, executive judgment). Given a material
    objective, controllable chemistry, process and architecture choices, partial knowledge of the resulting material
    and an experimental budget, the system proposes defensible designs, predicts what specified tests will observe,
    names the uncertainties that can change the decision, chooses informative experiments and updates the design,
    keeping every claim's provenance and scope. Achieved state comes from the route through SRP, a measurement or a
    labelled assumption (§20A); the first positive scientific result is a coupled recipe-and-process decision
    (G-GYM-40); progress is reported on three scorecards, and passing engineering gates is never evidence of
    discovery (§54.15).
```

**Old (line 343):**
```
| The answer | One identity layer, one claim authority and one protocol-run gym, composed over FrankenSim's evidence types and continuum laws, with refusal as a first-class output. |
```
**New:**
```
| The answer | One identity layer, one claim authority and one protocol-run gym, composed over FrankenSim's evidence types and continuum laws and joined to the manufacturing route (recipe + route → achieved state → measured behaviour → decision; §20A), with refusal as a first-class output. |
```

---

### R3XA-V7-05 — Medium — Priority map: A01 is first-workstream work but a capped lane; no entry order when the cap binds

**Lines:**

| Line(s) | Item |
|---|---|
| 4967–4968 | §28A preamble |
| 12905 | ADR-041 |
| 10775 | §54.5 M3 process row |
| 11752 | §56.6 M3 lanes row |
| 11718 | BD-310 |
| 10367 | RISK-41 |

**Problem.**
- **A01 is first-workstream work.** The review's highest-priority revision map puts S01, A01 and A03 in its first
  workstream, "Complete recipe/process → material state".
- **The plan caps it.** A01 is one of ten lanes under a cap of "at most three active", and it can be recorded
  `CAP-QUEUED`.
- **More lanes are scheduled than the cap allows.** §54.5 and §56.6 list five candidates for M3 (A01's schema, A02,
  A05, A07, A08). §54.6 lists A01, A03, A04, A08 and A10 at M4.
- **There is no entry order.** Nothing says which lanes enter, so the review's order (active scientific learning
  before platform expansion, Part VI.3) is not reflected.
- **A03 sits oddly under the cap.** Its M2–M3 part is SRP (WP-40) on the critical path. BD-310's "(A03 pointing to
  WP-40)" says so, but ADR-041's "none before G-WEDGE-02" and RISK-41's "lane work before G-WEDGE-02" do not.

**Old (lines 4967–4968):**
```
record kept and a re-open trigger (KILL-PORT-40; ADR-015). No lane draws critical-path budget before G-WEDGE-02; at
most three lanes are active at once besides the SRM lanes (default, reviewed at each phase exit). Lane outputs are
```
**New:**
```
record kept and a re-open trigger (KILL-PORT-40; ADR-015). No lane draws critical-path budget before G-WEDGE-02; at
most three lanes are active at once besides the SRM lanes (default, reviewed at each phase exit). A01 and A03 are
outside the cap and are never `CAP-QUEUED`: with SRP they are the review's first workstream (recipe and process →
achieved state; R3X review, highest-priority revision map), and A03's M2–M3 part is SRP itself on WP-40. When more
capped lanes are eligible than the cap allows, they enter in the review's stage order, decision and active-learning
lanes before platform expansion (Part VI.3): A02, A05, A08, A10, then A04, A09, A07, A06; a phase review changes the
order only by a recorded ruling. Lane outputs are
```

**Old (line 12905, fragment):**
```
at most three active; none before G-WEDGE-02.
```
**New:**
```
at most three capped lanes active, A01 and A03 outside the cap as the first workstream, the rest entering in §28A's order; none before G-WEDGE-02 except A03's SRP part on WP-40.
```

**Old (line 10775, fragment):**
```
lanes entered only on their gates, at most three active: A02 feasibility (G-GYM-41), A05 synthetic worlds (G-GYM-42), A07 workbench with franken_manim offline (G-IO-40; OPEN-SUB-40), A08 economics inputs (OPEN-OWN-43), A01's graph schema.
```
**New:**
```
G-GYM-40 arm (r), the retrospective coupled decision, recorded at the exit (KILL-GYM-40; never a wedge row); A01's graph schema and its synthetic arm (G-GYM-43 (a)), outside the lane cap; capped lanes entered only on their gates, at most three active, in §28A's order: A02 feasibility (G-GYM-41), A05 synthetic worlds (G-GYM-42), A08 economics inputs (OPEN-OWN-43), then A07's workbench (G-IO-40; plain views, franken_manim only through OPEN-SUB-40 (b)).
```

**Old (line 11752, whole row):**
```
| M3 | Lanes A02 (feasibility witnesses), A05 (synthetic challenge bank), A07 (workbench, franken_manim offline), A08 (economic inputs) and A01's graph schema, each entered only on its §28A gate, at most three active | WP-41 | BD-310; G-WEDGE-02 | G-GYM-41, G-GYM-42 (synthetic), G-IO-40, G-GYM-46 inputs |
```
**New:**
```
| M3 | A01's graph schema and synthetic worlds (outside the lane cap); lanes A02 (feasibility witnesses), A05 (synthetic challenge bank), A08 (economic inputs) and A07 (workbench: plain views, franken_manim only through OPEN-SUB-40 (b)), each entered only on its §28A gate, at most three active, in §28A's order | WP-41 | BD-310; G-WEDGE-02 | G-GYM-43 arm (a), G-GYM-41, G-GYM-42 (synthetic), G-IO-40, G-GYM-46 inputs |
```

**Old (line 11718, fragment):**
```
≤ 3 active; lanes not entered recorded `CAP-QUEUED`
```
**New:**
```
≤ 3 capped lanes active, A01 and A03 outside the cap, entry in §28A's order; capped lanes not entered recorded `CAP-QUEUED`
```

**Old (line 10367, fragment):**
```
More than three active lanes; a lane with no gate record at its tranche end; lane work before G-WEDGE-02 | ≤ 3 active lanes;
```
**New:**
```
More than three capped lanes active (A01 and A03 are outside the cap); a lane with no gate record at its tranche end; lane work before G-WEDGE-02 other than A03's SRP part | ≤ 3 capped lanes active, entering in §28A's order;
```

---

### R3XA-V7-06 — Medium — Preservation list and A05: the diagnostic-measurement exception is missing from summaries

**Lines:**
- NS-07: 817–818;
- App. K FCHEM table: 14300;
- §28.3: 4909–4912 (correct).

**Problem.** The review's "What should be preserved" section says "Diagnostic measurements of model-conditional
candidates are also already allowed in §28.3; the conflicting broad summary restriction needs alignment". A05 adds
that "the diagnostic-measurement exception should be consistently represented across all summaries".

§28.3 keeps the exception ("A diagnostic measurement may still be bought to resolve it, without promotion"). Two
places still state the broad restriction:
- NS-07: "can neither be promoted nor spend lab budget";
- App. K, `FCHEM-GYM-MODEL-CONDITIONAL`: "offered for promotion or lab spend".

There is no honest control showing that a diagnostic sheet is allowed.

**Old (lines 817–818):**
```
with an extreme card value dominating a linear mixing rule); a flagged ranking is model-conditional and can neither
be promoted nor spend lab budget (`FCHEM-GYM-MODEL-CONDITIONAL`, alias `FCHEM-REF-406`). *Outputs:* nothing promoted;
```
**New:**
```
with an extreme card value dominating a linear mixing rule); a flagged ranking is model-conditional and can neither
be promoted nor spend lab budget toward acceptance (`FCHEM-GYM-MODEL-CONDITIONAL`, alias `FCHEM-REF-406`); a
diagnostic measurement may still be bought to resolve the flag, labelled diagnostic and without promotion (§28.3; R3X
review, A05). *Outputs:* nothing promoted;
```

**Old (line 14300):**
```
| FCHEM-GYM-MODEL-CONDITIONAL | Model-conditional ranking offered for promotion or lab spend; alias FCHEM-REF-406 | §5 (also §28.3, §29.6) |
```
**New:**
```
| FCHEM-GYM-MODEL-CONDITIONAL | Model-conditional ranking offered for promotion or for lab spend toward acceptance (a labelled diagnostic measurement stays allowed, §28.3); alias FCHEM-REF-406 | §5 (also §28.3, §29.6) |
```

**Old (§28.3, line 4911–4912):**
```
`model-conditional` and cannot be promoted or spend lab budget (FCHEM-GYM-MODEL-CONDITIONAL). A diagnostic measurement
may still be bought to resolve it, without promotion.
```
**New:**
```
`model-conditional` and cannot be promoted or spend lab budget (FCHEM-GYM-MODEL-CONDITIONAL). A diagnostic measurement
may still be bought to resolve it, without promotion. Honest control: a diagnostic `lab.sheet` for a flagged finalist
is issued with its diagnostic label; the same sheet relabelled as an acceptance measurement refuses (PD-267).
```

---

### R3XA-V7-07 — Medium — A01: G-GYM-43 is thin and has no M3 arm

**Lines:**
- G-GYM-43: 10104;
- BET-42: 594.

**Problem.** The §28A.1 A01 row is complete (phase "M3 schema and synthetic worlds; M4 flagship demonstration"), but
the binding gate is one line at M4: "Paired decision quality at equal data and compute on the J-B demonstration".
- **No M3 arm.** The M3 work has no gate.
- **No inverse-pass test.** The review requires that the inverse pass "estimates the set or distribution of states
  compatible with observed traces", and nothing tests its coverage.
- **No factor-obligation test.** Nothing tests that each factor states "units, domains, assumptions, conservation
  obligations, uncertainty links and derivative availability".
- **No no-second-ledger test.** Nothing tests that the graph "is an extension of the existing handoff and study
  machinery, not a competing ledger".
- **No named baseline or metric.** The §50.2 row names neither.

**Old (line 10104):**
```
| G-GYM-43† | Coupled inference against per-property models (§28A, A01) | `fchem-gym` | M4 | Paired decision quality at equal data and compute on the J-B demonstration | Sealed test record | BET-42 miss |
```
**New:**
```
| G-GYM-43† | Coupled inference against per-property models (§28A, A01) | `fchem-gym` + `fchem-ir` | Arm (a): M3; arm (b): M4 | **(a)** Hidden synthetic worlds with known latent state: over seeded worlds the inverse pass's compatible-state set or distribution covers the true state at its nominal level; a factor missing a declared unit, domain, assumption, conservation obligation, uncertainty link or derivative-availability flag refuses at graph build; a graph node that stores a value instead of referencing an existing handoff, study or receipt record fails (PD-263: the competing ledger). **(b)** The §28A.1 J-B demonstration: cure, network and uptake alternatives inferred from DMA, DSC, mass and tack traces, the separating protocol named, and a recipe or route edit proposed with its predicted effect and validation requirement; decision regret and assays consumed compared, paired, at equal data and compute against independently fitted per-property models on the same cards, under a frozen pre-analysis plan | Sealed test record per arm | Arm (a) miss: the graph stays a schema; arm (b) miss: BET-42 miss, the graph stays a provenance view |
```

**Old (line 594, "Tested at" cell, unique within the row):**
```
| G-GYM-43's paired comparison shows no decision-quality gain. | M4 (month 24) |
```
**New:**
```
| G-GYM-43 arm (a) misses its coverage level, or arm (b)'s paired comparison shows no decision-quality gain. | M3 (arm (a), synthetic); M4 (month 24, arm (b)) |
```

---

### R3XA-V7-08 — Medium — A02: soundness is checked one way, and usefulness not at all

**Lines:**

| Line(s) | Item |
|---|---|
| 10102 | G-GYM-41 |
| 595 | BET-43 |
| 4975 | §28A.1 A02 acceptance cell |
| 726, 857–866 | NS-41 (correct) |

**Problem.** A02 asks for proof that a specification is impossible, *or* that "a candidate is feasible across stated
tolerances", returning "a mathematical witness, and the smallest legitimate specification or design-space change that
restores feasibility". NS-41 adds "the bound that fails and by how much", which is the owner's "binding limitation".

G-GYM-41 checks only one direction: "no planted feasible specification certified impossible". It is missing:
- the direction "no infeasible candidate certified feasible", which is the more dangerous of the two for product
  decisions;
- any arm for the restoring change (does it restore feasibility; is it minimal; in which metric).

BET-43's usefulness falsifier ("no witness on the battery's decidable cases") therefore has no gate arm. "Smallest" is
undefined without a declared edit metric.

**Old (line 10102):**
```
| G-GYM-41† | Feasibility-witness soundness (§28A, A02) | `fchem-arena` | M3 | No planted feasible specification certified impossible; every witness re-verified by an independent evaluator; every conflict set minimal | Test + planted battery | Sev-0 on a soundness miss: withdraw that solver's witnesses (BET-43) |
```
**New:**
```
| G-GYM-41† | Feasibility-witness soundness and usefulness (§28A, A02) | `fchem-arena` | M3 | Soundness in both directions on a planted battery: no feasible specification certified impossible, and no candidate that violates a requirement somewhere in its stated tolerance box certified feasible (PD-261); every witness carries its premises and the binding bound with its shortfall, and re-verifies under an independent evaluator in enclosure arithmetic; every conflict set minimal (dropping any member restores feasibility). Usefulness: on the battery's decidable infeasible cases, each returned restoring change, measured in the specification's or design space's declared edit metric, restores feasibility when applied and is minimal at the solver's declared resolution (the change shortened by one resolution step stays certified infeasible); a planted non-minimal change fails (PD-262); the share of decidable cases with a witness is reported against BET-43's declared share | Test + planted battery | Sev-0 on a soundness miss: withdraw that solver's witnesses and certificates (BET-43); a usefulness miss keeps the engine as a refusal explainer |
```

**Old (line 595, falsifier cell):**
```
| Any planted feasible specification certified impossible (Sev-0); or no witness on the battery's decidable cases. |
```
**New:**
```
| Any planted feasible specification certified impossible, or any planted infeasible candidate certified feasible (Sev-0); or a returned restoring change that fails G-GYM-41's restoration or minimality check; or no witness on the battery's decidable cases. |
```

**Old (line 4975, fragment):**
```
G-GYM-41: on a planted battery, no feasible specification is certified impossible; every witness re-verifies under an independent evaluator; every conflict set is minimal (dropping any member restores feasibility)
```
**New:**
```
G-GYM-41: on a planted battery, no feasible specification is certified impossible and no infeasible candidate is certified feasible; every witness names its binding bound and re-verifies under an independent evaluator; every conflict set is minimal (dropping any member restores feasibility); every restoring change restores feasibility and is minimal in the declared edit metric (§50.2)
```

---

### R3XA-V7-09 — Medium — A04: "a sourcing record may describe a synthesis route" exists only as prose

**Lines:**

| Line(s) | Item |
|---|---|
| 5521 | §31.1 records |
| 5610–5611 | §31.4 |
| 4502–4503 | §26.3 |
| 693–694 | §4.3 item 8 |
| 10109 | G-ID-40 |
| 4977 | §28A.1 (correct) |

**Problem.** A04 asks for three things: "A sourcing record can describe a synthesis route; it should not require the
finished new molecule to be commercially sold", product acceptance keeping the full evidence policy, and "evaluate
novelty, route feasibility and empirical performance separately".

§28A.1 states this as "IW-27 amended for this lane". But:
- no type in §31.1 can hold a route-described source;
- no refusal enforces the existing "no lab sheet without a sourcing record" rule (a grep for `SOURCING` finds no
  code);
- three implementer-facing summaries still read as catalogue-only: §26.3, §31.4 and §4.3 item 8.

G-ID-40 omits byproducts, yield, purification and the separate novelty, feasibility and performance records that the
lane's capability text lists. This is a type-level protection implemented only as prose, with residue.

**Old (line 5521):**
```
pub struct LotReceipt { ingredient: IngredientRef, lot: String, coa: Option<ContentHash> }   // never identity
```
**New:**
```
pub struct LotReceipt { ingredient: IngredientRef, lot: String, coa: Option<ContentHash> }   // never identity
pub enum SourcingRecord {                        // what `lab.sheet` needs per ingredient (IW-05; R3X review, A04)
    Catalogue { grade: IngredientRef, spec: SpecRevisionRef },             // immediately purchasable
    SynthesisRoute { program: Id<RouteProgram>,  // balanced reaction-and-process program, fchem-formulation (G-ID-40)
        precursors: Vec<SourcingRecord>,         // each sourced in turn; every chain ends in `Catalogue`
        precedent: Option<ContentHash>,          // a cited route document, or None = labelled precedent-free
        yield_frac: QtyInterval, byproducts: Vec<IngredientRef>, purification: Vec<Operation>,
        unknowns: Vec<String> } }                // named load-bearing unknowns; issued only under OPEN-OWN-42
```

**Old (lines 5610–5611):**
```
- **De novo chemistry** lives in an exploratory lane at `NoClaim` or `Prior`, with no `lab.sheet` without a sourcing
  record (IW-05). PU and PCM families come first; others enter only with a consumer (§32.9).
```
**New:**
```
- **De novo chemistry** lives in an exploratory lane at `NoClaim` or `Prior`, with no `lab.sheet` without a
  `SourcingRecord` (§31.1; IW-05): `Catalogue`, or `SynthesisRoute` in lane A04 under OPEN-OWN-42, so a genuinely new
  material need not be sold; a sheet whose precursor chain does not end in catalogue records, or a synthesis sheet
  without the authorization, refuses `FCHEM-GYM-SOURCING-UNRESOLVED` (R3X review, A04). Novelty, route feasibility and
  empirical performance are scored as separate records. PU and PCM families come first; others enter only with a
  consumer (§32.9).
```

**Old (lines 4502–4503):**
```
**DESIGN.** De novo structures outside the catalogue run in an exploratory lane at NoClaim or Prior authority and get
no lab sheet without a sourcing record (IW-27). That answers B5's pre-mortem PM-5: optimisers inventing unsynthesisable
```
**New:**
```
**DESIGN.** De novo structures outside the catalogue run in an exploratory lane at NoClaim or Prior authority and get
no lab sheet without a `SourcingRecord` (§31.1; IW-27), which may be a balanced synthesis route in lane A04 under
OPEN-OWN-42 (`FCHEM-GYM-SOURCING-UNRESOLVED`; R3X review, A04). That answers B5's pre-mortem PM-5: optimisers inventing unsynthesisable
```

**Old (lines 693–694):**
```
8. **Agent-invented chemistry in the design lane:** de novo structures stay exploratory at NoClaim or Prior, and get
   no lab sheet without a sourcing record (IW-05).
```
**New:**
```
8. **Agent-invented chemistry in the design lane:** de novo structures stay exploratory at NoClaim or Prior, and get
   no lab sheet without a `SourcingRecord`, which may be a balanced synthesis route under OPEN-OWN-42 (IW-05; §31.1;
   R3X review, A04).
```

**Old (line 10109):**
```
| G-ID-40† | Synthesis route programs (§28A, A04) | `fchem-formulation` + `fchem-molgraph` | M4 | Exact atom and equivalent balance; precedent cited or labelled absent; precursors with sourcing records; a planted unbalanced program refuses `FCHEM-ID-COMPOSITION-UNCLOSED` | Test | Generator stays NoClaim |
```
**New:**
```
| G-ID-40† | Synthesis route programs (§28A, A04) | `fchem-formulation` + `fchem-molgraph` | M4 | Exact atom and equivalent balance, byproducts included; precedent cited or labelled absent; yield as an interval and purification steps declared; precursors with `SourcingRecord`s whose chains end in `Catalogue` records; a planted unbalanced program refuses `FCHEM-ID-COMPOSITION-UNCLOSED`, and a planted sheet with an unresolved precursor chain or without OPEN-OWN-42's authorization refuses `FCHEM-GYM-SOURCING-UNRESOLVED` (PD-264); novelty, route feasibility and empirical performance are separate records | Test | Generator stays NoClaim |
```

Add `FCHEM-GYM-SOURCING-UNRESOLVED` to the §29.6 catalogue and to App. K, and PD-264 to App. K. Then regenerate both
counts.

---

### R3XA-V7-10 — Medium — A05: no test for a missing state variable or for combined-parameter reporting

**Line:** 10103 (G-GYM-42).

**Problem.** A05 requires two things:
- experiments that "discover missing state variables";
- stating "when data identify only a combined rate or modulus rather than individual microscopic parameters".

The §28A.1 capability text lists "tests for missing state variables", and the owner asks that the system "identifies
unresolved mechanisms". G-GYM-42 only scores recovery of a family or equivalence class. A selector that always
returns the best-fitting bank member passes, even in a world whose true mechanism lies outside the bank.
§26.6's G-GYM-62 covers identifiability design, but G-GYM-42 does not require the A05 report to use it.

**Old (line 10103):**
```
| G-GYM-42† | Mechanism discovery by disagreement (§28A, A05) | `fchem-gym` | M3 synthetic; M5 physical | Recovery of the true mechanism family or its equivalence class in hidden synthetic worlds beats VOI on one model and the gap ladder at equal experiments; then blinded physical challenges | Sealed test record | BET-45 miss: challenge bank stays a fixture |
```
**New:**
```
| G-GYM-42† | Mechanism discovery by disagreement (§28A, A05) | `fchem-gym` | M3 synthetic; M5 physical | Recovery of the true mechanism family or its equivalence class in hidden synthetic worlds beats VOI on one model and the gap ladder at equal experiments; where the data fix only a combined rate or modulus the report names that combination, never one member (§26.6, G-GYM-62); in a hidden world whose generating mechanism needs a state variable absent from every bank member, the selector returns a model-inadequacy record (§11.3) rather than a recovered family, and a planted selector that reports the best-fitting wrong family as recovered fails (PD-260); then blinded physical challenges | Sealed test record | BET-45 miss: challenge bank stays a fixture |
```

---

### R3XA-V7-11 — Medium — A07: the default franken_manim path does not exist at the pin, and certification is overstated

**Lines:**

| Line(s) | Item |
|---|---|
| 7796 | FD-34 |
| 10519 | OPEN-SUB-40 |
| 10110 | G-IO-40 |
| 12906 | ADR-042 |
| 4980 | §28A.1 A07 phase cell |

**Problem.** The integrator inspected the repository before claiming anything (the I-A log), but two claims are wrong
at `81001ba65b`.

**(1) There is no Cargo-free path.** FD-34's consumer is "Its CLI rendering a scene file that `fchem view export`
writes … (OPEN-SUB-40 default: offline, never a Cargo dependency)". But:
- "Standalone `fmn` renders built-in scenes and compiled FMTL/1 bundles; your own scenes reach it through the Rust
  library (or the Python portal)" (`README.md:514`);
- an FMTL/1 bundle is written only by `fmn::export_bundle` / `fmn_scene::TimelineBundle`, whose writer "PROVES
  reconstructibility … through the engine" (`docs/FMNT1_TIMELINE_BUNDLE.md`, `docs/NATIVE_SCENE_BUNDLES.md`).

So no path exists from an fchem-written file to `fmn` without linking `fmn`, which is option (b). Option (a), the
default, can only ever fall back to plain JSON and SVG views, so the "named consumer from M3" is never served by
default.

**(2) Cross-platform bit-identity is target-tense.** "Bit-certified on linux-x86-64, linux-aarch64 and macos-aarch64"
is labelled FACT, but it is README target-tense text. At v0.5.0 the README says "single-host identity holds in
v0.5.0; the cross-platform matrix has not been re-verified since the 2026-09-24 CI run" (`README.md:719-721`).
G-IO-40 inherits the overclaim ("on its certified platforms"). The review warned to "pin and validate the exact
consumer path".

**Old (line 7796, fragment 1):**
```
Its CLI rendering a scene file that `fchem view export` writes from a sealed snapshot (OPEN-SUB-40 default: offline, never a Cargo dependency).
```
**New:**
```
Only through OPEN-SUB-40 (b): `fchem-viz`, in the separate `adapters/viz` workspace, reads the view file that `fchem view export` writes from a sealed snapshot, builds the scene through the `fmn` library and renders certified PNG or PNG-sequence frames (optionally an FMTL/1 bundle for the standalone `fmn` CLI or its browser player). FACT at the pin: the standalone CLI renders only built-in scenes and FMTL/1 bundles written by `fmn`'s own exporter after it proves reconstructibility through the engine (`README.md:514`; `docs/FMNT1_TIMELINE_BUNDLE.md`), so no Cargo-free path from an fchem file exists; the default is plain JSON and SVG views.
```

**Old (line 7796, fragment 2):**
```
`--reproducible` covers png, png_sequence and wav with a sidecar manifest, bit-certified on linux-x86-64, linux-aarch64 and macos-aarch64;
```
**New:**
```
`--reproducible` covers png, png_sequence and wav with a sidecar manifest; the README states bit-identity on linux-x86-64, linux-aarch64 and macos-aarch64 in its 1.0 target tense, while at v0.5.0 "single-host identity holds … the cross-platform matrix has not been re-verified since the 2026-09-24 CI run" (`README.md:719-721`);
```

**Old (line 7796, fragment 3):**
```
| Pinned binary built from an offline clone, like FD-24 |
```
**New:**
```
| Under (b) only: `fmn` pinned by full git rev in `adapters/viz`'s own lock, built from an offline clone, like FD-24 |
```

**Old (line 10519):**
```
| OPEN-SUB-40† | The workbench's renderer path: (a) offline franken_manim CLI on exported view files, or (b) a separate `adapters/viz` workspace linking it (§28A, A07; §41.3) | operator | (a): no Cargo edge; plain JSON and SVG views if no pinned binary qualifies | A G-IO-40 replay of one exported view | M3 entry (month 12) |
```
**New:**
```
| OPEN-SUB-40† | The workbench's renderer path: (a) plain JSON and SVG views from `fchem-cli` only, or (b) a separate `adapters/viz` workspace whose `fchem-viz` links franken_manim's `fmn` library at a pinned rev and renders exported view files (§28A, A07; §41.3). At `81001ba65b` the standalone `fmn` CLI renders only built-in scenes and its own FMTL/1 bundles, so no Cargo-free franken_manim path exists | operator | (a): no renderer and no Cargo edge | A G-IO-40 replay of one exported view under (b) | M3 entry (month 12) |
```

**Old (line 10110, fragment):**
```
(franken_manim `--reproducible` outputs on its certified platforms)
```
**New:**
```
(franken_manim certified outputs on the rendering host; cross-host identity is claimed only after the pinned build re-verifies its platform matrix, §45.5)
```

**Old (line 12906, fragment):**
```
gets a named consumer through an offline CLI by default, or a separate `adapters/viz` workspace (OPEN-SUB-40), because its git-rev asupersync pin rules out a main-workspace edge;
```
**New:**
```
gets a named consumer only through a separate `adapters/viz` workspace (OPEN-SUB-40 (b)), because its git-rev asupersync pin rules out a main-workspace edge and its standalone CLI renders only built-in scenes and its own FMTL/1 bundles; the default is plain JSON and SVG views;
```

**Old (line 4980, fragment):**
```
M3 (franken_manim, offline); ≥ M4 (franken_threed)
```
**New:**
```
M3 (plain views; franken_manim through OPEN-SUB-40 (b)); ≥ M4 (franken_threed)
```

FD-35 (franken_threed) is verified as stated. Optionally, add to it that its consumer path is a Three.js application
built with a node CLI, so it stays an offline downstream tool outside INV-SUB-14's runtime closure.

---

### R3XA-V7-12 — Medium — A10 and novelty: the benchmark cannot fail, and the integration claim cites the wrong bet

**Lines:**

| Line(s) | Item |
|---|---|
| 4983 | §28A.1 A10 kill cell |
| 10106 | G-GYM-45 |
| 386 | §1.2 |
| 458 | §1.4 |
| 12874 | App. I |
| after 601 | new BET-180 row |

**Problem.** A10 asks for an evaluation of "whether the whole system changes real formulation choices". The owner's
novelty test is "measurable improvement from complete integration".
- **A10 has no bet of its own.** Its kill is "BET-49 (its scoring instrument)", but BET-49's falsifier is G-GYM-40,
  not G-GYM-45.
- **G-GYM-45 cannot fail.** It has no comparator, and its "On fail" is "Reported as unscored".
- **§1.2's integration claim cites the wrong bet.** §1.2, §1.4 and App. I cite "(BET-42, BET-49)" for "composed … over
  the same pieces used separately". Only BET-42 tests that, and only on J-B at M4.

The fix gives G-GYM-45 a paired ablation arm, mints BET-180 as A10's falsifier, and re-points the citations.

**Insert after line 601 (BET-49):**
```
| BET-180 | **The joined system beats its parts on hidden challenges** (A10; R3X review, Part VI.4): on G-GYM-45's refreshed blinded challenges, the complete system (shared graph, SRP, measurement operators, campaign state and selection policy) reaches a confirmed useful candidate with lower decision regret, or with fewer experiments at equal regret, than the same components used separately at equal data, compute and experiment budget. | G-GYM-45's paired ablation arm shows no regret or experiment reduction on the synthetic set (M4) or on the physical challenges (M5–M6); or no custodian-held blinded set exists by M4 (`UNMEASURED-KILLED`). | M4 (synthetic); M5–M6 (physical) | The integration claim of §1.2 is reported as not shown; the components keep their own gates and the benchmark stays a reporting instrument; nothing is relabelled. |
```

**Old (line 10106):**
```
| G-GYM-45† | Discovery benchmark (§28A, A10) | `fchem-vv` + `fchem-gym`; custodian | M4 synthetic; M5–M6 physical | Hidden multi-episode challenges scored on improvement, experiments consumed, regret, calibration and remaining-uncertainty quality, on a refreshed blinded set, reported as the research-value scorecard | Custodian-sealed record | Reported as unscored; never replaced by engineering gates |
```
**New:**
```
| G-GYM-45† | Discovery benchmark (§28A, A10) | `fchem-vv` + `fchem-gym`; custodian | M4 synthetic; M5–M6 physical | Hidden multi-episode challenges scored on improvement, experiments consumed, regret, calibration and remaining-uncertainty quality, on a refreshed blinded set, reported as the research-value scorecard. Ablation arm (BET-180): each episode is run, paired, by the complete system and by the same components used separately (per-property models, the formulation-only process baseline and the gap ladder, no shared graph), at equal data, compute and experiment budget under a frozen pre-analysis plan; a planted comparison that gives the baseline less data, compute or budget fails (PD-266) | Custodian-sealed record | No set: reported as unscored; an ablation miss is BET-180's falsifier; never replaced by engineering gates |
```

**Old (line 4983, fragment):**
```
| BET-49 (its scoring instrument); KILL-PORT-40 |
```
**New:**
```
| BET-180 (its ablation arm); KILL-PORT-40; BET-49's coupled decision is reported beside it, not scored by it |
```

**Old (line 386, fragment):**
```
equal data and compute over the same pieces used separately (BET-42, BET-49).
```
**New:**
```
equal data and compute over the same pieces used separately (BET-42 on J-B; BET-180 on hidden multi-episode
challenges; BET-49's baseline is the same pieces).
```

**Old (line 458, fragment):**
```
BET-42's and BET-49's question
```
**New:**
```
BET-42's and BET-180's question
```

**Old (line 12874, fragment):**
```
measurable decision improvement (BET-42, BET-49)
```
**New:**
```
measurable decision improvement (BET-42, BET-180)
```

Add BET-180 and PD-266 to App. K. The BET header becomes "(34)", or "(35)" with V7-17.

---

### R3XA-V7-13 — Medium — Dated lane and coupled-decision kills are missing from §54.0 and §54.12

**Lines:**
- §54.0 kill column: 10631 (M2), 10632 (M3), 10633 (M4);
- §54.12 calendar: Month 18, 24 and 30 rows (10928–10930).

**Problem.** §54.0 rule 3 says "an unmeasured kill fires at its date". These dated kills and gates appear in neither
the phase summary's kill column nor the calendar of dated checks:
- KILL-RUNG-40 (month 12);
- KILL-RUNG-41 (month 18);
- KILL-GYM-40 (month 24);
- the lane gates of M3–M5.

They live only in the §54.4–§54.7 "Process, architecture and lanes" rows. An operator scheduling from §54.12 would
miss them. The integrator log lists §54.0 as "not done".

**Old (line 10631, fragment):**
```
KILL-WEDGE-06 (month-12 arm), -08, -12; KILL-GYM-02, -06, -07; KILL-DUR-01 |
```
**New:**
```
KILL-WEDGE-06 (month-12 arm), -08, -12; KILL-GYM-02, -06, -07; KILL-DUR-01; KILL-RUNG-40 (month 12, per observable) |
```

**Old (line 10632, fragment):**
```
KILL-PORT-01, KILL-WK-02 (from month 15), KILL-VV-06 |
```
**New:**
```
KILL-PORT-01, KILL-WK-02 (from month 15), KILL-VV-06; KILL-RUNG-41 (month 18); KILL-GYM-40 arm (r) (month 18) |
```

**Old (line 10633, fragment):**
```
KILL-DUR-02 if OPEN-OWN-08 caps the plan at 24 months; re-scope before M5 spend |
```
**New:**
```
KILL-DUR-02 if OPEN-OWN-08 caps the plan at 24 months; KILL-GYM-40 arm (p) (month 24); KILL-PORT-40 at each lane's tranche end; re-scope before M5 spend |
```

**Old (Month 18 row):**
```
| Month 18 | G-WEDGE-03; G-CLM-01 (KILL-GYM-03); KILL-GYM-01 (frozen census); KILL-CLM-02 (live enrolled witness) | M3 epic (§56.6) |
```
**New:**
```
| Month 18 | G-WEDGE-03; G-CLM-01 (KILL-GYM-03); KILL-GYM-01 (frozen census); KILL-CLM-02 (live enrolled witness); G-RUNG-42 (KILL-RUNG-41); G-GYM-40 arm (r) (KILL-GYM-40); the M3 lane gates G-GYM-43 (a), G-GYM-41, G-GYM-42 (synthetic) and G-IO-40, or each capped lane's `CAP-QUEUED` record | M3 epic (§56.6) |
```

**Old (Month 24 row, fragment):**
```
KILL-DUR-02 under a 24-month cap | M4 epic |
```
**New:**
```
KILL-DUR-02 under a 24-month cap; G-GYM-40 arm (p) (KILL-GYM-40); G-GYM-43 (b); G-ID-40; G-GYM-45 synthetic (BET-180); G-GYM-46 | M4 epic |
```

**Old (Month 30 row):**
```
| Month 30 | G-WEDGE-05; KILL-DUR-02 at the latest | M5 epic |
```
**New:**
```
| Month 30 | G-WEDGE-05; KILL-DUR-02 at the latest; G-GYM-42 (physical); G-GYM-44; G-CLM-40 if OPEN-OWN-41 authorized the study; G-RUNG-40's transfer arm (KILL-RUNG-40) | M5 epic |
```

---

### R3XA-V7-14 — Medium — A03, and S13 at the interface (owner item 3): §26.5's knob lists omit route and architecture actions

**Line:** 4590–4593.

**Problem.** §26.3 and §31.3 make route steps (from M2) and `MaterialArchitecture` (layers, graded loading, capsule
distribution, conductive paths, interfaces) optimizer actions; that is the owner's "make that executable". But
§26.5's "J-A and J-B" paragraph, which tells an implementer what each flagship campaign searches, still lists only:
- J-A: catalogue choices, loading, index and blowing level;
- J-B: chemistry and cure schedule, with no film thickness, flash or substrate temperature.

**Old (lines 4590–4593):**
```
**J-A and J-B.** J-A's knobs: polyol and PCM capsule choice from the catalogue, PCM loading, index, blowing level; its
compliance and touch atoms run on closed-form and worker chains. J-B's knobs: polyol backbone class (ester, ether,
carbonate as separate families; OPEN-OWN-10 default), index, crosslinker functionality, catalyst, cure schedule; plateau
modulus and Tg are predicted Rank outputs, never edited.
```
**New:**
```
**J-A and J-B.** J-A's knobs: polyol and PCM capsule choice from the catalogue, PCM loading, index, blowing level;
from M2 the route actions of §26.3 (water, catalyst, surfactant, mould temperature, venting, mixing energy), which
reach achieved state only through SRP or measurement (§20A; INV-RUNG-40); and the architecture actions of §31.3 (layer
thickness, capsule distribution per layer, graded loading, conductive paths and interfaces), evaluated through their
consuming laws and exploratory until G-RUNG-42 passes (KILL-RUNG-41). Its compliance and touch atoms run on
closed-form and worker chains. J-B's knobs: polyol backbone class (ester, ether, carbonate as separate families;
OPEN-OWN-10 default), index, crosslinker functionality, catalyst, cure schedule, and from M2 wet film thickness,
flash time and substrate temperature through SRP's lumped-film domain (R3X review, S01, S13, A03); plateau modulus and
Tg are predicted Rank outputs, never edited.
```

---

### R3XA-V7-15 — Low — A06: G-CLM-40 lacks the design elements the review names

**Line:** 10108 (G-CLM-40). BET-46 (598) inherits the gap.

**Problem.** A06 asks for:
- randomized blinded comparisons;
- within-person repeatability;
- participant and environmental effects;
- prospective transfer tests.

The owner asks for "blinded, randomized human comparisons". G-CLM-40 has only "predictive accuracy above chance with
stated within-person repeatability". It does not require a randomization record, modelled participant or environment
effects, preregistered power, or a transfer session. The strict separation of heat transfer, probe tack and feel is
correctly kept (NONGOAL-07, INV-CLM-40, §38.10 line 7236).

**Old (line 10108):**
```
| G-CLM-40† | Perception qualification (§28A, A06) | `fchem-claim` + `fchem-protocol` | M5–M6 | Frozen blinded paired-comparison design for one population and protocol; predictive accuracy above chance with stated within-person repeatability | Sealed study record | `FCHEM-CLM-PERCEPTION-UNQUALIFIED` stays in force |
```
**New:**
```
| G-CLM-40† | Perception qualification (§28A, A06) | `fchem-claim` + `fchem-protocol` | M5–M6 | A preregistered randomized blinded paired-comparison design for one population and protocol: presentation order and specimen assignment randomized and recorded, participants and experimenter blind to specimen identity; participant and environment effects (skin temperature, ambient T and RH, session) declared and modelled; within-person repeatability measured by test–retest; the sensory model's sealed predictions of paired preference beat chance at the preregistered effect and power, with the gain over the instrumental endpoint alone reported as utility, not validity; then a prospective transfer session on new specimens and new participants from the same declared population passes the same test | Sealed design, session and transfer records | `FCHEM-CLM-PERCEPTION-UNQUALIFIED` stays in force |
```

---

### R3XA-V7-16 — Low — A03: transfer drops "mixing", and coupon-scale admission lacks a transfer refusal

**Lines:**

| Line | Item |
|---|---|
| 10098 | G-RUNG-40 |
| 4976 | §28A.1 A03 |
| 10800 | §54.7 |
| 432 | §1.3 pitch |
| 592 | BET-40 |

V7-02's §56.6 M4 row already carries "mixing".

**Problem.** A03 says "test transfer across thickness, mold geometry, mixing and scale. A good small coupon is not
automatically a good manufactured cushion". Every gate-facing statement drops "mixing", and nothing says that an SRP
slot admitted on coupon clusters refuses outside them. BET-40's "Tested at" omits the M4–M5 transfer arm that
KILL-RUNG-40 schedules.

**Old (line 10098, fragment):**
```
the transfer arm holds out thickness, mould and scale clusters
```
**New:**
```
the transfer arm holds out thickness, mould, mixing and scale clusters; until it passes, an admitted SRP slot carries thickness, mould, mixing equipment and batch scale as validity-domain axes of its scored clusters and refuses `FCHEM-RUNG-OUT-OF-DOMAIN` outside them
```

**Old (line 4976, fragment):**
```
G-RUNG-40's transfer arm: held-out thickness, mould and scale clusters
```
**New:**
```
G-RUNG-40's transfer arm: held-out thickness, mould, mixing and scale clusters
```

**Old (line 10800, fragment):**
```
G-RUNG-40's transfer arm across thickness, mould and scale |
```
**New:**
```
G-RUNG-40's transfer arm across thickness, mould, mixing and scale |
```

**Old (line 432, fragment):**
```
thickness, mould and scale, synthesis-aware creation, discovery
```
**New:**
```
thickness, mould, mixing and scale, synthesis-aware creation, discovery
```

**Old (line 592, fragment):**
```
Month 12 (M2) first scoring; M3 with the 1-D path
```
**New:**
```
Month 12 (M2) first scoring; M3 with the 1-D path; M4–M5 transfer arm
```

---

### R3XA-V7-17 — Low — A07 has no bet, and §1.7 mis-maps the lanes' GOAL and BET ranges

**Lines:**
- §1.7: 549;
- §28A.1 A07 kill cell: 4980.

**Problem.** The integrator log says every lane has "a BET with a falsifier". A07 has none: its kill is KILL-PORT-40
only, and it carries GOAL-15. §1.7 attributes "(GOAL-40…49, BET-40…49)" to the ten lanes, but:
- GOAL-41 and BET-41 belong to S13 architecture;
- A07 has GOAL-15 and no BET;
- A10 has no BET of its own (V7-12).

**Insert after BET-180 (V7-12):**
```
| BET-181 | **The workbench explains without minting** (A07): every rendered view is a faithful function of its sealed snapshot, and on a planted set of passports reviewers using the workbench locate the load-bearing assumption or the refusal cause at least as often, and no slower, than from the JSON passport alone. | Any view that alters a value or renders without a snapshot escapes G-IO-40 (Sev-0); or no recorded reviewer gain by the tranche end. | M3 (month 18) | Views stay plain JSON and SVG from `fchem-cli`; FD-34 and FD-35 stay unadmitted. |
```

**Old (line 4980, kill cell):**
```
| KILL-PORT-40 | §41.3 FD-34, FD-35; GOAL-15 |
```
**New:**
```
| BET-181; KILL-PORT-40 | §41.3 FD-34, FD-35; GOAL-15 |
```

**Old (line 549, fragment):**
```
(GOAL-40…49, BET-40…49)
```
**New:**
```
(GOAL-40, GOAL-42…49 and GOAL-15 for A07; BET-40, BET-42…48, BET-180 for A10 and BET-181 for A07)
```

---

### R3XA-V7-18 — Low — A08: G-GYM-46 lacks the robustness arm, and its M4 closing row is missing

**Line:** 10107 (G-GYM-46). The §56.6 M4 row is fixed in V7-02's replacement.

**Problem.** A08's output is "a recipe/process portfolio robust to supplier substitutions and variation" (BET-47
repeats it). G-GYM-46 tests only expected loss against accuracy-only selection, plus the cost-for-requirement refusal.
§56.6 closes A08 at M3 with "G-GYM-46 inputs" only, and no row closes G-GYM-46 itself.

**Old (line 10107, fragment):**
```
Lower expected decision loss than accuracy-only selection under declared interval inputs; a planted cost-for-requirement trade refused (PD-147)
```
**New:**
```
Lower expected decision loss than accuracy-only selection under declared interval inputs; a planted cost-for-requirement trade refused (PD-147); the selected portfolio meets every requirement under each declared supplier substitution and across the declared batch-variation interval, and a planted portfolio that passes only at nominal supplier and batch values fails (PD-268)
```

---

## 3. Lists the review says must survive (my area)

| Item | Status |
|---|---|
| Method- and history-qualified properties; immutable specimen provenance; raw-data retention; physical versus virtual | Intact (§8, §24, §35, §22.2) |
| PCM core and shell mass; feed versus post-CO₂; latent capacity versus rate; surface versus moving-front flux | Intact (§31.6 lines 5697–5698 with D10's 9.0075 convention; G-WEDGE-01 row 2 GF-11) |
| No universal TTS across multiphase; isothermal cards retained | Intact (§20.4, §36.1) |
| Instrumental tack versus modulus screen versus perceived feel | Intact. A06 keeps all three distinct (NONGOAL-07 amended, INV-CLM-40, §38.10) |
| Fixed-sample versus sequential; retired holdouts; abstention denominators; dependence-aware counting; joint multiplicity | Intact (§10.5, §25.7, OPEN-CLM-02; "retire" 27 hits) |
| Custodian-held blinded archives; diagnostic measurements of model-conditional candidates | §28.3 is intact. **Summaries are misaligned: V7-06.** |
| Exact-binomial power; 59-unit example (0.049508) | Intact (§54.8, §37.5 G-WEDGE-06) |
| Native Rust ownership; explicit law consumers; pinning; typed refusals; positive controls with planted defects | Intact |
| Part VIII: four favourable pairs, sign-test tail 1/16 = 0.0625 | Intact (App. E line 12450). It is reused correctly in §20A.6: G-RUNG-40 needs at least 5 clusters, because 0.5⁴ = 0.0625 and 0.5⁵ = 0.03125, recomputed. |
| Part VIII: base task graph, 193 beads / 453 edges / 7-27-39-47 | Kept as history in §54.16 and §56.1. The current graph has 257 beads; the parse here reproduces the longest chains BD-075 = 27, BD-142 = 41 and BD-180 = 50, as §54.16 states. |
| Part VIII: App. K 991 IDs without duplicates | Not re-run (another auditor's area) |

## 4. Residue-sweep appendix

All greps were run on PLAN_R3, with case-insensitive counts where marked "-i".

| # | Pattern | Hits | Disposition |
|---|---|---|---|
| 1 | `model-conditional` (-i) | 9 | §28.3 (4911) is correct. NS-07 (817) and App. K (14300) are residue (V7-06). The §29.6 row (5114) and the §28.3 table rows are correct. |
| 2 | `sourcing record` (-i) | 4 | 694, 4503, 5610 are residue (V7-09). 10109 is G-ID-40, amended in V7-09. |
| 3 | `SOURCING` (refusal code) | 0 | No enforcement code exists (V7-09). |
| 4 | `SourcingRecord` | 0 | No type exists (V7-09). |
| 5 | `certified platform\|bit-certified` (-i) | 2 | FD-34 (7796) and G-IO-40 (10110) both overstate (V7-11). |
| 6 | `offline franken_manim\|offline CLI\|offline, never a Cargo` (-i) | 5 | 3126 and 6131 are unrelated (GAFF, LGPL oracles). 7796, 10519 and 12906 are wrong (V7-11). |
| 7 | `scene file` | 1 | 7796 (V7-11) |
| 8 | `FMTL` | 0 | The plan never names the only CLI input format (V7-11). |
| 9 | `single-host` | 0 | The v0.5.0 caveat is absent (V7-11). |
| 10 | `wedge rows` | 8 | 11017 is the scorecard source (V7-01). 7659, 10223 and 10854 are KILL-VV-01 counting and correct. The rest are bead and exit text, also correct. |
| 11 | `G-GYM-43…46` | 1 | 11019 (V7-01) |
| 12 | `first positive scientific result\|first coupled decision` (-i) | 11 | 416, 539, 601, 666, 10101, 10789, 10986, 11753, 12905, 13071, 13479. The timing ones (539, 601, 10101, 10789, 11753) are amended in V7-02. The rest are consistent with arms (r) and (p). |
| 13 | `BET-42, BET-49\|BET-42's and BET-49's` | 3 | 386, 458, 12874 (V7-12) |
| 14 | `GOAL-40…49\|BET-40…49` | 1 | 549 (V7-17) |
| 15 | `J-A's knobs` | 1 | 4590 (V7-14) |
| 16 | `thickness, mould and scale` | 6 | 432, 4976, 10098, 10800, 11753 are amended in V7-16 and V7-02. 657 (GOAL-40, "thickness, mould and scale") is left as is; adding "mixing" there is optional. |
| 17 | `at most three\|≤ 3 active` (-i) | 9 | 5168 and 10084 are G-GYM-15 passports, unrelated. 4968, 10317, 10367, 10463, 10775, 11718, 11752 and 12905 are the lane cap: amended in V7-05 (4968, 10367, 10775, 11718, 11752, 12905). 10317 (RISK summary) and 10463 (OPEN-PORT-01, "while G-WEDGE-02 is red") are consistent. |
| 18 | `above chance` (-i) | 3 | 598 (BET-46) and 10108 (G-CLM-40) are amended in V7-15; the third is the §28A text. |
| 19 | `Before more gates encode` | 1 | 10978 (V7-03) |
| 20 | `de novo` (-i) | 3 | 693, 4502, 5610 (V7-09) |
| 21 | `wet-lab spend\|spend zero\|defaults to zero` (-i) | 6 | All state OPEN-OWN-06's default. This is the premise of V7-02. |
| 22 | `restoring change` (-i) | 3 | 595 (BET-43), 660 (GOAL-43), 726 (NS-41). The concept exists, with no gate arm (V7-08). |
| 23 | `certified feasible\|feasible across` (-i) | 1 | 4975 (§28A A02 capability only). The feasibility-direction soundness arm is missing (V7-08). |
| 24 | `missing state variable\|missing state` (-i) | 2 | 4978 (A05 capability) only, plus an unrelated refusal row. No gate arm (V7-10). |
| 25 | `product promise` (-i) | 0 | The executive judgment's promise is not adopted (V7-04). |
| 26 | `refusal-only\|refusals alone` (-i) | 0 | Covered by G-PORT-100 and KILL-PORT-100 semantics. No residue. |
| 27 | `perceived tack\|perceived coolness\|perception statement` (-i) | 12 | All consistent with "qualified lane, instrumental claim by default" (NONGOAL-07, INV-CLM-40, §38.10, §39). No "banned forever" residue. |
| 28 | `KILL-GYM-40` in §54.0 / §54.12 | 0 / 0 | Missing (V7-13) |
| 29 | `KILL-RUNG-41` in §54.0 / §54.12 | 0 / 0 | Missing (V7-13) |
| 30 | `-18[0-9]\b` IDs, and `PD-26[0-9]` | BD-180…189 used; BET, G, PD-26x free | So no bead IDs were minted. BET-180, BET-181 and PD-260…268 are free (PD-260…268 only in this file). |

### Scripts

`$TMPDIR/V7/beads.py` parses §56 and computes ancestors and descendants:
- BD-300 has 124 ancestors, BD-450 among them;
- BD-136 is unrelated to BD-300.

`$TMPDIR/V7/chain.py` computes the longest chains:
- today: 27, 41 and 50 to BD-075, BD-142 and BD-180;
- with the edge BD-136 ← BD-300: 27, 43 and 52.
