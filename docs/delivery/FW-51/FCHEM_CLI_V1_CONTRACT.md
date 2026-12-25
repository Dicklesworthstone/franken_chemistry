# `fchem` v1 Unified CLI UX & Envelope Contract (`FW-51.01`)

- **Schema ID:** `fchem.cli-envelope.v1`
- **Machine-readable JSON Schema:** [`fchem_envelope_v1.schema.json`](fchem_envelope_v1.schema.json)
- **Status:** Frozen v1 contract (`FW-51.01`, parent `FW-51`, label `track:barbell-4w`)
- **Plan authority:** `§29` (agent surface, Five Explicits, Claim Passport), `§29.6` (refusal catalogue), `§46.3` (runtime entry), `GOAL-15`, `BD-107`, `BD-108`, `BD-110`.
- **Amended 2026-12-21 (`FW-51.08`), additions only:** the staged build's provenance `annex:fchem`, the verbs marked *staged* in §2, `git_rev` `unrecorded` and a null `peak_rss_mib` for builds other than `workspace:fchem`. Every earlier envelope still validates.
- **Standalone off-graph probe compatibility:** Shared verbatim by `workspace:fchem` (`FW-51.02`), `off-graph-probe:r003-thermochem` (`r003-lab`, `FW-52.10`), `off-graph-probe:r004-abinitio` (`r004-abinitio`, `FW-54.12`), and `off-graph-probe:r005-mlip-scout` (`FW-55`).

---

## 1. Process Entry & Resource-Envelope Contract (§46.3; RULE 1.1)

Every `workspace:fchem` binary **must** execute in order:

1. `fchem_runtime::ensure_thread_env()` — pins deterministic worker/Rayon thread counts before any pool initializes (never calling `std::env::set_var` in edition 2024; `INV-SUB-08`).
2. `fchem_runtime::enter()` — enters the single `asupersync::Cx` runtime boundary (`fchem-runtime` is the sole constructor of `asupersync::Cx`; `ADR-008`).
3. Enforce **RULE 1.1** per-run machine law defaults (`cores <= 8`, `rss_mib <= 16384`, `wall_s <= 3600`, retries charged cumulatively). Exceeding the cap exits with code **`3`** and typed refusal `FCHEM-WK-BUDGET` or `FCHEM-GYM-EXCEEDS-MACHINE-LAW`.

Standalone off-graph probe CLIs (`r003-lab`, `r004-abinitio`) enforce identical budget ceilings, carry explicit `provenance: "off-graph-probe:<probe-id>"`, and never impersonate admitted main-workspace receipts (`provenance: "workspace:fchem"`).

The staged binary in `annex/fchem-cli` runs the same two entry steps and prints `provenance: "annex:fchem"`. It wraps commands that already work, so people can use them before M1 and M2 open. It has no admission path. It prints only `NoClaim`, `Estimated` or `Refused`, including for the exact arithmetic that §2 lists as `Verified`.

---

## 2. Subcommand Tree (`fchem` v1)

| Group / Verb | Subcommands / Arguments | Backing Crate / Probe | Default `claim_class` |
|---|---|---|---|
| `formula` | `parse <formula>`, `reaction <coefficient> <formula> ...`, `balance <reactant> ... --to <product> ...` | `fchem-formula` | `Verified` (exact rational stoichiometry) |
| `structure` | *staged:* `inspect <smiles> [--count <smarts>]...` | `fchem-molgraph` | `NoClaim` |
| `formulate` | `pu [flags...]`, *staged:* `recipe <file\|->`, `weighed <recipe> <record> [flags...]`, `limits <file\|-> [--lowest\|--highest <name>]` | `fchem-formulation`; `fchem-admit` checks `limits` | `Verified` (exact rational recipe balance) / `NoClaim` |
| `compare` | *staged:* `index <a> <b> [--shared <slot>]...`, `gel <a> <b> --functionality <slot>=<f> ... [--shared <slot>]...`, `latent <a> <b> --capsule-heat\|--core-heat <slot>=<lo>,<hi> ... [--shared <slot>]...` | `fchem-formulation`, `fchem-rung-network` | `NoClaim` (index) / `Estimated` (gel, latent) |
| `pack` | `inspect <id>`, `verify` (`fchem-pack seal --root .`), `seal`, `rights <artifact>` | `fchem-packs` | `NoClaim` (metadata/integrity) |
| `network` | `--illustrative`, `[--recipe <file>] [--scission <lo> <hi>] ...`, `cure-tg ...` | `fchem-rung-network` | `Estimated` |
| `meso` | `[thermal\|foam-thermal\|recharge\|recharge-history]`, *staged:* `foam-recharge`, `phase-stability` | `fchem-rung-meso` | `Estimated` |
| `migrate` | *staged:* `ledger --input <file\|->`, `film --ledger <file> --transport <file>` | `fchem-durability` | `Estimated` |
| `tack` | *staged:* `trace <file\|-> [--product]`, `panel <schedule> <trace>... [--product]` | `fchem-durability` | `NoClaim` |
| `durability` | *staged:* `screen <requirement\|-> [--plan <plan>]` | `fchem-claim` | `NoClaim` / `Refused` |
| `sim` | `touch`, `hysteresis`, `dma` | `fchem-fsim-client` / worker (`r002-tierb` pre-M1) | `Estimated` |
| `optimize` | `[--problem <spec.json>] [--budget <N>]` | `fs-bo` via worker | `Estimated` |
| `equilibrate` | `--mix <spec> --mode hp\|tp\|uv\|sv --t-k <K> --p-pa <Pa>` | `fchem-thermo-bridge` (`r003-lab` pre-M2) | `Estimated` |
| `reactor` | `[--mech ohmech\|gri30\|<file.json>] [--mode isochoric\|isobaric] ...` | `fchem-process` (`r003-lab` pre-M2) | `Estimated` |
| `flash` | `[--eos pr] --mix <spec> --t-k <K> --p-pa <Pa>` | `fchem-thermo-bridge` (`r003-lab` pre-M2) | `Estimated` |
| `mix` | `[--model nrtl\|uniquac] --mix <spec> --t-k <K>` | `fchem-thermo-bridge` (`r003-lab` pre-M2) | `Estimated` |
| `cure` | `[--kinetics nth\|kamal-sourour\|bz\|titrate] ...` | `fchem-process` (`r003-lab` pre-M2) | `Estimated` |
| `design-experiment` | `--hypotheses <file.json> --budget <q>` | `fchem-gym` (`fchem-oed-probe` pre-M2) | `Estimated` |
| `abinitio` | `energy`, `opt`, `freq`, `aimd`, `neb`, `thermo`, `reactor` | `r004-abinitio` (off-graph probe per `ADR-125`) | `Estimated` |
| `robot-docs` | *staged:* `[<verb>]`; prints a reference page in Markdown, not an envelope | `fchem-cli` | none |
| `explain` | `<FCHEM-CODE \| receipt.json>` | `fchem-claim` / catalogue | `NoClaim` |
| `replay` | *staged:* `<receipt.json>` | `fchem-cli` | `NoClaim`; `payload.claim_class` is that of the replayed verb |
| `catalog` | *staged:* `query [--pack <id>] [--property <text>]` | `fchem-packs` | `NoClaim` |

*Durability guardrail (`J-B-02`, §39):* Any multi-year service-life / "won't turn sticky" query emits exit **`2`** with typed refusal **`FCHEM-DUR-SERVICE-LIFE`** naming the deciding accelerated-aging protocol IDs.

---

## 3. Global Flags & TTY-Aware Output Format

| Flag | Type / Values | Default | Behavior |
|---|---|---|---|
| `--format` | `json \| table` | `json` when stdout is non-TTY; `table` when stdout is an interactive TTY (always overridable explicitly) | `json` emits **exactly one** canonical single-line JSON object (`fchem.cli-envelope.v1`) per result on stdout (NDJSON for streaming batches); `table` prints a human-readable Claim Passport header + aligned table |
| `--help-json` | flag | `false` | Emits machine-readable command/flag/schema discovery JSON and exits `0` (also accepted as `--help --json`) |
| `--version` | flag | `false` | *Staged:* prints the version, commit and compiler of the binary and exits `0`; one JSON object with `--format json` |
| `--schema` | flag | `false` | Prints `fchem_envelope_v1.schema.json` verbatim and exits `0`. *Staged:* after a verb, prints that verb's schema, which adds its payload and refusal codes |
| `--seed` | `<u64>` | verb-pinned deterministic default | Explicit deterministic PRNG seed recorded in `replay_handle` |
| `--budget-wall-s` | `<u64>` | `<= 3600` (verb-specific tighter default) | Per-run wall cap; values `> 3600` refuse with `FCHEM-GYM-EXCEEDS-MACHINE-LAW` (exit `3`) |
| `--out-receipt` | `<path>` | omitted | Also writes the canonical JSON envelope atomically to `<path>` (independent of `--format table` on stdout) |
| `--quiet` | flag | `false` | Suppresses diagnostic progress lines on stderr; never alters stdout JSON |

All diagnostic logs and warnings go strictly to **stderr**; stdout carries only the requested JSON-lines envelope (or `--format table` rendering).

---

## 4. Deterministic Exit-Code Table

| Exit Code | Meaning | Stdout Envelope `claim_class` | `refusal` Field |
|---:|---|---|---|
| **`0`** | Success, `--help`, `--help-json`, or `--schema` | `Verified \| Estimated \| Validated \| NoClaim` | `null` |
| **`1`** | CLI usage error, invalid UTF-8, unreadable path, I/O error, or internal bug | `Refused` (when JSON emitted) | Non-null error detail or CLI diagnostic |
| **`2`** | Typed epistemic, rights, stoichiometry, or physics refusal (`FCHEM-<AREA>-<CODE>`) | `Refused` | Mandatory `{code, what, fix, deciding_experiment}` |
| **`3`** | Resource-envelope exceeded (`FCHEM-WK-BUDGET` / `FCHEM-GYM-EXCEEDS-MACHINE-LAW`) | `Refused` | Mandatory `{code, what, fix, deciding_experiment}` |

*(Note on legacy compatibility: `fchem-pack` M0 binary uses exit `1` for refusal and `2` for usage; the unified `fchem pack` wrapper translates to this canonical `0/1/2/3` table and documents the mapping in `explain`.)*

---

## 5. Mandatory Top-Level Envelope Keys (`fchem.cli-envelope.v1`)

Every single emitted JSON line MUST include keys 1 to 17 (`additionalProperties: false`). Every line of `annex:fchem` also has key 18:

1. `schema`: literal `"fchem.cli-envelope.v1"`
2. `provenance`: enum-patterned tag distinguishing main workspace vs off-graph probes:
   - `"workspace:fchem"`
   - `"annex:fchem"`: the staged binary. It never sets `admitted`, `grants` or `writes_to_chemdb`.
   - `"off-graph-probe:r002-tierb"`
   - `"off-graph-probe:r003-thermochem"`
   - `"off-graph-probe:r004-abinitio"`
   - `"off-graph-probe:r005-mlip-scout"`
3. `fchem_version`: semver string (e.g. `"0.1.0"`)
4. `git_rev`: 40-char lowercase hex commit hash (or 40-char hash + `"-dirty"` suffix for uncommitted trees), or `"unrecorded"` when a build other than `workspace:fchem` was not told its revision
5. `command`: canonical verb array, e.g. `["equilibrate"]` or `["abinitio", "thermo"]`
6. `run_id`: deterministic or opaque non-empty identifier
7. `inputs_blake3`: `"b3:<64 lowercase hex>"` over canonicalized inputs
8. `replay_handle`: `{argv, seed, inputs_blake3, frankensim_rev, toolchain}`
9. `claim_class`: `"Verified" | "Estimated" | "Validated" | "NoClaim" | "Refused"`
10. `admitted`: boolean (**hard invariant:** `claim_class == "Validated"` **requires** `admitted == true` AND `grants.length >= 1`; all other classes **require** `admitted == false` and `grants == []`! Off-graph probes **cannot** emit `"Validated"`.)
11. `grants`: array of `{grant_id, operation, population, selection_policy, regime, expires_at}`
12. `writes_to_chemdb`: boolean (always `false` for all computed/model verbs per `NL-01`/`NL-05`)
13. `five_explicits`: **mandatory** object `{population, protocol, regime, uncertainty, stopping_policy}` (non-empty strings; omission is `FCHEM-GYM-EXPLICIT-MISSING`)
14. `conservation_residuals`: object or `null` (populated with named residual + unit entries for balance/physics verbs)
15. `budget_used`: `{wall_ms, peak_rss_mib, cores, limit_wall_s, limit_rss_mib, limit_cores}` (limits `<= 3600 / 16384 / 8`; `peak_rss_mib` is `null` where the platform gives no measurement, which `workspace:fchem` may not leave out)
16. `payload`: verb-specific JSON object carrying explicit `units` alongside every numeric quantity (`null` when `claim_class == "Refused"` unless partial refusal diagnostics apply)
17. `refusal`: `null` on exit `0`; mandatory `{code, proposed, what, fix, deciding_experiment, protocol_ids}` on exit `2`/`3` (`code` verified against `plan/rendered/sec29_6_refusal_catalogue.md`, or `proposed: true` when tagged `[PROPOSED §29.6]`, with non-empty `what` and `fix` strings).
18. `passport`: `fchem.passport.v1` (plan §29.4), or `null` for a refusal and for a verb's help. `authority.admitted` is `null` unless the envelope is admitted. `authority.declared` equals `claim_class`, and is `null` for `NoClaim`. Every `promote` step names a protocol or an owner question that the plan defines.

---

## 6. Refusal-Code Grounding (§29.6)

All refusal codes referenced in this contract are verified verbatim in `plan/rendered/sec29_6_refusal_catalogue.md`:
- `FCHEM-CLM-RAW-COLOR` (rejecting raw/unadmitted `Validated` color claims)
- `FCHEM-DUR-SERVICE-LIFE` (refusing unsupported multi-year durability / stickiness claims)
- `FCHEM-GYM-EXCEEDS-MACHINE-LAW` (refusing runs over RULE 1.1 caps)
- `FCHEM-GYM-EXPLICIT-MISSING` (refusing bare numbers lacking `five_explicits`)
- `FCHEM-WK-BUDGET` (worker budget exhaustion)
- `FCHEM-RUNG-BUDGET` (rung compute budget / fallback for `[PROPOSED §29.6: FCHEM-QM-SCF-UNCONVERGED]`)
- `FCHEM-IO-XYZ-UNIT-AMBIG` (missing unit in XYZ/extXYZ input)
- `FCHEM-IO-SMILES-VALENCE` (disallowed formal charge/valence in OpenSMILES)
- `FCHEM-IO-SMILES-STEREO-AMBIG` (unspecified stereocenter under strict mode)
- `FCHEM-RUNG-BARRIER-STATE-MISMATCH` (unconfirmed TS / IRC mismatch)
- `FCHEM-RUNG-MLIP-OOD` (MLIP out-of-distribution deviation vs DFT)
- `FCHEM-RUNG-LICENCE` (disallowed licence tier on model/weights)
