# AGENTS.md — franken_chemistry

**Use Eidetic Engine (`ee`) before starting work and before handoff.** Resume the workspace and retrieve the
relevant research history first. See [Memory](#memory-ee-eidetic-engine-cli) for commands.

> Guidelines for AI coding agents working in this repository. Initial **partial SR0 kernels** now exist in
> `crates/`; `docs/implementation/SR0.md` records their scope and verification. The specification remains
> `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Bead BD-003 (repository skeleton, plan §56) owns the final form
> of this file; refine it there, never weaken it. The full substrate and scientific admission gates remain open.

---

## RULE 0 — THE FUNDAMENTAL OVERRIDE PREROGATIVE

If I tell you to do something, even if it goes against what follows below, YOU MUST LISTEN TO ME. I AM IN CHARGE, NOT YOU.

---

## RULE 0.5 — SUITE-WIDE RULES LIVE IN /Users/jemanuel/projects/AGENTS.md

The suite-wide rules in **`/Users/jemanuel/projects/AGENTS.md`** bind you here too. Read it. They are not duplicated
below, so they cannot drift. The load-bearing ones:

- no file deletion without the owner's exact command in the current session (RULE 1, restated below);
- no destructive git or filesystem commands;
- signal only processes you started, by recorded PID; never `pkill`, `killall`, or pgrep-fed kills;
- never restart, stop or kill `am` (Agent Mail);
- coding-agent-search (cass) data and `/private/tmp/claude-501/` session scratch are sacred;
- big build output and scratch go on `$BUILD_SSD`, never `/tmp`;
- every `cargo` command goes through the rch shim as plain `cargo`, never by absolute path.

---

## RULE NUMBER 1: NO FILE DELETION

**YOU ARE NEVER ALLOWED TO DELETE A FILE WITHOUT EXPRESS PERMISSION.** Even a new file that you yourself created,
such as a test file or a scratch script. If you think something should be removed, stop and ask, and receive clear
written approval before any deletion command is even proposed.

---

## RULE 1.1 — THE PER-RUN RESOURCE ENVELOPE IS MACHINE LAW

Every run, builds and tests included, stays within **≤ 16 GiB, ≤ 8 cores and ≤ 3600 s**, with retries charged
cumulatively (plan Part 0, rule 9; §46). It is enforced by cooperative and sampled caps everywhere, and as a hard
limit only by the OS execution boundary of a qualified host class, whose receipt states which limit was enforced
(§46.6). Larger runs, and the budgeted campaigns designed in §46.8, need the owner's written approval (OPEN-OWN-02).
Governing ruling (`ADR-124`, `OPEN-OWN-02`, 2026-12-09T04:17:14Z; `custody: cooperative`, revocable by owner): binding,
no chains (fail-closed default ratified; unapproved chained campaigns refuse `FCHEM-SUB-CAMPAIGN-UNAPPROVED`).

---

## Irreversible Git & Filesystem Actions — DO NOT EVER BREAK GLASS

1. **Forbidden:** `git reset --hard`, `git clean -fd`, `rm -rf`, force pushes, or any command that can delete or
   overwrite code or data, unless the owner gives the exact command and states, in the same message, that they want
   the irreversible consequences.
2. **No guessing.** If you are unsure what a command deletes or overwrites, stop and ask.
3. **Safer alternatives first:** `git status`, `git diff`, copies to a backup location.
4. **Record it.** When an approved destructive command runs, record the authorizing text, the exact command and the
   time in the session notes. Without that record, the operation did not happen.
5. **Canonical Branch & No Worktrees (Owner Override):** Always work directly on `main` (never on feature branches),
   keep local `main` and `origin/main` synchronized, and mirror `main` to both local `master` and `origin/master`.
   **NEVER create or use git worktrees for any reason.** The sole checkout is
   `/Users/jemanuel/projects/franken_chemistry` on `main`. Verify this with `git worktree list --porcelain`
   and `git branch --show-current`. The listing must contain one entry, at that path, on `refs/heads/main`.
   This rule covers temporary, detached and locked worktrees, test fixtures, builds, CI and parallel agents.
   Never ask another agent or tool to create a worktree. Disable automatic worktree isolation in launchers and
   test harnesses. Never create a second clone or any other copy of this repository that can commit, including
   the retired `~/projects/fchem_*` checkouts.
   Inspect other revisions with `git show` and `git diff`. For reproducible tests use a read-only source export
   with separate build output. Test worktree refusal with recorded Git listings, without creating a checkout.
6. **Commit only when asked** (or when following an explicit owner directive to commit and push to `main`/`master`). End
   commit messages with the attribution line the harness supplies.

---

## Project Mission

FrankenChemistry is a bottom-up virtual chemistry and materials-design system, and a gym for virtual experiments,
in pure memory-safe Rust on asupersync, the franken suite and FrankenSim. It extends FrankenSim's materials database
with measured, licence-clean cards and never forks it. Flagships: **J-A**, a cooling viscoelastic PCM-loaded foam
(§38), and **J-B**, a soft-touch electronics coating that must not turn sticky (§39).

The epistemic core is non-negotiable. Read §6.0 before writing anything that emits a number:

- `Verified` only for model-free enclosures; every model output is `Estimated`.
- `Validated(regime)` only through the deny-all admission verifier with independent anchored measurements, and only
  for the operation, population and selection policy the evidence covers (operation-specific grants; no permission
  ladder).
- Endpoint validation never propagates authority back to components or to mechanism truth.
- Every refusal is typed (`FCHEM-<AREA>-<CODE>`, catalogue §29.6) and names the measurement or experiment set that
  would decide the question, or returns an irreducible-ambiguity result.
- Computed values never enter the measured corpus (NL-01, NL-05).

---

## Where Things Are

| Path | What it is |
|---|---|
| `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | The specification. Parts 0–IX plus Appendices A–K (K is the ID index, A the glossary). |
| `planning/reviews/` | Review rounds R1–R7 and the R3X and R6X external deep reviews, with their fix briefs and integration and consolidation logs (`R<n>_*.md`), the R3X external deep review and its second-pass audit (`R3X_AUDIT_V1..V7.md`), frozen snapshots `snapshots/PLAN_R<n>.md` (the plan after round n; PLAN_R6X, after the R6X integration, follows PLAN_R6). |
| `planning/beads/` | `BEADS_BRIEF.md`, the rules for the bead elaboration and polishing rounds, and the round logs. |
| `docs/delivery/` | `import_beads.py` (import, `verify`, `lint`), `bead_map.tsv` and `beads_graph.json` (§56.7). |
| `planning/brenner/` | The Brenner-method research session: intake, marching orders, distillations, phase log. |
| `planning/idea_wizard/`, `planning/research/`, `planning/PLAN_SPINE.md` | Idea generation and the drafting spine. |
| `MOR_CASE.md`, `MOR_CLAIMS.jsonl`, `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`, `.mor/` | The modes-of-reasoning analysis: case file, 152 audited claims, report, and run record. |
| `planning/tools/` | Plan checkers (below). |
| `CHANGELOG.md` | The plan's revision history. |

The plan declares several stores **out of git** (§32.4, §33): `evidence/` (rights-restricted payloads),
`quarantine/` (NIST SRD, NC/ND and unknown-licence material), `cache/upstream/`, `cache/raw/` and `.deps/`.
`.gitignore` enforces this. Never commit restricted or quarantined bytes, even temporarily.

---

## Editing the Plan

The plan is ~17,400 lines (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`) and is edited by many agents. Follow these rules.

- **Targeted edits only.** Use exact-string replacements. Never rewrite the whole file with a script, `sed -i`, or
  a redirect. Several agents may edit at once: re-read the region and retry when an edit misses.
- **Never renumber existing IDs.** New IDs take the next free number in their family, after a grep confirms it is
  unused.
- **Keep the registers in step.** A new ID gets its owning register row: §50 gates, §51 kills, §53 OPEN, the §53.2
  owner packet for owner rulings, §29.6 for refusal codes, Appendix J for ADRs, and Appendix K always. Recount any
  summary count you change.
- **Beads (§56).** Table order is topological. A new bead sits above its first dependent, and every dependency
  exists. Every code bead's "Done when" names its tests and gates.
- **Style.** FACT / DESIGN / TARGET / OPEN / HYPOTHESIS labels. Prose wrapped at about 118 characters. No
  review-process chatter in the plan text.
- **Do not loosen epistemics to make something pass.** Correct a wrong rule; never weaken a right one.

Run the checkers after any substantive plan edit:

```bash
python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md   # IDs, K duplicates, DAG basics
python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md  # bead graph, phase exits,
                                                                                         # five fallback branches
python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md \
  COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews                           # R3X entry traceability
```

Expected: no duplicate Appendix K rows; `cycles=0`; `topo_order_violations=0`; `ALL OK` from the bead check; zero
missing entries from the coverage check. `check_plan_ids.py` reports a small set of known provenance false positives
(e.g. `UA-1`…`UA-9`, `BET-1`, `NL-1`, `OPEN-OWN-LAB`) that refer to source documents, not plan IDs.

---

## Toolchain

- Rust nightly pinned to `nightly-2026-08-31` (`rust-toolchain.toml`; ADR-013, G-WEDGE-00). The workspace pins
  `edition = "2024"` in root `Cargo.toml` (for example, `std::env::set_var` is `unsafe` and barred by INV-SUB-08).
- `asupersync` is the only async runtime, and `fchem-runtime` is the only constructor of `asupersync::Cx`. The MCP
  adapter `fchem-mcp` lives in its own workspace, `adapters/mcp/`, because fastmcp_rust pins asupersync `=0.6.2`
  (ADR-008). Each workspace has exactly one approved runtime identity (R3X review, AR14).
- FrankenSim Tier A crates are consumed by pinned git rev. Tier B runs out of process in `workers/fsim-worker/`.
- Plain `cargo`, which goes through rch. `CARGO_TARGET_DIR` goes on `$BUILD_SSD`. For ad-hoc remote builds/tests,
  prefer `sh planning/tools/rch_cargo.sh <subcmd> ...` (or explicitly set `-j 1`, `RCH_BUILD_SLOTS=1`,
  `CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`, and
  `RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS=82800`, because a build that reaches this limit starts again at the back of
  the queue) to avoid the multi-slot `RCH-I012`/`cpu_admission_refused`,
  300 s queue-timeout, and `RCH-E330` disk-budget failures documented in `docs/delivery/FW-79/FLEET.md` (FW-79.04).
- CI is one command run through DSR directly, never GitHub Actions (BD-003, BD-603).
- Before you commit to `crates/`, `xtask/`, `registries/` or `data/`, run `python3 -I docs/delivery/FW-75/void_check.py`.
  Exit 3 means that gate receipts are being refreshed: ask the owner named in `docs/delivery/FW-75/WINDOW.toml` first.

---

## Memory: ee (Eidetic Engine CLI)

This repository is initialized for `ee` (store in `.ee/`, gitignored). Use it on every non-trivial session. Always
pass the **absolute** workspace path.

```bash
W=/Users/jemanuel/projects/franken_chemistry
ee resume --workspace "$W" --json                         # cold session: "where was I?" (read-only)
ee pack "<task description>" --workspace "$W" --max-tokens 4000 --format markdown
ee remember "<one-sentence rule>" --workspace "$W" --level procedural --kind rule --tags fchem,<area> --json
ee outcome <memory-id> --workspace "$W" --signal helpful|harmful --reason "<one sentence>"
ee decide record "<topic>" --chosen <x> --alternative <y> --rationale "<why>" --workspace "$W" --json
```

- Treat procedural rules and known failures in a pack as constraints. Run `ee why <id>` before overriding one.
- Levels: `working` for task scratch, `episodic` for events and decisions, `semantic` for project facts,
  `procedural` for rules and anti-patterns.
- Record the outcome in the same tick you use a memory.
- The owner's research goal is to derive phase behavior from molecular structures and fundamental physics.
  Keep measured inputs, calibrated comparisons and predictions from structure alone distinct. Before a new
  test, check prior exposure and record the forecast and scoring rule before retrieving results.
- Link each investigation in `ee` to its long-range goal and Bead. Record the physical assumptions, code
  revision, inputs, decisive tests, negative results, limitations and next experiment. Preserve failed
  forecasts when updating a hypothesis. Track task status in `br` and keep restricted payloads out of memory.
- Exit 8 means run `ee migrate run --workspace "$W"`. Exit 10 means a wrong path: never `ee init` reflexively.
- `ee preflight check` is advisory only; never wire it into a blocking hook.

---

## Beads (br) — Converting the Plan

The owner asked (2026-11-28) for the plan to become `br` beads after round R7. `docs/delivery/import_beads.py` imports it, and
`planning/beads/BEADS_BRIEF.md` governs the polishing rounds. The plan's own bead table
(§56, `BD-NNN`, with dependencies, work packages and "Done when") is the conversion source. It must survive intact:
beads without dependency edges are a conversion bug.

```bash
br ready --json          # unblocked work
br show <id>             # detail and dependencies
br dep add <issue> <depends-on>
bv --robot-insights      # graph diagnostics (never bare `bv`, it opens a TUI)
python3 -I planning/tools/effort_split.py --ready  # warn (exit 1) when ready queue has no product or m0-exit bead (FW-79.06)
```

- JSONL under `.beads/` is tracked truth; the SQLite DB is disposable and gitignored.
- `br` never runs git.
- Close a bead only on cited evidence that its "Done when" tests passed.
- A new bead under the M0-exit epics (BD-027, 062, 063, 068, 069, 074, 075, 561, 603) names the §37.5 or §54.2 exit
  row it serves, or goes under another epic (FW-80.04, ruled 2026-12-22).

---

## Session Completion ("Landing the Plane")

1. File beads for remaining work, once beads exist. Until then, add OPEN items to the plan (§53) with a fail-closed
   default and a deadline.
2. Run the plan checkers if the plan changed, and the quality gates if code changed.
3. `ee remember` the durable lessons, and `ee outcome` the memories you used.
4. Hand off: what changed, the checks run and their results, the remaining risks, and the next concrete steps.
