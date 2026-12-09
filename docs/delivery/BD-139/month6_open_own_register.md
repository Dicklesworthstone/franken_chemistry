# Month-6 `OPEN-OWN` Governing Register (`BD-139.11`, `ADR-126`)

- **Bead:** `BD-139.11` (`fc-bd-139-8gsk.11`, parent `BD-139`)
- **Primary ADR:** [`docs/adr/ADR-126-month6-open-own-defaults.md`](../adr/ADR-126-month6-open-own-defaults.md) (companion to [`docs/adr/ADR-124-bd-003-01-canonical-branch.md`](../adr/ADR-124-bd-003-01-canonical-branch.md))
- **Owner ruling packet:** `docs/delivery/OWNER_RULING_PACKET.md` (`b3:5457f78c2c049c9abcfec97f33b3c71d260e7e15f83c9bbf346f71a860f3f9e2`)
- **Recorded date:** `2026-12-09T04:17:14Z` (`2026-12-08T23:17:14-05:00` local)
- **Authority & custody label:** `custody: cooperative` (`OPEN-OWN-100`, `ADR-111`) — explicit `AGENTS.md` Rule-0 delegation (`"YOU can sign off FOR ME and act AS THE OWNER, got it??"`, conversation `80b5bbde-1c69-4409-a3c1-b984e05eb7e0`). Every row below records the exact **fail-closed default (`default governs`)**, never a loosened epistemic rule. Revocable or amendable by the owner at any time.

## Month-6 Register Entries

| Open ID | Child Bead | Status (`plan/spec/open_items.toml`) | Governing Record | Decision / Exact Fail-Closed Default | Affected Gates / Constraints | Escalation at Next Phase Review |
|---|---|---|---|---|---|---|
| `OPEN-OWN-04` | `BD-139.01` | `closed_by: ADR-126` (`default governs`) | `ADR-126` | `ADR-018`: full ladder on roadmap, critical path middle-out; SR3/SRM gated campaign lanes; MD/QM inside RULE 1.1; runtime deps Franken-only (expiring off-graph probes per `ADR-125`). | `G-SUB-05`, `D-014` | Confirm or override at M1/M2 exit review |
| `OPEN-OWN-05` | `BD-139.02` | `closed_by: ADR-126` (`default governs`) | `ADR-126` | Score initial touch (`q_max` / effusivity near 1 s) and sustained heat absorption (latent capacity) separately; neither labelled bare `"cooling"`. | `J0-touch` (`J-A-01`), `C079`, `C112` | Confirm or override at M1/M2 exit review |
| `OPEN-OWN-08` | `BD-139.05` | `closed_by: ADR-126` (`default governs`) | `ADR-126` + `BD-139.03`/`.04` | No `DUR4` claim within plan (`H <= 24` ordinary `MVC-2` calendar ceiling; optional `DUR4` cohort must enroll by month `36 - H`, verified via `docs/delivery/BD-139.03/roster.toml` and `BD-139.04` late-enrollment refusal arm). | `§9.6`, `G-DUR-*` | Confirm horizon `H` or separate enrollment at M1/M2 review |
| `OPEN-OWN-10` | `BD-139.06` | `closed_by: ADR-126` (`default governs`) | `ADR-126` | Ester, ether, and polycarbonate polyols kept as separate families (**zero cross-family pooling**, `§28A A09`); all PCM chains carried. | `J-A`, `J-B`, `C064`–`C066` | Confirm polyol/PCM class narrowing at M1/M2 review |
| `OPEN-OWN-11` | `BD-139.07` | `closed_by: ADR-126` (`default governs`) | `ADR-126` | Conditioned endpoints with bounds only; conformance verdicts remain `Indeterminate` (no binary pass/fail verdict without owner thresholds/duty distributions). | First `J-A`/`J-B` task files | Supply numeric thresholds/duty distributions at M1/M2 review |
| `OPEN-OWN-12` | `BD-139.08` | `closed_by: ADR-126` (`default governs`) | `ADR-126` | No qualified claim or `DurabilityForecast` below lowest tested temperature; regime-bounded comparisons and conforming unqualified `ConditionalPrognosis` only. | `INV-DUR-01`, `INV-DUR-02` | Confirm sub-test-T policy at M1/M2 review |
| `OPEN-OWN-13(b)` | `BD-139.09` | `closed_by: ADR-126` (`default governs`) | `ADR-126` | Internal use only under FrankenSim MIT + OpenAI/Anthropic rider (`frankensim/LICENSE`); open packs kept separate from rider-licensed code (`OPEN-OWN-RIDER`). | `§33`, external sharing gate | Counsel/owner review prior to any external binary redistribution |
| `OPEN-OWN-14` | `BD-139.10` | `closed_by: ADR-126` (`default governs`) | `ADR-126` | No local rate-law algebra (`ADR-010`); mechanism claims only as `MechanismDiscrimination`/`Ordinal`; L3 worker integration (except lumped balances in `fchem-process`, `ADR-040`); `fchem-laws` adapters (`ADR-011`); lossless local method keys; `NL-01/05/08`. Upstream asks remain `QUEUED` (`docs/delivery/UPSTREAM_ASKS.toml`). | `D-007`, `UA-01/03/07/08` | Review upstream ask responses prior to M2 coating kinetics |
| `OPEN-OWN-100` | ref. `BD-608` | `closed_by: ADR-126` (`default governs`) | `ADR-126` | Cooperative-agent authority model (`ADR-111`): verb-level policy at `fchemd` is an accidental-misuse barrier; confirmation records carry `custody: cooperative`. | `§47.7`, `G-CLM-100` | Re-evaluate strong OS separation before any blinded confirmation lane |

## Companion Rows Explicitly Separated

- **Month-3 `OPEN-OWN-06` (`BD-123`):** `closed_by: ADR-126` (`Estimated` ceiling, `$0` wet-lab spend; separate `BD-123` branch record handles M2 physics scoping).
- **Month-12 `OPEN-OWN-13(a)` (TraPPE transcription):** **REMAINS OPEN** (dev-only fixtures only, never shipped, until K2 month-12 decision).
- **Month-9 `OPEN-OWN-40` & Month-18 `OPEN-OWN-41/42/43`:** **REMAIN OPEN** (fail-closed defaults continue to govern until their respective deadlines).
- **Month 1–2 Priority-1 rows (`OPEN-OWN-02, -03, -07, -09, -13(c–f)`):** Recorded separately under `ADR-124` (`BD-070`, `BD-071`, `BD-550.11`).
