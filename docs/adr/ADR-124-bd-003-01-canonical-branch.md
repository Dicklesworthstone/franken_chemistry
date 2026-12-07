# ADR-124 — Canonical Branch Policy (`BD-003.01`) & M0 `OPEN-OWN` Fast-Unblock Checklist

- **ID:** `ADR-124` (unique slot between `ADR-123` in `plan/spec/adrs.toml` and `ADR-125` in `docs/adr/ADR-125-rule0-offgraph-abinitio-probes.md`)
- **Status:** `DRAFT_AWAITING_EXPLICIT_OPTION` (**NOT RATIFIED** — per `§53.0 rule 2`, fail-closed defaults continue to govern and `BD-003.01` / `FW-50.01` remain **OPEN** until the owner supplies explicit written text selecting Option A or Option B!)
- **Prepared for:** `FW-50.01` (`fc-fw-50-unblock-chemdb-adr-5uflt.1`), `BD-003.01` (`fc-bd-003-1sz.1`)
- **Date drafted:** 2026-12-07 UTC (companion to `docs/delivery/OWNER_FAST_UNBLOCK_CARD.md` and `docs/delivery/OWNER_RULING_PACKET.md`)

---

## 1. Context & Conflict (`BD-003.01`)

`BD-003.01` blocks `BD-003 -> BD-004 -> BD-016 -> M1` (gating the main plan tree). There is an unresolved conflict between two documents:

1. **Plan `§47.6` / `BD-003.01`:** requires `git clone --bare` at an operator-chosen path outside `~/projects/franken_chemistry`, detaching the dev checkout HEAD, and turning `origin` into a push-only mirror.
2. **`AGENTS.md` Rule 5 (Owner Override):** *"Always work directly on `main` (never on feature branches), keep local `main` and `origin/main` synchronized, and mirror `main` to both local `master` and `origin/master`. NEVER create or use git worktrees for any reason."*

Under `§53.0 rule 2`, an agent MUST NEVER infer or fabricate an owner resolution between Option A and Option B.

---

## 2. Explicit Decision Options (Select One)

### Priority 0 — Item 1: `BD-003.01` Canonical Branch & Bare Integration Repo
- [ ] **Option A (Recommended for speed):** Ratify `AGENTS.md` Rule 5 direct-`main` + `master`-mirror workflow (`origin/main` and `origin/master` synchronized; no git worktrees; no detached HEAD). Retain hermetic DSR qualification via clean archive/export snapshots (`git archive` / clean checkout inside DSR runner) so reproducibility invariants stay intact without a local bare authority repo.
- [ ] **Option B (Strict plan `§47.6`):** Stand up external bare integration authority repo at exact path: `__________________________` (e.g., `~/git-authorities/franken_chemistry.git`) and authorize detaching `~/projects/franken_chemistry`.

### Priority 0 — Item 2: Git Commit & Push (`AGENTS.md` Rule 6)
- [ ] **Option A:** Authorize creating clean logical commits on `main`, pushing `origin/main`, and mirroring to local `master` and `origin/master` (`0` deleted files; `.gitignore` keeps `cache/`, `evidence/`, `quarantine/`, `.ee/`, `.deps/` out of git).
- [ ] **Option B:** Keep working tree uncommitted while reviewing diffs.

---

## 3. Priority 1 — M0 / Month 1–2 `OPEN-OWN` Default-Ratification Checklist

Until explicitly amended below, each item remains on its fail-closed default (`§53.0 rule 2`):

| # | Item | Bead | Fail-Closed Default (Recommended) | Ratify Default? | Override / Note |
|---|---|---|---|---|---|
| 3 | `OPEN-OWN-02` | `BD-070.02` | RULE 1.1 (`<=16 GiB, <=8 cores, <=3600 s`) binding; no chained campaigns (`FCHEM-SUB-CAMPAIGN-UNAPPROVED`) | [ ] | |
| 4 | `OPEN-OWN-03` | `BD-071.01` | Local sealed `data/chemdb/` (destination-agnostic emitter) | [ ] | |
| 5 | `OPEN-OWN-07` | `BD-071.02` | Five-item MOR loss ordering ratified | [ ] | |
| 6 | `OPEN-OWN-09` | `BD-071.03` | `ADR-016` separate crates (`12/22/27/28 + xtask`) | [ ] | |
| 7 | `OPEN-OWN-13(c–e)` | `BD-071.05` | Quarantine `T-FACTS`; PI1070 for `rho, cp, k`; PolyMetriX dataset-level `T-OPEN` w/ lineage audit | [ ] | |
| 8 | `OPEN-OWN-13(f)` | `BD-550.11` | `docs/adr/OPEN-OWN-13-f-default.md` (deny `Unknown` purpose rights; `FCHEM-DATA-RIGHTS-PURPOSE`) | [ ] | |

---

## 4. Priority 2 — External Actions & Optional Cleanup (`OWNER_FAST_UNBLOCK_CARD.md` Items 9–13)

- [ ] **#9 Forward 26 upstream Appendix-F asks** (`docs/delivery/UPSTREAM_ASKS.toml` / `docs/delivery/UPSTREAM_ASKS_FORWARDING_BRIEF.md`, notably `OPEN-RUNG-10` cure kinetics affecting `FW-52.08`). Forwarding date / issue IDs: `______________`.
- [ ] **#10 Send 3 `QUEUED` author data-availability drafts** (`BD-561.05` / `data/chemreg/leads/requests.toml`: Palle 2023, Serrano 2021, Vevere 2025).
- [ ] **#11 `OPEN-OWN-06` (Month 3 — lab vs `Estimated` ceiling, `BD-123` / `G-DATA-17`):** `[ ]` Accept `Estimated` ceiling (`$0` lab) | `[ ]` Authorize 6–10 coupon lab batch / external partner.
- [ ] **#12 Month-6 rulings (`OPEN-OWN-04, 05, 08, 10, 11, 12, 13(b), 14` — `BD-139.01/.02/.05–.10`):** `[ ]` Defer to Month 6 | `[ ]` Ratify defaults now.
- [ ] **#13 Optional file deletion (RULE 1 — requires exact owner command):** untouched `BD-111.05`, `BD-119.02` (0-byte), `crates/.ee`.

---

## 5. Verbatim Owner Authorization Record (Filled ONLY Upon Explicit Reply)

- **Owner quote:** `PENDING`
- **UTC timestamp:** `PENDING`
- **Follow-on steps once stamped:**
  1. Change status from `DRAFT_AWAITING_EXPLICIT_OPTION` to `ACCEPTED`.
  2. Append `ADR-124` (and `ADR-125`) rows to `plan/spec/adrs.toml`, update `plan/spec/open_items.toml`, and regenerate rendered plan tables (`xtask plan render`).
  3. Run `check_plan_ids.py`, `check_beads_dag.py`, `xtask plan check`, and `xtask check-log`.
  4. Close `BD-003.01` (plus any ratified `BD-070.02`, `BD-071.*`, `BD-550.11`) and `FW-50.01`.
  5. Only if Item #2 Option A is explicitly selected, commit and push to `main`/`master` (`origin/main`, `origin/master`).
