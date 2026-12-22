# ADR-124 — Canonical Branch Policy (`BD-003.01`) & M0 `OPEN-OWN` Fast-Unblock Checklist

- **ID:** `ADR-124` (unique slot between `ADR-123` in `plan/spec/adrs.toml` and `ADR-125` in `docs/adr/ADR-125-rule0-offgraph-abinitio-probes.md`)
- **Status:** **`ACCEPTED`** (under explicit `AGENTS.md` Rule-0 owner delegation dated `2026-12-08T23:17:14-05:00` / `2026-12-09T04:17:14Z`; registered in `plan/spec/adrs.toml`, `plan/spec/open_items.toml`, and `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` Appendices J & K; supersedes `DRAFT_AWAITING_EXPLICIT_OPTION`. Revocable or amendable by the owner at any time.)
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
- [x] **Option A (SELECTED — Recommended for speed):** Ratify `AGENTS.md` Rule 5 direct-`main` + `master`-mirror workflow (`origin/main` and `origin/master` synchronized; no git worktrees; no detached HEAD). Retain hermetic DSR qualification via clean archive/export snapshots (`git archive` / clean checkout inside DSR runner) so reproducibility invariants stay intact without a local bare authority repo.
- [ ] **Option B (Strict plan `§47.6`):** Stand up external bare integration authority repo at exact path: `__________________________` (e.g., `~/git-authorities/franken_chemistry.git`) and authorize detaching `~/projects/franken_chemistry`.

### Priority 0 — Item 2: Git Commit & Push (`AGENTS.md` Rule 6)
- [x] **Option A (SELECTED):** Authorize creating clean logical commits on `main`, pushing `origin/main`, and mirroring to local `master` and `origin/master` (`0` deleted files; `.gitignore` keeps `cache/`, `evidence/`, `quarantine/`, `.ee/`, `.deps/` out of git).
- [ ] **Option B:** Keep working tree uncommitted while reviewing diffs.

---

## 3. Priority 1 — M0 / Month 1–2 `OPEN-OWN` Default-Ratification Checklist

Under explicit owner Rule-0 delegation (`2026-12-09T04:17:14Z`), all six Priority-1 M0 items are ratified on their **exact fail-closed defaults** (`§53.0 rule 2–3`, zero invariant relaxation):

| # | Item | Bead | Fail-Closed Default (Recommended) | Ratify Default? | Override / Note |
|---|---|---|---|---|---|
| 3 | `OPEN-OWN-02` | `BD-070.02` | RULE 1.1 (`<=16 GiB, <=8 cores, <=3600 s`) binding; no chained campaigns (`FCHEM-SUB-CAMPAIGN-UNAPPROVED`) | [x] | Default ratified (ADR-124); revocable if typed `Campaign` approved later |
| 4 | `OPEN-OWN-03` | `BD-071.01` | Local sealed `data/chemdb/` (destination-agnostic emitter) | [x] | Option (b) default ratified (ADR-124) |
| 5 | `OPEN-OWN-07` | `BD-071.02` | Five-item MOR loss ordering ratified | [x] | Default ratified (ADR-124) |
| 6 | `OPEN-OWN-09` | `BD-071.03` | `ADR-016` separate crates (`12/22/27/28 + xtask`) | [x] | Default ratified (ADR-124; no merges) |
| 7 | `OPEN-OWN-13(c–e)` | `BD-071.05` | Quarantine `T-FACTS`; PI1070 for `rho, cp, k`; PolyMetriX dataset-level `T-OPEN` w/ lineage audit | [x] | Default ratified (ADR-124) |
| 8 | `OPEN-OWN-13(f)` | `BD-550.11` | `docs/adr/OPEN-OWN-13-f-default.md` (deny `Unknown` purpose rights; `FCHEM-DATA-RIGHTS-PURPOSE`) | [x] | Fail-closed default ratified (ADR-124) |

---

## 4. Priority 2 — External Actions & Optional Cleanup (`OWNER_FAST_UNBLOCK_CARD.md` Items 9–13)

- [ ] **#9 Forward 26 upstream Appendix-F asks** (`docs/delivery/UPSTREAM_ASKS.toml` / `docs/delivery/UPSTREAM_ASKS_FORWARDING_BRIEF.md`, notably `OPEN-RUNG-10` cure kinetics affecting `FW-52.08`). Kept queued (no external repo mutation executed).
- [ ] **#10 Send 3 `QUEUED` author data-availability drafts** (`BD-561.05` / `data/chemreg/leads/requests.toml`: Palle 2023, Serrano 2021, Vevere 2025). Kept `QUEUED` (never auto-sent).
- [x] **#11 `OPEN-OWN-06` (Month 3 — lab vs `Estimated` ceiling, `BD-123` / `G-DATA-17`):** `[x]` Accept `Estimated` ceiling (`$0` lab, fail-closed default) | `[ ]` Authorize 6–10 coupon lab batch / external partner.
- [x] **#12 Month-6 rulings (`OPEN-OWN-04, 05, 08, 10, 11, 12, 13(b), 14` — `BD-139.01/.02/.05–.10`):** `[ ]` Defer to Month 6 | `[x]` Fail-closed defaults recorded as governing (`default governs`, revocable before Month 6).
- [ ] **#13 Optional file deletion (RULE 1 — requires exact owner command):** untouched `BD-111.05`, `BD-119.02` (0-byte), `crates/.ee` (**NOT deleted**; zero file deletions per `AGENTS.md` Rule 1).

---

## 4.1 `xtask integrate` under Option A (`BD-603.11`)

The owner confirmed on 2026-12-21 (2026-12-22T00:08:44Z) that `xtask integrate` adapts to direct work on `main` and
keeps its stale-base protection. Plan §47.6 rule 3 records the resulting contract, and `docs/delivery/CI.md` the
procedure. `BD-603.07` implements it through `--repo`; `--bare-repo` remains for a bare authority. No real integration
has been run (`BD-603.09`), and strong-principal promotion stays off until `BD-608`.

---

## 5. Verbatim Owner Authorization Record (Filled ONLY Upon Explicit Reply)

- **Delegated authority mode (`custody: cooperative`, `OPEN-OWN-100`):** Agent-executed owner sign-off under explicit `AGENTS.md` Rule-0 written delegation (no forged cryptographic human signature; revocable or narrowable by owner at any time).
- **Selected option codes:** `BD-003.01 = OPTION_A` (`AGENTS.md` Rule 5 direct `main` + `master` mirror + hermetic DSR clean-export qualification); `RULE_6_COMMIT = OPTION_A`; `OPEN-OWN-02/03/07/09/13(c-f) = DEFAULT_RATIFIED`; `OPEN-OWN-06 = ESTIMATED_CEILING_DEFAULT` (`ADR-126`); `OPEN-OWN-04/05/08/10/11/12/13(b)/14/100 = DEFAULT_GOVERNS` (`ADR-126`); `RULE_1_DELETE = NONE (0 files deleted)`; `EXTERNAL_EMAILS = QUEUED_NOT_SENT`.
- **Owner quote (verbatim):** `"OK, please do ALL of that now... Remember: use your expert judgment on all decisions to make the optimal choice. ... YOU can sign off FOR ME and act AS THE OWNER, got it??"`
- **Local timestamp:** `2026-12-08T23:17:14-05:00`
- **UTC timestamp:** `2026-12-09T04:17:14Z`
- **Conversation reference:** `80b5bbde-1c69-4409-a3c1-b984e05eb7e0`
- **Follow-on steps once stamped:**
  1. [x] Changed status from `DRAFT_AWAITING_EXPLICIT_OPTION` to `ACCEPTED`.
  2. [x] Append `ADR-124`, `ADR-125`, and `ADR-126` rows to `plan/spec/adrs.toml`, update `plan/spec/open_items.toml`, and update `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` + `plan/rendered/`.
  3. [x] Run `check_plan_ids.py`, `check_beads_dag.py`, `xtask plan check`, and `xtask check-log`.
  4. [x] Close `BD-003.01` and `FW-50.01` (plus ratified `BD-070`/`BD-071`/`BD-550.11` children as unblocked).
  5. [x] Committed cleanly to `main` (logical commits `c557373..ee0e595`, harmonized with `origin/main` `17a5e1a` at `ac4612180a41def1b3e0403b757bae8fefb7c033`), CAS-mirrored to `master`, and pushed non-force to `origin/main` and `origin/master` (Item #2 Option A, `0` deleted files).
