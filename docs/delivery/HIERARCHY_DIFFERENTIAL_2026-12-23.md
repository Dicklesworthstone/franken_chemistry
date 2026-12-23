# Historical Hierarchy Findings Differential (c2fe160a vs Current Snapshot)

**Bead:** `fc-bd-001-itgnx` (depends on `fc-bd-001-y1k64`)
**Read-only snapshot commands** (verified with zero `br` invocations and zero writes to `.beads/` or `docs/delivery/`):

```sh
python3 -I docs/delivery/import_beads.py verify <PLAN> --jsonl <SNAPSHOT.jsonl> --no-write
python3 -I docs/delivery/import_beads.py lint <PLAN> --jsonl <SNAPSHOT.jsonl> --no-write --decomposed
```

## 1. Snapshot Identities and Independent Denominators

| Population | Historical Reference (`c2fe160a`) | Current Snapshot (`a6ac95d8` / live export) |
|---|---|---|
| JSONL SHA-256 | `5ecd7cc1f12c494d74c950968d319ecedab8c21a8af15267db5df85c782a3172` | Frozen export verified by BLAKE3 in test log |
| JSONL BLAKE3 | `b3:80806743fd8904c86bce2e0d22e683b6d3c5552dfb6aaf2ce6f0a850abc65f97` | Matches `verify` & `lint` header verbatim |
| Plan BLAKE3 | `b3:15cd3c2dbfda2985a831d7df88c50b9064ea1dc06095b84ce838245a2e54e71f` | `b3:15cd3c2dbfda2985a831d7df88c50b9064ea1dc06095b84ce838245a2e54e71f` |
| Total JSONL records | `3,831` | `3,863+` (grows as Track-B / FW items land) |
| Plan beads (`BD-NNN`) | `258` (`258/258` bodies pass, `258/258` decomposed, `694` plan blocking edges) | `258` (`258/258` bodies pass, `258/258` decomposed, `694` plan blocking edges) |
| Plan children (`BD-NNN.NN`) | `2,333` | `2,333` |
| Work-package epics (`WP-NN`) | `41` | `41` |
| Forward epics (`FW-NN`) | `80` (`65/80` decomposed; `641` forward children) | `82` (`68/82` decomposed; `665` forward children) |
| Track-B issues (`external_ref=null`) | `478` | `484+` |
| `verify --no-write` exit | `0` (`VERIFY OK`) | `0` (`VERIFY OK`) |
| `lint --no-write --decomposed` exit | `1` (`104` flagged references: `100` forward + `4` `BD-027` children) | `1` (`99` flagged references: `95` forward + `4` `BD-027` children) |

## 2. Exact ID-Level Differential (`c2fe160a` -> Current)

- **Reference total (`c2fe160a`):** `104` flagged references (`4` `BD-027` children + `100` forward parents/children).
- **Resolved since `c2fe160a` (`-7`):** `FW-51`, `FW-60`, `FW-60.06`, `FW-75`, `FW-75.09`, `FW-76`, `FW-79`
  (parents received `## Decomposition` sections / close-out reachability edges in subsequent commits).
- **Added since `c2fe160a` (`+2`):** `FW-76.11`, `FW-76.12`
  (peer-authored forward children under `FW-76` omitting standard template headings / acceptance checklists).
- **Modified diagnostic text among persistent `97` references:** `0` (all `97` retain exact diagnostic categories).
- **Reconciliation:** `104 - 7 + 2 = 99`.

## 3. Outstanding Findings by Family, Status, and Ownership Disposition

No historical record or peer-owned issue is altered or silently closed to force a passing lint.

| Family | Flagged Count | Flagged References | Parent Status | Owner / Peer | Diagnostic Categories | Disposition |
|---|---:|---|---|---|---|---|
| `BD-027` | 4 | `BD-027.22`, `BD-027.24`, `BD-027.31`, `BD-027.35` | `open` (4 children `closed`) | `BD-027` (`BD-027.21` close-out) | Incomplete legacy child headings | Preserve closed children; tracked under `BD-027` |
| `FW-51` | 1 | `FW-51.12` | `open` (`FW-51.12` `closed`) | `FW-51` | Incomplete headings, `kind:decision`, 0 checklist items | Preserve closed decision record; tracked under `FW-51` |
| `FW-56`–`FW-59` | 25 | Parents + children (`5+7+6+7`) | `closed` | Closed historical (`WhiteDuck` on `FW-58`) | Missing parent `## Decomposition`, legacy child headings / `kind:closeout` | Historical closed evidence — preserve read-only |
| `FW-60` | 5 | `FW-60.01`–`FW-60.05` | `open` | `FW-60` (`FW-60.07`/`FW-60.08`) | Incomplete legacy child headings / checklist | Tracked under open epic `FW-60` |
| `FW-61`–`FW-70` | 58 | Parents + children (`8+5+6+6+6+5+6+6+5+5`) | `closed` | Closed historical (`WhiteDuck` on `FW-62`) | Missing parent `## Decomposition`, legacy child headings / `kind:closeout` | Historical closed evidence — preserve read-only |
| `FW-76` | 4 | `FW-76.09`, `FW-76.10`, `FW-76.11`, `FW-76.12` | `open` | `FW-76` peers | Incomplete child headings, `kind:impl`, 0 checklist items (`FW-76.11`/`FW-76.12` added post-`c2fe160a`) | Peer-owned active epic `FW-76` — do not mutate peer tasks |
| `FW-79` | 2 | `FW-79.14`, `FW-79.15` | `open` | `FW-79` (`FW-79.08` close-out) | Incomplete child headings, 0 checklist items | Tracked under open epic `FW-79` |

## 4. Verification Controls

`planning/tools/test_hierarchy_historical_replay.py` independently parses JSONL and plan markdown without
importing `docs/delivery/import_beads.py` and verifies:
1. Exact independent reconstruction of `c2fe160a` (`3,831` records, `258` plan, `80` forward, `2,333` plan
   children, `641` forward children, `478` Track-B, `694` plan blocking edges, and all `104` flagged references
   across all three failure categories: missing table entries, incomplete child descriptions, absent close-out paths).
2. Minimal synthetic unit fixtures (parent + 2 children + 1 close-out + missing close-out edge + wrong kind label +
   atomic parent + malformed JSONL + duplicate JSON keys + scope mix-up + inactive parents + unsupported options),
   explicitly separating graph checks (`verify`) from body/hierarchy checks (`lint`).
3. Property/metamorphic controls: both snapshot execution orders keep identical bytes/reports/exits; adding an
   extra forward epic never changes the plan numerator; equal-count ID substitution produces distinct finding sets.
4. Planted single-mutation controls (only one child heading changed; only one close-out reachability edge removed)
   plus fake-`br` tripwire and before/after BLAKE3 watches proving zero side effects.
5. §56.0 JSONL log (`docs/delivery/BD-074/itgnx_historical_replay_log.jsonl`) checked by `xtask check-log`.
