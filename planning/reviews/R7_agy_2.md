# R7 Review & K-GOV Audit (`agy_2`)

- **Reviewer:** `agy_2` (Gemini family)
- **Round:** R7 (fresh-eyes governance coherence review + item-by-item audit of K-GOV [Claude] partition: `R01`–`R06`, `ED-21`, `X07`, `ORDER`)
- **Plan baseline audited:** `planning/reviews/snapshots/PLAN_R6X.md` (16,904 lines, v0.8, commit `daa9f03`, byte-identical to `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` at session start; note that the live working tree moved to 16,917 lines during the session while this review was in progress, so every line number, grep count, and verbatim block below is pinned to the frozen `PLAN_R6X.md` snapshot per `MO-07-plan-review-R7.md:8-9`).
- **Companion logs and code verified:** `planning/reviews/R6X_K-GOV_LOG.md`, `planning/reviews/R6X_CONSOLIDATION_LOG.md`, `planning/reviews/R6X_INTEGRATION_BRIEF.md`, `planning/reviews/R6X_deep_review_external.md`, `planning/reviews/R6X_summary_external.md`, `docs/delivery/import_beads.py`, and FrankenSim `crates/fs-evidence/src/claim_class.rs` at pinned rev `fc82b4ab2e`.

---

## 1. Verdict & Steady-State Call

**Verdict: `NOT STEADY`**

**Structural reason:** K-GOV landed the intent, mathematics, and core architecture of all nine assigned R6X items (`ORDER` is fully reflected, and every numerical/statistical decidability statement in `R03`, `R04`, and `ED-21` recomputes cleanly in `python3`). However, **three High findings** sit directly in R6X-added or R6X-touched governance text on M0/M1 foundation beads (`BD-059`, `BD-066`, `BD-600`, `BD-610`), where an implementer or bead-polishing pass would hit unresolvable contradictions before M1 even begins:

1. **`R7-agy_2-01` (High, R01 / `BD-059`):** `§49.1` (`provider_scope: null` fail-closed rule) and stale `X-Exact` CG0 wording (`§48.12:11534`) break M0 seed rows and `§49.2`'s own `J0-touch`/`J0-network` examples, forcing inapplicable gates (e.g., Ewald `CG2-03`, `CG0-*` on `interval-source-fact` and `graph-equivalence`) into `gate_battery`, where `CGR-07` non-deletion and `NotApplicable ≠ Pass` permanently deadlock rows from going `green`.
2. **`R7-agy_2-02` (High, R01 / `BD-059`, `BD-066`):** `§48.12:11516` maps `proposition_kind: refusal` *exclusively* to upstream `claim_class: exact-long-chaotic-trajectory` (`FCHEM-REF-304`), breaking M0 journey `J-B-02` (MR47 service-life refusal) and every non-chaotic refusal row (`§49.4:11858-11860`) — reproducing R01's own defect inside R01's table.
3. **`R7-agy_2-03` (High, R06 + ED-21 + Governance Coherence / `BD-600` → `BD-610`):** `BD-600` (`plan/spec/`) retains a flat 6-variant outcome enum (`Passed`, `Failed`, `NotRun`, `Unavailable`, `NotApplicable`, `Superseded`) that conflicts directly with `§54.0 rule 7` and `BD-610`'s three-field status record (`test_disposition`, `scientific_conclusion`, `portfolio_action`), violating Reconciliation Rule 8 ("Do not create a third status lattice"). Simultaneously, `§54.0 rule 7` omits `Pending` and `NotApplicable` (breaking `G-VV-100` representability) and miscounts "one of the four that are not measurements" across five non-measurement variants.

In addition, **six Medium findings** and **one Low finding** cover incomplete `§50.4` vs `§37.5` wedge-exit reconciliation (`G-WEDGE-00`–`-02` still violate R06's `G-VV-102` single-definition rule), `CGR-05` threshold-requalification contradictions (`§50.5` residue and missing `§0.7` boundaries against sealed pre-analysis plans and `TaskId` objectives), `§38.5`/`§48.12` composition gaps (`EvaluatorQualified` out-of-box synthetic fixtures and missing `domain-enclosure` `proposition_kind`), `X07` (`BET-550`) omission from `§56.6` bead minting and `§54.12` calendar, stale `257`/`BD-610` bead counts in `§56.0`/`§56.6`/`§56.7`, and `INV-WEDGE-03` merge-gating / status-mapping gaps in `§37.0`–`§37.3`.

---

## 2. Job 1 — K-GOV Audit Verdict Table

| Item | Verdict | Where it landed (§ and IDs) | Acceptance test ID(s) | Finding IDs |
|---|---|---|---|---|
| `R01` | `GAP` | §6.2–§6.3 (`PLAN_R6X.md:1051, 1111, 1136`), §6.9 (`INV-CLM-08`, `:1303`), §48.10 (`CGR-01`, `:11445`), §48.12 (`:11473-11541`), §48.16 (`:11649`), §49.0–§49.4 (`:11670-11860`), §51.1 (`KILL-VV-06`, `:12199`), §53.1 (`OPEN-VV-10`, `:12452`), §56.3 (`BD-059`, `:13590`), App. A/K (`:14105, 14203, 16601`) | `G-VV-CGR-01` (`PD-450`), `KILL-VV-06`, `BD-059` | `R7-agy_2-01`, `R7-agy_2-02`, `R7-agy_2-06`, `R7-agy_2-10` |
| `R02` | `GAP` | §0.7 (`:370-371`), §7.7 (`:1410`), §10.3 (`:2166-2168`), §29.7 (`:6352`), §37.2 (`INV-WEDGE-03`, `:8153`), §37.3 (`JourneyReceipt`, `:8173-8175`), §37.7 (`:8395-8396`), §49.4 (`:11857-11858`), §56.3 (`BD-068`, `:13606`), App. K (`:15508, 16604`) | `BD-068` (`PD-453`), `G-CLM-07` (`§10.3` invalidation arm), `G-GYM-45` (`PD-459` arm 2) | `R7-agy_2-09` |
| `R03` | `GAP` | §0.7 (`:371`), §23.5 (`:4876`), §29.6 (`:6292`), §38.5 (`GF-82`, `PD-454`, `:8575-8624`), §38.8 (`:8661-8663`), §50.2 (`G-GYM-50`, `:12052`), §56.4 (`BD-103`, `:13669`), App. J/K (`:15196, 16421, 16605, 16733-16735`) | `G-GYM-50` (`GF-55`, `GF-82`, `PD-155`, `PD-454`), `BD-103` | `R7-agy_2-06` |
| `R04` | `RESIDUE` | §0.7 (`:371`), §25.7 (`:5231-5232`), §48.10 (`CGR-05`, `:11449`), §48.13 (`:11545-11602`), §48.16 (`:11644`), §56.3 (`BD-060`, `:13592`), App. K (`:16602-16603`) | `G-VV-CGR-05` (`PD-56`, `PD-451`, `PD-452`), `BD-060` | `R7-agy_2-05` |
| `R05` | `RESIDUE` | §0.4 item 15 (`:195-197`), §37.0 (`:8068`), §37.2 (`INV-WEDGE-01`, `:8151`), §37.7 (`:8399`), §56.3 (`BD-018`, `:13515`), App. K (`:15491, 15506, 16606`) | `BD-018` (`PD-455`), `INV-WEDGE-01` lints | `R7-agy_2-10` |
| `R06` | `GAP` | §0.7 (`:363-364`), §37.5 (`:8222-8227, 8265, 8273`), §50.3 (`G-VV-102`, `:12105`), §50.4 (`G-WEDGE-03`, `-05`, `:12115, 12117`), §53.1 (`OPEN-WEDGE-09`, `:12458`), §54.7 (`:12817, 12820`), §56.3 (`BD-600`, `:13527`), App. J/K (`:15237, 16127, 16607`) | `G-VV-102` (`PD-456`), `BD-600` | `R7-agy_2-03`, `R7-agy_2-04`, `R7-agy_2-08` |
| `ED-21` | `GAP` | §0.7 (`:372`), §2 (`BET-550`, `:660`), §10.3 (`:2160-2166`), §12.5 (`:2538-2539`), §15.4 (`:3096`), §50.3 (`G-VV-101`, `:12104`), §51.0–§51.1 (`KILL-RUNG-01`, `:12164-12167, 12187`), §54.0 rule 7 (`:12682-12703`), §56.4 (`BD-610`, `:13711`), App. A/K (`:14230, 16609`) | `G-VV-101` (`PD-458`), `BD-610` | `R7-agy_2-03` |
| `X07` | `SUBOPTIMAL` | §2 (`BET-550`, `:660`), §28A.1 (A10, `:6078`), §50.2 (`G-GYM-45`, `:12062`), §51.2 (`:12275-12276`), §54.7–§54.8 (`:12821, 12831`), App. K (`:15357, 15792, 16610`) | `G-GYM-45` longitudinal arm (`PD-459`, `BET-550`) | `R7-agy_2-07` |
| `ORDER` | `FULLY REFLECTED` | §0.7 (safeguard-scope rule, `:365-372`), §50.2 (`G-GYM-40` arm (p), `:12057`), §54.15 (integration order & seven-link trace, `:13056-13059, 13081-13095`), App. K (`PD-457`, `:16608`) | `G-GYM-40` arm (p) (`PD-457`) | None |

---

## 3. Findings Table

| ID | Severity | Job | Item / Section | Problem | Fix |
|---|---|---|---|---|---|
| `R7-agy_2-01` | **High** | Audit | `R01` / §48.12, §49.1, §49.2, §49.3 | `provider_scope: null` fail-closed rule (`§49.1:11686`) and stale `X-Exact` CG0 floor (`§48.12:11534`) reject M0 seed rows and `§49.2` examples (`J0-touch`, `J0-network`, `dsc-integrated-enthalpy`) and permanently deadlock rows via `CGR-07` non-deletion + `NotApplicable ≠ Pass`. | Restrict `provider_scope: null` to `unimplemented`/`ungated` rows checking only unconditional + exactness floors and refusing `green`; derive exact provider-conditioned floor once receipt exists; replace `X-Exact`'s CG0 mandate with kind-matched exact-certificate liveness; add `CG1-02` to `dsc-integrated-enthalpy`. |
| `R7-agy_2-02` | **High** | Audit | `R01` / §48.12, §49.3, §48.10, `BD-059` | `§48.12:11516` maps `proposition_kind: refusal` solely to `exact-long-chaotic-trajectory` (`FCHEM-REF-304`), breaking `J-B-02` (M0 `BD-066`) and all non-chaotic refusal rows (`§49.4:11858-11860`). | Match `refusal` to `exact-long-chaotic-trajectory` only for requested chaotic MD trajectories and otherwise to `none` with local refusal certificate + declared refusal gate; restrict rule 9 and add a 5th `PD-450` arm. |
| `R7-agy_2-03` | **High** | Audit + Review | `R06`, `ED-21` / `BD-600`, `BD-610`, §54.0 rule 7, §37.5 | Dual status lattice between `BD-600` (`Passed/Failed/NotRun/...`) and `§54.0 rule 7` / `BD-610` (`CriterionMet/CriterionNotMet/...`) breaks Reconciliation Rule 8; `§54.0 rule 7` omits `Pending` and `NotApplicable` (breaking `G-VV-100`) and miscounts "four" unmeasured variants out of five. | Unify `plan/spec/` from M0 (`BD-600`) onto `§54.0 rule 7`'s three-field status record; add `Pending` and `NotApplicable` to `test_disposition`; explicitly name the four `UNMEASURED-KILLED` dispositions (`Underpowered`, `Unavailable`, `AwaitingAcquisition`, `OperationallyBlocked`); type `§37.5`'s `status` field to it. |
| `R7-agy_2-04` | **Medium** | Audit | `R06` / §50.4 (`G-WEDGE-00`–`-02`) vs §37.5, `G-VV-102` | `§50.4:12112-12114` still contradicts `§37.5`: adds phantom obligations (`PubChem test subset`, hard `100%` PolyMetriX, `CG0 residuals < 1e-10`), drops required rows (`J-A-02`, `G-DUR-01`, `KILL-RUNG-01`, data searches), and reintroduces banned `"touch cooling"` — violating `G-VV-102`. | Regenerate `§50.4` rows `G-WEDGE-00`–`-02` strictly from `§37.5` (noting §50.4 is a derived summary of §37.5), align `PD-456` to check all seven wedge exits. |
| `R7-agy_2-05` | **Medium** | Review + Audit | `R04` / §50.5, §48.13, §52.2 (`RISK-19`) | `§50.5:12137` contradicts `§48.13` (`thresholds sit in the ratchet (G-VV) or in an ADR (all others)`); `CGR-05` omits `§0.7` scope boundaries against post-unblinding edits to sealed pre-analysis plans (`G-RUNG-13`, `G-CLM-07`) and immutable `TaskSpec` thresholds (`G-GYM-50`); `RISK-19` still says only `"tolerance loosening"`. | Update `§50.5` and `RISK-19` to reflect bidirectional `CGR-05` requalification across all registered gates; add explicit `§0.7` scope exclusions in `§48.13` for sealed pre-analysis plans / active monitors and `TaskId` objectives. |
| `R7-agy_2-06` | **Medium** | Review + Audit | `R03`, `R01` / §38.5, §48.12, §49.1 | (a) `§38.5` leaves ambiguous whether `EvaluatorQualified` synthetic cards may lie outside the admissible design box (colliding with `GF-82` / `PD-454` arm 2) and lacks precedence when clauses are logically incompatible over observable space; (b) `§48.12` has no `proposition_kind` for sound domain-enclosure bounds (A02 / `GF-82` / `G-DATA-90`). | Type `SyntheticEvaluatorFixture` separately from admissible candidates and state clause-wise qualification precedence for intrinsically unsatisfiable tasks in `§38.5`; add `domain-enclosure` (`none`, A02/`G-DATA-90`/`G-GYM-41`/`G-VV-103`) to `§48.12` and `§49.1`. |
| `R7-agy_2-07` | **Medium** | Audit | `X07` / §56.6, §54.12, §50.2 (`G-GYM-45`) | `X07` (`BET-550` / A10 longitudinal arm) is absent from `§56.6` (bead-minting table), `§54.12` (Months 30 & 36), and `G-GYM-45`'s `On fail` column; its M5 entry dependency on `G-GYM-44` (also M5) lacks intra-phase sequencing. | Add `BET-550` / `PD-459` longitudinal arm explicitly to `§56.6`, `§54.12` (Months 30 & 36), and `G-GYM-45` `On fail`, stating the intra-M5 sequence after `G-GYM-44`. |
| `R7-agy_2-08` | **Medium** | Audit | `R06` / §56.0, §56.6, §56.7, §54.16 | Stale bead count `257` (actual `258` after `BD-675`) in `§56.0:13295` and `§56.7:13961`, and stale max ID `BD-610` in `§56.6:13895` (`ids continue after BD-610`), risking ID collision with `BD-675` at M3 bead minting. | Update `257` → `258`, add R6X `BD-675` to `§56.0:13305` and `§54.16:13140`, and update `§56.6:13895` ceiling `BD-610` → `BD-675`. |
| `R7-agy_2-09` | **Medium** | Audit + Review | `R02` / §37.0, §37.1, §37.2–§37.3 (`INV-WEDGE-03`) | `§37.0:8071` and `§37.1:8091` still tie "green / merge-passing" solely to `journey.toml`'s static allow-list, without stating that an `INV-WEDGE-03` invalidation withdrawal with passing `integrity` does not block merge, and `§37.3` does not define `IntegrityStatus` or map stage invalidations into `§54.0 rule 7`. | Bind merge-blocking ("red") in `§37.0`–`§37.1` to `IntegrityStatus::Fail` (unchanged-context regression, unapplied invalidation, stub, or known-answer failure) and define `IntegrityStatus` + `§54.0 rule 7` disposition mapping in `§37.3`. |
| `R7-agy_2-10` | **Low** | Audit | `R01`, `R05` / §36, §47.5, App. K | Residual summary/index labels: `§36:7862` column still titled `Claim class` for transformation roles; `App. K:15381` (`INV-CLM-08`) and `App. K:16116` (`OPEN-VV-10`) omit R01 clauses; `§47.5:10993-10994` omits `INV-WEDGE-01` / `journey --check-schema` lints. | Retitle `§36:7862` column to `Role / claim form`, sync `App. K` rows with `§6.9` and `§53.1`, and add `INV-WEDGE-01` lints to `§47.5`. |

---

## 4. Detailed Findings, Rationale, and Exact Replacements

### `R7-agy_2-01` (High — Job 1 Audit: `R01`)

**Problem & rationale:**
`R01` correctly separates proposition kind, numerical guarantee, empirical permission, and provider applicability (`§48.12`), but two normative clauses in `§48.12` and `§49.1` make M0 bead `BD-059` (`xtask check-chem-claims` with the 13 seed rows + `J0-network`) unimplementable without contradicting the plan:

1. **`provider_scope: null` fail-closed deadlock (`§49.1:11686` vs `§49.2`, `§49.3` rules 1 & 6, `§48.2:11299`, `CGR-07:11451`).**
   `§49.1:11686` specifies that `provider_scope` is "`null` until the provider's receipt exists, and then every provider-conditioned gate of the kind's floor applies (fail-closed)" and also "decides ... whether a kind matches an upstream class". At M0 (`BD-059`), all 14 rows are `unimplemented`/`ungated` with `provider_scope: null` (confirmed verbatim in `§49.2:11717` and `:11736`). Under `§49.3` rule 6 (`gate_battery ⊇` the §48.12 floor):
   - `§49.2`'s own `J0-network` (`plateau-modulus`, `:11734-11746`, `constitutive-evaluation`, `provider_scope: null`, `exactness: ["X-Exact", "X-Est"]`) fails rule 6 because its battery lacks `CG3-05`, `CG3-08`, `CG0-80`, and `CGO-02`.
   - `§49.2`'s own `J0-touch` (`contact-temperature`, `:11715-11726`, `dynamical-observable`, `provider_scope: null`, `claim_class: "none"`) fails rule 6 because `provider_scope: null` cannot distinguish `none` from `long-horizon-mean-load` and even on the `none` branch its battery omits `CG0-02` and `CG0-03`.
   - Worst of all, forcing provider-conditioned gates (such as `CG2-03` Ewald on uncharged TraPPE-UA `md-alkane / sr3-trappe-ua-nvt / liquid-density`, `§49.4:11852`) into `gate_battery` at M0 permanently deadlocks the row: `§48.12:11501` ("Rows may add gates, never remove them") and `§49.3` rule 1 / `CGR-07` (`:11451`, `:11764`) forbid ever removing a gate ID from `gate_battery`, while `§48.2:11299` forbids `AuditVerdict::NotApplicable` from counting as a pass.
2. **Stale `X-Exact` CG0 floor (`§48.12:11534`) & missing `CG1-02` on `J0-touch` DSC (`§49.2:11752`).**
   `§48.12:11534` still requires "the CG0 construction-liveness test" for every `X-Exact` row — residue from `PLAN_R6.md:10204` when `standard-atomic-weight-interval` and `structure-identity` sat under `conserved-quantity`. In `PLAN_R6X.md`, `interval-source-fact` (`CGO-03; CG3-04; CG5-01`, `:11507`) and `graph-equivalence` (`CG3-01; CG3-02; CGX-04; CG5-01`, `:11509`) are both `X-Exact` (`§49.4:11837, 11840`) and deliberately have **no CG0 gate** ("a canonicalization witness, never an energy ledger"). Leaving "plus the CG0 construction-liveness test" on `X-Exact` re-imposes a conservation/CG0 gate on both seed rows via rule 6. Separately, `§49.2:11752` (`dsc-integrated-enthalpy`) declares `X-Consist` (requiring `CG1-02` per `:11535`), yet its listed battery (`CG0-01…04, CG0-09, CG2-01, CG2-02, CG1-03, CG3-10, CG5-01`) omits `CG1-02`.

**Exact change (`PLAN_R6X.md:11534`, `:11686`, `:11752`, `:11798-11803`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§48.12, L11532-11535)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 | Exactness (registry vocabulary, `kitchen_claims.rs:35`) | Additional obligation |
 |---|---|
-| X-Exact | An exact fixture (rational or closed form) plus the CG0 construction-liveness test |
+| X-Exact | An exact fixture (rational or closed form) plus the proposition kind's exact-certificate liveness test (its CG0 identity gate for `algebraic-identity` or `constitutive-evaluation` where applicable; `CGO-03` and `CG3-04` for `interval-source-fact`; `CG3-01`, `CG3-02` and `CGX-04` for `graph-equivalence`) |
 | X-Consist | A CG1 order gate with a declared expected order and an asymptotic range (CG1-02) |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§49.1, L11686)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| `provider_scope` | `{ equations, solver_family, ensemble, boundary, algorithms }`, each a ref into the provider's method card and run receipt, or `null` | §48.12 (R6X review, R01) | Read from the provider, never declared by the row; decides which provider-conditioned floor gates apply and whether a kind matches an upstream class. `null` until the provider's receipt exists, and then every provider-conditioned gate of the kind's floor applies (fail-closed) |
+| `provider_scope` | `{ equations, solver_family, ensemble, boundary, algorithms }`, each a ref into the provider's method card and run receipt, or `null` | §48.12 (R6X review, R01) | Read from the provider, never declared by the row; decides which provider-conditioned floor gates apply and whether a kind matches an upstream class. `null` is permitted only while `implementation_status` is `unimplemented` and `gate` is `ungated`: rule 6 then enforces the kind's unconditional floor, the exactness floor and an allowed `claim_class` for that kind, and refuses `green` (fail-closed). Once the provider's method card and run receipt exist, `provider_scope` is populated and rule 6 derives the exact `claim_class` match and all applicable provider-conditioned floor gates from it; a later change to `provider_scope` that drops an already-recorded gate supersedes the row (`superseded_by`) rather than deleting a gate id |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§49.2, L11750-11753)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 | Journey | Key | Proposition, class / form / exactness | Kind / colour | Battery |
 |---|---|---|---|---|
-| J0-touch | pcm-composite / wk-phase-composite-dsc / dsc-integrated-enthalpy | conservation-law, conserved-quantity / Absolute / X-Consist | Estimate / estimated | CG0-01…04, CG0-09, CG2-01, CG2-02, CG1-03, CG3-10, CG5-01 |
+| J0-touch | pcm-composite / wk-phase-composite-dsc / dsc-integrated-enthalpy | conservation-law, conserved-quantity / Absolute / X-Consist | Estimate / estimated | CG0-01…04, CG0-09, CG2-01, CG2-02, CG1-02, CG1-03, CG3-10, CG5-01 |
 | J0-network | pu-network / sr1b-flory-stockmayer / gel-point | root-enclosure, root-or-event-time / Absolute / X-Exact (exact fixtures) | Enclosure / **estimated** | CG0-01, CG0-11, CG0-12, CG2-01, CG3-07, CG3-11, CG5-02 |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§49.3 rule 6, L11798-11803)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 6. `gate_battery` ⊇ the §48.12 floor generated from the row's `proposition_kind`, numerical guarantee (`numerical_kind`,
    `exactness`, `stochastic_estimand`) and `provider_scope`, with the upstream class floor where the kind matches a
-   class, plus its declared scope gates. A kind or class the map marks unsupported or has no row for, an upstream class
-   on a kind the map does not match it to, a certificate or evidence regime that does not match the kind or class, and
-   a provider-conditioned floor gate dropped on the row's own declaration rather than its provider's receipt are
-   refused (R6X review, R01).
+   class, plus its declared scope gates. While `provider_scope` is `null` (only permitted on `unimplemented`/`ungated`
+   rows; `green` is refused), rule 6 checks the kind's unconditional floor, the exactness floor and an allowed
+   `claim_class` for the kind; once `provider_scope` resolves from the provider's method card and receipt, all
+   applicable provider-conditioned floor gates and the exact `claim_class` match become mandatory (and any later scope
+   change that would remove a recorded gate id supersedes the row via `superseded_by`). A kind or class the map marks
+   unsupported or has no row for, an upstream class on a kind the map does not match it to, a certificate or evidence
+   regime that does not match the kind or class, and a provider-conditioned floor gate dropped on the row's own
+   declaration rather than its provider's receipt are refused (R6X review, R01).
```

---

### `R7-agy_2-02` (High — Job 1 Audit: `R01`)

**Problem & rationale:**
`§48.12:11516` maps `proposition_kind: refusal` exclusively to upstream `claim_class: exact-long-chaotic-trajectory` (`NoUsefulBound`) with mandatory floor `A refusal gate (FCHEM-REF-304)` (`:11529`). Unlike `dynamical-observable` (`:11514`) and `predictive-population-statement` (`:11515`), `refusal` has **no** "only for ...; otherwise `none`" split. Because `§48.12:11501-11503` and `§49.3` rule 6 make the map total and fail-closed, every chemistry refusal row required by `§49.4:11858-11860` ("tack acceptance beyond the screen, chemical compression set, exact chaotic trajectories, service life") and `§37.3:8187` (including M0 journey `J-B-02` in `BD-066`, whose expected output is `Refused(FCHEM-DUR-SERVICE-LIFE)`) hits a direct contradiction:
- Assigning `claim_class: "none"` is rejected by `check-chem-claims` rule 6 (`§48.12:11516` permits only `exact-long-chaotic-trajectory`).
- Assigning `claim_class: "exact-long-chaotic-trajectory"` with floor `FCHEM-REF-304` forces a durability service-life or tack-acceptance refusal to claim it is an MD chaotic-trajectory refusal — directly violating `§48.12:11492` ("A proposition never adopts an evidence class only because that class is the closest variant") and `INV-CLM-08` (`:1303`).

**Exact change (`PLAN_R6X.md:11516`, `:11812`, `:11445`, `:13590`, `:16601`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§48.12, L11516)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| `refusal` | `exact-long-chaotic-trajectory` | `NoUsefulBound` | A specific long MD trajectory requested as a claim | The `exact-long-chaotic-trajectory` floor below |
+| `refusal` | `exact-long-chaotic-trajectory` only for a requested specific chaotic MD trajectory; otherwise `none` | Matched: `NoUsefulBound` (`FCHEM-REF-304`). Otherwise a typed chemistry refusal (`ClaimForm::NoUsefulBound` with its declared `FCHEM-*` code and an `EvidenceActionPlan` or `NoKnownIdentifyingAction`, §7.6, §49.3 rule 15) | Matched: a specific long MD trajectory requested as a claim. Otherwise: service life (MR47, J-B-02), tack acceptance beyond the screen (G-DUR-01), chemical compression set | Matched: the `exact-long-chaotic-trajectory` floor below. Otherwise: the row's declared refusal gate (e.g. G-DUR-01, G-GYM-03, G-CLM-06) with its planted refusal-bypass defect and honest control, plus CG5-01 |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§49.3 rule 9, L11812)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-9. `claim_class: "exact-long-chaotic-trajectory"` is refused as a target; it exists only on refusal rows.
+9. `claim_class: "exact-long-chaotic-trajectory"` is refused as a target and on any non-MD-trajectory refusal row; it exists only on chaotic-trajectory refusal rows (other refusal rows take `claim_class: "none"` under §48.12).
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§48.10 CGR-01, L11445)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| CGR-01 | `check-chem-claims` | `xtask`, `fchem-vv` | All §49.3 rules. The name avoids FrankenSim's `check-claims`, which already means "README hashes/crates/sentinels must exist in code" (`xtask/src/main.rs:37`). Obligations come from the row's proposition kind, numerical guarantee and provider scope (§48.12, rule 6): each of the 13 seed rows passes its kind's floor with its matched certificate through every permitted lifecycle transition, and refuses a deliberately mismatched one (R6X review, R01) | PD-52† a green row with an unresolvable or stale evidence ref (a changed implementation under unchanged test names); PD-450 a mismatched certificate, in four arms: the canonical-graph row carrying a `DiscreteBalanceCertificate` in place of its equivalence witness; the Prony row offering its exact evaluation receipt as the law's physical grant; the Gibson–Ashby row typed `long-horizon-mean-load`; the MD density row without its ensemble gates (CG2-61, CG3-60). Each is refused; the honest Gibson–Ashby row passes rule 6 with no Ewald or ensemble gate | M0 |
+| CGR-01 | `check-chem-claims` | `xtask`, `fchem-vv` | All §49.3 rules. The name avoids FrankenSim's `check-claims`, which already means "README hashes/crates/sentinels must exist in code" (`xtask/src/main.rs:37`). Obligations come from the row's proposition kind, numerical guarantee and provider scope (§48.12, rule 6): each of the 13 seed rows passes its kind's floor with its matched certificate through every permitted lifecycle transition, and refuses a deliberately mismatched one (R6X review, R01) | PD-52† a green row with an unresolvable or stale evidence ref (a changed implementation under unchanged test names); PD-450 a mismatched certificate, in five arms: the canonical-graph row carrying a `DiscreteBalanceCertificate` in place of its equivalence witness; the Prony row offering its exact evaluation receipt as the law's physical grant; the Gibson–Ashby row typed `long-horizon-mean-load`; the MD density row without its ensemble gates (CG2-61, CG3-60); a non-chaotic refusal row (J-B-02 service life) typed `exact-long-chaotic-trajectory`. Each is refused; the honest Gibson–Ashby row passes rule 6 with no Ewald or ensemble gate, and the honest J-B-02 refusal row passes with `proposition_kind: "refusal"` and `claim_class: "none"` | M0 |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§56.3 BD-059, L13590)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| BD-059 | `fchem-claims.json` and `xtask check-chem-claims` | WP-28 | BD-058, BD-023 | §49.1 row schema; M0 seed rows; `green` derived only from candidate-bound `gate_evidence` receipts (dependency, policy, obligation, fixture and scope digests; §49.3 rule 2); CGR-01 fails PD-52 (the stale-evidence negative control: a changed implementation under unchanged test names, or a changed fixture the gate reads) and PD-53; the publish-and-recheck fixture: an exact-revision receipt published out of tree, and an execution-input-digest receipt committed in tree, each stays fresh across the receipt-only commit, and a gate reading an undeclared input is refused digest reuse (R2 review); a row whose kind or class the map marks unsupported, has no map row, carries an upstream class its kind does not match, or carries a mismatched certificate or evidence regime is refused (rule 6), with PD-450's four mismatched-certificate arms refused and the 13 seed rows passing their kind's floor (R6X review, R01); CGR-02 manifest parity; the §49.3 rule 5 conformance test through each pinned consumer's parser (booleans, nested empties, escapes, duplicate keys); planted: a JSON `true` in a flag field is refused, never coerced (PD-253; R3X review, consistency corrections) |
+| BD-059 | `fchem-claims.json` and `xtask check-chem-claims` | WP-28 | BD-058, BD-023 | §49.1 row schema; M0 seed rows; `green` derived only from candidate-bound `gate_evidence` receipts (dependency, policy, obligation, fixture and scope digests; §49.3 rule 2); CGR-01 fails PD-52 (the stale-evidence negative control: a changed implementation under unchanged test names, or a changed fixture the gate reads) and PD-53; the publish-and-recheck fixture: an exact-revision receipt published out of tree, and an execution-input-digest receipt committed in tree, each stays fresh across the receipt-only commit, and a gate reading an undeclared input is refused digest reuse (R2 review); a row whose kind or class the map marks unsupported, has no map row, carries an upstream class its kind does not match, or carries a mismatched certificate or evidence regime is refused (rule 6), with PD-450's five mismatched-certificate arms refused and the 13 seed rows plus the J-B-02 refusal row passing their kind's floor (R6X review, R01); CGR-02 manifest parity; the §49.3 rule 5 conformance test through each pinned consumer's parser (booleans, nested empties, escapes, duplicate keys); planted: a JSON `true` in a flag field is refused, never coerced (PD-253; R3X review, consistency corrections) |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (App. K PD-450, L16601)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| PD-450 | a mismatched certificate: a graph identity with a discrete-balance certificate, an exact Prony evaluation offered as the law's physical grant, the Gibson–Ashby row typed `long-horizon-mean-load`, the MD density row without its ensemble gates | §48.10 (CGR-01; §48.12; BD-059) |
+| PD-450 | a mismatched certificate: a graph identity with a discrete-balance certificate, an exact Prony evaluation offered as the law's physical grant, the Gibson–Ashby row typed `long-horizon-mean-load`, the MD density row without its ensemble gates, a non-chaotic refusal row typed `exact-long-chaotic-trajectory` | §48.10 (CGR-01; §48.12; BD-059) |
```

---

### `R7-agy_2-03` (High — Job 1 Audit: `R06` & `ED-21` + Job 2 Governance Coherence)

**Problem & rationale:**
`BD-600` (M0, `PLAN_R6X.md:13527`) defines the `plan/spec/` Rust/TOML schema for gates, kills, and branches, and `BD-610` (M1, `:13711`, depending directly on `BD-600`) consumes the exact same `plan/spec/` records. Four defects collide at this M0→M1 seam:

1. **Dual status lattice (violates Reconciliation Rule 8, `R6X_INTEGRATION_BRIEF.md:200-204`).** `BD-600` still defines outcomes as the flat 6-variant enum `Passed`, `Failed`, `NotRun`, `Unavailable`, `NotApplicable`, `Superseded` and adds a single `status` field per gate record (`§37.5:8225`, `BD-600:13527`). `§54.0 rule 7` (`:12682-12695`) and `BD-610` (`:13711`) require every gate, kill, and branch record in `plan/spec/` to carry three separate fields (`test_disposition`, `scientific_conclusion`, `portfolio_action`) over a disjoint 7-variant `test_disposition` enum (`CriterionMet`, `CriterionNotMet`, `Underpowered`, `Unavailable`, `AwaitingAcquisition`, `OperationallyBlocked`, `Superseded`). An implementer building `BD-600` at M0 builds a flat `Passed`/`Failed` schema that `BD-610` and `G-VV-101` cannot use without a breaking schema rewrite, and `Failed` reintroduces the exact ambiguity ED-21 was meant to eliminate.
2. **Missing `Pending` and `NotApplicable` in `§54.0 rule 7`.** `§50.0:11895, 11901` and `G-VV-100` (`:12103`) require `PENDING` (unrun / desk check / stale receipt; never coerces to pass) and `NotApplicable` (branch- or coverage-excluded arm; never counts as pass, `§48.2:11299`). Neither exists in `§54.0 rule 7`'s closed `test_disposition` list (`:12683-12685`).
3. **Internal off-by-one count in `§54.0 rule 7:12686`.** The text states "`UNMEASURED-KILLED` [records] one of the four that are not measurements", yet `test_disposition` lists **five** variants besides `CriterionMet`/`CriterionNotMet` (`Underpowered`, `Unavailable`, `AwaitingAcquisition`, `OperationallyBlocked`, `Superseded`) and never states that `Superseded` is excluded from `UNMEASURED-KILLED`.
4. **Untyped `status` field in `§37.5:8225`.** `§37.5` names `status` as one of each gate record's five fields without binding it to `§54.0 rule 7`'s three-field status record.

**Exact change (`PLAN_R6X.md:8222-8226`, `:12682-12688`, `:13527`, `:13711`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§37.5, L8222-8226)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 **DESIGN (one definition per gate; R6X review, R06).** This table is the one definition of each wedge exit. §50.4,
 §54 and every other summary are rendered from it and add no obligation. Each gate record keeps separate fields:
 **engineering completion** (the numbered rows), **empirical test** (the registered risk or utility criterion, or OPEN),
-**allowed claim effects** (what a pass permits and what the default permits without one), **fallback** and **status**.
+**allowed claim effects** (what a pass permits and what the default permits without one), **fallback** and **status**
+(§54.0 rule 7's three-field record: `test_disposition`, `scientific_conclusion` and `portfolio_action`).
 A phase can complete engineering while reporting no empirical grant.
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§54.0 rule 7, L12682-12687)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
    - *Status (R6X review, ED-21).* Each result carries three separate fields, and none is ever relabelled as another:
-     - **test disposition**, exactly one of `CriterionMet`, `CriterionNotMet` (a measured failure to meet the
-       registered criterion), `Underpowered`, `Unavailable` (no eligible data or host), `AwaitingAcquisition`,
-       `OperationallyBlocked` or `Superseded`. These refine rule 3's records: `MEASURED-MISS` records a
-       `CriterionNotMet` disposition, and `UNMEASURED-KILLED` one of the four that are not measurements;
+     - **test disposition**, exactly one of `CriterionMet`, `CriterionNotMet` (a measured failure to meet the
+       registered criterion), `Pending` (not yet run, desk check or stale evidence; maps §50.0's `PENDING` and never
+       coerces to `CriterionMet`), `NotApplicable` (arm excluded by claimed coverage or branch scope; never counts as
+       `CriterionMet`, §48.2), `Underpowered`, `Unavailable` (no eligible data or host), `AwaitingAcquisition`,
+       `OperationallyBlocked` or `Superseded`. These refine rule 3's records: `MEASURED-MISS` records a
+       `CriterionNotMet` disposition, and `UNMEASURED-KILLED` records one of the four unmeasured-kill dispositions
+       (`Underpowered`, `Unavailable`, `AwaitingAcquisition` or `OperationallyBlocked`), never `Pending`,
+       `NotApplicable` or `Superseded`;
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§56.3 BD-600, L13527)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| BD-600 | The typed plan specification, `xtask plan check` and `xtask plan render` (§56.7 item 6; ADR-113, ADR-117; R3X review, AR17, AR22) | WP-27 | BD-017, BD-016 | `plan/spec/` holds typed records for gates, kills, OPEN items, ADRs, beads with edges, branch conditions, outcomes (`Passed`, `Failed`, `NotRun`, `Unavailable`, `NotApplicable`, `Superseded`, each with evidence and scope), allowed claim effects, required evidence, version ranges and resource units. `xtask plan check` is the plan compiler: it rejects unsatisfiable phase obligations, an obligation with no producer, contradictory version ranges and conflicting resource units (G-VV-102). It is also the phase evaluator: it generates each gate's required arms from claimed host coverage, so a single-ISA and a dual-ISA manifest each yield their permitted claims, outstanding obligations and exit status, and no `PENDING` coerces to `PASS` (G-VV-100). `xtask plan render` regenerates the §50–§53 registers, the summary counts, Appendix K and the other repeated registers that §56.7 item 6 names, from the refusal catalogue to the work-package register (R3X review, AR22). Each gate record keeps separate fields for engineering completion, empirical test, allowed claim effects, fallback and status, and has exactly one defining source; a rendered summary that adds or drops an obligation is rejected (§37.5; R6X review, R06). Unit tests per check; property test: render then parse is the identity on the spec; planted: the AR05, AR14 and AR17 contradictions and an orphan obligation are each rejected, and PD-456's two drifts are rejected and then regenerated cleanly from §37.5: a §50.4 G-WEDGE-03 summary that adds the ≥ 3× compute condition as an exit row, and a G-WEDGE-05 record that files OPEN-WEDGE-09's empirical criterion as its engineering exit; honest: a phase whose engineering completion passes with its empirical test OPEN renders as engineering-complete with no empirical grant; e2e: the M0 exit record rendered from the spec, logged. BD-600 lands at M0, before the month-3 branch (BD-610 → BD-123) |
+| BD-600 | The typed plan specification, `xtask plan check` and `xtask plan render` (§56.7 item 6; ADR-113, ADR-117; R3X review, AR17, AR22) | WP-27 | BD-017, BD-016 | `plan/spec/` holds typed records for gates, kills, OPEN items, ADRs, beads with edges, branch conditions, status outcomes using §54.0 rule 7's single three-field status record (`test_disposition` in `{CriterionMet, CriterionNotMet, Pending, NotApplicable, Underpowered, Unavailable, AwaitingAcquisition, OperationallyBlocked, Superseded}`, `scientific_conclusion` in `{Inconclusive, EvidenceOfNoMaterialBenefit, CounterexampleFound, Disproven}`, `portfolio_action` in `{Continue, Stop, Shelve, Reopen}`, each with evidence and scope; no separate `Passed`/`Failed`/`NotRun` lattice), allowed claim effects, required evidence, version ranges and resource units. `xtask plan check` is the plan compiler: it rejects unsatisfiable phase obligations, an obligation with no producer, contradictory version ranges and conflicting resource units (G-VV-102). It is also the phase evaluator: it generates each gate's required arms from claimed host coverage, so a single-ISA and a dual-ISA manifest each yield their permitted claims, outstanding obligations and exit status, and no `Pending` or `NotApplicable` coerces to `CriterionMet` (G-VV-100). `xtask plan render` regenerates the §50–§53 registers, the summary counts, Appendix K and the other repeated registers that §56.7 item 6 names, from the refusal catalogue to the work-package register (R3X review, AR22). Each gate record keeps separate fields for engineering completion, empirical test, allowed claim effects, fallback and status (§54.0 rule 7's three-field record), and has exactly one defining source; a rendered summary that adds or drops an obligation is rejected (§37.5; R6X review, R06). Unit tests per check; property test: render then parse is the identity on the spec; planted: the AR05, AR14 and AR17 contradictions and an orphan obligation are each rejected, and PD-456's drifts across all seven wedge exits are rejected and then regenerated cleanly from §37.5 (including a §50.4 G-WEDGE-03 summary that adds the ≥ 3× compute condition as an exit row, and a G-WEDGE-05 record that files OPEN-WEDGE-09's empirical criterion as its engineering exit); honest: a phase whose engineering completion passes with its empirical test OPEN renders as engineering-complete with no empirical grant; e2e: the M0 exit record rendered from the spec, logged. BD-600 lands at M0, before the month-3 branch (BD-610 → BD-123) |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§56.4 BD-610, L13711)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| BD-610 | Scoped consequences and the evidence-dependency query (§54.0 rule 7; ADR-114; R3X review, AR19) | WP-37 | BD-600, BD-073 | Every gate, kill and branch record in the plan specification carries its `(hypothesis, operation, material family, observable, domain, intended use)` scope and three separate status fields (§54.0 rule 7; R6X review, ED-21): a test disposition (`CriterionMet`, `CriterionNotMet`, `Underpowered`, `Unavailable`, `AwaitingAcquisition`, `OperationallyBlocked` or `Superseded`), a scientific conclusion (`Inconclusive`, `EvidenceOfNoMaterialBenefit`, `CounterexampleFound` or `Disproven`, each under its stated condition) and a portfolio action (`Continue`, `Stop`, `Shelve` or `Reopen` with conditions). `xtask plan check --consequences <event>` propagates an event only along evidence dependencies. Unit tests on propagation; property test: an event never reaches a node outside its dependency closure; planted: removing only the PU-series dataset blocks PU-network qualification while PCM thermal and crystallization rows (BD-148, BD-169, BD-400) and coating-transport rows (BD-190, BD-353) still schedule, and a measured failure of one law names exactly its requalification set; the rule-7 fixture (63 per arm, observed 0.20) records `CriterionNotMet`, `Inconclusive`, `Stop`, and its observed −0.10 twin records `EvidenceOfNoMaterialBenefit`; PD-15's deterministic mass-closure violation records `CounterexampleFound`; PD-458, a status map that sends every `CriterionNotMet` to `Disproven` or infers `EvidenceOfNoMaterialBenefit` from the planned power alone, is rejected; e2e: the month-3 scenarios evaluated and logged (G-VV-101) |
+| BD-610 | Scoped consequences and the evidence-dependency query (§54.0 rule 7; ADR-114; R3X review, AR19) | WP-37 | BD-600, BD-073 | Uses BD-600's single `plan/spec/` three-field status record (§54.0 rule 7; R6X review, ED-21: `test_disposition` in `{CriterionMet, CriterionNotMet, Pending, NotApplicable, Underpowered, Unavailable, AwaitingAcquisition, OperationallyBlocked, Superseded}`, `scientific_conclusion` in `{Inconclusive, EvidenceOfNoMaterialBenefit, CounterexampleFound, Disproven}`, `portfolio_action` in `{Continue, Stop, Shelve, Reopen}`) and binds every gate, kill and branch record to its `(hypothesis, operation, material family, observable, domain, intended use)` scope. `xtask plan check --consequences <event>` propagates an event only along evidence dependencies. Unit tests on propagation; property test: an event never reaches a node outside its dependency closure; planted: removing only the PU-series dataset blocks PU-network qualification while PCM thermal and crystallization rows (BD-148, BD-169, BD-400) and coating-transport rows (BD-190, BD-353) still schedule, and a measured failure of one law names exactly its requalification set; the rule-7 fixture (63 per arm, observed 0.20) records `CriterionNotMet`, `Inconclusive`, `Stop`, and its observed −0.10 twin records `EvidenceOfNoMaterialBenefit`; PD-15's deterministic mass-closure violation records `CounterexampleFound`; PD-458, a status map that sends every `CriterionNotMet` to `Disproven` or infers `EvidenceOfNoMaterialBenefit` from the planned power alone, is rejected; e2e: the month-3 scenarios evaluated and logged (G-VV-101) |
```

---

### `R7-agy_2-04` (Medium — Job 1 Audit: `R06`)

**Problem & rationale:**
`§37.5:8222-8223` (R06) declares `§37.5` the single definition of every wedge exit and specifies that "`§50.4`, `§54` and every other summary are rendered from it and add no obligation", enforced by `G-VV-102` (`BD-600`). K-GOV reconciled only the two rows named as examples in R6X (`G-WEDGE-03` and `G-WEDGE-05`), leaving **three** other rows in the same 7-row `§50.4` table (`G-WEDGE-00`, `G-WEDGE-01`, `G-WEDGE-02`) in violation of `G-VV-102`:

- **`G-WEDGE-00` (`§50.4:12112` vs `§37.5:8231-8240`):** adds obligations absent from `§37.5` (`plus a PubChem test subset`, hard `100%` PolyMetriX parse instead of `§37.5` row 4's `TARGET` with `target miss recorded` fallback, `G-WK-00 receipt`, `method-keyed Tg model (C124)`, and `29 gates live` — the last three are separate M0 gates in `§50.1`/`§48.14`/`BD-075`, not wedge rows); drops `§37.5` row 9's data searches (`DR-X2-04`, `DR-X2-17`), row 6's `A-1`/`A-2`/`A-9` + `G-VV-CGR-03`, and row 7's `J-B-02`.
- **`G-WEDGE-01` (`§50.4:12113` vs `§37.5:8241-8250`):** adds `CG0 residuals < 1e-10` (absent from `§37.5`, and wrong for exact CG0 gates whose bound is `0` and `CG0-02` whose bound is `1e-11`); drops `§37.5` row 2 (known answers `GF-01`/`02a`/`02b`/`03`/`11`/`54`), row 5 (separate touch/latent scoring, no `"cooling"`), row 6 (`F-E2`), row 8 (`≥ 3` protocols), and row 9 (`--json` passport & `KILL-WEDGE-10`).
- **`G-WEDGE-02` (`§50.4:12114` vs `§37.5:8251-8259`):** drops `§37.5` row 1's cellular scaling and composite `k` bounds, all of row 2 (`J-A-02` capsule population `GF-60` + `fchem-laws` supercooling + `PROT-DSC-02`), all of row 6 (three state variables + `G-DUR-01`), and all of row 7 (`KILL-RUNG-01` K1 dated disposition); writes `"touch cooling"` (violating `OPEN-OWN-05` / `§37.5` G-WEDGE-01 row 5 and G-WEDGE-02 row 1's `"touch and stiffness"`) and `"5-year service-life"` instead of `"N-year service life"`.

Rated **Medium** (not High) because `§37.5:8222` already resolves precedence and locally determines the fix.

**Exact change (`PLAN_R6X.md:12108-12115`, `:16607`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§50.4, L12108-12115)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 ### 50.4 Wedge exits (B5 G-FC-0…4, relabelled and amended; R1 §3.2)
+
+Derived summary rendered from §37.5 (the one defining source; adds and drops no obligation, G-VV-102; R6X review, R06). Non-wedge phase gates (e.g. G-WK-00, G-ID-02, the §48.14 G-VV count) sit in §50.1–§50.3 and §54.2–§54.8.
 
 | ID | Phase, date | Pass criterion | On fail |
 |---|---|---|---|
-| G-WEDGE-00 | M0, month 2 | Owner packet sent with workspace approval; Tier A pins and G-SUB-01…03 green; G-WK-00 receipt; method-keyed Tg model (C124); licence firewall (G-DATA-06: planted packs rejected 100%); claim/admit core (`Verified` for model-free enclosures, `Validated` deny-all; §7.1); `fchem-molgraph` parses 100% of PolyMetriX's 7,367 PSMILES plus a PubChem test subset deterministically; an fs-matdb round trip replays bit-identically; incremental test build ≤ 60 s; 29 gates live (§48.14); the worker-free journey runs on every merge (D-002) | No M1 crate is created until it passes (KILL-PORT-02) |
-| G-WEDGE-01 | M1, month 6 | Claim relabelled "tooling and PCM thermal handoff proven" (DR-X2-03): worker receipt and replay (G-WK-01); an unsupported assay refused (G-WK-03); a same-recipe history collision (G-ID-01); `J0-touch` and the coating refusal journey on one contract; Tg and PCM metrics as **correctness** gates (Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global / ≤ 25 K in-family; PCM T_m/ΔH_f ranking ρ ≥ 0.85; TARGET); CG0 residuals < 1e-10; same-ISA replay of scientific digests (G-WK-06); E2E receipt fresh at HEAD. On a fallback branch the gate record publishes the selected branch, its supported protocols, and the expected, executed and deferred gate IDs from the branch manifest (§56.7); the worker fallback closes the gate only as "tooling proven" (§37.5 rows 1, 2, 6 and 8; R2, R3 review) | KILL-WK-03, KILL-WEDGE-06, KILL-VV-01; month-4 tripwire per G-DATA-18 |
-| G-WEDGE-02 | M2, month 12 | (1) The foam gym ranks held-out MVC-1 foams on touch cooling and stiffness, beating NULL-0/1/2; (2) the coating screen reaches ≥ 80% pairwise ordinal accuracy **on the frozen subset of pairs NULL-R cannot decide** (DR-X2-08) with a powered edge over the predictive baseline, NULL-R's deferrals compared only under §25.5's registered costs, and refuses every planted "5-year service-life" query with a typed MR47 refusal; (3) the anti-exploitation suite catches 100% of planted gaming candidates; (4) both flagship journeys run on one CLI/MCP surface with fresh receipts. Under the D-003 freeze or KILL-WK-03 the §37.5 freeze and fallback forms apply, each with the receipt producer BD-143's branch manifest names; the MR47, integrity and surviving CLI/MCP checks stay live on every branch (§56.5; R2 review) | D-003 freeze form; KILL-WK-03; KILL-WEDGE-06 (month-12 arm); BET-08 fallback |
+| G-WEDGE-00 | M0, month 2 | §37.5 rows 1–9: week-1 compile receipt on `nightly-2026-08-31` and at most one asupersync id in main (row 1); licence firewall rejects 100% of planted NC-ND, quarantine-tier and unlicensed packs (row 2); fs-matdb pack round trip replays bit-identically (row 3); PolyMetriX PSMILES (`10.5281/zenodo.15210035`) parse deterministic over two runs with zero panics, **TARGET** 100% (row 4); incremental test build ≤ 60 s **TARGET** (row 5); `fchem-admit` `Verified` enclosure-only, A-1 refusal arm, A-2, A-9 and G-VV-CGR-03 live (row 6); J-B-01 stoichiometry and J-B-02 run every merge with fresh receipts (row 7); M0 crate list dependency-closed and KILL-PORT-02 not fired (row 8); week-1 owner packet sent and DR-X2-04/DR-X2-17 data searches reported (row 9) | Row fallbacks as §37.5 (KILL-WEDGE-01 on row 5; target miss recorded on row 4); no M1 crate created until it passes (KILL-PORT-02) |
+| G-WEDGE-01 | M1, month 6 | §37.5 rows 1–9, label "tooling and PCM thermal handoff proven" (DR-X2-03): worker `PcmComposite`/fs-thermal run for J-A-01 after G-WK-01 with same-ISA replay (row 1); known answers GF-01, GF-02a, GF-02b, GF-03, GF-11, GF-54 (row 2); unsupported assays refused (virtual PROT-TACK-01, DMA through Tg; row 3); wet→hot ≠ hot→wet collision detected (G-ID-01; row 4); contact transient and latent capacity scored separately, neither called "cooling" (row 5); F-E2 (±25% on ≥ 5 PCM benchmarks) scored when worker and benchmarks exist (row 6); Tg and PCM metrics as **correctness** gates (Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global / ≤ 25 K in-family; PCM T_m/ΔH_f ranking ρ ≥ 0.85; TARGET; row 7); ≥ 3 virtual-experiment protocols end to end with fresh receipts (row 8); both J0 journeys emit CLI `--json` with claim passport and no crate frozen by KILL-WEDGE-10 (row 9). On a fallback branch the gate record publishes the branch manifest (§56.7); KILL-WK-03 closes only as "tooling proven" (§37.5 rows 1, 2, 6, 8) | Row fallbacks as §37.5 (KILL-WK-03, KILL-WEDGE-09, KILL-WEDGE-06); KILL-VV-01; month-4 tripwire G-DATA-18 |
+| G-WEDGE-02 | M2, month 12 | §37.5 rows 1–8: J-A-03 cellular scaling endpoint-or-refuse, composite k brackets Maxwell–Eucken, held-out MVC-1 foams ranked on touch and stiffness beside NULL-0/1/2 (row 1); J-A-02 capsule population GF-60 (or BD-400 shelved form), supercooling fixture with G-RUNG-61 scalar-reduction gate, PROT-DSC-02 end to end (row 2); J-B-04 coating screen ≥ 80% pairwise ordinal accuracy (**TARGET**) on frozen rule-undecidable pairs with powered edge over predictive baseline and NULL-R per §25.5 (row 3); 100% of planted "N-year service life" queries return typed MR47 refusal (row 4); anti-exploitation suite catches 100% of planted gaming candidates (row 5); coating three state variables and G-DUR-01 equal-G′ indeterminacy (row 6); KILL-RUNG-01 (K1) dated §15.4 disposition (row 7); both flagship journeys on one CLI/MCP surface with fresh receipts (row 8). Under D-003 freeze or KILL-WK-03 the §37.5 freeze/fallback forms apply through BD-143's branch manifest | Row fallbacks and D-003 freeze form as §37.5; KILL-WK-03; KILL-WEDGE-06 (month-12 arm); KILL-WEDGE-12 (BET-08) |
 | G-WEDGE-03 | M3, month 18 | §37.5 rows 1–5: the MD per-slot admission decision recorded (G-RUNG-06 on SR3); the mechanism-change detector catches a planted, powered and identifiable two-mechanism non-Arrhenius shift with ≥ 90% power and ≤ 5% false positives (G-DUR-02 arm (b); the C141 hot window stays a low-power fixture); MVC-2 scoped validation (L4 assimilation passes planted truth plus a real MVC-2 holdout) if OPEN-OWN-06 funds one, else NoClaim at L4; J-A-04 compression-set discrimination; J-B-05 MechanismDiscrimination. Reported **TARGET**, not an exit condition: multi-fidelity escalation at ≥ 3× compute at matched top-k recall (R6X review, R06) | Lanes frozen per KILL-RUNG-02; row fallbacks as §37.5 |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (App. K PD-456, L16607)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| PD-456 | a summary that adds the ≥ 3× compute condition to G-WEDGE-03, or files G-WEDGE-05's empirical criterion as its engineering exit | §50.3 (G-VV-102; BD-600; §37.5) |
+| PD-456 | a §50.4 summary across G-WEDGE-00…06 that adds or drops an obligation from §37.5 (including adding ≥ 3× compute to G-WEDGE-03, adding a PubChem subset to G-WEDGE-00, or filing G-WEDGE-05's empirical criterion as its engineering exit) | §50.3 (G-VV-102; BD-600; §37.5) |
```

---

### `R7-agy_2-05` (Medium — Job 2 Governance Coherence + Job 1 Audit: `R04`)

**Problem & rationale:**
1. **Surviving contradiction (`§50.5:12137`).** `§50.5` still asserts `thresholds sit in the ratchet (G-VV) or in an ADR (all others)`, contradicting `§48.13:11545-11549` ("One file, owned by `fchem-vv`, read by every gate (INV-VV-02)... `statistical` (the acceptance region of a `StochasticOperatingCharacteristic` or `EmpiricalValidation` gate, §48.2)") and `§25.7:5231-5232` (routing gym statistical threshold changes to `CGR-05`).
2. **Missing `§0.7` safeguard-scope boundaries in `§48.13` (`CGR-05`).** Applying `§0.7` ("A safeguard states its scope") to `CGR-05` across `G-CLM-07`, `G-GYM-50`, and `G-RUNG-13` (see §5 below) exposes two threshold classes that must **never** be mutated via an in-place `fchem-gate-tolerances.toml` history row even with valid nominal operating characteristics:
   - **Sealed pre-analysis plans and active monitors (`G-RUNG-13` §15.4, `G-CLM-05` §10.5, `G-CLM-07` §10.3):** editing a statistical region after outcome access on a sealed cohort or mid-stream on an active monitor breaches preregistration and α-spending (`INV-CLM-81`). `CGR-05` requalification applies only prospectively to a new sealed design or fresh α-spent monitor segment.
   - **Product task objectives (`G-GYM-50` §38.5):** requirement thresholds (`Q_min`, `T_max`, `f_min`) live in `TaskSpec` (`TaskId`), never in `fchem-gate-tolerances.toml`; changing one mints a new `TaskId` with a recorded unmet function (`FCHEM-GYM-TASK-MUTATED`, `PD-454` arm 3).
3. **One-directional residue in `RISK-19` (`§52.2:12352`, `App. K:16207`).** Still says only `"tolerance loosening"`, whereas `§48.16:11644` was updated to include unjustified tightening below the error enclosure or narrowing a statistical region until honest code fails.

**Exact change (`PLAN_R6X.md:11590-11598`, `:12136-12138`, `:12352`, `:16207`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§48.13, L11590-11598)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 - a `statistical` region change in either direction needs a new qualification record computed for the new region:
   its null and alternative operating characteristics, dependence assumptions and multiplicity treatment (§48.2,
   CGR-80). **Computed (python3).** With K ~ Binomial(500, 0.01), an honest gate's miss count at its registered rate,
   accepting K ≤ 11 falsely rejects it with probability 0.0052080443; "tightening" to K ≤ 5 raises that to 0.3840378682
   with nothing in the implementation changed, so that change fails requalification (PD-451). With this fixture's
   registered characteristics (honest false rejection ≤ 0.01; detection ≥ 0.80 at a 3× defect rate, 0.03), K ≤ 11
   gives 0.0052 and 0.8193; K ≤ 12, a loosening, fails on detection (0.7362); and a change to 1,000 seeds with
   K ≤ 18 is admitted on its recomputed record (0.0069 and 0.9881).
+
+**Scope (§0.7).** CGR-05 governs gate acceptance regions in `fchem-gate-tolerances.toml` (for G-VV and non-G-VV
+statistical gates alike; §25.7). It never authorizes (a) a retroactive edit to a sealed pre-analysis plan after outcome
+access (G-RUNG-13, G-CLM-05) or a mid-stream threshold change on an active monitor (G-CLM-07, INV-CLM-81) — any such
+requalification applies only prospectively to a new sealed design or fresh α-spent segment — or (b) an in-place edit to
+a product task's objective thresholds (G-GYM-50, §38.5), which live in `TaskSpec` and always mint a new `TaskId`
+(PD-454 arm 3).
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§50.5, L12136-12138)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 - **Liveness rot:** a gate with no owner crate, or a threshold that drifts to fit the result. Gates go live only in
-  the PR that creates their owner (D-013); thresholds sit in the ratchet (G-VV) or in an ADR (all others).
+  the PR that creates their owner (D-013); gate acceptance regions sit in `fchem-gate-tolerances.toml` under CGR-05
+  bidirectional requalification (§48.13), with an ADR where a non-G-VV policy or empirical design changes prospectively.
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§52.2 RISK-19, L12352)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| RISK-19 | Coding agents game the gauntlet: tolerance loosening, golden re-freeze, deletion, or weakening a mis-declared gate | B6 §5.7 | CGR-05/07 hits; ratchet history | Ratchet; non-deletion; fix declarations, never delete | High |
+| RISK-19 | Coding agents game the gauntlet: unrequalified tolerance changes (loosening, tightening below the error enclosure or narrowing a statistical region), golden re-freeze, deletion, or weakening a mis-declared gate | B6 §5.7; R6X R04 | CGR-05/07 hits; ratchet history | Bidirectional CGR-05 requalification; non-deletion; fix declarations, never delete | High |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (App. K RISK-19, L16207)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| RISK-19 | Coding agents game the gauntlet: tolerance loosening, golden re-freeze, deletion, or weakening … | §52.2 |
+| RISK-19 | Coding agents game the gauntlet: unrequalified tolerance changes (either direction), golden re-freeze, deletion … | §52.2 |
```

---

### `R7-agy_2-06` (Medium — Job 2 Governance Coherence + Job 1 Audit: `R03` & `R01`)

**Problem & rationale:**
Composing `§38.5` (`G-GYM-50` / `R03`) with `§48.12` (`R01`) and `§31.8` (`G-DATA-90`) reveals two specification gaps:

1. **`EvaluatorQualified` vs `InfeasibilityCertified` precedence and out-of-box synthetic cards (`§38.5:8578-8591`, `GF-82:8617-8624`).**
   `§38.5:8578-8582` requires at least one card ("synthetic allowed") to pass the requirement and every counter jointly to achieve `EvaluatorQualified`, else `FCHEM-GYM-EVALUATOR-UNQUALIFIED`. In `GF-82`, the `Q ≥ 80 kJ/m²` task is `InfeasibilityCertified` over the design box (`w ≤ 0.4`, `Q ≤ 60 kJ/m²`), while `PD-454` arm 2 forbids offering an out-of-box `w = 0.7` card (`Q = 97.5 kJ/m²`) as a feasibility witness. `§38.5` never states that (i) an `EvaluatorQualified` fixture is a typed `SyntheticEvaluatorFixture` (observable/property record allowed to sit outside the design box solely to test evaluator clauses, never admissible as a `FeasibilityWitnessed` candidate), and (ii) when a task's requirement and counter clauses have empty intersection over observable space itself (e.g. `T_c ≤ 30 °C` and `T_c ≥ 35 °C`), each clause is qualified individually on synthetic observable records and the task emits `InfeasibilityCertified` (`FCHEM-GYM-TASK-UNSATISFIABLE`) rather than `FCHEM-GYM-EVALUATOR-UNQUALIFIED`.
2. **Missing `proposition_kind` for sound domain-enclosure bounds in `§48.12`.**
   `§48.12:11505-11516` defines a closed 10-kind table under a total fail-closed rule (`:11501-11503`), and `§49.0:11674` requires every emitted number to hold a registry row. None of the 10 kinds represents a certified global bound over a design/composition domain (such as `GF-82`'s `Q ≤ 60 kJ/m²` upper bound, `§31.8` `G-DATA-90` nonlinear composition enclosures, or A02 `G-GYM-41` feasibility/infeasibility certificates). It is not `refusal` (it emits a certified numeric bound with premises), not `algebraic-identity` (it is a box optimization inequality), not `constitutive-evaluation` (point evaluation), and not `root-enclosure` (no root is enclosed). Adding `domain-enclosure` as the 11th `proposition_kind` closes this gap cleanly without misclassifying A02/ED-01/R03 certificates.

**Exact change (`PLAN_R6X.md:8578-8588`, `:11515-11517`, `:11685`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§38.5, L8578-8588)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 - **`EvaluatorQualified`:** the requirement and every paired counter-requirement are implemented correctly, shown on
-  synthetic and known control cards: at least one card, synthetic allowed, passes the requirement and every counter
-  together; each counter is shown to bind by a card, synthetic allowed, that passes the requirement and fails that
-  counter; a reversed or mis-declared clause (PD-155) is caught. A task whose evaluator is not qualified runs no
-  campaign (`FCHEM-GYM-EVALUATOR-UNQUALIFIED`).
+  `SyntheticEvaluatorFixture` or known control cards: at least one card passes the requirement and every counter
+  together, and each counter is shown to bind by a card that passes the requirement and fails that counter; a reversed
+  or mis-declared clause (PD-155) is caught. A `SyntheticEvaluatorFixture` tests evaluator logic over observable space
+  only (it may lie outside the admissible design box, e.g. for an `InfeasibilityCertified` task such as GF-82's
+  80 kJ/m² arm, and is refused by type as a `FeasibilityWitnessed` candidate, PD-454 arm 2). Where the requirement and
+  counter clauses have empty intersection over observable space itself, each clause is qualified individually on
+  synthetic observable records and the task reports `EvaluatorQualified` together with `InfeasibilityCertified`
+  (`FCHEM-GYM-TASK-UNSATISFIABLE`), not `FCHEM-GYM-EVALUATOR-UNQUALIFIED`. A task whose evaluator is not qualified runs
+  no campaign (`FCHEM-GYM-EVALUATOR-UNQUALIFIED`).
 - **A feasibility status,** exactly one of `FeasibilityWitnessed` (a real catalogue or measured candidate, or a
   mathematically certified admissible one, satisfies the requirement and every counter jointly),
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§48.12, L11515-11516; note R7-agy_2-02 also amends L11516)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 | `predictive-population-statement` | `duty-cycle-reliability` only for reliability over a declared duty-cycle population; otherwise `none` | Matched: `SequentialRareEventStatistics`. Otherwise the registered §10.5 design under a `PredictiveGuarantee` | DUR4; a population success fraction | Matched: the `duty-cycle-reliability` floor below. Otherwise the §10.5 design gates (G-CLM-05) |
+| `domain-enclosure` | `none` | A certified outward-rounded enclosure bound over a declared recipe, route or duty box with explicit premises and `ExpressionClassCertificate` where composition enters (§31.8, §38.5, §28A A02) | Realized-composition interval bounds (G-DATA-90); feasibility/infeasibility box bounds (GF-82, G-GYM-41, G-GYM-50) | G-VV-103 (`CertifiedEnclosure`); G-DATA-90 where composition enters; G-GYM-41 (A02) or G-GYM-50 (`GF-82`) for task-feasibility bounds; CG5-01 |
 | `refusal` | `exact-long-chaotic-trajectory` | `NoUsefulBound` | A specific long MD trajectory requested as a claim | The `exact-long-chaotic-trajectory` floor below |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§49.1, L11685)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| `proposition_kind` | `interval-source-fact`, `algebraic-identity`, `graph-equivalence`, `constitutive-evaluation`, `conservation-law`, `root-enclosure`, `local-stability`, `dynamical-observable`, `predictive-population-statement`, `refusal` | §48.12 (R6X review, R01) | Closed; selects the certificate and the local floor; never inferred from `claim_class` |
+| `proposition_kind` | `interval-source-fact`, `algebraic-identity`, `graph-equivalence`, `constitutive-evaluation`, `conservation-law`, `root-enclosure`, `local-stability`, `dynamical-observable`, `predictive-population-statement`, `domain-enclosure`, `refusal` | §48.12 (R6X review, R01) | Closed; selects the certificate and the local floor; never inferred from `claim_class` |
```

---

### `R7-agy_2-07` (Medium — Job 1 Audit: `X07`)

**Problem & rationale:**
`X07` (`BET-550`, `PD-459`, A10's longitudinal episode arm) is well defined in `§2:660`, `§28A.1:6078`, `§50.2:12062`, and `§54.7`–`§54.8` (`:12821, 12831`), but it is missing from the three delivery tables that turn post-M2 work into beads, calendar deadlines, and fail dispositions:
1. **`§56.6:13932` (beyond-M2 bead-minting table):** lists only `A10 physical challenges (M5–M6)` and `G-GYM-45 (M5–M6 physical)` with zero mention of the M5 synthetic longitudinal arm, M6 physical longitudinal arm, `BET-550`, or `PD-459`. Since R7 is the final round before bead conversion, the M5/M6 bead-minting rounds would omit `X07` entirely.
2. **`§54.12:12974-12975` (calendar of dated checks):** Month 30 omits `G-GYM-45 longitudinal arm (synthetic; BET-550)` and Month 36 omits `G-GYM-45 longitudinal arm (physical; BET-550)`.
3. **`§50.2` `G-GYM-45` `On fail` (`:12062`):** names only `BET-180` (`UNMEASURED-KILLED` / falsifier), omitting `BET-550`'s fail/unscored/shelving disposition (`§2:660`, `§51.2:12275-12276`).
4. **Intra-M5 entry-gate sequencing (`§28A.1:6078`, `§50.2:12062`):** both state that the longitudinal synthetic arm enters "at M5 (synthetic) after G-GYM-45's synthetic arm and G-GYM-44", while `G-GYM-44` itself is due at M5 (`§50.2:12061`, `§54.12:12974`). `§56.6` must explicitly sequence the longitudinal synthetic bead inside M5 after `G-GYM-44` closes (under `§54.16`'s capacity schedule, slipping to early M6 if `G-GYM-44` closes at month 30).

**Exact change (`PLAN_R6X.md:12062`, `:12974-12975`, `:13932`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§50.2 G-GYM-45 On fail, L12062)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-PD-459 is caught in four arms: a policy given read access to a later episode's hidden outcomes (detected by the custodian's access log and commit order), a grant carried across the revoked-source episode, the `FeasibilityUnknown` episode refused as unsatisfiable, and a transfer that keeps its pre-substitution interval widths after the supplier substitution and leaves the calibration band | Custodian-sealed record | No custodian-held set: reported as unscored, and BET-180 is `UNMEASURED-KILLED` at that arm's date; an ablation miss is BET-180's falsifier; never replaced by engineering gates |
+PD-459 is caught in four arms: a policy given read access to a later episode's hidden outcomes (detected by the custodian's access log and commit order), a grant carried across the revoked-source episode, the `FeasibilityUnknown` episode refused as unsatisfiable, and a transfer that keeps its pre-substitution interval widths after the supplier substitution and leaves the calibration band | Custodian-sealed record | No custodian-held set: reported as unscored, and BET-180 or BET-550 is `UNMEASURED-KILLED` at that arm's date; an ablation miss is BET-180's falsifier and a longitudinal miss is BET-550's falsifier (`CriterionNotMet`, shelved through KILL-PORT-40; a failed honesty arm blocks the pass as a defect, §2); never replaced by engineering gates |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§54.12, L12974-12975)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| Month 30 | G-WEDGE-05; KILL-DUR-02 at the latest; G-GYM-42 (physical); G-GYM-44; G-GYM-45 (physical; through M6); G-CLM-40 if OPEN-OWN-41 authorized the study; G-RUNG-40's transfer arm (KILL-RUNG-40) | M5 epic |
-| Month 36 | G-WEDGE-06; KILL-RUNG-151 at the latest (its date is the second phase review after the host lane's admission) | M6 epic |
+| Month 30 | G-WEDGE-05; KILL-DUR-02 at the latest; G-GYM-42 (physical); G-GYM-44; G-GYM-45 (physical, through M6; and longitudinal synthetic arm, BET-550, sequenced after G-GYM-44); G-CLM-40 if OPEN-OWN-41 authorized the study; G-RUNG-40's transfer arm (KILL-RUNG-40) | M5 epic |
+| Month 36 | G-WEDGE-06; G-GYM-45 longitudinal physical arm (BET-550; PD-459); KILL-RUNG-151 at the latest (its date is the second phase review after the host lane's admission) | M6 epic |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§56.6, L13932)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| M4–M6 | A05 blinded physical challenges (M5); A06 perception study (M5–M6) if OPEN-OWN-41 authorizes it; A09 transfer (M5); A10 physical challenges (M5–M6); franken_threed views from M4 after its renderer path qualifies; every lane graduated or shelved at its tranche end | WP-41 | Each lane's entry gate | G-GYM-42 (M5 physical), G-CLM-40 (M5–M6), G-GYM-44 (M5), G-GYM-45 (M5–M6 physical); KILL-PORT-40 |
+| M4–M6 | A05 blinded physical challenges (M5); A06 perception study (M5–M6) if OPEN-OWN-41 authorizes it; A09 transfer (M5); A10 physical challenges (M5–M6) and A10's longitudinal arm (M5 synthetic episode sequence after G-GYM-45's synthetic arm and G-GYM-44, sequenced within M5's capacity schedule; M6 physical episodes; BET-550, PD-459; R6X review, X07); franken_threed views from M4 after its renderer path qualifies; every lane graduated or shelved at its tranche end | WP-41 | Each lane's entry gate (longitudinal arm: G-GYM-45 synthetic + G-GYM-44) | G-GYM-42 (M5 physical), G-CLM-40 (M5–M6), G-GYM-44 (M5), G-GYM-45 (M5–M6 physical; M5 synthetic / M6 physical longitudinal arm, BET-550); KILL-PORT-40 |
```

---

### `R7-agy_2-08` (Medium — Job 1 Audit: `R06` / Bead-Conversion Readiness)

**Problem & rationale:**
After R6X minted `BD-675` (`E20`), `§56.1:13349` and `check_beads_dag.py` correctly report **258 beads** (and `docs/delivery/import_beads.py` dynamically parses `§56.2–§56.5`, so it will create 258 issues). Four Part IX locations still carry stale pre-R6X counts or ID ceilings:
- `§56.0:13295` says "the first **257** units of work";
- `§56.0:13305` lists R3X bead blocks ending at `BD-600…BD-610` and omits R6X's `BD-675`;
- `§56.6:13895` says `ids continue after the highest id minted so far (BD-610)` — following this rule when minting M3 beads (`BD-611…`) would collide with `BD-675`;
- `§56.7` item 1 (`:13961`) says the import script "creates the **257** issues";
- `§54.16:13140` says "the R3X beads (BD-300…BD-610) included" without mentioning `BD-675`.

**Exact change (`PLAN_R6X.md:13140`, `:13295`, `:13303-13306`, `:13894-13896`, `:13961`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§54.16, L13140-13141)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-3. **Coverage of new beads.** The per-bead record covers every bead in the tables, the R3X beads (BD-300…BD-610)
-   included, and the last column below names the beads known today to hold a scarce resource.
+3. **Coverage of new beads.** The per-bead record covers every bead in the tables, the R3X beads (BD-300…BD-610) and
+   R6X's BD-675 included, and the last column below names the beads known today to hold a scarce resource.
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§56.0, L13295)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-The beads below are the first 257 units of work: week 1, M0 and M1 in full detail, M2 in outline. Each becomes one
+The beads below are the first 258 units of work: week 1, M0 and M1 in full detail, M2 in outline. Each becomes one
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§56.0, L13303-13306)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 minted this way. The R3 review minted no bead; it added edges only (§56.1). The R3X review minted 64 beads in id
 blocks that leave gaps: BD-300…BD-311, BD-350…BD-354, BD-400…BD-404, BD-450…BD-460, BD-500…BD-506, BD-550…BD-562
-and BD-600…BD-610; the ids between BD-193 and BD-300 are unused. Each sits above its first dependent, most beside
-the beads it extends rather than directly above that dependent (§56.1).
+and BD-600…BD-610, and the R6X review minted BD-675; the ids between BD-193 and BD-300 (and between BD-610 and BD-675)
+are unused. Each sits above its first dependent, most beside the beads it extends rather than directly above that
+dependent (§56.1).
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§56.6, L13894-13896)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 **DESIGN.** Beads for M3 and later are minted at each exit record, from this table and §54.5–§54.9, in the same
-format and under the same rules; ids continue after the highest id minted so far (BD-610), each new bead listed above
+format and under the same rules; ids continue after the highest id minted so far (BD-675), each new bead listed above
 its first dependent (§56.0).
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§56.7 item 1, L13961-13962)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-1. **Import.** One script, checked in under `docs/delivery/`, creates the 257 issues in table order and adds the
+1. **Import.** One script, checked in under `docs/delivery/`, creates the 258 issues in table order and adds the
    edges from the Depends on column; it refuses to run if the §56.1 graph check fails.
```

---

### `R7-agy_2-09` (Medium — Job 1 Audit: `R02` + Job 2 Governance Coherence)

**Problem & rationale:**
`INV-WEDGE-03` (`§37.2:8153`) and `BD-068` (`:13606`) introduce the registered invalidation event and split `JourneyReceipt` into `integrity: IntegrityStatus` and `coverage: CoverageReport` (`:8175`), stating "A required withdrawal is never a regression." However, two pieces right around `INV-WEDGE-03` were left unlinked:
1. **`§37.0:8070-8071` and `§37.1:8091-8092`** still define "green" (merge-passing) exclusively against `journey.toml`'s static `allowed` map ("provided the journey file allows that outcome for that stage at the current phase"), without stating that an invalidation-derived withdrawal whose `integrity` passes does **not** make the journey red or block merge (it lowers `coverage` on the scientific-capability scorecard instead).
2. **`§37.3:8175`** leaves `IntegrityStatus` undefined and does not map an invalidated stage/journey outcome into `§54.0 rule 7`'s three-field status record (unlike `§10.3:2166-2168`, which explicitly maps invalidation of `CalibrationAssessment` to `Unassessed` / `Unavailable` or `AwaitingAcquisition`, never `CriterionNotMet`). Without this mapping, `BD-068` and `BD-610` implementers must guess whether an invalidated stage records `Superseded`/`Unavailable`/`AwaitingAcquisition` and whether CI gates merge on `integrity` alone.

**Exact change (`PLAN_R6X.md:8071`, `:8091-8092`, `:8173-8176`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§37.0, L8070-8071)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 | When it runs | Every merge to `main`. A red journey blocks the merge. | **DESIGN** | IW-01; D-002 |
-| What counts as green | Every scheduled stage returns an allowed typed outcome. No stubs. Known answers hold. | **DESIGN** | IW-01 |
+| What counts as green | `IntegrityStatus::Pass`: every scheduled stage returns its phase-allowed outcome (or, after a registered INV-WEDGE-03 invalidation event, the exact withdrawal/downgrade derived from that event), no stubs, and known answers hold. A required withdrawal lowers `coverage` and is reported on the scientific-capability scorecard, never blocking merge as red. | **DESIGN** | IW-01; INV-WEDGE-03 (R6X review, R02) |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§37.1, L8091-8092)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 - **Typed outcomes count as green.** A stage may return `Evaluated`, `Refused{code}` or `Indeterminate{unknowns}`,
-  provided the journey file allows that outcome for that stage at the current phase.
+  provided either the journey file allows that outcome for that stage at the current phase under an unchanged evidence
+  context, or a registered INV-WEDGE-03 invalidation event derives that refusal/downgrade (`IntegrityStatus::Pass` with
+  reduced `coverage`; only `IntegrityStatus::Fail` turns a journey red and blocks merge).
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§37.3, L8173-8176)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
     contexts: Vec<(StageName, EvaluationContextDigest)>, // INV-WEDGE-03's evidence context per stage
     invalidations: Vec<InvalidationEventRef>,   // registered events applied since the last receipt (R6X review, R02)
-    integrity: IntegrityStatus, coverage: CoverageReport, // reported separately; a withdrawal lowers coverage only
+    integrity: IntegrityStatus,                 // Pass | Fail { reasons } (only Fail blocks merge); an applied
+                                                // invalidation maps affected stage records to §54.0 rule 7's
+                                                // `Superseded` (replaced card) or `Unavailable`/`AwaitingAcquisition`
+                                                // (revoked/defective evidence), never `CriterionNotMet`
+    coverage: CoverageReport,                   // share of scheduled stages evaluating; reported separately from integrity
     replay: ReplayHandle,                       // `fchem replay <receipt>`; scientific digests at their replay scope (G5)
```

---

### `R7-agy_2-10` (Low — Job 1 Audit: `R01` & `R05` Residue)

**Problem & rationale:**
Four small summary/index rows missed R01 or R05 updates:
1. `§36:7862`: right beneath `§36:7854` ("Each workflow declares its proposition kind and claim class (§48.12)"), the table column header is still `Claim class` even though its cells hold transformation roles / claim forms (`Measured-derived`, `Calibrated model`, `Ordinal`), not `fs_evidence::ClaimClass` values.
2. `§47.5:10993-10994`: the `xtask` CI gate summary table omits `INV-WEDGE-01` (`xtask journey --check-schema`, identifier and constant-and-branch lints required by `INV-WEDGE-01:8151` and `BD-018:13515`).
3. `Appendix K:15381`: `INV-CLM-08` still says only `ClaimClass is never extended` (omitting R01's "no claim adopts an unmatched class", `§6.9:1303`).
4. `Appendix K:16116`: `OPEN-VV-10` still says `No fs-evidence class for ordinal or contrast rows (DR-X4-3)` (omitting R01's "and unmatched proposition kinds", `§53.1:12452`).

**Exact change (`PLAN_R6X.md:7862`, `:10993-10994`, `:15381`, `:16116`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§36, L7862)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| Workflow | Inputs | Outputs | Claim class | Refusal codes |
+| Workflow | Inputs | Outputs | Role / claim form | Refusal codes |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (§47.5, L10993-10994)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
 | `check-schedule`, `check-journey-coverage` | Dependency-closed rows, KILL-PORT-01/02, probes; the 14-day freeze | INV-SUB-15; G-SUB-05, G-SUB-06 |
-| `loc`, `check-scope`, `check-contracts`, `check-layers` | LOC budgets and charters; ten headings; downward edges | G-SUB-07; INV-SUB-13; CGR-07 |
+| `loc`, `check-scope`, `check-contracts`, `check-layers`, `journey --check-schema` | LOC budgets and charters; ten headings; downward edges; INV-WEDGE-01 identifier and constant-and-branch product-coupling lints (BD-018; R6X review, R05) | G-SUB-07; INV-SUB-13; INV-WEDGE-01; CGR-07 |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (App. K INV-CLM-08, L15381)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| INV-CLM-08 | ClaimClass is never extended | §6.9 |
+| INV-CLM-08 | ClaimClass is never extended; unmatched proposition kinds map to None | §6.9 |
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md (App. K OPEN-VV-10, L16116)
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
-| OPEN-VV-10 | No fs-evidence class for ordinal or contrast rows (DR-X4-3) | §53.1 |
+| OPEN-VV-10 | No fs-evidence class for ordinal, contrast or unmatched proposition-kind rows (DR-X4-3; R6X R01) | §53.1 |
```

---

## 5. Job 2 — Fresh Governance Coherence Review (Three-Gate Composition Walkthrough)

**Question:** *Do the R6X status vocabulary (§54.0 rule 7), proposition-typed evidence (§48.12), feasibility states (§38.5), threshold requalification (CGR-05) and the safeguard-scope rule (§0.7) compose without contradiction? Apply each to three gates from different parts of the plan.*

### Selected Triad (Three Distinct Parts)
1. **`G-CLM-07` (Part II — Claims & Calibration, §10.3, §11.4, §50.2:12012, `BD-159`):** Monitor semantics, delayed-outcome filtrations (`ED-03`), and scoped `CalibrationAssessment` (`ED-11`).
2. **`G-GYM-50` (Part IV / VI — Gym & Flagship Task Qualification, §23.5, §38.5, §50.2:12052, `BD-103`):** Task evaluator qualification and feasibility status (`R03`, `GF-55`, `GF-82`).
3. **`G-RUNG-13` (Part III — Scale-Ladder Empirical Utility Kill, §15.4, §50.2:11986, §51.1 `KILL-RUNG-01`:12187, `BD-155`/`BD-193`):** K1 frozen paired test for SR1b/SR2 vs `R∅`.

### 5 × 3 Composition Matrix

| R6X Mechanism | `G-CLM-07` (Part II) | `G-GYM-50` (Part IV / VI) | `G-RUNG-13` (Part III) |
|---|---|---|---|
| **1. Status vocabulary (`§54.0 rule 7`)** | **Mostly coherent, 1 schema break:** `§10.3:2162-2168` cleanly maps `CalibrationAssessment` (`Unassessed`→`Unavailable`/`AwaitingAcquisition`, `CompatibleWithRegisteredTolerances`→`CriterionMet`, `Contradicted`→`CriterionNotMet`, `InsufficientlyInformative`→`Underpowered`) and R02 invalidation (`→Unassessed`, never `Contradicted`). **Break (`R7-agy_2-03`):** `BD-600`'s `plan/spec/` flat enum (`Passed/Failed/NotRun/...`) cannot encode `CalibrationAssessment`'s dispositions. | **1 schema break:** `PD-155` evaluator failure is `CriterionNotMet` + `CounterexampleFound`, whereas `FeasibilityUnknown` is an exploratory precondition (not a gate miss). **Break (`R7-agy_2-03`):** `BD-600` cannot store the three-field status record or `Pending` before M1 execution. | **Clean consumer, 2 schema breaks:** `§15.4:3096` and `§51.1:12187` properly separate `CriterionNotMet` + `Inconclusive` + `Stop` from `EvidenceOfNoMaterialBenefit` (upper bound < MUE) and month-6 `UNMEASURED-KILLED` (`Unavailable`/`Underpowered`), revoking no `RankGrant` (`EP-15`). **Breaks (`R7-agy_2-03`):** `BD-600` still uses `Failed`/`NotRun`; `§54.0 rule 7` lacks `Pending` (month 6→9 sealed pre-analysis state) and miscounts "four" unmeasured dispositions. |
| **2. Proposition-typed evidence (`§48.12`)** | **Coherent once `R7-agy_2-01` fixed:** guards `predictive-population-statement` (`none`, `X-Est`) and `dynamical-observable` calibration views with `CGR-80` OC envelopes; no forced upstream class mismatch. | **Gap (`R7-agy_2-06`):** `GF-82`'s sound upper bound (`Q ≤ 60 kJ/m²`) and A02's feasibility/infeasibility certificates have **no** `proposition_kind` row in `§48.12`'s closed 10-kind fail-closed table (`:11505-11516`). | **Blocked upstream at M0 (`R7-agy_2-01`):** scores SR1b/SR2 outputs (`constitutive-evaluation`, `root-enclosure`), but `§49.1:11686`'s `provider_scope: null` fail-closed rule rejects `J0-network` (`sr1b-affine-network`) and `sr2-gibson-ashby` at M0 (`BD-059`) before K1 reaches M2. |
| **3. Feasibility states (`§38.5`)** | **Cleanly orthogonal under `§0.7`:** statistical monitor has no design-box feasibility state; its small-sample `n = 2` no-alarm (`[0.15811, 1.00000]`) maps to `InsufficientlyInformative` / `Underpowered`, matching `FeasibilityUnknown`'s anti-overclaim discipline. | **Gap (`R7-agy_2-06`):** `EvaluatorQualified` demands a jointly passing synthetic card without separating out-of-box `SyntheticEvaluatorFixture` cards from admissible witnesses (`PD-454` arm 2) and lacks clause-wise precedence when clauses are logically incompatible over observable space. | **Cleanly orthogonal under `§0.7`:** month-6 `BD-193` tests *study-design* feasibility (`≥ 5` independent untied units; 4 disjoint pairs give exact one-sided tail `0.5⁴ = 0.0625 > 0.05`, `§15.4:3095`), yielding `Underpowered`/`Unavailable` (`UNMEASURED-KILLED`), never `InfeasibilityCertified` or `Disproven`. |
| **4. Threshold requalification (`CGR-05`)** | **Quantitative check (`python3`):** on `G-CLM-07`'s ED-03 maturity cohort (`n = 100, p₀ = 0.20, p₁ = 0.40`), registered `k ≥ 28` gives `P(K ≥ 28 | 0.20) = 0.034152 ≤ 0.05`, power `0.995400`; tightening to `k ≥ 27` gives false alarm `0.055833 > 0.05`, and `k ≥ 25` gives `0.131353` (both properly rejected by `CGR-05`). **Breaks (`R7-agy_2-05`):** `§50.5:12137` excludes non-G-VV gates from the ratchet, and `§48.13` fails to bar mid-stream threshold edits on an active monitor (`INV-CLM-81`). | **Break (`R7-agy_2-05`):** task objective thresholds (`Q ≥ 50 kJ/m²`, `f_min = 0.9`) must never be edited in place via `CGR-05` (must mint a new `TaskId`, `PD-454` arm 3), yet `§48.13:11545` claims "read by every gate" with no `TaskSpec` exclusion. | **Break (`R7-agy_2-05`):** K1's paired loss, MUE, `α`, and power are sealed at month 6 (`BD-193`) before month-9 outcome access; `§50.5:12137` contradicts `§48.13`, and `CGR-05` does not prohibit retroactive post-unblinding edits even with valid nominal OC curves. |
| **5. Safeguard-scope rule (`§0.7`)** | **Sound in intent, drives `R7-agy_2-05`:** explicitly scopes 80%-interval miss monitoring away from full-distribution/subgroup calibration and separates operational reveal-order alerts from maturity-cohort inference. | **Sound in intent, drives `R7-agy_2-05` & `-06`:** canonical example of `§0.7` ("unfound control ≠ impossibility"), whose own scope discipline exposes the `SyntheticEvaluatorFixture` and `TaskSpec` boundaries. | **Sound in intent, drives `R7-agy_2-03` & `-05`:** cleanly separates utility kills (`EP-15`), evidence-dependency scope (`AR19`), and `CriterionNotMet` vs `Disproven` (`ED-21`). |

**Synthesis:** The five R6X mechanisms are **philosophically unified** — all five instantiate `§0.7`'s rule against over-broad local safeguards — and zero conceptual contradictions exist among their core principles. Every real contradiction found in Job 2 is a **schema-or-boundary wiring defect** where an older M0/M1 table (`BD-600`, `§50.5`, `§49.1`, `§37.0`) or a missing scope boundary (`CGR-05` vs sealed studies/`TaskSpec`, `EvaluatorQualified` vs out-of-box fixtures, `§48.12` vs `domain-enclosure`) was not closed across partitions. Closing `R7-agy_2-01` through `R7-agy_2-09` makes all five mechanisms compose cleanly end to end.

---

## 6. Residue-Sweep Appendix (`PLAN_R6X.md`, 16,904 lines)

| Pattern / Grep | Hits | Key lines | Disposition |
|---|---|---|---|
| `\bconserved-quantity\b\|\bConservedQuantity\b` | 6 | 11362, 11476, 11511, 11522, 11752, 11846 | **Clean:** all 6 refer only to actual conservation/balance laws (element, mass, enthalpy closure). |
| `\bexact-long-chaotic-trajectory\b` | 3 | 11516, 11529, 11812 | **Defect (`R7-agy_2-02`):** L11516 forces all `refusal` rows into this class; L11812 lacks non-MD-trajectory guard. |
| `\| X-Exact \|` | 1 | 11534 | **Defect (`R7-agy_2-01`):** still demands CG0 construction-liveness on `interval-source-fact` and `graph-equivalence`. |
| `\bOPEN-VV-10\b` | 5 | 11530, 11687, 11731, 12452, 16116 | **Residue (`R7-agy_2-10`):** L11530, L11687, L12452 updated; App. K L16116 still omits unmatched proposition kinds. |
| `\bINV-CLM-08\b` | 2 | 1303, 15381 | **Residue (`R7-agy_2-10`):** §6.9 L1303 updated; App. K L15381 still says only `ClaimClass is never extended`. |
| `\|\s*Claim class\s*\|` | 1 | 7862 | **Residue (`R7-agy_2-10`):** §36 table column header still says `Claim class` for role/form entries. |
| `\boutcome ratchet\b` | 5 | 370, 8153, 8395, 13606, 15508 | **Clean** in wording; **Gap (`R7-agy_2-09`):** §37.0 L8071 and §37.1 L8091 still omit invalidation-derived merge-green rule. |
| `FCHEM-GYM-TASK-UNSATISFIABLE` | 8 | 4876, 8591, 8618, 8661, 12052, 12062, 13669, 16733 | **Clean** across all 8 hits (all scoped to `InfeasibilityCertified`); composition gap on `EvaluatorQualified` in `R7-agy_2-06`. |
| `positive[- ]control` | 1 | 8590 | **Clean:** explicitly states absence establishes unwitnessed feasibility, never infeasibility. |
| `thresholds sit in the ratchet` | 1 | 12137 | **Defect (`R7-agy_2-05`):** §50.5 contradicts §48.13 and §25.7. |
| `tolerance loosening` | 2 | 12352, 16207 | **Residue (`R7-agy_2-05`):** `RISK-19` (§52.2 and App. K) omits unjustified tightening/narrowing. |
| `flagship[- ]named crate\|named after a flagship` | 4 | 195, 926, 2708, 15491 | **Clean:** all 4 align with `INV-SUB-05`/`INV-WEDGE-01` (scientific names explicitly permitted at L196, L8068, L8151, L15491). |
| `\bsofttouch\b\|\bfoam-flagship\b\|\bcoating-flagship\b` | 3 | 8151, 8399, 13515 | **Clean:** all 3 are prohibited-example identifiers in `INV-WEDGE-01` / `BD-018`; **Residue (`R7-agy_2-10`):** §47.5 omits `INV-WEDGE-01` lints. |
| `3× compute\|≥ 3×` | 5 | 4474, 8265, 12115, 13527, 16607 | **Clean** on `G-WEDGE-03` (all mark as reported TARGET, not exit row); **Defect (`R7-agy_2-04`):** `§50.4:12112-12114` (`G-WEDGE-00`–`-02`) still drift from `§37.5`. |
| `\bOPEN-WEDGE-09\b` | 8 | 8273, 12117, 12458, 12817, 12820, 13527, 13919, 16127 | **Clean:** consistent across all 8 sites. |
| `` `Passed`, `Failed`, `NotRun` `` | 1 | 13527 | **Defect (`R7-agy_2-03`):** `BD-600` defines a conflicting flat 6-variant status enum against §54.0 rule 7 / `BD-610`. |
| `one of the four that are not measurements` | 1 | 12686 | **Defect (`R7-agy_2-03`):** off-by-one count (five non-measurement variants listed) and missing `Pending`/`NotApplicable`. |
| `\bDisproven\b` / `\bdisprov(?:e\|ed\|es\|ing\|al)\b` | 7 / 1 | 9205, 12104, 12166, 12690, 12699, 13711, 16609 / 14587 | **Clean:** all 7 `Disproven` hits obey §54.0 rule 7; L14587 is an App. E physics note about an analytical counterexample. |
| `\b257\b` | 7 | 338–342 (history), 13295, 13961 | **Defect (`R7-agy_2-08`):** L338–342 are historical R3X–R6 counts (clean); §56.0 L13295 and §56.7 L13961 are stale (actual: 258). |
| `highest id minted so far \(BD-610\)\|BD-300…BD-610` | 3 | 13140, 13305, 13895 | **Defect (`R7-agy_2-08`):** omit R6X `BD-675`; §56.6 L13895 risks ID collision at M3 bead minting. |
| `\bBET-550\b` / `\blongitudinal\b` | 9 / 9 | 660, 6078, 12062, 12275, 12821, 12831, 15357, 15792, 16610 | **Gap (`R7-agy_2-07`):** 0 hits in §56.6 (bead minting) and 0 hits in §54.12 (calendar). |
| `integration order` / `A safeguard states its scope` | 5 / 1 | 342, 365, 12057, 13059, 13081 | **Clean:** `ORDER` fully reflected with zero residue. |

---

## 7. Checked and Sound

1. **Plan checkers (all run clean on `PLAN_R6X.md`):**
   - `python3 -I planning/tools/check_plan_ids.py`: `defined=1816 referenced=1743 undefined=21 dup_in_K=0 beads=258 edges=673 cycles=0 topo_order_violations=0 exit=0` (only the 21 known source-document provenance aliases such as `UA-1`…`UA-9`, `BET-1`, `NL-1`).
   - `python3 -I planning/tools/check_beads_dag.py`: `beads 258 edges 673`, `75 of 75 OK`, `ALL OK`, `exit=0`.
   - `python3 -I planning/tools/r6x_coverage.py`: `items=80 logs=6`, 0 missing dispositions/citations, `exit=0`.
2. **Independent code & numerical recomputations (all verified exact):**
   - **FrankenSim `claim_class.rs` (`git -C /Users/jemanuel/projects/frankensim show fc82b4ab2e:crates/fs-evidence/src/claim_class.rs`):** verified all 8 `ClaimClass` variants and `required_evidence()` mappings cited in `§48.12:11475-11477` (`ConservedQuantity` → `DiscreteBalanceCertificate`, `LongHorizonMeanLoad` → `StatisticalObservableWithModelEvidence`, `ExactLongChaoticTrajectory` → `NoUsefulBound`, etc.).
   - **`R03` (`GF-82` & `GF-55`, `§38.5:8609, 8617-8624`):** recomputed in `python3`: `Q_max = 0.5*(0.4*250 + 2.0*10) = 60.0 kJ/m²`, `Q_bad (w=0.7) = 0.5*(0.7*250 + 20) = 97.5 kJ/m²`; `GF-55` Card C crystallized fraction `0.5*(1 - exp(-1800/60)) + 0.5*(1 - exp(-1800/7500)) = 0.606686` (plan `0.607 < 0.9`). All match.
   - **`R04` (`CGR-05`, `§48.13:11592-11597`):** recomputed exact binomial tails in `python3`: for `K ~ Binomial(500, 0.01)`, `P(K > 11) = 0.0052080443`, `P(K > 5) = 0.3840378682` (73.74× increase); at `p = 0.03`, `P(K > 11) = 0.8192775417`, `P(K > 12) = 0.7361790820` (< 0.80 detection threshold); for `n = 1000, K ≤ 18`, `P(K > 18 | 0.01) = 0.0069049948` and `P(K > 18 | 0.03) = 0.9880712339`. All match to full reported precision.
   - **`ED-21` (`§54.0 rule 7:12697-12703`):** recomputed in `python3`: two-arm normal test (`σ = 1, n = 63/arm`), `SE = sqrt(2/63) = 0.178174`, one-sided `α = 0.025` power at `Δ = 0.5` is `0.801301` (`miss = 0.198699`); `obs = 0.20` gives `z = 1.1225`, 95% CI `[-0.1492, 0.5492]`; `obs = -0.10` gives 95% CI `[-0.4492, 0.2492]` (< 0.3 MUE); `P(upper 95% CI < 0.3)` is `0.001026` at `Δ = 0.5` and `0.025000` at `Δ = 0.3`. All match.
   - **`R01` (`§48.10` `PD-450` arms 1–4), `R02` (`BD-068` `PD-453`), `R05` (`BD-018` `PD-455`), `R06` (`BD-600` `PD-456` on `G-WEDGE-03`/`-05`), `ORDER` (`G-GYM-40` arm (p) `PD-457`), `X07` (`G-GYM-45` `PD-459`):** each decidability statement has a well-defined failing defect arm, passing honest control, and executable decision rule.
3. **"Important architecture to preserve" items 1–10 (`R6X_deep_review_external.md:70-79`):** All 10 remain intact across K-GOV's edits — recipe/process/state separation (1), method-keyed property identities (2), unordered operation-specific grants (3), independent confirmation and guarded acquisition (4), shared uncertainty-source graph (5), separation of exact/verified/validated/utility (6), separation of material/instrument/perception (7), process isolation and capability-scoped extensions (8), pure safe Rust + explicit dependency qualification + DSR (9), and A01–A10 lanes / three scorecards / replay capsules / feasibility reasoning / independent discovery challenges (10).
4. **Reconciliation Rules 1–17 (`R6X_INTEGRATION_BRIEF.md:150-235`):** Rules 1, 7, 9, 13, and 16 respect single ownership with clean cross-references (with K-SCI1 `X01`, K-DATA `ED-01`/`ED-09`, K-STAT `ED-11`/`ED-22`, and K-ENG `E16`/`E18`/`E20` citing K-GOV's definitions); the sole Reconciliation Rule breach in K-GOV's partition is **Rule 8** (`BD-600` vs `§54.0 rule 7` / `BD-610`), captured in `R7-agy_2-03`.
5. **Cleanly reflected item:** **`ORDER`** (`§0.7:365-372`, `§50.2:12057`, `§54.15:13056-13059, 13081-13095`, `PD-457`) is `FULLY REFLECTED` with no parallel milestone ladder, concise Part 0 diagnosis, and an executable 7-link acceptance arm.

PASS R7 DONE planning/reviews/R7_agy_2.md
