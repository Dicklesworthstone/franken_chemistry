# R4 fix integration: I-PROC log

Integrator I-PROC. Scope: the process-to-state rung (§20A), the route-to-product tests and `fchem-process` wiring.
Findings: R3XA-V3-02, V3-03, V3-07 (`R3X_AUDIT_V3.md`); R3XA-V7-02, V7-16 (`R3X_AUDIT_V7.md`); R4-agy_1-04
(`R4_agy_1.md`). All plan edits were made with the Edit tool and located by content. Reconciliation rule 13 governs.
Scratch scripts are in `$TMPDIR/I-PROC/` (`binom.py`, `anc.py`, `succ.py`).

## 1. Dispositions

| Finding | Sev | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R3XA-V3-02 | Medium | Applied with correction | §20A.6 (G-RUNG-140 DESIGN; KILL-RUNG-40 paragraph); §20A.7 (G-RUNG-140 row; KILL-RUNG-40 and OPEN-DATA-40 rows); §50 (G-RUNG-140† row); §51 (KILL-RUNG-40† row); §28A.1 A03 row; §1.6 horizon paragraph; NS-40 targets; §54.4 process row; §54.12 Month 9 row; §54.15 (decision paragraph; stage row; scientific-capability scorecard sources); §53.1 OPEN-DATA-40†; §56.5 BD-306; §56.6 (new M3 row); App. K (G-RUNG-140; KILL-RUNG-40 meaning) | G-RUNG-140 | Timing aligned to the M3 exit with G-GYM-40 arm (r), sealing rule added, moved to the Acceptance column in A03, and the KILL-RUNG-40 register extended. See §2. |
| R3XA-V3-03 | Medium | Applied with correction | §20A.6 (synthetic-arm DESIGN); §50 G-RUNG-40† (phase, pass and record cells); §56.5 BD-306 (Done when, new edge to BD-158, title); §54.12 Month 9; §54.4 process row; App. K (PD-220, PD-221) | PD-220, PD-221 | The synthetic truth is a harness fixture rather than SRP, a power bound was added, and BD-306 gains BD-158. See §2. |
| R3XA-V3-07 | Low | Applied with correction (one merged edit with R4-agy_1-04 item 4) | §20A.3 K0 row | — | The FACT is cited at both revisions; the c_v positivity requirement and the meaningless affinities were added; the provenance tag was fixed. |
| R3XA-V7-02 | High | Applied | G-GYM-40† (§50); KILL-GYM-40† (§51); KILL-PORT-100† fragment; BET-49; §1.6; NS-40; §54.6 M4 process row; §54.15 decision paragraph and stage row; BD-309; §56.6 (new M3 arm (r) row; M4 row replaced); App. K KILL-GYM-40 meaning | — | Rule 13 extension: where arm (r) and G-RUNG-140 share held-out clusters, the selection is sealed with the chain's predictions and both are scored in one frozen analysis (G-GYM-40, BD-309, §54.15, §20A.6). The M4 row carries G-GYM-43 (b), G-GYM-46 and BET-180; I-AMB had already applied those before my edit. |
| R3XA-V7-16 | Low | Applied | G-RUNG-40† pass cell; §28A.1 A03 row; §54.7 process row; §1.3 pitch; BET-40 "Tested at"; plus residue: §20A.6 (transfer arm and domain refusal), GOAL-40 | — | §20A.6 had no transfer arm at all, so I added it there, with the `FCHEM-RUNG-OUT-OF-DOMAIN` refusal. I also added "mixing" to GOAL-40, which the audit marked optional. |
| R4-agy_1-04 | High | Applied with correction | §20A.3 (K0 row; integrator paragraph); §41.3 FD-19; §41.4 FD-02 row and confinement DESIGN; §41.5 `dep_kinds` sentence; §44.2 rows 25 and 28; §44.3 rule; §56.5 BD-302 and BD-306 (BD-306 moved directly above BD-302); §56.6 prose; App. K PD-143 | — | Every code claim was verified (§2.6). Corrections: the licence consequence for `check-licenses`; the second half of the row's data condition (the `CureTrajectory` card); the rayon closure. |

Totals: 6 findings. Applied: 2. Applied with correction: 4. Rejected: 0. Merged: 0, though V3-07 and agy_1-04 item 4 were
applied as one edit. No extra IDs from my block (230–239; PD-290–294) were used.

## 2. Corrections, with evidence

### 2.1 V3-07 and R4-agy_1-04 item 4 (the K0 row's [U] becomes FACT)

- Both claims are true. At `fc82b4ab2e` and at `819d36bd96`:
  - `crates/fs-thermochem/src/kinetics.rs` has `pub fn irreversible` at line 268 (doc lines 265–267).
  - `evaluate` is at line 574, and `evaluate_thermodynamics` at line 494.
  - `let pressure = (R * t) * n.value();` is at line 551.
  - `CONTRACT.md:3691` reads "`ElementaryReactionV1::irreversible()` explicitly disables reverse progress and reverse
    derivatives".
- The diff between the two revisions touches only equilibrium and solution files in `fs-thermochem`. The edit
  therefore cites `fc82b4ab2e` "unchanged at `819d36bd96`", which reconciles V3's pin with agy's.
- Added from the same read:
  - `evaluate_thermodynamics` refuses any species whose c_p − R ≤ 0, so placeholder NASA-9 entries must also satisfy
    that.
  - An irreversible channel's signed `R*q*affinity` uses the NASA-9 Gibbs energies (CONTRACT.md 3694–3697), so with
    placeholders its affinities are meaningless as well as its pressure.
- The provenance tag "(R3X audit V3)" became "(R3X review, S01; R4 review)", per the brief's style rule.

### 2.2 V3-03 (the synthetic arm)

- **The synthetic truth cannot be SRP.** V3-03's text said "a frozen SRP truth". R4-agy_1-04 adds the edge
  BD-302 → BD-306, so BD-306 now sits above `fchem-process` and cannot use it. The truth is now "a frozen synthetic
  route-to-state law … a harness fixture, not `fchem-process`". The arm still tests what it must: split leakage
  (PD-220), a baseline that sees the route (PD-221), the null false-positive rate and power.
- **New edge BD-306 → BD-158.** The arm scores by CRPS (G-DATA-04), which BD-158 owns, and BD-158 was not an ancestor
  of BD-306 (checked with `anc.py`). Without the edge the dependency would be undeclared.
- **Recomputed** (`binom.py`). For X ~ Bin(200, 0.05), P(X ≤ 17) = 0.987911 and P(X ≤ 18) = 0.994176. So 18 is the
  smallest 99% bound, and V3's 0.9942 is confirmed.
- **The power half was untestable as worded** ("shows the honest model's edge at the declared power"). It is now
  stated as the 1% lower binomial bound over 200 route-dependent worlds: 146 of 200 at power 0.8, since
  P(X < 146) = 0.00657. (At power 0.9 the bound is 170.)
- "(R3X audit V3)" became "(R3X review, S01)".

### 2.3 V3-02 (G-RUNG-140)

- **Timing.** V3-02 said "scored M3–M4, before G-GYM-40". That was written when G-GYM-40 sat at M4. V7-02 moves the
  first coupled decision to the M3 exit as arm (r). Rule 13 makes route → state → product → decision one joined test,
  so G-RUNG-140 is now scored by the M3 exit (month 18), and unmeasured at that date is killed per endpoint. The
  §56.6 row's phase changed from M3–M4 to M3 to match.
- **Sealing.**
  - G-RUNG-40's month-12 scoring (BD-307) opens the state outcomes of the same held-out clusters.
  - §25.7 retires a holdout once it informs the team.
  - The rule added: G-RUNG-140 uses G-RUNG-40's sealed SRP predictions and never a model refitted after those state
    outcomes were opened. Its downstream laws and product predictions are sealed before any held-out product outcome
    is opened. Where it shares clusters with G-GYM-40 arm (r), arm (r)'s selection is sealed with the chain's
    predictions and the two are scored in one frozen analysis, with joint multiplicity (§25.7).
- **Validity domain.** A pass holds only inside the scored clusters' thickness, mould, mixing and scale. This applies
  V7-16's transfer rule to the chain.
- **A03 row column.** V3-02 put "G-RUNG-140's chain record" in the Entry-gate column. It is the lane's acceptance
  test: the capability cell already promises the whole-chain `EndpointValidation`. It was moved to Acceptance, and
  the Kill cell now reads "per observable and per product endpoint".
- **Register consistency.** V3-02 makes KILL-RUNG-40 the kill for G-RUNG-140 endpoints but left the kill's rows
  unchanged. The §20A.6 paragraph, the §20A.7 row, the §51 row (trigger, evidence, date and effect) and the App. K
  meaning are now extended.
- **Chatter removed.** "(V3-03)" and "R3X audit V3" were removed from the gate row.
- **Residue added.** G-RUNG-140 now appears in the §1.6 horizon, the NS-40 targets, the §54.4 process row, the
  §54.12 Month 9 row (sealed design), the §54.15 stage row ("whole-pipeline endpoint validation" names it) and the
  scientific-capability scorecard sources (an endpoint validation is capability, not decision value). OPEN-DATA-40 in
  §20A.7 and §53.1 now names the product observables.

### 2.4 V7-02 (G-GYM-40's two arms)

- Applied as proposed, with the joint-analysis clause of §2.3 added to the G-GYM-40 row, BD-309 and §54.15.
- I verified that §27.3, EP-24 and the OPEN-OWN-06 default (wet-lab spend zero) exist as cited.

### 2.5 V7-16 (mixing and the transfer refusal)

- Applied as proposed.
- Residue: §20A.6, G-RUNG-40's own design paragraph, never mentioned the transfer arm or the coupon-domain refusal.
  Both were added there. GOAL-40 also gained "mixing".

### 2.6 R4-agy_1-04: claims verified (read-only `git show`)

| Claim | Result |
|---|---|
| frankenscipy `f16c708bc` `Cargo.toml:28-29`: version 0.5.2, `license = "MIT"` | Confirmed. Every `fsci-*` member uses `license.workspace = true`. |
| `LICENSE:1` reads "MIT License (with OpenAI/Anthropic Rider)" | Confirmed. Also, the file is byte-identical to `frankensim@819d36bd96:LICENSE` (SHA-256 `32a82e0a5754…cc3509`, 73 lines). |
| `crates/fsci-integrate/Cargo.toml:31-36` depends on fsci-opt, fsci-runtime, fsci-sparse, nalgebra 0.35 and optional sha2; no asupersync | Confirmed. Only `fsci-conformance` names asupersync. Also, `fsci-sparse` and `fsci-linalg` link `rayon` unconditionally, and `bdf` and `radau` modules exist. |
| FD-02 omits `process`, while §44.2 row 28 declares FD 01, 02 | Confirmed |
| §44.2 row 28 omits FD-19 | Confirmed |
| §41.4 DESIGN restricts the dev-only kind to FD-15 alone | Confirmed |
| BD-004 leaves FD-19 rev-less until its first consumer's bump PR, and BD-302 never opened that PR | Confirmed |
| BD-302 does not depend on BD-306, although §44.3 and §54.11 make OPEN-DATA-40's search record a row condition | Confirmed |
| §44.3 and §56.6 omit `process` from `fchem-gym`'s M2 edges, while §44.2 row 25 has it | Confirmed. Row 25's description ("composition root for packs, rungs, durability and io") also omitted it, and is fixed. |
| `kinetics.rs:268` makes §20A.3's [U] a FACT | Confirmed (§2.1) |

Corrections to the proposed fix:

- **The licence consequence.**
  - The proposal said "`check-licenses` and OPEN-OWN-13 treat it under the rider". As §47.2 item 3 specifies it,
    `check-licenses` reads the SPDX `license` field, and `MIT` is a plain allowed identifier, so it would pass
    frankenscipy as plain MIT and miss the rider.
  - The FD-19 row now states the FACT, including the byte-identical hash. It requires `check-licenses` to map every
    frankenscipy package to the registered rider text and never to plain MIT.
  - BD-302's FD-19 bump PR performs that mapping.
  - See the cross-integrator note on §47.2 and BD-026.
- **Version.** "Observed 0.5.1" is kept as the dated 2026-11-27 observation, beside the FACT of 0.5.2 at `f16c708bc`.
  0.5.2 landed at `f267480d8` on 2026-11-27 at 18:43.
- **Rayon.** The FD-19 row records that the rayon closure is bounded by the main workspace's
  `RAYON_NUM_THREADS = 8` (§46.3).
- **The data condition has two halves.** §44.3 and §54.11 state two conditions: an admitted measured cure-trajectory
  card and OPEN-DATA-40's search record. The proposal wired only the second.
  - BD-306 now also reports eligibility for measured cure trajectories for §31.6's and §31.5's systems, each admitted
    as a `CureTrajectory` card or recorded as a shortfall.
  - BD-302's row rule names both halves. Without a card the row stays gated, never dropped, and is re-dated by AR19.
- **Generalised kind confinement.**
  - The §41.4 DESIGN now records allowed kinds per consumer: FD-15 is dev only; FD-19's `fsci-integrate` is dev only
    in `fchem-process`; `fchem-rung-md` is normal from M3.
  - The §41.5 sentence on `dep_kinds` was changed from "within the row's kinds" to "within the kinds the row allows
    that consumer", because FD-19 has both kinds.
  - BD-302's PD-143 now fails `check-stack-lock`.
  - BD-302 also adds `fchem-gym`'s downward edge to `fchem-process`, per §56.6's rule.
- **Chain length.** The proposal's "longest chains unchanged at 7/27/41/50" is true for its edge alone. Combined with
  the BD-306 → BD-158 edge that V3-03's arm needs, the BD-180 chain becomes 51:
  … 143 → 150 → 156 → 158 → 306 → 302 → 303 → 305 → 307 → 180.

### 2.7 Bead checker

`python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, run after my edits.

- 257 beads and 667 edges (others were editing at the same time).
- No duplicate ids, and no unknown or not-earlier dependencies.
- Kahn's sort visits 257/257, so the graph is acyclic.
- Every bead reaches BD-180, and the D3 closure listing matches the computed one.
- All six branch projections are OK.
- Longest chains: 7 / 27 / 41 / **51**.
- **One FAIL, not mine.** The negative control "WK0/WK1 without BD-180 → BD-400 → orphans" is no longer refused,
  because BD-400 now has the successor BD-303. That edge is BD-303 → BD-400, from R4-agy_1-05 (I-DEL). My edges
  (BD-302 → BD-306, BD-306 → BD-158) do not touch BD-400. The control in the checker script needs updating, or I-DEL
  should confirm the intended projection.

`check_plan_ids.py`: G-RUNG-140, PD-220 and PD-221 are defined in App. K, and there are no duplicates.

### 2.8 Confirmations requested by the lead (relaying I-SUB)

- **FD-19 dev-only confinement: kept.** The §41.4 DESIGN now reads that FD-19 "allows `fsci-integrate` in
  `fchem-process` as a dev dependency only (PD-143; ADR-040)". The §41.5 `dep_kinds` check reads per-consumer kinds.
  So I-SUB's BD-020 clause ("a planted dev-kind breach of FD-15 or of FD-19's dev-only `fsci-integrate` entry for
  `fchem-process`") has its rule and stays. I did not edit BD-020, and the plant appears there exactly once.
- **BD-180 chain at 51: intended.** It comes from two of my edges together:
  - BD-302 → BD-306, from R4-agy_1-04. It enforces the row's stated data condition (§44.3, §54.11).
  - BD-306 → BD-158, my V3-03 correction. BD-306's month-9 synthetic arm scores by CRPS, which is G-DATA-04 and is
    owned by BD-158.
- Without the second edge the chain would be 49. It is a bead-count length, not a calendar slip: BD-306 is still due
  by month 9, and BD-158 is an M2 bead that BD-307 already needs.
- The cost is that BD-302 now waits on BD-306's synthetic arm as well as its search record. Splitting the arm into its
  own bead would avoid that, but needs a new bead id. The brief says to ask first, so I did not split it. The
  consolidation pass may revisit this.

## 3. Counts affected (for the consolidation pass; none edited)

- §56.1 and every bead-graph edge total: +2 edges from me (BD-302 → BD-306, BD-306 → BD-158). The bead count is
  unchanged.
- §56.1 and §54.16 longest-chain statements: BD-180 goes from 50 to 51.
- §50 gate counts (the G-RUNG family, total gates, and any "N gates" summary): +1 (G-RUNG-140).
- App. K group headers:
  - G — Gates: +1 row.
  - PD — Planted defects: +2 rows.
  - KILL, OPEN and BET: rows edited, none added.
- §56.6: +2 table rows (M3 G-RUNG-140; M3 G-GYM-40 arm (r)). No count is stated there, as far as I found.
- §54.12 calendar: the Month 9 row gained an entry.

## 4. Cross-integrator notes

- **I-DEL (R3XA-V7-13).**
  - The §54.12 Month 18 row should list G-RUNG-140 (KILL-RUNG-40 per product endpoint) beside G-GYM-40 arm (r).
  - §54.0's M3 kill column could add "KILL-RUNG-40 (G-RUNG-140 endpoints, month 18)".
  - Also the stale BD-400 negative control (§2.7).
- **I-AMB (R3XA-V7-05).** The §54.5 M3 process row now names G-GYM-40 arm (r) but not G-RUNG-140. Suggested addition:
  "G-RUNG-140, the route-to-product chain (KILL-RUNG-40 per endpoint)".
- **I-SUB (§47.2 item 3, BD-026).**
  - frankenscipy declares a plain SPDX `MIT` but ships the rider `LICENSE`, byte-identical to FrankenSim's.
  - The §47.2 mapping rule and BD-026's planted set should state that frankenscipy packages map to the registered
    rider text by the repository `LICENSE` hash, not to the SPDX field.
  - A planted "frankenscipy package passed as plain MIT" should fail.
  - The FD-19 row and BD-302 now require this. I-SUB's BD-020 already carries the FD-19 dev-kind plant.
- **I-SCI1.**
  - V3-01's §20A intro text ("§23.3's rheometer with expressible cure kinetics") is in the paragraph I left
    untouched.
  - BD-302's GF-40 shared-NCO arm (V3-06) was preserved in my BD-302 edit.
  - PD-222 and PD-223 still lack App. K rows; `check_plan_ids` reports them undefined.
- **I-EV (R3XA-V7-01).** The research-value scorecard sources should read "G-GYM-40 (arm (r) at M3, arm (p) at M4)",
  which is consistent with my application of V7-02. I added G-RUNG-140 only to the scientific-capability row.
- **Dated residue, left as is.** §32.5's "FD-19's observed 0.5.1 fails the `=0.4.0` edges" is still true at 0.5.2.
