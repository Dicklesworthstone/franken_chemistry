# FW-79.04 · 24-Hour `franken_chemistry` RCH Fleet Audit & Repo-Side Fixes

- **Measurement window:** `2026-12-21T08:54:04Z` → `2026-12-22T08:54:04Z` (`24.0 h`)
- **Collector & §56.0 emitter:** [`docs/delivery/FW-79/fleet_audit.py`](fleet_audit.py) → [`docs/delivery/FW-79/fleet_log.jsonl`](fleet_log.jsonl) (`118` rows; zero worker hostnames or worker IP addresses anywhere in this report or log)
- **Sources combined (local RCH state filtered strictly to `/Users/jemanuel/projects/franken_chemistry`):**
  1. Durable job leases (`~/.local/state/rch/job-leases/*.json`): **42** unique remote builds
  2. Pre-execution admission/proof incidents (`~/.local/state/rch/incidents.jsonl`): **45** events
  3. Daemon queue & source-owner events (`~/.config/rch/logs/daemon.log`): **31** events

---

## 1. Summary of 24-Hour Outcomes (`118` Events)

### Overall Outcomes Across All Three Sources

| Outcome | Count | Share | Notes |
|---|---:|---:|---|
| `REFUSED` | 57 | 48.3% | 45 pre-execution incidents + 12 durable-lease admission refusals |
| `QUEUE_TIMEOUT` | 23 | 19.5% | Daemon queue wait expired before worker placement (`14,997 s` total wait) |
| `PASS` | 17 | 14.4% | Remote builds/tests exited `0` (40.5% of the 42 durable leases) |
| `BUILD_OR_TEST_FAIL` | 12 | 10.2% | Remote execution ran and returned cargo exit `1` (7), `101` (4), or `2` (1) |
| `WORKER_EXCLUDED` | 8 | 6.8% | Source-owner contention (`bd-p3kuz`: another owner held project source on worker) |
| `TIMEOUT` | 1 | 0.8% | Remote execution hit 3600 s wall deadline (`exit 137`) |

### Durable Job Leases (`42` Unique Remote Builds)

| Command Class | `PASS` | `BUILD_OR_TEST_FAIL` | `REFUSED` | `TIMEOUT` | Total |
|---|---:|---:|---:|---:|---:|
| `test` | 3 | 6 | 2 | 0 | 11 |
| `build` | 7 | 1 | 3 | 0 | 11 |
| `clippy` | 2 | 1 | 7 | 0 | 10 |
| `other` (including `mutants` shell jobs) | 5 | 4 | 0 | 1 | 10 |
| **Total** | **17** | **12** | **12** | **1** | **42** |

- **Passed lease wall time (`n = 17`):** min `127.8 s`, median `616.6 s`, max `4,479.8 s`.
- **Refused lease wasted wall time (`n = 12`):** min `66.5 s`, median `504.7 s`, max `1,824.1 s`, **total `6,241.7 s` (`1.73 h`)**.
- **Queue-timeout wasted wait time (`n = 23`):** min `300 s`, median `300 s`, max `3,299 s`, **total `14,997 s` (`4.17 h`)**.
- **Combined wasted time from preventable refusals and queue timeouts:** **`21,238.7 s` (`5.90 h`)** in one 24-hour period.

---

## 2. Breakdown by Refusal / Failure Cause

| Cause / Code | Count | Source | Primary Trigger |
|---|---:|---|---|
| `RCH-I012` (`ProofRefusal`) | 38 | `incidents.jsonl` | `33` `all workers at capacity`, `3` `RCH_SOURCE_NAMESPACE_PRE_ADMISSION_FAILED`, `1` dependency preflight, `1` queue timeout |
| `QUEUE-TIMEOUT-300s` / `301s` | 19 | `daemon.log` | Callers left `RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS` at the 300 s default during fleet bursts |
| `RCH-SOURCE-OWNER-EXCLUSION` | 8 | `daemon.log` | Another owner/session held `franken_chemistry` source checkout on candidate `rch-worker` (`bd-p3kuz`) |
| `RCH-CPU/cpu_admission_refused` | 7 | `job-leases` | All 7 occurred on `clippy` jobs requesting multiple slots under worker CPU contention |
| `RCH-I001` (`NoAdmissibleWorkers`) | 7 | `incidents.jsonl` | `5` remote worker CPU admission refused + `2` `RCH-E330` remote build disk budget exceeded |
| `CARGO-EXIT-1` / `101` / `2` | 12 | `job-leases` | Genuine compilation or test failures during development/audit |
| `QUEUE-TIMEOUT-1199s..3299s` | 4 | `daemon.log` | Long queue timeouts (`1199 s`, `2399 s` × 2, `3299 s`) under sustained fleet saturation |
| `RCH-E330/disk_admission_refused` | 3 | `job-leases` | Pre-launch disk reservation (`20 GiB` budget + `10 GiB` floor) rejected even on workers with `55–61 GiB` free |
| `RCH-ADMISSION-120` | 2 | `job-leases` | Pre-execution admission exit `120` on `test` jobs |
| `RCH-DEADLINE-137` | 1 | `job-leases` | `fchem-specimen` mutation shard hit 3600 s wall limit |

---

## 3. Root Causes on Our Side

1. **Multi-slot requests (`-j 2` and inherited `.cargo/config.toml` `jobs = 8` → `estimated_cores = 4`) drove the vast majority of refusals:**
   - **43 of 45 (95.6%)** pre-execution incidents ran with `-j 2`, and **2 of 45 (4.4%)** omitted `-j` altogether (inheriting `[build] jobs = 8` from `.cargo/config.toml`, which `rch admit` maps to `estimated_cores = 4`, automatically disqualifying 2-slot workers with `slots.request_exceeds_capacity`).
   - **7 of 12 (58.3%)** durable-lease refusals were `cpu_admission_refused` on `clippy` jobs.
   - **0 of 45** incidents set `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_PROFILE_TEST_DEBUG=0`.
2. **Default `300 s` queue wait caused `19 of 23` (`82.6%`) of queue timeouts:**
   - Callers omitting `RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS` timed out at `300 s` and re-entered the queue repeatedly, amplifying contention and wasting `4.17 h`.
3. **Unignored non-Rust workspace bloat inflated every sync to `~49.8 MB`:**
   - `.rchignore` did not exclude untracked `web/out` (`42 MB`), `web/media` (`24 MB`), `web/node_modules`, `.beads/issues.jsonl.*.tmp` (`41 MB`), `.beads/*.db-wal-cert` (`2.3 MB`), or `.ruff_cache`. Slow SSH syncs took `5–7 min` per attempt before pre-launch disk checks even ran (multiplying the `504.7 s` median cost of every pre-launch refusal).
4. **Inflated disk reservations (`RCH-E330`, `20 GiB` growth budget + `10 GiB` floor):**
   - Full DWARF debug info (`debug = 2` default when `CARGO_PROFILE_*_DEBUG=0` is unset) bloats remote `target/` artifacts and pushes `rch`'s disk headroom reservation to `39–96 GiB` across active builds.

---

## 4. Fixes Applied Under Our Control & Follow-Up Bead

1. **Applied — Repo-standard 1-slot, zero-debuginfo RCH wrapper ([`planning/tools/rch_cargo.sh`](../../../planning/tools/rch_cargo.sh)) & [`AGENTS.md`](../../../AGENTS.md) Toolchain guidance:**
   - Enforces `RCH_BUILD_SLOTS=1`, `CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`, `RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS=1800`, and automatic `-j 1` injection on `cargo test|clippy|check|build|run|doc|rustdoc|bench` when no `-j` flag is provided, strictly via `rch exec --require-remote`.
   - Leaves `.cargo/config.toml` untouched so `xtask/src/ci/lanes.rs:131` (`BD-003.08` / §46.5 exact `jobs = 8` check) and the 30+ M0 gate receipt inputs in `registries/gate_inputs.toml` remain valid.
2. **Applied — Trimmed non-Rust sync bloat in [`.rchignore`](../../../.rchignore):**
   - Added `web/node_modules`, `web/out`, `web/media`, `.beads/issues.jsonl.*.tmp`, `.beads/*.db-wal-cert`, and `.ruff_cache`. Verified against `xtask/src/check_stack_lock/probe_sync.rs` (zero forbidden patterns excluded) and `registries/gate_inputs.toml` (not a gate input; zero receipt invalidation).
3. **Beaded for coordinated/owner-gated follow-up — `FW-79.14` (`fc-bd-001-fw-79-steering-and-capacity-owner-ruling-et617.14`):**
   - Covers relaxing `xtask/src/ci/lanes.rs:131` from exact `jobs == Some(8)` to `1..=8`, propagating `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_PROFILE_TEST_DEBUG=0` into `lanes::child_env`, and clearing stale inflated disk footprints after `FW-79.01` / `FW-79.13` rule on gate receipt reuse.
