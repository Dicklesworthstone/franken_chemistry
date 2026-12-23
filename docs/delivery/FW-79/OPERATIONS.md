# FW-79 Operating Instructions: Effort Split, Ready Supply & Verified Alarm Continuation

Governs weekly steering runs of `planning/tools/effort_split.py` (`FW-79.05`, `FW-79.06`, `FW-79.16`–`FW-79.20`).

## 1. Weekly Effort Split & Alarm Continuation (`--days` / `--since` .. `--until`)

```bash
python3 -IB planning/tools/effort_split.py \
  --days 7 --until YYYY-MM-DD \
  --issues .beads/issues.jsonl \
  --state docs/delivery/FW-79/alarm_state_v2.json \
  --jsonl docs/delivery/FW-79/weekly_log.jsonl \
  --report docs/delivery/FW-79/EFFORT_YYYY-MM-DD.md
```

- **Exact rational e-process:** Daily factor `(100 + 3 * x_t) / 100` (`alpha = 1/20`, `bet_fraction = 3/4`, `scale = 25`, threshold `20`, predictable lower bound `L_t >= -100/3`). Parameters, cohort definition, and UTC clock are locked across runs.
- **Snapshot caveat:** `.beads/issues.jsonl` is a terminal snapshot; it cannot reconstruct hidden reopenings or intermediate transitions absent from the event log. Always distinguish nine-parent M0-exit (`BD-027..603`) from forward exit (`FW-74`, `FW-75`, `FW-80`, `track:m0-exit`).
- **Canonical daily prefix digest (`fchem-fw79-19-alarm-state-v2`):**
  - Genesis: `H_0 = b3(canonical_json({schema, policy, origin_since}))`.
  - Daily step (updated ONCE per UTC day): `H_d = b3(canonical_json({prev: H_{d-1}, day_record}))` where `day_record` commits only to `(day, arrivals, closures, net_flow, lower_bound, opening_count, opening_ids_b3, arrival_ids_b3, closure_ids_b3)` effective on or before day `d`.
  - A closure strictly after day `d` (`closed_day > d`) or a new arrival strictly after day `d` (`created_day > d`) never retroactively modifies day `d`.
  - All ordered partitions of an unchanged sequence produce the bit-identical `prefix_digest`, `daily_digests`, and exact rational wealth.
- **Prefix verification before continuation:**
  - Before continuing from `--state`, the script reconstructs `[origin_since .. last_accepted_day]` from the current `--issues` snapshot and compares every per-day digest, `prefix_digest`, exact rational wealth, peak, `support_valid`, `alarmed`, `alarm_day`, and `first_valid_crossing_day`.
  - **On any disagreement** (reparenting, substituted member IDs with identical totals, retroactive closure): the alarm is reported `unavailable_history_mismatch` (`alarm_available = false`, `alarmed = false`), `first_affected_day` and both digests are reported, raw lane counts and prior snapshot scope remain visible, and `--state` is **NOT overwritten**.
  - **On legacy v1 state** (e.g. `docs/delivery/FW-79/alarm_state.json`) or truncated v2 state: reported `unavailable_legacy_state` / `unavailable_truncated_state` with explicit recovery route, never silently spliced or overwritten.
  - **Safe recovery route:** Run a fresh full replay from `--since <origin_since> --until <until>` into a new `--state` path. Never splice a changed day into an old state.
- **Authorized alarm reset:** Requires BOTH `--reset-decision <ID>` AND `--reset-ruling-file <ruling.json>` containing `{decision_id, authorized_by, scope, effective_day, reason}`. A bare reference string alone is refused (`exit 2`).

## 2. Ready-Queue Supply Check (`--ready`)

```bash
python3 -IB planning/tools/effort_split.py --ready --issues .beads/issues.jsonl --json
python3 -IB planning/tools/effort_split.py --ready --strict-contributor --issues .beads/issues.jsonl
```

- Joins sparse `br ready --json` rows against full `.beads/issues.jsonl` by `id` (never trusting sparse title/label hints over tracker structure).
- Separates literal supply (`m0-exit + product > 0`) from contributor-startable engineering supply (excluding owner-only items like `BD-561.05` and `ESTIMATES.tsv` `resource == owner` rows).
- Unknown ready IDs or contradictory structural hints return `exit 2` with zero contributor supply.
