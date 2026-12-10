# BD-505 Close-Out Record (`G-VV-CGR-80`; R3X review, EP-20)

- **Closing Candidate Revision:** `2d233820e272bbf629974b516e28899a4fef89a1`
- **Date:** `2026-12-10`
- **Bead Scope:** `BD-505.01` (`fc-bd-505-2vh.1`) through `BD-505.07` (`fc-bd-505-2vh.7`). Parent `BD-505` (`fc-bd-505-2vh`) remains open solely on its plan-graph policy edge to `BD-075` (`G-WEDGE-00`).

## Artefacts & BLAKE3 Digests

| Artefact | Lines / Scope | BLAKE3 Digest |
|---|---|---|
| `docs/delivery/BD-505/log.jsonl` | 19 §56.0 JSON-lines (`BD-505.01`–`.07`, incl. `gate-record-stale`) | `b3:2ec43cafc7d9b14a1475ea92013c7c6f49c2039038fe1e4c185d734349d5d001` |
| `docs/delivery/BD-505/e2e_bernoulli.jsonl` | 1,001 §56.0 lines (500 honest + 500 planted + 1 envelope event) | `b3:15ceafd7aa5b5c6cd2ddc69a69a340a99250f2d689064ec3916a2be904346bb4` (first 1,000 per-seed lines: `b3:0cb98c8504ed71788a664730c956c47f97ea33bfa04d8ccdba2527ee76163813`) |
| `docs/delivery/BD-505/envelope_receipt.json` | Verbatim OC-envelope receipt (`G-VV-CGR-80` at `2d23382`) | `b3:d19eb67aa386882f5f16064526586052844512d247bc298b343bd0f37269a299` |
| `docs/delivery/BD-505/gate_evidence.json` | Candidate-bound BD-063 `gate_evidence` record (`2d23382`) | `b3:fa365bc14bcb0c9b23bc4246e7e2c64ae6ae012734bec5f05c1549dbf080df5d` |
| `docs/delivery/records/G-VV-CGR-80.md` | Delivery index record for `G-VV-CGR-80` | — |

## Remote Verification Receipts (`rch`, RULE 1.1: `<= 16 GiB`, `<= 8 cores`, `<= 3600 s`)

1. **RH-13 Clippy `-D warnings` (strictly preceding final tests at `2d23382`):**
   - `rch exec --clean-overlay --base HEAD --no-overlay -- cargo clippy --locked -j 2 -p fchem-vv -p xtask --features fchem-vv/gauntlet --all-targets -- -D warnings`
   - Worker `vmi1167313`, Job `j-30147264391414701`, `exit=0`, `0 warnings` (`2026-12-10T22:16:43Z`).
2. **ADR-009 No-`gauntlet` Release Check (at `127a96f`, byte-identical no-`gauntlet` inputs to `2d23382`, which only edited `tests/gate_kind_cgr80.rs` behind `required-features = ["gauntlet"]`):**
   - `cargo test --locked -j 2 -p fchem-vv` (without `--features gauntlet`)
   - Worker `vmi1152480`, Job `j-30147264391414596`, `exit=0` (compile_fail doctest confirmed `gauntlet` unavailable without feature).
3. **`fchem-vv` Gauntlet & BD-505 Verbatim Log/Receipt Suite at `2d23382`:**
   - `cargo test --locked -j 2 -p fchem-vv --features gauntlet --test gate_kind_cgr80 --test oc_envelope_e2e --test gate_model --test registry --test tolerances --test registered_arms --test liveness --test cgr_06 -- --nocapture`
   - Worker `trj`, Job `j-30147264391414704`, `exit=0` in `7.9s` (`BD-505.01`..`.04`, `.06`, `.07` schema check, `registered_arms`, `registry`, `liveness`, `cgr_06` all PASS).
4. **`xtask` CGR-80 Rule 7, Claims, Ratchet & Gate Records Suite at `2d23382`:**
   - `cargo test --locked -j 2 -p xtask --test cgr_80_rule7 --test chem_claims --test chem_claims_uses --test chem_claims_receipts --test cgr_05 --test cgr_05_rules --test cgr_07 --test bd_063_gate_records --test det_lints -- --nocapture`
   - Worker `ts1`, Job `j-30147264391414705`, `exit=0` in `20.5s`.
5. **Workspace `xtask` CLI Gates at `2d23382`:**
   - `xtask check-chem-claims`: Worker `vmi1167313`, Job `j-30147264391414707`, remote `exit=0`.
   - `xtask check-tolerances --no-base`: Worker `ovh-a`, Job `j-30147264391414708`, remote `exit=0`.
   - `xtask check-det-lints`: Worker `trj`, Job `j-30147264391414709`, remote `exit=0`.
   - `xtask check-gates`: Worker `hz4`, Job `j-30147264391414710`, remote `exit=0`.
   - `xtask loc`: Worker `trj`, Job `j-30147264391414711`, remote `exit=0` (`2.5s`, workspace `KILL-SUB-04` / fixtures / reserved-crate check green; per-crate non-test LOC of `fchem-vv` and `xtask` were already above uncalibrated M0 `loc_budget.toml` TARGET highs prior to `c6a9b6d`, pending M1 §44.4 calibration).
   - Independent read-only SM-1 audit (`ef1651ba-333c-41df-9717-f652c918901d`): `VERDICT: CLEAN — 0 blocking findings`.
   - `xtask check-log docs/delivery/BD-505/log.jsonl`: Worker `trj`, Job `j-30147264391414712`, remote `exit=0` (19/19 lines valid).
   - `xtask check-log docs/delivery/BD-505/e2e_bernoulli.jsonl`: Worker `ts1`, Job `j-30147264391414713`, remote `exit=0` (1,001/1,001 lines valid).
   - `xtask check-closures`: Worker `trj`, Job `j-30147264391414718`, remote `exit=0` (`0` findings across `768` closed beads; `import_beads.py verify` = `VERIFY OK`).

## Done-When Clause-by-Clause & Arm-by-Arm Summary

- **`BD-505.01` (`GateKind`, `INV-VV-80`, §48.2 declarer rule):** All 264 gates in `crates/fchem-vv/registers/gates.txt` declare exactly one `GateKind`: `219 DeterministicInvariant`, `8 NumericalConvergence`, `26 EmpiricalValidation`, `11 StochasticOperatingCharacteristic` (each bound to its committed `registries/oc/*.toml` record). Kind-less gates, bare stochastic gates, pass-rule contradictions, and second declarations outside the register row fail closed.
- **`BD-505.02` (Exact binomial cutoffs & count oracle):** Pure-safe `BigUint` arithmetic (`crates/fchem-vv/src/gauntlet/binomial.rs`, zero `powi`/`libm`, zero `unsafe`):
  - `500` honest seeds at `p = 0.01`: cutoff `<= 11`, exact tail `P[X > 11] = 0.005208044254171333 <= 0.01`.
  - `200` power seeds at `p = 0.90`: cutoff `>= 170`, exact tail `P[X < 170] = 0.009508311946973259 <= 0.01`.
  - D1P-044 `p = 0.05` (`n = 200` -> `<= 18`, tail `0.005824`; `n = 500` -> `<= 38`, tail `0.004606`).
  - `1,000`-case seeded property (`seed = 0xbd50500210000001`): monotonicity, exact bound, and deterministic `CountOracle` verified.
- **`BD-505.03` (OC registration & `PD-185b` Registration arm):** All 11 committed `registries/oc/*.toml` files validate against `fchem-vv/fchem-gate-tolerances.toml` and `xtask check-tolerances`. Planted `PD-185b` ("every honest run passes", `accept_max_honest_failures = 0`, exact all-pass `0.99^1000 = 4.317e-5`) refused at registration; fixed-observed-ratio scaling refused; near-null `0.03` alternative refused; `1,000`-case parameter-omission property (`seed = 0xbd50500310000001`) PASS.
- **`BD-505.04` (Sealed-seed OC-envelope driver):** Counter-based BLAKE3 `SealedSeeds` (`crates/fchem-vv/src/gauntlet/oc_envelope.rs`); independent draws & revision/seed-root binding verified; `2,000` independent honest 500-seed envelopes at `p = 0.01` rejected `8 / 2,000 = 0.004 <= 0.01` (`seed = 0xbd50500420000001`); `500`-case rate-monotonicity property (`seed = 0xbd50500405000002`) PASS.
- **`BD-505.05` (`check-chem-claims` rule 7 arm):** Live CGR-80 validation enabled in `xtask/src/check_chem_claims/receipts.rs` (`("rule-7-cgr80-envelope", "BD-505")` removed from `FAIL_CLOSED`); planted one-seed receipt, 1-seed object, and wrong-revision stale receipt refused; honest candidate-bound 500-seed receipt accepted (`xtask/tests/cgr_80_rule7.rs`).
- **`BD-505.06` (500-seed Bernoulli e2e Envelope arm):** On sealed `500`-seed streams (`seed_root = b3:e65151fdb098e4ed27e7c1418457bb90a2bd1ec0789de8c32c422449bfbeb3ce`), honest `0.01` stream recorded `9 / 500 <= 11` (`PASS`, exact `P[acc] = 0.994792`); planted `0.05` stream recorded `19 / 500 > 11` (`DETECTED`, exact `P[acc] = 0.001144`); near-null `0.03` stream (`P[acc] = 0.180722`) refused as an invalid planted arm.
- **`BD-505.07` (Candidate binding, conformance list, deferrals, hand-offs):**
  - **Conformance list (`crates/fchem-vv/CONTRACT.md`):** Registration (`PD-185b`), Rule 7, and Envelope (`0.05` stream) entries verified present and wired into `crates/fchem-vv/src/planted/entries.rs` (`registered_arms` PASS).
  - **Deferred arm (§56.0 rule 4, NEVER `PASS`):** `PD-185` (trapped multi-seed double-well sampler, `G-VV-CG5-05`) — **DEFERRED** to owner `BD-153` (M2 `fchem-rung-network` kinetic MC / M3 `fchem-rung-md`), dated `2026-12-10` (`CG5-05` is not live in M1 per §48.14).
  - **Hand-offs:** `G-VV-CG2-61` pilot sampler arms (`PD-167`/`PD-168`/`PD-545`) -> `BD-402`; §10.3 betting monitor boundary arm (`G-CLM-07`) -> `BD-159`; M1 gate activation -> `BD-136`; `fchem-ledger` ingestion -> `BD-142` (§50.0 / `D1P-025`, no `BD-084` wait).
  - **Stale-copy schema check (`stage = "gate-record-stale"`):** `check_gate_evidence_binding` returns `CurrentPass` at `2d23382` and `StalePending` (`PENDING`) when evaluated against another revision (`ffffffffffffffffffffffffffffffffffffffff`).
