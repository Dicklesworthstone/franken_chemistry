# G-VV-CGR-80 — Gate Kinds and Operating-Characteristic Envelopes (BD-505.01–BD-505.07)

- **Outcome:** `Historical(2026-12-10)`
- **Method:** `measured`
- **Value:** `honest=9/500<=11 PASS (P=0.994792); planted=19/500>11 DETECTED (P=0.998856); PD-185b refused; rule-7 1-seed refused; PD-185 DEFERRED (CG5-05/BD-153)`
- **Artefact:** `docs/delivery/BD-505/gate_evidence.json`
- **Artefact Digest:** `b3:fa365bc14bcb0c9b23bc4246e7e2c64ae6ae012734bec5f05c1549dbf080df5d`
- **Envelope Receipt:** `docs/delivery/BD-505/envelope_receipt.json` (`b3:d19eb67aa386882f5f16064526586052844512d247bc298b343bd0f37269a299`)
- **Per-Seed Log:** `docs/delivery/BD-505/e2e_bernoulli.jsonl` (1,000 per-seed lines `b3:0cb98c8504ed71788a664730c956c47f97ea33bfa04d8ccdba2527ee76163813`; 1,001 lines with envelope event `b3:15ceafd7aa5b5c6cd2ddc69a69a340a99250f2d689064ec3916a2be904346bb4`)
- **Commit:** `2d233820e272bbf629974b516e28899a4fef89a1`
- **Date:** `2026-12-10`

## Notes

- Registration (`PD-185b`), Rule 7 (one-seed stochastic receipt), and Envelope (`0.05` planted stream) arms are live in both directions (CGR-06) and listed in `crates/fchem-vv/CONTRACT.md` and `crates/fchem-vv/src/planted/entries.rs`.
- `PD-185` (`G-VV-CG5-05` multi-seed trapped sampler) is **DEFERRED** to `BD-153` (`2026-12-10`, M2/M3; `CG5-05` not live in M1 per §48.14), never `PASS`.
- Hand-offs recorded: `G-VV-CG2-61` pilot sampler arms (`BD-402`), §10.3 betting monitor (`BD-159`), M1 gate activation (`BD-136`), and `fchem-ledger` ingestion (`BD-142`, per §50.0 / `D1P-025`).
- Stale copy check verified (`stage = "gate-record-stale"`): a copy of `gate_evidence.json` checked against another candidate revision reads `PENDING`, never `PASS`.
- The gate passed at its own commit above. The record is dated and is not restamped as `PASS` at the M0 candidate, where no M0 row needs it.
  Its test `cgr_80_e2e_bernoulli_500_seeds_honest_planted_and_near_null` also passes there (`docs/delivery/BD-075/logs/vv.txt`).
