# G-CLM-71 M1 Gate Record (BD-451.10)

- **Decision record:** **ADR-072** (Appendix J; COVERAGE_CLOSURE row ADR-072)
- **Candidate revision:** `31704276fd68972c200f3be853c7b32b8192e358`
- **Execution-input digest:** `b3:6a28092c8525abf9597ef021d0dd919dae071e44434f9df8f77ecc3436de87a8`
- **Machine-readable candidate-bound `gate_evidence` (BD-063 form):** `docs/delivery/BD-451/gate_evidence.json` (`b3:20e5e2c533e6d92f9bebe98690c6cfaea3ee3a4402e95f412f9d0de1a07b62ef`)
- **RCH runs (RULE 1.1, remote `rch-worker`):** `j-30162036042236055-rch-worker` (`fchem-claim`), `j-30162036042236075-rch-worker` (`fchem-vv` BD-505 `OcEnvelopeDriver`)
- **Ledger status:** ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)
- **Fallback if any arm is red (§50.2):** Gate stays red; optimizer picks stay `"Estimated, exploratory: selection not covered"` holding `PriorUse` only (§6.4).

## Live M1 Arms (CGR-06: Both Directions)

| Arm | Planted defect | Planted verdict | Honest verdict | Log artefact |
|---|---|---|---|---|
| Island (`BD-451.05`) | `PD-170` 1% `+100` island (top 37 -> 0/37) | FAIL (`FCHEM-CLM-SELECTION-NOT-COVERED`) | PASS (score-calibrated >= 34/37) | `docs/delivery/BD-451/bd_451_05_log.jsonl` |
| Winner's curse deterministic (`BD-451.06`) | `PD-121` marginal-only grant for top 37 of 10^5 | FAIL (`FCHEM-CLM-SELECTION-NOT-COVERED`) | PASS (refuses until confirmed) | `docs/delivery/BD-451/bd_451_06_log.jsonl` |
| Winner's curse stochastic envelope (`BD-451.07`) | `PD-121` as-if-unselected mutant (>5/400 frames) | FAIL (detected by BD-505 `OcEnvelopeDriver`) | PASS (<=5/400 frames; exact P=0.99335) | `docs/delivery/BD-451/bd_451_07_log.jsonl` |
| Selection episodes (`BD-451.08`) | `ED-20` 20 picks in 1 ICC=0.9 episode (`n_eff=1.10`) | FAIL (`FCHEM-CLM-INSUFFICIENT-CLUSTERS`) | PASS (20 independent episodes qualify) | `docs/delivery/BD-451/bd_451_08_log.jsonl` |
| Pool growth (`BD-451.08`) | Silent reuse of `M=20` guarantee at `M=10,000` | FAIL (`FCHEM-CLM-SELECTION-NOT-COVERED`) | PASS (matching `M` passes; mismatch refuses) | `docs/delivery/BD-451/bd_451_08_log.jsonl` |

## BD-505 OC-Envelope Driver Verdict (`BD-451.07`)
- Driver: `fchem_vv::gauntlet::oc_envelope::OcEnvelopeDriver::run_cutoff_envelope`
- Test: `crates/fchem-vv/tests/g_clm_71_oc_driver.rs::bd_451_07_g_clm_71_winners_curse_400_frames_judged_by_bd_505_oc_driver`
- Envelope: 400 sealed independent frames of 10^5 Gaussian candidates, cutoff `<= 5` frames reaching `>= 34/37` (exact binomial acceptance `0.99335`; count oracle accepts 5, rejects 6; `PD-185b` refused at registration).
- Verdict: `honest_accepted = true`, `planted_detected = true`, `overall_accepted = true`.

## Stale-Binding Verification (§50.0)
Verified by `docs/delivery/BD-557/verify_m1_gate_records.py bd-451-g-clm-71`: candidate revision `31704276fd68972c200f3be853c7b32b8192e358` returns `PASS`; a copy bound to `0000000000000000000000000000000000000000` reads stale and `PENDING`.
