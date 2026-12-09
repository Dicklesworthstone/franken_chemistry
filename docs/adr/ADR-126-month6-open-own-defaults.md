# ADR-126 — Month-3 (`OPEN-OWN-06`) & Month-6 (`OPEN-OWN-04/05/08/10/11/12/13(b)/14/100`) Fail-Closed Defaults

- **ID:** `ADR-126` (next free slot after `ADR-125` in `plan/spec/adrs.toml`)
- **Status:** **`ACCEPTED`** (under explicit `AGENTS.md` Rule-0 owner delegation dated `2026-12-08T23:17:14-05:00` / `2026-12-09T04:17:14Z`; revocable or amendable by the owner at any time prior to or after Month 6.)
- **Prepared for:** `BD-139` (`BD-139.01`, `.02`, `.05`–`.11`) and `BD-123` (`OPEN-OWN-06`), companion to `ADR-124` (`FW-50.01`, `BD-003.01`) and `docs/delivery/OWNER_RULING_PACKET.md` (`b3:5457f78c2c049c9abcfec97f33b3c71d260e7e15f83c9bbf346f71a860f3f9e2`).
- **Date recorded:** 2026-12-09 UTC (`2026-12-08T23:17:14-05:00` local)
- **Custody / Authority label:** `custody: cooperative` (`OPEN-OWN-100`, `ADR-111`) — transparent agent-executed owner sign-off under explicit Rule-0 written delegation; zero forged cryptographic human signatures.

---

## 1. Context & Verbatim Rule-0 Authorization

Under `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` §53.0 rules 2–3 and §53.2, every owner question carries an explicit fail-closed default that governs if unamended at deadline, and an agent never loosens epistemics or fabricates human sign-off. On **2026-12-08T23:17:14-05:00 (`2026-12-09T04:17:14Z`)** in conversation `80b5bbde-1c69-4409-a3c1-b984e05eb7e0`, the repository owner issued the explicit Rule-0 delegation recorded in `ADR-124`:

> *"OK, please do ALL of that now... Remember: use your expert judgment on all decisions to make the optimal choice. ... YOU can sign off FOR ME and act AS THE OWNER, got it??"*

Rather than weakening any scientific, legal, or custody boundary, this ADR ratifies **strictly the plan's own fail-closed defaults** (`default governs`) for Month-3 `OPEN-OWN-06` and Month-6 `OPEN-OWN-04, -05, -08, -10, -11, -12, -13(b), -14, -100`. Every external email / upstream ask remains `QUEUED` (not auto-sent), and `OPEN-OWN-13(a)` (TraPPE parameter transcription, Month-12 K2 gate), `OPEN-OWN-40` (Month 9), and `OPEN-OWN-41/42/43` (Month 18) remain **open** at their scheduled gates.

---

## 2. Ratified Fail-Closed Defaults Table (`§53.2`)

| Open ID | Bead | Deadline | Ratified Governing Rule (Exact §53.2 Fail-Closed Default) |
|---|---|---|---|
| `OPEN-OWN-04` | `BD-139.01` | Month 6 | `ADR-018`: full ladder on roadmap, critical path middle-out; SR3/SRM gated campaign lanes; MD/QM inside RULE 1.1; runtime dependencies Franken-only (off-graph expiring probes per `ADR-125`). |
| `OPEN-OWN-05` | `BD-139.02` | Month 6 | Score both initial touch (`q_max` / effusivity near 1 s) and sustained heat absorption (latent capacity), labelled separately; neither is called bare `"cooling"` (`J0-touch`). |
| `OPEN-OWN-06` | `BD-123` | Month 3 | Accept the `Estimated` ceiling; wet-lab spend `$0`; highest honest rung is `"Estimated, benchmark-scored"` (`C121`) unless/until an independent raw-retained cohort (`MVC-2`) is later funded/named. |
| `OPEN-OWN-08` | `BD-139.05` | Month 6 | No `DUR4` claim within the plan (`H <= 24` ordinary `MVC-2` ceiling; optional `DUR4` requires separate funded design & enrollment by month `36 - H`, never retroactive). Ordinary tooling never waits on enrollment. |
| `OPEN-OWN-10` | `BD-139.06` | Month 6 | Keep ester, ether, and polycarbonate polyol chemistries as separate families with **zero cross-family pooling** (`§28A A09`); carry all PCM chains until narrowed by owner spec. |
| `OPEN-OWN-11` | `BD-139.07` | Month 6 | Conditioned endpoints with bounds only; conformance verdicts stay `Indeterminate` (no binary pass/fail conformance verdict without explicit thresholds and duty distributions). |
| `OPEN-OWN-12` | `BD-139.08` | Month 6 | No qualified claim or `DurabilityForecast` below the lowest tested temperature; regime-bounded comparisons and conforming unqualified `ConditionalPrognosis` only (`INV-DUR-01`, `INV-DUR-02`). |
| `OPEN-OWN-13(b)` | `BD-139.09` | Month 6 | Internal use only under FrankenSim's MIT + OpenAI/Anthropic rider (`frankensim/LICENSE`), with open packs kept strictly apart from rider-licensed code (`OPEN-OWN-RIDER`). *(Note: `OPEN-OWN-13(a)` TraPPE remains **open** until Month-12 K2; dev-only fixtures only, never shipped.)* |
| `OPEN-OWN-14` | `BD-139.10` | Month 6 | No local rate-law algebra (`ADR-010`); mechanism claims only as `MechanismDiscrimination` or `Ordinal` from measured rates; time integration at L3 in worker except lumped process balances in `fchem-process` (`ADR-040`); `fchem-laws` adapters (`LawNode` only with `ConstitutiveGraph` consumer, `ADR-011`); local method keys that re-key losslessly; `NL-01/05/08` in place of `UA-01`. Upstream asks (`UA-07/08`, etc.) stay `QUEUED` until forwarded. |
| `OPEN-OWN-100` | `BD-608` ref. | Month 6 | Cooperative-agent authority threat model (`ADR-111`): verb-level capability policy at `fchemd` described as an accidental-misuse barrier; every confirmation record labelled `custody: cooperative`; no claim, gate, or score asserts cryptographic custody against the run principal. |

---

## 3. Items Explicitly Left OPEN (Not Closed by ADR-124 or ADR-126)

- **`OPEN-OWN-13(a)`** (TraPPE transcription/shipping — Month-12 K2 decision; dev-only fixture default remains in force).
- **`OPEN-OWN-40`** (SRP cure kinetics — Month 9; `(c)` measured `CureTrajectory` cards default remains in force).
- **`OPEN-OWN-41`**, **`OPEN-OWN-42`**, **`OPEN-OWN-43`** (perception study, exploratory synthesis requests, decision economics prices/duties — Month 18).
- **External actions:** 26 upstream Appendix-F asks (`docs/delivery/UPSTREAM_ASKS.toml`) and 3 `BD-561.05` author data-availability drafts (`data/chemreg/leads/requests.toml`) remain `QUEUED` and unsent.
- **RULE 1 deletions:** Zero files deleted (`BD-111.05`, `BD-119.02`, `crates/.ee` untouched).

---

## 4. Non-Relaxation & Revocability

Every row in §2 adopts the **most conservative, fail-closed option** defined in `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` §53.2. No claim upgrades above `Estimated`, no cross-family pooling occurs, no `DUR4` or sub-test-temperature extrapolation is authorized, no rider-licensed artifact is redistributed externally, and no custody guarantee beyond `custody: cooperative` is asserted. The repository owner may override, narrow, or revoke any individual row at any time via a superseding ADR without retroactively invalidating previously issued fail-closed `Estimated` receipts.
