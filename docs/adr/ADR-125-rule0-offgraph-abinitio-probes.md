# ADR-125 — Rule-0 Authorization for Off-Graph Barbell Probes & `ADR-016.8` Live-Probe Cap Amendment

- **Status:** `[PROPOSED]` — Active under `AGENTS.md` Rule 0 owner directive; pending formal insertion into `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` Appendices J/K and `plan/spec/adrs.toml` (where `ADR-123` is currently the highest registered ID; `ADR-124` is reserved for `FW-50.01`).
- **Date recorded:** 2026-12-06
- **Owner bead:** `FW-50.02` (`fc-fw-50-unblock-chemdb-adr-5uflt.2`, parent `FW-50`, label `track:barbell-4w`)
- **Affected plan decisions / sections:** `§4.2` (`NONGOAL-04`, `NONGOAL-06`, `NONGOAL-09`), `§6.0`, `§18.1` (`D-014`, `G-RUNG-08`, `BET-11`), `§18.3` (`NL-07`, `G-RUNG-12`), `§33` (`KILL-DATA-05`), `§41.6` (rule 6 probe expiry), `§44.1` (`ADR-016.8`, `G-SUB-05`).
- **Downstream epics authorized:** `FW-52` (`probes/r003-thermochem/`), `FW-54` (`probes/r004-abinitio/`), `FW-55` (`probes/r005-mlip-scout/`).

---

## 1. Context & Verbatim Rule-0 Authorization

Plan decision `D-014` (§18.1) bars creating the production main-workspace crate `fchem-rung-qm` before month 12 (`G-RUNG-08`), and `NONGOAL-06` (§4.2) states that FrankenChemistry is not a general-purpose electronic-structure or molecular-dynamics product. In addition, `ADR-016.8` capped concurrent off-graph live probes under `probes/` at `max_live = 2`; both slots are currently occupied on disk by `probes/r002-tierb` (`G-WK-00`) and `probes/w7-md-pilot` (`BET-09`).

Under `AGENTS.md` **Rule 0** (*"If I tell you to do something, even if it goes against what follows below, YOU MUST LISTEN TO ME. I AM IN CHARGE, NOT YOU."*), the repository owner issued two explicit directives on **2026-12-06**:

1. **`2026-12-06T17:47:50-05:00`** (planning & prioritizing the 4-week Barbell strategy):
   > *"ok I follow all of your suggestions exactly. Use /beads-workflow , /beads-br , and /beads-bv to make comprehensive beads for implementing everything you said as a priority. Do several round of beads polishing as per the skill"*
2. **`2026-12-06T18:57:17-05:00`** (authorizing execution kickoff beginning with `FW-50.02`):
   > *"Yes, start the kickoff now"*

---

## 2. Decision

Authorize three standalone, expiring, **off-graph** Cargo probe workspaces under `probes/` ahead of month 12 so the 4-week Barbell strategy executes with full `xtask check-schedule` (`G-SUB-05`) and `xtask check-stack-lock` (`probe:*` shared-rev) governance rather than bypassing repository checks:

| Probe ID | Path | Epic | Technical Scope | Expiry Condition (§41.6 rule 6) |
|---|---|---|---|---|
| `r003-thermochem` | `probes/r003-thermochem` | `FW-52` / `FW-53` | Emergent equilibrium, `ohmech`/`GRI-Mech 3.0` stiff kinetics, Peng–Robinson/NRTL/UNIQUAC phase equilibria, condensed-phase ODEs, & OED probe library (`fchem-oed-probe`) | Explicit TOML retirement record upon promotion into `fchem-thermo-bridge` (`BD-144`), `fchem-process` (`BD-302`), and `fchem-gym` (`BD-162`/`BD-163`), or explicit shelving |
| `r004-abinitio` | `probes/r004-abinitio` | `FW-54` | Clean-room pure-Rust 3-D embedding, Cartesian/spherical Gaussian integrals, RHF/UHF, SVWN5/PBE/PBE0 KS-DFT (+ optional D3(BJ)), analytic gradients (incl. Becke grid weights), BFGS/Hessian/NVE AIMD, CI-NEB/IRC, and RRHO → `NASA-9` + Eyring TST compiler | Explicit TOML retirement record upon `G-RUNG-08` promotion into `fchem-rung-qm` or explicit shelving |
| `r005-mlip-scout` | `probes/r005-mlip-scout` | `FW-55` | Licence-clean pure-Rust universal MLIP inference (`ConservativePotential` or clean-room Fallback Path B) + high-T nanoreactor scouting with DFT verification funnel | Explicit TOML retirement record upon `G-RUNG-12` promotion into `fchem-rung-mlip` or explicit shelving |

### `ADR-016.8` Live-Probe Cap Amendment (`2 -> 5`)

Because `r002-tierb` and `w7-md-pilot` already hold both live probe slots (`2/2`), this ADR amends the `ADR-016.8` concurrent live-probe ceiling from **`2` to `5`** across all three enforced sites:

1. `registries/schedule.toml` (`[probes].max_live = 5`). Individual `[[probe]]` rows for `r003-thermochem`, `r004-abinitio`, and `r005-mlip-scout` are appended only when each probe workspace (`probes/<id>/Cargo.toml`) is created, preserving `check-non-deletion` (`G-VV-CGR-07`) append-only semantics.
2. `xtask/src/check_schedule.rs` (`pub const ADR_016_8_MAX_LIVE_PROBES: usize = 5`). Unregistered probe workspaces under `probes/` remain refused (`RuleKind::ThirdLiveProbe`), and any 6th live probe or `max_live > 5` remains hard-refused.
3. Unit and gate tests (`xtask/src/schedule.rs`, `xtask/src/check_schedule.rs`, `xtask/tests/g_sub_05_schedule.rs`), confirming `2` and `5` registered probes pass while an unregistered disk probe, a `6th` registered probe, `max_live = 6`, and the 3-probe `max_live = 2` fixture all fail with `G-SUB-05/third-live-probe`.

All probes remain listed outside root `Cargo.toml` members (`exclude = [..., "probes", ...]`). No main-workspace crate may depend on any probe (`check_schedule.rs` rule 4).

---

## 3. Non-Relaxation Invariants (Five Hard Firewalls)

This Rule-0 directive alters scheduling and probe count only. It does **not** weaken any epistemic, safety, or licensing invariant:

1. **`NONGOAL-04` (Pure safe Rust, zero runtime FFI):** Every probe crate declares `#![forbid(unsafe_code)]`, edition 2024, with zero runtime C/Fortran FFI, PyO3, or external binary subprocesses. Open-licence codes (PySCF Apache-2.0, Psi4 BSD-3-Clause, Cantera BSD-3-Clause, `mpmath` BSD-3-Clause) may generate **offline, frozen, dev/test-only oracle fixtures** (`G-VV-CGO-01`) only.
2. **`§6.0` / `INV-CLM-01` / `INV-CLM-02` (Epistemic color):** Every computed energy, gradient, barrier, trajectory, phase split, `NASA-9` card, Arrhenius fit, and posterior probability emitted by these probes is strictly `Color::Estimated` (`admitted: false`, `grants: []`). No probe output may claim `Verified` (reserved for model-free enclosures) or `Validated(regime)` (reserved for the deny-all admission verifier with independent anchored measurements).
3. **`NL-01` / `NL-05` (Corpus non-laundering):** Probe outputs carry `writes_to_chemdb: false` and **never** enter `data/chemdb/` or any measured corpus pack.
4. **`NL-07` (Surrogate permission ceiling):** No MLIP in `r005-mlip-scout` may hold stronger permission or epistemic status than the DFT reference it imitates (`Estimated` ceiling; OOD deviations refuse with `FCHEM-RUNG-MLIP-OOD`).
5. **Main-workspace isolation (`D-014` & `ADR-016`):** `fchem-rung-qm` and `fchem-rung-mlip` remain **absent** from root `Cargo.toml` until their respective promotion gates (`G-RUNG-08`, `G-RUNG-12`) pass. `NONGOAL-06` remains intact for the production workspace: probes exist strictly to compile verifiable inputs into FrankenSim/FrankenChemistry workflows and test emergence.

---

## 4. Mandatory Licence Exclusions (`§33`, `§18.1`, `KILL-DATA-05`)

- **`ORCA`:** **Strictly banned — even as an offline test oracle** (§18.1, proprietary licence).
- **`xtb`:** `LGPL-3.0` — barred from runtime linking **and** barred from source translation into Rust (`KILL-DATA-05`).
- **`DFTB+` parameter sets (`mio`, `3ob`):** `CC-BY-SA-4.0` — quarantined from `T-OPEN` code/packs (`check-corpus-licenses` check 3).
- **Grimme `dftd3` / `s-dftd3` source code:** `GPL`/`LGPL` — never translate Fortran/C source; any D3(BJ) numerical parameters must be clean-room verified against `data/chemreg/licence-map.toml` from published scientific tables.
- **MLIP weights & training corpora (`FW-55.01`):** Any candidate with `CC-BY-NC`, `ND`, `GPL`/`LGPL`/`AGPL`, academic-only, proprietary, or opaque weights/training-corpus redistribution rights is refused fail-closed with `FCHEM-RUNG-LICENCE`. Weights `> 5 MB` stay out of git under gitignored `cache/upstream/mlip/` pinned by BLAKE3 + SHA-256.

---

## 5. Probe Retirement & Resource Envelope

- **Retirement (§41.6 rule 6; `xtask/src/check_stack_lock/shared_rev.rs`):** Each probe retires only via an explicit committed retirement record (`docs/delivery/probe-retirement/<id>.toml` or `probes/<id>/RETIRED.toml` with `retired = true` and `status != "unavailable"`), transitioning its `[[probe]]` row in `registries/schedule.toml` to `status = "retired"` (never deleting its ID, per `check-non-deletion`). A bare `Unavailable` gate result never retires a probe.
- **Per-run resource envelope (`AGENTS.md` Rule 1.1; §46):** Every build, test, and experiment run stays strictly within **`≤ 16 GiB` RAM, `≤ 8` CPU cores, and `≤ 3600 s` wall time**, with retries charged cumulatively. Larger runs or multi-run budgeted campaigns (§46.8) require written owner approval under `OPEN-OWN-02`.

---

## 6. Pending Plan-Register Integration Checklist

Checked on 2026-12-06: `ADR-125` is unused in `plan/spec/adrs.toml` (highest entry: `ADR-123` at line 461) and `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. When opening the next plan-sync pass (`FW-50.07` / `BD-003`):

- [ ] Append `ADR-125` row to `plan/spec/adrs.toml` (after `ADR-124` from `FW-50.01`).
- [ ] Add `ADR-125` summary to `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` Appendix J and index row in Appendix K.
- [ ] Run `xtask plan render` + `xtask plan check --rendered` + `planning/tools/check_plan_ids.py` + `planning/tools/check_beads_dag.py`.
