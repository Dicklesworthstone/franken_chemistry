# G-DATA-18 Month-4 Tripwire Gate Record (BD-124.05)

> **Estimated ceiling in force: no model output claims Validated authority without independent anchored measurements (§6.0, §52.2 RISK-07).**

- **Candidate revision:** `2901282c2f01b6b798b73376ea6c473232b7a7e0`
- **Date:** `2026-12-20`
- **Execution-input digest:** `b3:d0f8c8e34cd396442f9618d99117634e693447f8fa53732d4c2737abee2d8985`
- **Machine-readable candidate-bound `gate_evidence` (BD-063 form):** `docs/delivery/BD-124/gate_evidence.json` (`b3:621ceeba72585343e289cfdbebe179d49a678c6e1e3f67cdcbf27c6b214a45cc`)
- **RCH run (RULE 1.1, remote `rch-worker`):** `j-30162036042236320-rch-worker`
- **Ledger status:** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)

## Month-4 Counts (`BD-124.04`)
- **Count (a) — Admitted rights-cleared PCM coupon benchmarks (DSC + contact/effusivity):** `0` (threshold `>= 5`; `2` raw sealed PCM packs present in `data/chemdb/` lacking committed two-key curation & month-2 audit files, failing closed per §34.1/§34.7; even raw count `2 < 5`).
- **Count (b) — Matched formulation-level evidence items (R1P-095):** `0` (threshold `>= 1`).
- **Relation to MVC-0 target (§34.3):** Month 4's threshold of `5` is the tripwire, not MVC-0 item 3's month-6 target of `>= 10` coupon benchmarks (`4+` `seed-v1` anchors and `6+` CC-BY PCM composites).
- **OPEN-DATA-12 default (§34.1):** F-E2 unscored; the thermal half rests on synthetic oracles and `seed-v1` anchors.

## Kill & Risk Statuses (§54.0 Rules 3 & 7)
- **G-DATA-18:** `CriterionNotMet` / `Inconclusive` / `Shelve` (`PM-3` fired, `PM-6` fired).
- **KILL-DATA-03 & KILL-WEDGE-09 (one linked event):** `MEASURED-MISS` — `CriterionNotMet` / `Inconclusive` / `Shelve` (identical on both kills; never `Disproven`).
  - `KILL-DATA-03`: J-A public journey runs on synthetic oracles only; lab ask sent to owner under `OPEN-OWN-06`.
  - `KILL-WEDGE-09`: F-E2 unscored; G-WEDGE-01 thermal half stated as synthetic oracles and `seed-v1` anchors; J-A-01 capped at tooling correctness (scoped to J-A-01; other rows untouched; G-WEDGE-01 relabelled `"tooling and PCM thermal handoff proven"`, `DR-X2-03`).
- **RISK-03:** TRIGGERED (open-data/metrology wall; `PM-3` fired).
- **RISK-06:** TRIGGERED (`PM-6` fired, 0 matched formulation-level pairs; proxy-transfer warning active on every J-A and J-B passport; enforcement `FCHEM-CLM-PROXY-TRANSFER` & `FCHEM-CLM-GATE-AS-EVIDENCE` owned by `fchem-claim`, BD-068; this record is a gate record, never formulation evidence under `INV-WEDGE-05`).
- **RISK-07:** ACTIVE — cites `BD-073` month-2 searches (`docs/delivery/G-DATA-17.toml`, `docs/delivery/BD-014_CROSSLINKED_PU_SERIES.md`, `docs/delivery/BD-015_PCM_COMPOSITE_DOIS.md`) and closed `BD-123` month-3 branch (`ADR-128`, commit `1821fc75d2700348879df12e3b599f0e16bd0aa6`, reconciled at `BD-142` per `D1P-029`). Estimated ceiling stated in every BD-124 output; cross-bead every-output proof belongs to `BD-142.13`.

## PD-548 Liveness Arm (CGR-06: Both Directions)
- `pd548-reprint-count`: Planted `FAIL` (`g_data_18_pd548_planted_reprint_counted_twice_fails`), Honest `PASS` (`g_data_18_honest_manifest_count_passes`).
- `pd548-quarantined-unadmitted`: Planted `FAIL` (`g_data_18_pd548_planted_quarantined_or_unadmitted_counted_fails`), Honest `PASS` (`g_data_18_honest_manifest_count_passes`).

## Stale-Binding Check (§50.0)
Verified via `docs/delivery/BD-557/verify_m1_gate_records.py bd-124-g-data-18`: candidate revision `2901282c2f01b6b798b73376ea6c473232b7a7e0` returns `PASS`; a copy bound to `0000000000000000000000000000000000000000` reads stale and `PENDING`.
