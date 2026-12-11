# `probes/w7-md-pilot` — W7 United-Atom & `G-RUNG-15` All-Atom MD Pilot Probe

- **Scope:** Standalone off-graph Cargo workspace (`members = [".", "timing"]`), excluded from the root `Cargo.toml`. Zero main-workspace crates may depend on this probe (`ADR-016.8`; `G-SUB-05`; `KILL-PORT-02`). Adds no new probe slot for `BD-188` (`G-RUNG-15`).
- **Named Bets / Gates & Lifecycle:** Names `BET-09`, `G-RUNG-07`, and `G-RUNG-15`. Expires at the **month-12 K2 decision** (folded into `fchem-rung-md` if `BET-09` / `G-RUNG-07` / `G-RUNG-15` pass, or frozen if `KILL-RUNG-04` / `KILL-RUNG-02` fires). Sits on no `loc_budget.toml` crate row (off-graph).
- **Operator Ruling (`BD-072` / `OPEN-RUNG-17`):** Confirmed by `ADR-122` on 2026-12-04 (`plan/spec/open_items.toml`, `plan/spec/adrs.toml`, `docs/delivery/BD-072/log.jsonl`) to host both the timing half (`BD-009`, `timing/`), the W7 pilot engine/sampler/density half (`BD-119`, `BD-402`, `BD-120`), and the `G-RUNG-15` all-atom extension (`BD-188`, `BD-189`).
- **Dependencies:** Pure Rust `std` only (`#![forbid(unsafe_code)]`, `edition = "2024"`, zero external crates).

## Epistemic & Licensing Boundaries

1. **TraPPE-UA Parameters (`INV-RUNG-15`; `D-012`; `OPEN-OWN-13(a)`):** Stored strictly as dev-only test fixtures under `tests/fixtures/trappe_ua.toml` with explicit citation (Martin & Siepmann, 1998). Never packed into `fchem-packs` and never shipped. Any non-dev / shipped path refuses `FCHEM-RUNG-LICENCE`.
2. **OpenFF Sage All-Atom Parameters (`BD-188.03`; `INV-RUNG-15`; `OPEN-OWN-13(a)`):** Stored strictly as dev-only fixtures under `fixtures/ff/openff_sage_dev.toml` (`dev_only = true`, `shippable = false`, CC-BY-4.0 citation, verbatim 1-4 decimal source strings `"0.8333333333"` / `"0.5"`). Never packed into `fchem-packs` and never shipped; any non-dev / shipped path refuses `FCHEM-RUNG-LICENCE`.
3. **Verification Only:** Every receipt emitted by `w7-md-pilot` is marked `"verification only"`, emits `colour = null` and `grants = []`, and feeds no product slot. The W7 united-atom half (`BD-119`/`BD-402`/`BD-120`) is ineligible for `G-RUNG-15`; `BD-188` delivers and verifies the all-atom engine on small configurations only and makes **no timed `G-RUNG-15` run** (`BD-189` freezes `g-rung-15.toml` and runs the single capped 30k-atom timed case).
4. **Ensemble-Sampler Gate (`BD-402`):** An NVT or NPT stage result taken from a sampler without `BD-402` verification refuses `FCHEM-RUNG-ENSEMBLE-UNVERIFIED`.
5. **No Production Run Without `OPEN-RUNG-17` Confirmation:** `BD-119` and `BD-188` deliver the engines and unit/property/metamorphic/liveness tests; `BD-120` owns the frozen `w7-reference.toml` density run and `BD-189` owns the frozen `g-rung-15.toml` timed run.

## Local Budget & Envelope Types (`BD-119.06` / `BD-030`)

Because this probe is strictly off-graph and must not introduce main-workspace dependency edges, `src/budget.rs` carries a **local std-only copy** of `crates/fchem-runtime/src/envelope.rs` (`Envelope { mem_bytes, cores, wall }`, `RULE_1_1` = 16 GiB / 8 cores / 3600 s, `KernelBudget { wall, steps, bytes }`, `LineageId`) with identical field names and cumulative lineage-charging semantics (`BD-030`, `ADR-016.13`, `RULE 1.1`). Every test and run executes under `RULE 1.1` through `rch`: `timeout <= 3600 s`, `<= 8 threads`, `<= 16 GiB`, retries charged cumulatively to the lineage.
