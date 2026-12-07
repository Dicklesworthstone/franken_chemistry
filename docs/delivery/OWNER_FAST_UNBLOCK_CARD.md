# Owner Fast-Unblock Card (One-Reply Decision Sheet)

Dated 2026-12-06. Companion to the verbatim full packet [`OWNER_RULING_PACKET.md`](OWNER_RULING_PACKET.md) (BD-001).
Nothing here modifies a default or records a ruling (`§53.0 rule 2`): every `OPEN-OWN-*` stays on its fail-closed default
until you write an answer, which we then convert into the corresponding ADR and close its bead.

## Reply Template (Copy, Edit, Paste)

Reply with a short line per item (or **"accept recommended defaults on all"** plus your choice for #1 and #2):

### Priority 0 — Unlocks the Entire Bead Tree (`BD-003` → `BD-004` → `BD-016` → M1)

1. **`BD-003.01` (bare integration repo vs `AGENTS.md` L58 canonical-branch override)**
   - **Conflict:** `BD-003.01` requires `git clone --bare` at an operator-chosen path outside `~/projects/franken_chemistry`, detaching the dev checkout, and making `origin` a push-only mirror. `AGENTS.md` L58 (Owner Override) says *"Always work directly on `main` ... mirror `main` to `master` and `origin/master`."*
   - **Option A (Recommended for speed):** Record an ADR amending `BD-003.01` to ratify the direct-`main` + `master`-mirror workflow in `AGENTS.md` L58 (keeps DSR qualification via clean export, drops detached-HEAD requirement).
   - **Option B (Strict plan §47.6):** Specify the exact bare-repo path (e.g. `~/git-authorities/franken_chemistry.git`) and confirm detaching `~/projects/franken_chemistry`.

2. **Git commit & push of dirty `main` tree (`178+` entries on top of `873b852aecaa`, `0` deleted files)**
   - **Option A:** Approve committing & pushing to `main` + `master` (`origin/main` + `origin/master`) in clean logical commits.
   - **Option B:** Keep uncommitted while reviewing diffs.

### Priority 1 — M0 / Month 1–2 Owner Rulings (Closes `BD-070.02`, `BD-071.01/.02/.03/.05`, `BD-550.11`)

| # | ID | Bead | Question (short) | Default (Recommended if undecided) | Alternative |
|---|---|---|---|---|---|
| 3 | **OPEN-OWN-02** | `BD-070.02` | RULE 1.1 (`≤16 GiB, ≤8 cores, ≤1h`) & chained campaigns? | **Binding, no chains** (`FCHEM-SUB-CAMPAIGN-UNAPPROVED`) | Binding, typed approved `Campaign` chains allowed (unlocks multi-run MD) |
| 4 | **OPEN-OWN-03** | `BD-071.01` | Where do new material packs land? | **(b) Local sealed `data/chemdb/`** (destination-agnostic emitter) | (a) Upstream `frankensim/data/matdb/` or (c) Hybrid stage-then-PR |
| 5 | **OPEN-OWN-07** | `BD-071.02` | Five-item MOR loss ordering? | **Ratify MOR ordering** | Amend ordering |
| 6 | **OPEN-OWN-09** | `BD-071.03` | Crate layout at M1/M2? | **ADR-016 separate crates** (`12/22/27/28 + xtask`) | X-R1-6 merged layout (`11/18/23/24 + xtask`) |
| 7 | **OPEN-OWN-13(c–e)** | `BD-071.05` | `T-FACTS` textbooks / PI1070 / PolyMetriX terms? | **Quarantine `T-FACTS`; PI1070 for `ρ, c_p, k`; PolyMetriX dataset-level `T-OPEN` w/ lineage audit** | Custom licence override |
| 8 | **OPEN-OWN-13(f)** | `BD-550.11` | NIST SRD / ThermoML / CC BY-NC-ND 4.0 purpose rights? | **Fail-closed default** (`docs/adr/OPEN-OWN-13-f-default.md`: deny `Unknown` for compute/validate) | Named `ProvisionalGrant` per release |

### Priority 2 — External Actions & Optional Cleanup

| # | Item | Bead / File | Action needed |
|---|---|---|---|
| 9 | **Forward 26 upstream asks** | [`UPSTREAM_ASKS.toml`](UPSTREAM_ASKS.toml) / [`UPSTREAM_ASKS_FORWARDING_BRIEF.md`](UPSTREAM_ASKS_FORWARDING_BRIEF.md) | Confirm forwarding date & any issue IDs (all 26 still open at `/dp/frankensim` `b35ffaef6c39`). |
| 10 | **Send 3 author data-availability emails** | `BD-561.05` (`data/chemreg/leads/requests.toml`) | Approve sending the 3 `QUEUED` drafts (Palle 2023, Serrano 2021, Vevere 2025). |
| 11 | **OPEN-OWN-06 (Month 3 — lab vs `Estimated` ceiling)** | `BD-123` (`G-DATA-17`) | Decide: accept `Estimated` ceiling ($0 lab) vs fund 6–10 coupon batch (~$5K–$15K) / external partner. |
| 12 | **Month-6 rulings (`OPEN-OWN-04, 05, 08, 10, 11, 12, 13(b), 14`)** | `BD-139.01/.02/.05–.10` | Can ratify defaults now or defer to month 6 (see `OWNER_RULING_PACKET.md`). |
| 13 | **Optional file deletion (RULE 1)** | `BD-111.05`, `BD-119.02` (0-byte), `crates/.ee` | Untouched per Rule 1; state exact deletion command if you want them removed. |
