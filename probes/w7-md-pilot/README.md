# `probes/w7-md-pilot` — W7 United-Atom n-Alkane MD Pilot Probe

- **Scope:** Standalone off-graph Cargo workspace (`members = [".", "timing"]`), excluded from the root `Cargo.toml`. Zero main-workspace crates may depend on this probe (`ADR-016.8`; `G-SUB-05`; `KILL-PORT-02`).
- **Lifecycle:** Expires at the month-12 K2 decision (folded into `fchem-rung-md` if `BET-09` / `G-RUNG-07` passes, or frozen if `KILL-RUNG-04` fires). Sits on no `loc_budget.toml` crate row (off-graph).
- **Operator Ruling (`BD-072` / `OPEN-RUNG-17`):** Confirmed by `ADR-122` on 2026-12-04 (`plan/spec/open_items.toml`, `plan/spec/adrs.toml`, `docs/delivery/BD-072/log.jsonl`) to host both the timing half (`BD-009`, `timing/`) and the pilot engine/sampler/density half (`BD-119`, `BD-402`, `BD-120`).
- **Dependencies:** Pure Rust `std` only (`#![forbid(unsafe_code)]`, `edition = "2024"`, zero external crates).

## Epistemic & Licensing Boundaries

1. **TraPPE-UA Parameters (`INV-RUNG-15`; `D-012`; `OPEN-OWN-13(a)`):** Stored strictly as dev-only test fixtures under `tests/fixtures/trappe_ua.toml` with explicit citation (Martin & Siepmann, 1998). Never packed into `fchem-packs` and never shipped. Any non-dev / shipped path refuses `FCHEM-RUNG-LICENCE`.
2. **Verification Only:** Every receipt emitted by `w7-md-pilot` is marked `"verification only"`, emits `colour = null` and `grants = []`, feeds no product slot, and is **ineligible for `G-RUNG-15`** (plan §17.7, §50.2; all-atom timing is `BD-188`/`BD-189`).
3. **Ensemble-Sampler Gate (`BD-402`):** An NVT or NPT stage result taken from a sampler without `BD-402` verification refuses `FCHEM-RUNG-ENSEMBLE-UNVERIFIED`.
4. **No Production Run Without `OPEN-RUNG-17` Confirmation:** `BD-119` delivers the engine and unit/property/liveness tests; `BD-120` owns the frozen `w7-reference.toml` density run.

## Local Budget & Envelope Types (`BD-119.06` / `BD-030`)

Because this probe is strictly off-graph and must not introduce main-workspace dependency edges, `src/budget.rs` carries a **local std-only copy** of `crates/fchem-runtime/src/envelope.rs` (`Envelope { mem_bytes, cores, wall }`, `RULE_1_1` = 16 GiB / 8 cores / 3600 s, `KernelBudget { wall, steps, bytes }`, `LineageId`) with identical field names and cumulative lineage-charging semantics (`BD-030`, `ADR-016.13`, `RULE 1.1`). Every test and run executes under `RULE 1.1` through `rch`: `timeout <= 3600 s`, `<= 8 threads`, `<= 16 GiB`, retries charged cumulatively to the lineage.
