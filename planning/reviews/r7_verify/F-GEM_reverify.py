"""Read-only re-verification of every F-GEM edit in the plan and check_beads_dag.py."""
from pathlib import Path
import sys

PLAN = Path('/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md')
TOOL = Path('/Users/jemanuel/projects/franken_chemistry/planning/tools/check_beads_dag.py')

plan_txt = PLAN.read_text()
tool_txt = TOOL.read_text()

PLAN_NEW = [
    # §0.4 items 9 & 16
    ("§0.4 item 9",
     "Substantial builds and tests through rch require the early build-runner qualification or OPEN-OWN-01's\n"
     "   separately labelled bootstrap build exception, else they are `Unavailable` (§46.1; R7 review)."),
    ("§0.4 item 16",
     "without any owner answer except OPEN-OWN-01's\n"
     "    workspace approval, which also says whether §46.1's bootstrap build exception applies; nothing builds before it\n"
     "    (§53, §54.1; R7 review)."),
    # §9.7 ED-12
    ("§9.7 opening",
     "In general, marginal predictive\n"
     "distributions at individual checkpoints do not determine the probability of crossing a threshold by horizon t_h (the\n"
     "exceptions are an absorbing crossing at a checkpoint horizon and `TerminalFailure` at a checkpoint horizon, both equal\n"
     "to `p_K`; R7 review)."),
    ("§9.7 non-absorbing PersistentFailure split",
     "`PersistentFailure{dwell}` under\n"
     "`DiscreteInspectionOnly` over the checkpoint windows `w` its dwell spans within `[0, t_h]` gets\n"
     "`[max_w max(0, Σ_{k∈w} p_k − (|w| − 1)), min(1, Σ_w min_{k∈w} p_k)]`, and under `ContinuousTimeBridge` gets `[0, 1]`"),
    ("§9.7 absorbing rules",
     "With `absorbing = true`, the failure indicator is nondecreasing in time, so checkpoint marginals\n"
     "must be nondecreasing (`p_1 ≤ … ≤ p_K`) and any declared `JointPathLaw` must have zero recovery probability\n"
     "(`P(F_k \\ F_{k+1}) = 0`); decreasing marginals or a recovering joint law declared absorbing refuse\n"
     "`FCHEM-DUR-PATH-LAW-UNDECLARED` naming the absorbing-flag conflict (`PD-495`)."),
    ("§9.7 three-world computed note",
     "The last two worlds recover after a checkpoint-1 failure, so declared\n"
     "`absorbing = true`, only the comonotone world is coherent and the exact point value is `0.10`."),
    # §9.8 INV-DUR-510 & G-DUR-510
    ("§9.8 INV-DUR-510",
     "checkpoint marginals alone yield a point value only for `TerminalFailure` at a checkpoint horizon and for the exact absorbing checkpoint cases of §9.7 (an absorbing declaration with decreasing marginals or a recovering joint law refuses `FCHEM-DUR-PATH-LAW-UNDECLARED`; PD-495)"),
    ("§9.8 G-DUR-510 (a)",
     "(a) three two-checkpoint worlds declared `absorbing = false` and `DiscreteInspectionOnly` with identical marginals (0.1, 0.1)"),
    ("§9.8 G-DUR-510 (e) PD-480",
     "(e) scoped marginal-only bounds and absorbing coherence (R7 review):"),
    ("§9.8 G-DUR-510 (e) PD-480/495",
     "a union-bound-everywhere mutant (PD-480) emits `[0.10, 0.15]` for `TerminalFailure`, excluding `0.05`, and fails"),
    ("§9.8 G-DUR-510 (e) absorbing",
     "an absorbing forecast accepting any of the three fails (PD-495) | M2 (BD-147) |"),
    # §10.2 residue
    ("§10.2 caveat",
     "point crossing forecasts require a joint path law or qualified direct event model (except the exact checkpoint-horizon `p_K` cases in §9.7), else §9.7's scoped marginal-only bound for the declared functional, between-checkpoint rule and absorbing flag (R7 review)"),
    # §29.6 DUR row
    ("§29.6 DUR -PATH-LAW-UNDECLARED",
     "-PATH-LAW-UNDECLARED (a point crossing-by-time probability requested from checkpoint marginals alone without a registered joint path law or qualified direct event model outside §9.7's exact checkpoint-horizon `p_K` cases, or a declared path law or marginal sequence incoherent with `absorbing: true`; §9.7, INV-DUR-510; R6X review, ED-12; R7 review)"),
    # §29.7 E20 / R7-cc_8-04 & -02
    ("§29.7 M1 SQL-free projection",
     "M1 tests the projection by rebuilding the receipt-log query state from the restored log with no\n"
     "SQL engine (`rusqlite` is forbidden, §41.5, and FD-17 frankensqlite stays rev-less until its M2 bump); BD-150 runs the\n"
     "same reconstruction against the M2 fsqlite index (R7 review)."),
    ("§29.7 G-SUB-104 restoration split",
     "BD-675 runs the store-level kinds, BD-607 adds the active intent (`PD-485`)\n"
     "and BD-608 the consumed capability nonce (`PD-486`); activating a restored store stays fenced in BD-109 until all three\n"
     "pass (R7 review)."),
    # §42.2 enforcer map
    ("§42.2 enforcer map",
     "Map\n"
     "each bound to its enforcer (R7 review). The asupersync builder enforces scheduler workers, `blocking_threads(min, max)`"),
    ("§42.2 builder citation",
     "(asupersync `src/runtime/builder.rs:3102-3539` at\n"
     "`9c64d5d89`), read back through `Runtime::config()` (`builder.rs:5049`)"),
    # §42.6 G-SUB-09 split
    ("§42.6 production arm split",
     "**Production runtime arm of G-SUB-09 (R6X review, E13).** On every host class that runs the production runtime,\n"
     "`macos-dev` included, retain the compile/test receipt for the selected Asupersync source and §42.2 RuntimeProfile.\n"
     "Both arms below are in-process and bounded by construction"),
    # §46.1 G-SUB-09 move & Build-runner admission
    ("§46.1 G-SUB-09 still runs",
     "Bounded handler tests, lab replay, golden frames, analytic\n"
     "  fixtures and the in-process G-SUB-09 production arms (§42.6; R7 review) still run (R6 review);"),
    ("§46.1 bootstrap build exception",
     "the bootstrap build exception if OPEN-OWN-01's approval grants it (R7 review)."),
    ("§46.1 rch launcher & cooperative-exception label",
     "Each receipt is\n"
     "labelled `build-containment: cooperative-exception` and cannot satisfy hard-envelope qualification. BD-003 tries rch's\n"
     "own cgroup v2 envelope first as its pre-existing OS launcher (rch `rabs-sandbox/src/cgroup_envelope.rs`, which needs a\n"
     "delegated subtree; OPEN-SUB-100)."),
    # §47.6 Why & item 5
    ("§47.6 Why",
     "**Why (R3X review, AR04).** A merge is a fast-forward of the local authority's `main`; any remote is a mirror (R7\n"
     "review)."),
    ("§47.6 item 5",
     "5. **A protected remote** may later enforce the same rule; the local authority never assumes one, and any existing\n"
     "   GitHub `origin` stays a push-only publication mirror (OPEN-SUB-12; R7 review)."),
    # §50.1 & §50.2
    ("§50.1 G-SUB-09† phase & fallback",
     "Lab nightly (BD-183); production on every host class that runs it: runtime legs before the first worker spawn (BD-606), ledger-finalizer and intent-handoff legs (BD-607), and after relevant changes (R7 review)"),
    ("§50.1 G-SUB-09† On fail",
     "record production arms on unavailable host classes `Unavailable`"),
    ("§50.1 G-SUB-104† phase",
     "restore qualification on that path (BD-675, extended by BD-607 and BD-608; R7 review)"),
    ("§50.1 G-SUB-104† criterion",
     "Restore arm: §29.7 checkpoint verification and receipt-log projection rebuild (the fsqlite index rebuild with BD-150 at M2; intent and capability-nonce extensions in BD-607 and BD-608, PD-485 and PD-486; R7 review)"),
    ("§50.2 G-DUR-510†",
     "Planted path-law fixtures (PD-434, PD-480, PD-495) | `FCHEM-DUR-PATH-LAW-UNDECLARED`; scoped §9.7 bounds only |"),
    # §53.1 & §53.2
    ("§53.1 OPEN-SUB-12†",
     "The authority is the local protected bare repository; the existing GitHub `origin` is a push-only publication mirror updated from bare `main` after each CAS, never an authority or a fetch source for it, and never force-pushed (R7 review);"),
    ("§53.1 OPEN-SUB-100†",
     "Substantial builds through rch are `Unavailable` unless OPEN-OWN-01 grants §46.1's labelled bootstrap build exception (R7 review)."),
    ("§53.2 OPEN-OWN-01 question",
     "Approve the FrankenChemistry Cargo workspace and probe crate under `~/projects/franken_chemistry`, and say whether the approval carries §46.1's bootstrap build exception (C059; C152 item 1; R7 review)"),
    ("§53.2 OPEN-OWN-01 answer",
     "under the bootstrap exception labelled `build-containment: cooperative-exception` until that path qualifies; Yes without the exception and with no qualified path →"),
    # §54.1 & §54.16
    ("§54.1 row 2",
     "Workspace and probe-crate approval under `~/projects/franken_chemistry`, with or without §46.1's bootstrap build exception (R7 review) | OPEN-OWN-01; C059 | Written approval and any exception's scope, limits and expiry, recorded as an ADR"),
    ("§54.16 item 2 edge",
     "BD-607 → BD-675 is `science`: the intent restore extension runs BD-675's restore command (R7 review)."),
    ("§54.16 Owner's macOS host",
     "BD-009, the in-process, bounded-by-construction stages of every local journey, the scaled BD-183 and BD-606 fixtures, and BD-606/BD-607's in-process G-SUB-09 production legs (§42.6; R7 review)."),
    ("§54.16 Default inputs",
     "The build path is a scheduled input too (§46.1; R7 review): to evaluate downstream phase\n"
     "  feasibility, the base and stress schedules assume OPEN-OWN-01 approved with BD-003's build arm qualified or its\n"
     "  cooperative exception in force; with neither (including OPEN-OWN-01 at its \"nothing builds\" default), the schedule\n"
     "  holds every build-dependent bead and reports M0's exit as blocked on the build path, never as a date."),
    # §56.1
    ("§56.1 edge count",
     "finds 258 beads (week 1: 17; M0: 72; M1: 95; M2 outline: 74) and 674 dependency edges. The\n"
     "R6X review added one bead, BD-675, and two edges, BD-675 → BD-084 and BD-109 → BD-675 (R6X review, E20); R7 added\n"
     "BD-607 → BD-675 (R7 review)."),
    ("§56.1 BD-675 first dependent",
     "- BD-675 directly below its dependency BD-084 and above its first dependent, BD-607 (and BD-109), with intervening rows\n"
     "  (R6X review, E20; R7 review)."),
    ("§56.1 R7 checker controls",
     "The R7 checks assert\n"
     "  the computed sources, sink and per-section/edge totals against the §56.1 FACT sentences and assert BD-003's and\n"
     "  BD-016's build-path disposition clauses, with negative controls that empty a bead's Depends-on cell, drop an edge, or\n"
     "  delete either disposition clause (R7 review)."),
    # §56.2–§56.5 beads
    ("BD-002",
     "ADR records the written approval (and whether §46.1's bootstrap build exception is granted, with its scope, limits and expiry; R7 review);"),
    ("BD-003 bare repo transition",
     "Protected bare integration repository for `main` at an operator-recorded path outside every development checkout and outside DSR's checked Git root, recorded in `docs/delivery/CI.md` and created from this repository's `main` by `git clone --bare`;"),
    ("BD-003 CI mirror",
     "(CI host and remote: OPEN-SUB-12, default the owner's host with the GitHub `origin` as a push-only mirror)"),
    ("BD-003 R7 controls",
     "and the R7 source-set, stated-total and build-path-disposition controls: a bead whose Depends-on cell is emptied, a dropped edge, and a deleted BD-003 or BD-016 build-path disposition clause each fail (R7 review);"),
    ("BD-003 build-path disposition",
     "Qualify the §46.1 minimal rch build boundary before substantial builds (G-SUB-100), trying rch's cgroup v2 envelope first; record the build-path disposition (qualified, OPEN-OWN-01's cooperative exception, or `Unavailable`) for BD-016. Without a qualified boundary or the exception, only metadata and bounded-by-construction workloads run (§46.1; R7 review) |"),
    ("BD-004 bundle capture",
     "First, before any pin is chosen, write an authorized `git bundle` of every FrankenSim revision the plan cites as FACT that the declared origin's refs lack (at R7, `fc82b4ab2e`, `819d36bd96`, `3e579e7e03`, `93cb0d8678`, `6383b27a`, `40fe38f418`, `b21249bd88`, `f3656d0ebd`, `d2a44387` and `08e9195c` were reachable only from the owner's local clone), with its digest in the §41.7 source record (R7 review) |"),
    ("BD-016 build-path disposition",
     "and BD-003's build-path disposition (§46.1; R7 review); closes on those week-1 dispositions. Under a build path `Unavailable` the record states that every M0 build bead is blocked, never failed."),
    ("BD-029",
     "Versioned RuntimeProfile and effective-config/refusal tests (§42.2), including the ambient-default and inline-fallback refusals; the §42.6 production arms run in BD-606 and BD-607 (R7 review) |"),
    ("BD-183",
     "Delegate G-SUB-09 production arms to BD-606 and BD-607 (§42.6; R7 review), with availability and lab reports retained |"),
    ("BD-606 production legs",
     "Run the G-SUB-09 parked-child regression and the saturation arm's pool, queue, byte, ambient-default and inline-fallback legs on the selected pin and profile on each host class that runs the production runtime, `macos-dev` included (§42.6; R7 review);"),
    ("BD-606 No-runner form",
     "Record the unrun `linux-cgroup2` battery, full-size G-SUB-08 arms and live e2e as `Unavailable` (the G-SUB-09 production legs run on `macos-dev`, §42.6; R7 review)"),
    ("BD-675",
     "Exact query/digest/accounting reconstruction of the receipt-log projection with no SQL engine (the fsqlite index arm is BD-150's)"),
    ("BD-675 fence",
     "BD-607 extends the arm to live run intents (PD-485) and BD-608 to consumed capability nonces (PD-486); restore activation stays fenced in BD-109 until all three pass (recorded at BD-142; R7 review)."),
    ("BD-607 dep edge",
     "| BD-607 | Run intents, terminal states and the shielded finalizer (§42.8; ADR-105; R3X review, AR07) | WP-20 | BD-084, BD-095, BD-675 |"),
    ("BD-607 G-SUB-09 legs",
     "G-SUB-09 production legs (§42.6; R6X review, E13; R7 review): on every host class that runs the production runtime (`macos-dev` included)"),
    ("BD-607 restore extension",
     "Restore extension (§29.7; G-SUB-104 restoration arm; R7 review): checkpoint with an active intent, restore through BD-675's `fchem store restore --verify` and reconcile it exactly once with no free retry; planted PD-485:"),
    ("BD-109 fence",
     "Consume BD-675's recovery disposition as a policy record; activating a restored store stays fenced until BD-675's base arm and its BD-607 and BD-608 restore extensions all pass (§29.7; R7 review)."),
    ("BD-608 restore extension",
     "Restore extension (§29.7; G-SUB-104 restoration arm; R7 review): a capability nonce consumed before a BD-675 checkpoint stays consumed after restore, and a revocation journalled after it is imported from the verified continuation; planted PD-486: a restored store that accepts the replayed capability fails (§47.7 rule 2); passing this extension together with BD-675 and BD-607 satisfies BD-109's restore-activation fence lift (recorded at BD-142)."),
    ("BD-147 G-DUR-510 (e)",
     "union-bound-everywhere mutant PD-480 failing; under `absorbing = true` marginals `(0.1, 0.1)` return exact point `0.10`"),
    # App. K
    ("App. K INV-DUR-510",
     "| INV-DUR-510 | Crossing-by-time forecasts declare path functional, path law/bounds, cadence and absorbing flag; marginals alone yield §9.7's scoped bound (exact point only for checkpoint-horizon `TerminalFailure` and coherent absorbing cases; incoherent absorbing declarations refuse) | §9.8 (also §9.7) |"),
    ("App. K OPEN-OWN-01",
     "| OPEN-OWN-01 | Approve the FrankenChemistry Cargo workspace and probe crate under ~/projects/franken_chemistry, with or without the §46.1 bootstrap build exception (C059) | §53.2 (also §46.1) |"),
    ("App. K PD-480",
     "| PD-480 | applying the marginal-only Fréchet union bound to every crossing functional and between-checkpoint rule (`[0.10, 0.15]` for a reversible `TerminalFailure` whose true value is `0.05`, or discrete bounds applied to continuous-time excursions) | §9.7 (G-DUR-510 (e); BD-147) |"),
    ("App. K PD-485",
     "| PD-485 | a restored store that re-dispatches a committed run intent or drops an active run intent instead of reconciling it once with no free retry | §29.7 (G-SUB-104 restoration arm; BD-607) |"),
    ("App. K PD-486",
     "| PD-486 | a restored store that accepts a replayed capability nonce consumed before the checkpoint or drops a post-checkpoint revocation from the verified continuation | §29.7 (G-SUB-104 restoration arm; §47.7 rule 2; BD-608) |"),
    ("App. K PD-495",
     "| PD-495 | an absorbing `CrossingForecast` accepting decreasing checkpoint marginals or a joint path law with recovery after failure | §9.7 (G-DUR-510 (e); BD-147; `FCHEM-DUR-PATH-LAW-UNDECLARED`) |"),
    ("App. K FCHEM-DUR-PATH-LAW-UNDECLARED",
     "| FCHEM-DUR-PATH-LAW-UNDECLARED | Point crossing-by-time probability requested from checkpoint marginals alone without a registered joint path law or qualified direct event model (outside §9.7's exact checkpoint-horizon `p_K` cases), or a declared path law or marginal sequence incoherent with `absorbing: true` | §9.7 (also §7.6, §9.8, §29.6) |"),
]

PLAN_OLD = [
    ("§0.4 item 9 old", "Substantial builds and tests through rch require the early build-runner qualification (§46.1)."),
    ("§0.4 item 16 old", "without any owner answer (§53)."),
    ("§9.7 old opening", "Marginal predictive\ndistributions at individual checkpoints do not determine the probability of crossing a threshold by horizon t_h."),
    ("§9.7 old union bound", "emits set-valued Fréchet crossing bounds\n`[max_k p_k, min(1, Σ_k p_k)]` rather than silently imposing temporal independence"),
    ("§9.8 INV-DUR-510 old", "checkpoint marginals alone never yield a point crossing probability"),
    ("§9.8 G-DUR-510 (a) old", "(a) three two-checkpoint worlds with identical marginals (0.1, 0.1) yield distinct crossing probabilities"),
    ("§9.8 G-DUR-510 end old", "never passes solely on per-checkpoint marginal coverage | M2 (BD-147) |"),
    ("§10.2 old", "else set-valued Fréchet bounds (§9.7)"),
    ("§29.6 DUR old", "without a registered joint path law or qualified direct event model; §9.7, INV-DUR-510; R6X review, ED-12)"),
    ("§29.7 old SQLite", "M1 tests the projection against a disposable SQLite index"),
    ("§29.7 old restore", "an active intent and a withdrawn admission. Journal another charge and revocation after the checkpoint."),
    ("§42.2 old", "Application entry and worker adapters reject ambient defaults.\n\n```"),
    ("§42.6 old", "On a qualified host, retain the compile/test receipt for the\nselected Asupersync source and §42.2 RuntimeProfile."),
    ("§46.1 old G-SUB-09", "and the G-SUB-09 production runtime arms; G-SUB-08's full-size process arms"),
    ("§46.1 old exception", "an explicit written owner exception if granted"),
    ("§47.6 old Why", "The default is no remote, and a merge is a fast-forward of local `main`."),
    ("§47.6 old item 5", "the local-only configuration never assumes one\n   (OPEN-SUB-12)."),
    ("§50.1 G-SUB-09† old phase", "production before live admission and after relevant changes (BD-606)"),
    ("§50.1 G-SUB-09† old fallback", "record unrun production arms `Unavailable`"),
    ("§50.1 G-SUB-104† old phase", "restore qualification on that path (BD-675)"),
    ("§50.1 G-SUB-104† old crit", "Restore arm: §29.7 checkpoint verification and index rebuild"),
    ("§50.2 G-DUR-510† old", "Planted path-law fixtures (PD-434) | `FCHEM-DUR-PATH-LAW-UNDECLARED`; Fréchet bounds only (§9.7) |"),
    ("§53.1 OPEN-SUB-12† old", "No remote; each run's receipt and log hash in the merge log"),
    ("§53.2 OPEN-OWN-01 old q", "Approve the FrankenChemistry Cargo workspace and probe crate under `~/projects/franken_chemistry` (C059; C152 item 1)"),
    ("§53.2 OPEN-OWN-01 old ans", "the Apple-silicon timing receipt). No →"),
    ("§54.1 row 2 old", "Workspace and probe-crate approval under `~/projects/franken_chemistry` | OPEN-OWN-01; C059 | Written approval, recorded as an ADR"),
    ("§54.16 macOS old", "BD-009 and the in-process, bounded-by-construction stages of every local journey and the scaled BD-183 and BD-606 fixtures."),
    ("§56.1 old edges", "and 673 dependency edges."),
    ("§56.1 old first dep", "above its first dependent, BD-109, with intervening rows"),
    ("BD-002 old", 'ADR records the written approval; or the default "nothing builds"'),
    ("BD-003 old bare", "Protected bare integration repository for `main` with detached development checkout in `~/projects/franken_chemistry` (§47.6);"),
    ("BD-003 old CI", "default the owner's host with no remote)"),
    ("BD-003 old controls", "record-clause controls (R5 review); a virtual root"),
    ("BD-003 old closing", "absent runner records `Unavailable` and allows only admitted bootstrap workloads |"),
    ("BD-004 old closing", "G-SUB-01 exact-source restoration and refusal controls (§41.7) |"),
    ("BD-016 old", "with value, artefact, commit and date; closes on those week-1 dispositions."),
    ("BD-029 old", "Versioned RuntimeProfile and effective-config/refusal tests (§42.2); production arm in §42.6 |"),
    ("BD-183 old", "Delegate G-SUB-09 production arms to BD-606, with availability and lab reports retained |"),
    ("BD-606 old arms", "Run both G-SUB-09 production arms on the selected pin and profile;"),
    ("BD-606 old no-runner", "full-size G-SUB-08 arms, G-SUB-09 production arms and live e2e as `Unavailable`"),
    ("BD-675 old", "Exact query/digest/accounting/index reconstruction"),
    ("BD-607 old deps", "| WP-20 | BD-084, BD-095 |"),
    ("BD-109 old", "Consume BD-675's recovery disposition as a policy record; its PASS is required only to activate a restored store."),
    ("BD-147 old", "and path-functional predictions are validated directly rather than from checkpoint marginals alone; CG3-06 fails PD-30;"),
    ("App. K INV-DUR-510 old", "marginals alone yield no point probability | §9.8 (also §9.7) |"),
    ("App. K OPEN-OWN-01 old", "probe crate under ~/projects/franken_chemistry (C059) | §53.2 |"),
    ("App. K FCHEM-DUR-PATH-LAW-UNDECLARED old", "without a registered joint path law or qualified direct event model | §9.7 (also §7.6, §9.8, §29.6) |"),
]

TOOL_NEW = [
    ("tool m_src", "m_src = re.search(r'There are (\\w+) sources, (BD-\\d+) \\([^)]*\\) and (BD-\\d+) \\([^)]*\\), and one sink, (BD-\\d+)', facts)"),
    ("tool m_tot", "m_tot = re.search(r'finds (\\d+) beads \\(week 1: (\\d+); M0: (\\d+); M1: (\\d+); M2 outline: (\\d+)\\) and (\\d+) dependency edges', facts)"),
    ("tool sources fail", "fail(f'sources/sinks differ from §56.1: computed {sources} / {sinks}')"),
    ("tool totals fail", "fail(f'bead/edge totals differ from §56.1: computed {len(ids)} {dict(per)} {nedges}')"),
    ("tool build_path_issues", "def build_path_issues(cells):"),
    ("tool bp fail", "fail(f'build-path disposition clause missing in: {bp_missing}')"),
    ("tool R7 controls", "print('\\nR7 negative controls:')"),
]

TOOL_OLD = [
    ("tool old per section", "print('per section', dict(Counter(sec[b] for b in ids)))"),
]

errors = []
for label, needle in PLAN_NEW:
    c = plan_txt.count(needle)
    if c != 1:
        errors.append(f"PLAN_NEW {label}: expected 1, got {c}")
for label, needle in PLAN_OLD:
    c = plan_txt.count(needle)
    if c != 0:
        errors.append(f"PLAN_OLD {label}: expected 0, got {c}")
for label, needle in TOOL_NEW:
    c = tool_txt.count(needle)
    if c != 1:
        errors.append(f"TOOL_NEW {label}: expected 1, got {c}")
for label, needle in TOOL_OLD:
    c = tool_txt.count(needle)
    if c != 0:
        errors.append(f"TOOL_OLD {label}: expected 0, got {c}")

print(f"PLAN_NEW: {len(PLAN_NEW)} checked | PLAN_OLD: {len(PLAN_OLD)} checked")
print(f"TOOL_NEW: {len(TOOL_NEW)} checked | TOOL_OLD: {len(TOOL_OLD)} checked")
print(f"errors: {len(errors)}")
for e in errors:
    print("  ERROR:", e)
if errors:
    sys.exit(1)
print("REVERIFY F-GEM: ALL OK")
