# §56.0 E2E JSON-Lines Log Schema (`docs/delivery/LOG_SCHEMA.md`)

Authoritative field-name and value contract for every bead's e2e JSON-lines log (plan §7.2 A10,
§37.2 `StageOutcome`, §41.7, §44.4, §46, §50.0, §56.0; BD-018.06). Enforced by the std-only validator
`cargo xtask check-log <file.jsonl>` (alias `cargo xtask log --check <file.jsonl>`).

Receipt fields such as `crates_exercised` and `crates_linked` (§37.1, §44.4) belong to
`JourneyReceipt` (BD-064), not to these log lines.

## 1. File Format

- UTF-8 newline-delimited JSON (`.jsonl`), at least one event line, no blank lines.
- Each line is a single RFC 8259 JSON object containing all **15 required §56.0 fields** below.
  Extra domain-specific payload fields are permitted; removing any of the 15 required fields fails
  validation.

## 2. Fixed Field Names and Types

| # | Field | JSON Type | Contract & Validation Rule |
|---|---|---|---|
| 1 | `ts` | string | RFC 3339 timestamp: `YYYY-MM-DDTHH:MM:SS[.frac](Z\|±HH:MM)` |
| 2 | `run` | string | Non-empty run identifier (e.g., `b3:<64-lower-hex>` or structured run ID; no whitespace/control chars) |
| 3 | `bead` | string | Bead ID matching `BD-<digits>` or `BD-<digits>.<digits>` (e.g., `"BD-065"`, `"BD-018.06"`) |
| 4 | `journey` | string or `null` | Journey ID (e.g., `"J-B-01"`, `"J-A-01"`, `"J-B-02"`) for journey stage events, or `null` for non-journey plan, probe, or gate checks (fixture named in `stage`) |
| 5 | `stage` | string | Non-empty stage name (journey lines) or fixture/check path (non-journey lines) |
| 6 | `crate` | string or `null` | Valid crate name (`[a-z][a-z0-9_-]*`) or `null` for non-crate events (lock, register, or record checks) |
| 7 | `git_rev` | string | Exact 40-character lowercase hexadecimal Git SHA-1 (`[0-9a-f]{40}`); 39-hex or missing fails |
| 8 | `inputs` | array or object | BLAKE3 digests of every input plus decision-function or design digests (§56.0; beads PRP). Either an array of `"b3:<64-lower-hex>"` (or `"seed:<u64>"` for property tests per §56.0 rule 3), or an object `{ "<name>": "b3:<64-lower-hex>" }` (key `"seed"` may be a non-negative integer or `"seed:<u64>"`) |
| 9 | `outcome` | string | Fail-closed outcome vocabulary (Section 3 below); never an object or unlisted string |
| 10 | `refusal` | string or `null` | Canonical §29.6 refusal code `FCHEM-<AREA>-<CODE>` (`<AREA>` in `CLM, ID, DUR, RUNG, GYM, PROT, IO, WK, NUM, SUB, DATA`; never numeric `FCHEM-REF-nnn` or retired alias `FCHEM-WK-UNAVAILABLE`), or `null`. Required non-null when `outcome == "Refused"`; required `null` when `outcome` is `"Evaluated"` or `"Absent"` |
| 11 | `colour` | string or `null` | Epistemic colour (`"Verified"`, `"Estimated"`, `"Validated"`, or `"Validated(<regime>)"`), or `null` when no claim colour is emitted |
| 12 | `grants` | array of objects | List of `{ "kind": "<non-empty string>", "basis": "<non-empty string>" }` (e.g., `[{"kind":"AbsoluteThreshold","basis":"GR-7"}]`, or `[]`) |
| 13 | `policy` | string or `null` | §7.2 A10 admission policy fingerprint `"b3:<64-lower-hex>"` in force, or `null` when no admission decision is recorded. Decision-function or design digests go in `inputs`, never `policy` |
| 14 | `budget` | object | `{ "wall_s": <0..=3600>, "rss_mib": <0..=16384>, "cores": <int 1..=8> }` (RULE 1.1 caps; `wall_s` and `rss_mib` may be integers or finite decimals) |
| 15 | `elapsed_ms` | integer | Non-negative integer milliseconds (`u64`) |

## 3. Fail-Closed `outcome` Vocabulary

- **Journey lines (`"journey"` is a string):** MUST be a §37.2 `StageOutcome` variant:
  - `"Evaluated"`
  - `"Refused"`
  - `"Indeterminate"`
  - `"Absent"` (owner crate not yet created; neither green nor red)
  - `"Failed"`
- **Non-journey lines (`"journey": null`):** MUST be one of the listed non-journey verdicts:
  - `"PASS"` (§50.0)
  - `"PENDING"` (§50.0)
  - `"FAIL"` (§41.7)
  - `"Unavailable"` (§46.1)
  - `"gated"` (BD-078.01; ADR-015 / §56.7 item 5 branch gate held open, never closed as dropped)

Any further non-journey outcome must be added to this document by the bead that first emits it;
unlisted strings and non-string values fail validation.

## 4. Valid Sample Lines

Journey line (§56.0):
```json
{"ts":"2027-01-14T10:02:11Z","run":"b3:9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e","bead":"BD-065","journey":"J-B-01","stage":"stoichiometry","crate":"fchem-formulation","git_rev":"0123456789abcdef0123456789abcdef01234567","inputs":["b3:41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac"],"outcome":"Evaluated","refusal":null,"colour":"Verified","grants":[{"kind":"AbsoluteThreshold","basis":"GR-7"}],"policy":"b3:89af89af89af89af89af89af89af89af89af89af89af89af89af89af89af89af","budget":{"wall_s":0.004,"rss_mib":12,"cores":1},"elapsed_ms":4}
```

Non-journey line (`"journey": null`, `"crate": null`, `"colour": null`, `"policy": null`):
```json
{"ts":"2026-11-30T20:10:00Z","run":"xtask-check-log-01","bead":"BD-018.06","journey":null,"stage":"log-schema/sample-non-journey","crate":null,"git_rev":"0123456789abcdef0123456789abcdef01234567","inputs":["b3:41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac"],"outcome":"PASS","refusal":null,"colour":null,"grants":[],"policy":null,"budget":{"wall_s":0.01,"rss_mib":16,"cores":1},"elapsed_ms":10}
```
