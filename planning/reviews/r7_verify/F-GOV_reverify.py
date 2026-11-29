#!/usr/bin/env python3
"""F-GOV R7 final re-verification (read-only): every F-GOV new string occurs exactly once in the plan, and no
replaced string survives. Usage: python3 -I fgov_reverify.py [PLAN]  (default: the live plan, run from the repo root)."""
import sys
PLAN = sys.argv[1] if len(sys.argv) > 1 else "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
text = open(PLAN, encoding="utf-8").read()
new_once = [
    "the liveness test of the exact certificate the row's kind names above",
    "a `null` row meets rule 6's provider-independent floor and is never `green`",
    "only a gate conditioned on a fact that the provider's receipt alone states waits for",
    "CG2-02, CG1-02, CG1-03, CG3-10, CG5-01 |",
    "or a `green` row whose `provider_scope` is still `null`; R7 review); PD-450 a mismatched certificate, in five arms",
    "and a `green` row whose `provider_scope` is still `null`, while the same row `ungated` passes",
    "with PD-450's five mismatched-certificate arms refused",
    "| PD-52 | a green row with an unresolvable or stale evidence ref, or with a `null` provider scope |",
    "a service-life refusal row typed `exact-long-chaotic-trajectory` | §48.10 (CGR-01; §48.12; BD-059) |",
    "| INV-CLM-08 | ClaimClass is never extended; no claim adopts a class its proposition kind does not match |",
    "an unrequalified tolerance change in either direction (a loosening",
    "| RISK-19 | Coding agents game the gauntlet: an unrequalified tolerance change in either direction, golden",
    "| `domain-enclosure` | `none` | A sound outward-rounded bound",
    "| `refusal` | The class of the refused proposition, where that class's regime is itself a refusal",
    "A refusal gate (`FCHEM-GYM-CHAOTIC-TARGET`, ≡ B3 `FCHEM-REF-304`)",
    "it exists only on `refusal` rows that refuse",
    "`predictive-population-statement`, `domain-enclosure` (R7 review), `refusal` |",
    "predictive population statement, domain enclosure or refusal)",
    "`Pending` (not yet run, a desk check or stale evidence: §50.0's `PENDING`)",
    "unmeasured dispositions `Underpowered`, `Unavailable`, `AwaitingAcquisition` or `OperationallyBlocked`, never",
    "status records with §54.0 rule 7's three fields",
    "no `Pending` or `NotApplicable` arm coerces to `CriterionMet` (G-VV-100)",
    "PD-456's three drifts are rejected",
    "typed once in BD-600's record (§54.0 rule 7; R6X review, ED-21; R7 review): a test disposition from rule 7's closed list",
    "(§54.0 rule 7's three-field record; R7 review). A phase can complete engineering",
    "a summary that drops an obligation are rejected, with PD-456's G-WEDGE-03, G-WEDGE-05 and G-WEDGE-02 drifts",
    "or drops G-WEDGE-02's row 7 |",
    "**DESIGN.** These rows are rendered from §37.5, the one definition of each wedge exit",
    "**Scope (§0.7; R7 review).** CGR-05 governs every gate's acceptance region in this file",
    "every gate's acceptance region sits in the ratchet",
    "A control card tests the evaluator only",
    "longitudinal arm M5 synthetic, M6 physical (BET-550; R7 review) |",
    "Longitudinal arm: no custodian-held sequence by its date makes BET-550 `UNMEASURED-KILLED`",
    "G-GYM-45's longitudinal arm (synthetic, run after G-GYM-44 closes; BET-550; R7 review)",
    "| Month 36 | G-WEDGE-06; G-GYM-45's longitudinal arm (physical; BET-550; R7 review);",
    "A10's longitudinal arm (M5 synthetic, sequenced inside M5 after G-GYM-44 closes",
    "and the R6X review minted BD-675; the ids between BD-193 and BD-300, and between BD-610 and",
    "and R6X's BD-675 included (R7 review)",
    "each new bead takes the next id above the highest id in the §56 tables when it is",
    "| What counts as green | The receipt's `integrity` passes",
    "or a registered invalidation\n  event derives it (INV-WEDGE-03; R7 review).",
    "IntegrityStatus: Pass | Fail { reasons } (§37.0's green test)",
    "| Workflow | Inputs | Outputs | Role or claim form | Refusal codes |",
    "| `journey --check-schema`; the identifier and constant-and-branch lints |",
    "| G-WEDGE-00 | The M0 wedge exit: §37.5 rows 1–9",
    "| G-WEDGE-02 | The M2 wedge exit: §37.5 rows 1–8",
]
gone = [
    "plus the CG0 construction-liveness test |",
    "`null` until the provider's receipt exists, and then every provider-conditioned gate",
    "| `refusal` | `exact-long-chaotic-trajectory` | `NoUsefulBound` |",
    "A refusal gate (FCHEM-REF-304)",
    "it exists only on refusal rows.",
    "`UNMEASURED-KILLED` one of the four that are not measurements",
    "outcomes (`Passed`, `Failed`, `NotRun`",
    "PD-456's two drifts",
    "thresholds sit in the ratchet (G-VV) or in an ADR (all others)",
    "tolerance loosening",
    "touch cooling and stiffness",
    "5-year service-life",
    "plus a PubChem test subset deterministically",
    "CG0 residuals < 1e-10",
    "ids continue after the highest id minted so far (BD-610)",
    "| What counts as green | Every scheduled stage returns an allowed typed outcome.",
    "| Workflow | Inputs | Outputs | Claim class | Refusal codes |",
    "| INV-CLM-08 | ClaimClass is never extended | §6.9 |",
    "PD-450's four mismatched-certificate arms",
    "a mismatched certificate, in four arms",
    "| G-WEDGE-00 | Owner packet sent with workspace approval |",
]

new_once += [
    "**DESIGN.** These rows are rendered from §37.5, the one definition of each wedge exit, and add or drop no obligation",
    "each exit's status is §54.0 rule 7's three-field record. A phase's other exit gates are",
    "§37.5 rows 1–9: a week-1 compile receipt on `nightly-2026-08-31` and at most one asupersync package id in the main lock, exactly one from BD-029 on (row 1)",
    "100% parsed a **TARGET** with each non-parse a typed `FCHEM-IO-*` refusal (row 4)",
    "| Row fallbacks as §37.5 (row 4: target miss recorded; row 5: KILL-WEDGE-01 above 90 s); no M1 crate is created until it passes (KILL-PORT-02) |",
    "§37.5 rows 1–9, labelled \"tooling and PCM thermal handoff proven\" (DR-X2-03): the worker evaluates `PcmComposite`",
    "| Row fallbacks as §37.5: KILL-WK-03 (rows 1, 2, 6, 8), KILL-WEDGE-09 (row 6), KILL-WEDGE-06 (row 8); KILL-VV-01; month-4 tripwire per G-DATA-18 |",
    "§37.5 rows 1–8: J-A-03's cellular scaling returns an endpoint or refuses",
    "| Row fallbacks and the D-003 freeze form as §37.5 (row 1: ranking unscored; row 2: KILL-WK-03; row 3: KILL-WEDGE-12, BET-08); KILL-WEDGE-06 (month-12 arm) |",
    "| G-WEDGE-01 | The M1 wedge exit, \"tooling and PCM thermal handoff proven\" (DR-X2-03): §37.5 rows 1–9 |",
    "minted (BD-675 in this revision), so no id collides (R7 review), and is listed above its first dependent (§56.0).",
    "A required withdrawal lowers evaluation coverage and never turns the journey red (INV-WEDGE-03; R7 review). |",
    "only Fail turns the journey red (R7 review)",
    "the fifth a service-life refusal row typed `exact-long-chaotic-trajectory`, whose twin typed `none` passes (R7 review);",
    "and the same refusal row typed `none` passes | M0 |",
    "changing one mints a new `TaskId` (§25.1,\n`FCHEM-GYM-TASK-MUTATED`; PD-454).",
    "Neither\n       `Pending` nor `NotApplicable` ever counts as `CriterionMet` (G-VV-100; R7 review).",
    "a G-WEDGE-05 record that files OPEN-WEDGE-09's empirical criterion as its engineering exit, and a §50.4 G-WEDGE-02 summary that drops §37.5 row 7",
]
gone += [
    "A required withdrawal lowers coverage and never turns",
    "| G-WEDGE-01 | Claim relabelled \"tooling and PCM thermal handoff proven\" (DR-X2-03): worker receipt and … |",
    "| G-WEDGE-02 | (1) The foam gym ranks held-out MVC-1 foams on touch cooling and … |",
    "minted (BD-675 at the time of writing",
    "the CG0 construction-liveness test |",
    "| D-003 freeze form; KILL-WK-03; KILL-WEDGE-06 (month-12 arm); BET-08 fallback |",
    "outcomes (`Passed`",
    "a test disposition (`CriterionMet`, `CriterionNotMet`, `Underpowered`",
    "| RISK-19 | Coding agents game the gauntlet: tolerance loosening",
    "| PD-52 | a green row with an unresolvable or stale evidence ref | §48.10 |",
    "or files G-WEDGE-05's empirical criterion as its engineering exit | §50.3",
    "with PD-456's G-WEDGE-03 and G-WEDGE-05 drifts as fixtures",
    "| `fchem-vv` + `fchem-gym`; custodian | M4 synthetic; M5–M6 physical | Hidden",
    "A10 physical challenges (M5–M6); franken_threed",
    "| Month 36 | G-WEDGE-06; KILL-RUNG-151",
]

bad = []
for s in new_once:
    n = text.count(s)
    if n != 1:
        bad.append(f"NEW x{n}: {s[:100]!r}")
for s in gone:
    n = text.count(s)
    if n:
        bad.append(f"OLD x{n}: {s[:100]!r}")
for b in bad:
    print(b)
print(f"plan: {PLAN}")
print(f"new strings: {len(new_once)} (each must occur exactly once); replaced strings: {len(gone)} (each must be absent)")
print("ALL OK" if not bad else f"{len(bad)} FAILURES")
sys.exit(0 if not bad else 1)
