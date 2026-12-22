# Journey Specification Schema (`data/journeys/SCHEMA.md`)

Authoritative TOML schema for `data/journeys/INDEX.toml` and `data/journeys/<dir>/journey.toml`
(plan §37.1, §37.2, §44.3, §46; BD-018.01–BD-018.03). Enforced by `cargo xtask journey --check-schema`
using the std-only `xtask::journey::schema` validator and `registries/schedule.toml`.

## 1. Directory Layout (`§37.2`)

```
data/journeys/
├── INDEX.toml               # registered journeys: ids, aliases, cadence, first_phase, owning_gate
├── SCHEMA.md                # this schema specification
├── recipes/                 # G-DATA-15 illustrative recipe fixtures (§31.5, §31.6)
└── <journey-dir>/           # one directory per registered journey
    ├── journey.toml         # JourneySpec + [[stages]] (JourneyStage)
    ├── ingredients.toml     # IngredientRef list with §33 licence tiers & uncertainty status
    ├── recipe.toml          # formulator-native rational recipe
    ├── tasks/*.req          # requirement files (one per TaskId in journey.toml)
    ├── protocols.toml       # PROT-* card ids (§23)
    ├── nulls.toml           # NULL-0/1/2/R comparator arms (§25; INV-WEDGE-06)
    ├── foils.toml           # foil set audited before any campaign (IW-04; §28; INV-WEDGE-06)
    ├── expected/            # GF-* known answers and labelled extraction traces
    └── transcript.jsonl     # checked-in CLI transcript (empty at M0 until BD-064..BD-067)
```

At M0, three journeys are registered in `INDEX.toml`: `J-A-01` (`J0-touch`), `J-B-01` (`J0-network`),
and `J-B-02` (coating refusal journey). `WEDGE-1A` (`wedge-1a-tg-coupon/`) is an M1 addition noted
in `INDEX.toml` comments and not created at M0.

## 2. `INDEX.toml` Fields

| Table / Field | Type | Required | Rule |
|---|---|---|---|
| `[meta].schema_version` | string | yes | Must equal `"fchem.journey-index.v1"` |
| `[meta].source_section` | string | yes | Non-empty plan citation |
| `[meta].recipes_dir` | string | yes | Relative directory under `data/journeys/` (default `"recipes"`); must exist |
| `[[journey]].id` | string | yes | Non-empty unique journey ID (e.g., `"J-A-01"`) |
| `[[journey]].aliases` | array of strings | yes | Distinct aliases across all journeys (e.g., `["J0-touch"]`, `[]` allowed) |
| `[[journey]].flagship` | string | yes | Non-empty flagship tag (e.g., `"J-A"`, `"J-B"`) |
| `[[journey]].title` | string | no | Human-readable summary |
| `[[journey]].dir` | string | yes | Unique relative directory under `data/journeys/`; must contain the §37.2 layout |
| `[[journey]].cadence` | string | yes | `"EveryMerge"`, `"Nightly"`, or `"AtGate(<GateId>)"` |
| `[[journey]].first_phase` | string | yes | Phase enum: `M0`, `M1`, `M2`, `M3`, `M4`, `M5`, `M6` |
| `[[journey]].owning_gate` | string | yes | Non-empty gate ID (e.g., `"G-WEDGE-00"`, `"G-WEDGE-01"`) |
| `[[journey]].open_items` | array of strings | no | Referenced OPEN item IDs |

## 3. `journey.toml` Fields (`JourneySpec` & `JourneyStage`, §37.2)

TOML field spellings follow the plan §37.2 `JourneySpec` and `JourneyStage` field names directly
(`spec_hash` is computed at runtime over the canonical directory encoding by BD-064).

### Top-level (`JourneySpec`)

| Field | Type | Required | Rule |
|---|---|---|---|
| `schema_version` | string | yes | Must equal `"fchem.journey.v1"` |
| `id` | string | yes | Non-empty journey ID; must match `INDEX.toml` when checked under `data/journeys/` |
| `aliases` | array of strings | no | Optional alias list; if present must contain non-empty unique strings |
| `flagship` | string | yes | Non-empty flagship tag (data only; never a crate, module, type, or cfg — INV-WEDGE-01) |
| `first_phase` | string | no | Optional journey first phase (`M0`–`M6`) |
| `owning_gate` | string | no | Optional gate ID (`G-...`) |
| `cadence` | string | yes | `"EveryMerge"`, `"Nightly"`, or `"AtGate(<GateId>)"` where `<GateId>` starts with `G-` |
| `tasks` | array of strings | yes | Non-empty list of unique non-empty `TaskRef` identifiers (e.g., `"TASK-J-A-01-01"`) |
| `nulls` | array of strings | conditional | Null arm refs (e.g., `["NULL-0", "NULL-1", "NULL-2"]`). If absent or empty, INV-WEDGE-06 restricts every stage's `allowed` outcomes to `["Indeterminate"]` only |
| `foils` | string | conditional | Non-empty foil-set reference (e.g., `"foils.toml"`). If absent or empty, INV-WEDGE-06 restricts every stage's `allowed` outcomes to `["Indeterminate"]` only |
| `profiles` | array of strings | no | Unique kebab-case profile names (e.g., `["known-answer", "real-anchor"]`). Each profile is a separate run with its own receipt |
| `[budget]` | table | yes | Resource envelope per RULE 1.1 and §37.2 (see below) |
| `[[stages]]` | array of tables | yes | Non-empty ordered list of `JourneyStage` definitions |

### `[budget]` (`RunEnvelope` + Journey Total)

All bounds are exact integers (no floats) so `xtask`'s std-only TOML parser reads them without rounding.

| Field | Type | Rule |
|---|---|---|
| `per_run_wall_s` | integer | `1..=3600` (RULE 1.1 hard per-run cap) |
| `per_run_rss_mib` | integer | `1..=16384` (RULE 1.1: 16 GiB = 16384 MiB) |
| `per_run_cores` | integer | `1..=8` (RULE 1.1: 8 cores) |
| `journey_total_wall_s` | integer | `>= per_run_wall_s` (declared total budget) |
| `journey_total_rss_mib` | integer | `>= per_run_rss_mib` |
| `journey_total_cores` | integer | `>= per_run_cores` and `<= 8` |
| `retries_charged` | boolean | Must be `true` (retries and resumes charged cumulatively per RULE 1.1 / §37.2) |

### `[[stages]]` (`JourneyStage`)

| Field | Type | Required | Rule |
|---|---|---|---|
| `name` | string | yes | Non-empty stage name, unique within the journey |
| `owner_crate` | string | yes | Must have a creation-schedule row in `registries/schedule.toml` (main row, separate workspace, or ADR-118 extraction; never `xtask`, an alias, or an unscheduled crate) |
| `first_phase` | string | yes | Phase enum `M0`–`M6` (before `first_phase` the stage is `Absent`, neither green nor red); must not precede the owner crate's scheduled row |
| `inputs` | array of strings | no | Optional list of stage input keys used to verify INV-WEDGE-02 non-identity |
| `produces` | array of strings | yes | **INV-WEDGE-02 (no stubs):** non-empty list of unique non-empty observable keys, with at least one key absent from `inputs` |
| `allowed` | inline table `{ <Phase> = [<AllowedOutcome>, ...] }` | yes | **INV-WEDGE-03:** explicit non-empty map from `Phase` (`M0`–`M6`, each `>= first_phase`, must include `first_phase`) to non-empty list of `AllowedOutcome` values |
| `profile_refusals` | inline table `{ <profile> = { <Phase> = ["Refused(<CODE>)", ...] } }` | no | Refusals that one declared profile may also end in, per phase (`>= first_phase`). Refusals only: no profile gains `Evaluated` or `Indeterminate` here, and no other profile gains the refusal (§38.8; BD-027.12) |
| `known_answer` | string | no | Optional known-answer fixture ID matching `GF-<digits>[a-z]?` (e.g., `GF-01`, `GF-02a`, `GF-05`, `GF-11`) |

## 4. `AllowedOutcome` Enum (`§37.2`)

Each entry in `stages[*].allowed.<Phase>` MUST be one of:

- `"Evaluated"`
- `"Indeterminate"`
- `"Refused(<CODE>)"` where `<CODE>` is a canonical §29.6 refusal code `FCHEM-<AREA>-<CODE>`
  with `<AREA>` in `{CLM, ID, DUR, RUNG, GYM, PROT, IO, WK, NUM, SUB, DATA}` and never a
  numeric `FCHEM-REF-nnn` or retired alias (`FCHEM-WK-UNAVAILABLE`).

Note: `Absent` and `Failed` are runtime `StageOutcome` variants logged in §56.0 JSON-lines (BD-018.06),
never `AllowedOutcome` entries in `journey.toml`.

## 5. Enforced Invariants

| Rule | Meaning |
|---|---|
| `INV-WEDGE-01` | Flagship/journey identifiers (`J-A`, `J-B`, `softtouch`, `coating-flagship`, `INDEX.toml` ids/aliases, `TaskId`s, confidential labels) never appear in crate names/paths, module paths, public types, `cfg` features, or core-crate comparisons/literals. |
| `INV-WEDGE-02` | Every stage declares `produces` with at least one non-empty observable absent from its `inputs` (no stubs). |
| `INV-WEDGE-03` | Every stage explicitly declares `allowed` outcomes per phase (including `first_phase`) drawn strictly from `AllowedOutcome`. |
| `INV-WEDGE-06` | Without both non-empty `nulls` and non-empty `foils`, every stage's `allowed` outcomes may contain `Indeterminate` only. |
| Schedule fail-closed | Missing or unreadable `registries/schedule.toml` causes `xtask journey --check-schema` to fail (exit 2); it never passes by default. |
