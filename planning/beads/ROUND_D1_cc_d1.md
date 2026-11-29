# Round D1, agent cc_d1: decomposition (pilot)

Brief: `planning/beads/DECOMPOSE_BRIEF.md`, with the plan-fidelity rules of `planning/beads/BEADS_BRIEF.md`.
Model: Claude Opus 5.5 (Claude Code). Started 2026-11-29 13:00 EST. Worked directly, no subagents.

## Partition

`planning/beads/partitions/D1_cc_d1.txt` (3 plan beads), worked in table order:

| BD | br id | Kind | Phase | WP | Plan deps |
|---|---|---|---|---|---|
| BD-035 | fc-bd-035-vuc | row | M0 | WP-01 | BD-033 |
| BD-036 | fc-bd-036-om8 | code | M0 | WP-01 | BD-035, BD-034 |
| BD-039 | fc-bd-039-mxu | data | M0 | WP-02 | BD-038 |

Baseline before any write: verify OK (258 beads, 685 edges, 345 issues); lint 258 pass, 0 problems; hierarchy
1 of 258 decomposed (cc_d2's BD-002), 0 children.

## Beads, appended as each is finished

BD-035: 3 children (BD-035.01–.03: fc-bd-035-vuc.1, .2, .3); coverage complete (rule 2 (a)–(e) and the first-receipt clause, acceptance items 1–7); verify OK, lint 0 problems (3 of 258 decomposed, 11 children in all)
BD-036: 17 children (BD-036.01–.17: fc-bd-036-om8.1 … .17); coverage complete (every Done-when clause, acceptance items 1–18, every gate arm and planted defect); verify OK, lint 0 problems (5 of 258 decomposed, 46 children in all)
BD-035, BD-036 (amended after the lead's contain notes): child bodies updated in place (BD-035.01, .02; BD-036.01, .03, .04, .05, .07, .14, .16, .17) so every ID, backticked name and number with a unit or comparator of the sections a container loses appears in a child; the LOC budget rule is now quoted verbatim in BD-035.01 and BD-036.17; drop-nothing replica 0 missing for both; titles, acceptance and edges unchanged
BD-039: 6 children (BD-039.01–.06: fc-bd-039-mxu.1 … .6); coverage complete (every Done-when clause, acceptance items 1–8, the gate-arm table, the failure-mode rows); drop-nothing replica 0 missing; verify OK, lint 0 problems (7 of 258 decomposed, 66 children in all)
BD-036 (amended after the lead's --check note): BD-036.07's step 7 now names the parent's G-SUB-10 cite and why the child cites G-SUB-11; contain --check passes for BD-035, BD-036 and BD-039
BD-035, BD-036, BD-039 (amended after the lead's edge correction): removed the 26 parent-to-child blocks edges (br dep remove <parent> <child>, each confirmed); verify now reports for this partition only the three 'must be an epic' type items, which the lead's nest mode sets; BD-039's Decomposition paragraph corrected (children inherit BD-038 through containment); mk.py no longer adds the edge

## How the children were made

Each child was written as a spec file (front matter, body, acceptance) and checked before creation by a scratch
checker. It checks numbering, title prefix, `kind:`, the starred headings in template order, lines of at most 118
characters outside tables, acceptance of at least two `- [ ]` items, the edge rules (earlier siblings, plan ancestors,
children of ancestors), reachability of each parent dependency or an `Independent of:` line, and a last close-out
child that depends on every sibling. Children were created with `br create --parent ... --lock-timeout 60000` and,
as the brief then required, `br dep add <parent> <child>` (all 26 such edges were later removed, after the lead's
edge correction); the parent's `## Decomposition` was inserted above
`## Done when (plan text, verbatim)`, and the rest of the body was asserted byte-identical before
`br update --description-file`. A read-only replica of `import_beads.py contain`'s drop-nothing check, which imports
that module's own `split_sections`, `tokens` and `KEEP`, ran on all three parents after the lead's notes. No `--force`
was passed; `contain` was not run; nothing was closed or deleted; the plan was not edited.

Labels: exactly one `kind:`, the parent's `phase:`, `wp:` and `group:`, and one `crate:` label for each crate a child
edits. Priority: the parent's (1). Kinds used: `row`, `doc`, `code`, `test`, `gate`, `data` and, for close-outs,
`record`.

## Proposals

Each changes bead text, not a plan-table row, except where P-4 says otherwise. None was applied.

- **P-1 (BD-035, BD-036 bodies: wrong gate cite).** Both bodies cite G-SUB-10 for the `tests/oracles/` rule. G-SUB-10
  is the supply-chain gate (§47.2); the rule is G-SUB-11, CLEANROOM (§50.1: "Zero runtime or build-script FFI or
  process links to external chemistry or ML tools outside `tests/oracles/` (INV-VV-03; beads R1)"). Current text, in
  BD-035 and in BD-036 (Epistemic and safety rules): "under `tests/oracles/` (G-SUB-10); RDKit is never linked
  (CGO-02)". Proposed: "(G-SUB-11)". The plan's BD-035/BD-036 rows do not carry the cite. The children already cite
  G-SUB-11 (BD-035.02, BD-036.07).
- **P-2 (BD-035 acceptance item (e): wrong planted defect).** Current: "(e) CONTRACT.md lists first owned gates with
  planted defects: CG3-01, CG3-02 (PD-27), G-RUNG-01 round trip, CGX-04 (PD-47), CG3-11 (PD-33), G-ID-07 (M3), CG5-01,
  CGO-01". PD-33 (dropped end groups) is `fchem-polymer`'s CG3-11 arm. `fchem-molgraph`'s is PD-541 ("aromatic vs
  Kekulé SMILES path giving distinct `MoleculeId`", §48.6), which BD-035's own gate table lists. Proposed: "CG3-11
  (PD-541; PD-33 is `fchem-polymer`'s)". Acceptance lists are not mine to edit; BD-035.02 lists PD-541 for molgraph
  and PD-33 as polymer's, and `contain` archives the stale item.
- **P-3 (BD-035 body: CG3-01 row omits PD-540).** Current planted cell: "PD-09 / PD-11 (formulation's); PD-27 also
  makes the hash order-dependent". §48.6's CG3-01 row lists "PD-09 / PD-11; PD-540 (order-dependent `ElementalMatrix`
  or `SpeciesId` under formula-term permutation; beads R1)". Proposed: add "PD-540 (formula's, BD-034)". BD-035.02's
  table already includes it.
- **P-4 (BD-039 body and §32.4: no namespace for raw third-party downloads).** Current BD-039 text: "default: outside
  git under `cache/upstream/` (gitignored, §32.4), never committed until BD-052/BD-054 clear its tier". §32.4's row is
  "`cache/upstream/<rev>/` | FrankenSim packs compiled by the pinned xtask, by `UpstreamPackRef` |
  `fchem-pack import-upstream` | Derived; reproducible; not committed". No §32.4 namespace holds raw T-OPEN downloads
  waiting for a tier ruling, and BD-003's `.gitignore` covers only `target/` and `.deps/`. Default used (BD-039.01):
  the path comes from an environment variable, by default `cache/upstream/polymetrix-15210035/`. `git check-ignore`
  must report it ignored, or nothing is committed and BD-003's ignore rule is reported. Proposed: a §32.4 row for raw
  upstream downloads (for example `cache/raw/<source>/`, outside git, writer: an operator, never committed), owned by
  BD-052, with BD-003's `.gitignore` covering it.
- **P-5 (BD-039 body: LOC counting).** Current: "Code lives in the existing crates' test targets and counts against
  their LOC slices (§44.2 rows 3, 5)". §44.2: "LOC is R1's TARGET range of non-test Rust in thousands". Test-target
  code does not count by that definition. Proposed: "... in the existing crates' test targets, which do not count
  against their non-test LOC slices (§44.2 rows 3, 5)". Default used (BD-039.06): record both figures.
- **P-6 (BD-035 evidence: `check-substrate` outside the ancestry).** BD-035's evidence names "BD-019
  (`check-substrate`)", but BD-019 (WP-27) is not in BD-035's (WP-01) ancestry. A direct edge would cross work
  packages and trip §55.1's draws-on check. Proposed: drop `check-substrate` from BD-035's evidence list (BD-019's own
  planted fixtures cover it), or route the ordering through an existing upstream bead. Default in force: Q-1.

## Questions for the lead

Each states the fail-closed default the children use now.

- **Q-1 BD-035 needs `check-substrate` (BD-019), which is not an ancestor.** Default: BD-035.03 requires a green
  `check-substrate` log; while BD-019 is open, BD-035.03 and BD-035 stay open and this is reported. No other check
  substitutes (see P-6).
- **Q-2 Evidence infrastructure outside the ancestry.** The `gate_evidence` registry (BD-059) is named by BD-036's and
  BD-039's evidence lists, and `xtask bench` (`fchem-vv`; the ledger's `bench` namespace is M1) by BD-036's benchmark.
  Neither is an ancestor. Default:
  - Gate evidence (BD-036.17, BD-039.05): write each gate's arm outcomes, or row 4's record, in the form BD-063 or
    BD-075 binds (gate or row id, arm, test name, revision, outcome, log digest; value, artefact, commit, date) under
    `docs/delivery/`. A gate is cited only once its record exists there (§56.0 rule 1).
  - Benchmark (BD-036.15): use `xtask bench` if it exists at the closing revision. Otherwise use a std-only bench
    target writing the same fields as JSON lines, and record which harness ran.
- **Q-3 Checks owned by non-ancestors.** BD-020's `check-stack-lock` (FD-20's direct confinement of `fnx-algorithms`)
  and BD-026's `check-licenses` and clean-room lint (G-SUB-10, G-SUB-11) watch these crates but come after them.
  Default: the children run them where present at the closing revision and do not wait for them. BD-036.03 confirms
  the FD-20 pin, the feature ceiling and the single asupersync package id itself, with `cargo metadata --locked`.
- **Q-4 No `FCHEM-*` code for API-level malformed input.** Examples: a bond to a missing atom in the builder
  (BD-036.01), a short id string (BD-036.14). Default: a crate-local Rust error, no new code. Refusal codes come only
  from §29.6.
- **Q-5 The aromaticity model.** Neither the plan nor an OPEN item fixes it. Default (BD-036.04): one declared model
  at M0, with a stable id and version hashed into every `MoleculeId`, documented in `CONTRACT.md`, and its choice
  reported to the lead. An aromatic input with no valid assignment refuses with `FCHEM-IO-SMILES-VALENCE`, and no code
  is minted.
- **Q-6 Activation of shared M0 gates.** D-013: a gate goes live in the PR that creates its first owner crate. That
  crate is `fchem-formula` for CG3-01, and `fchem-molgraph` for CG3-02 and CGX-04. Default: molgraph's arms go live in
  the PR that lands them, and BD-063 records each gate at HEAD with every arm the phase evaluator requires.
- **Q-7 What the BD-039 run comparison excludes.** BD-039 excludes `ts`, `run` and `elapsed_ms`, but §56.0's example
  line shows `budget` as measured values (`"wall_s":0.004,"rss_mib":12`), so two honest runs cannot match on them.
  Default (BD-039.03, .05): also exclude `budget.wall_s` and `budget.rss_mib`, keeping `budget.cores`.
- **Q-8 The PubChem subset.** The plan names neither its fields nor its compounds. Default (BD-039.04):
  - Fields: CID and the PubChem-computed SMILES only. Every depositor or other field is excluded until BD-052 checks
    it.
  - Compounds: about 20, covering the reader's features, none from PolyMetriX.
  - Acquisition: retrieved once by an operator, never by code.
  - Tier: recorded in a committed sidecar for BD-052's `licence-map.toml`.
- **Q-9 The md5 pin check.** No md5 crate is admitted and §44.5's external tools include no md5 tool; no `FCHEM-*`
  code covers a source-file pin mismatch. Default (BD-039.01): a std-only md5 in `fchem-polymer`'s test support,
  checked against RFC 1321's vectors. A mismatch stops the run before any record is read, with `outcome` `Refused` and
  `refusal` null.
- **Q-10 Checkouts without the pinned file.** Default (BD-039.01): the real-file check logs "pinned file not
  configured" as `Refused` and the test passes, so CI stays green without the data. Such a line is never evidence:
  BD-039.05 and BD-039.06 accept only an `Evaluated` pin line.
- **Q-11 Smaller [U] defaults recorded in the children:**
  - the allowed-valence table, as data with its source named, refusing an element without a row (BD-036.02);
  - the canonical labelling algorithm: any complete one, held to CG3-01/-02 with no tie broken by input order
    (BD-036.05);
  - test randomness: an in-house, seeded, std-only, counter-based generator, because fs-rand (FD-18) is admitted only
    at M1 (BD-036.09);
  - illustrative e2e ingredients (1,4-butanediol, glycerol, hexamethylene diisocyanate), swappable for J-B-01's cards
    (BD-036.16);
  - the `bead` field is the plan bead's id (`BD-036`, `BD-039`), not the child's;
  - `policy` on claim-free lines is [U];
  - a missed ≤ 1 ms p50 TARGET keeps BD-036 open and is reported (BD-036.15; §46.4 calls it a TARGET calibrated at
    M1).

## Checks at the end (2026-11-29)

Rerun after the lead's edge correction, with the 26 parent-to-child edges removed:

```
$ python3 -I docs/delivery/import_beads.py contain COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md BD-NNN --check
BD-035: passes the drop-nothing check (3 children)
BD-036: passes the drop-nothing check (17 children)
BD-039: passes the drop-nothing check (6 children)
$ python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
(this partition's lines only; 20 "must not depend on its own child" lines remain, none of them this partition's)
 - BD-035 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-036 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-039 has children, so it must be an epic, is feature (import_beads.py nest)
issues by kind: child 69, fw 46, plan 258, wp 41
plan: 258 beads, 689 edges; br: 414 issues, 689 blocks edges between BD issues
VERIFY FAILED
$ python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 8 of 258 plan beads decomposed; 69 children; 0 with problems
$ br dep cycles --json
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

VERIFY FAILED here only on the epic types, which the lead's `nest` mode sets (the correction reserves it to the lead).
Before the correction, verify was OK on this partition with the parent-to-child edges in place.

The plan's edge count rose from 685 to 689 during the round, from cc_i2's concurrent R2 integration; none of the four
edges touches BD-035, BD-036 or BD-039. Of the 69 children, 26 are this partition's (3 + 17 + 6); the rest are
cc_d2's.

## Notes for the lead (on DECOMPOSE_BRIEF.md)

1. **List exactly what `contain` checks, in the brief.** It now covers IDs, backticked names, numbers with a unit
   or comparator, and the parent's acceptance items after item 1, and the Decomposition table no longer counts; each
   rule arrived mid-round. `contain --check` (read-only) made the final pass checkable; name it in the brief's
   process, step 5, as the gate before an agent's PASS line.
2. **Two tokenizer artifacts in that check.**
   - The backtick alternative pairs the closing backtick of a short span
     (`` `*` ``, `` `ts` ``) with the next opening one, so "`*` sites, valence refusals (`FCHEM-..." yields the
     pseudo-token "sites, valence refusals (" that a child must reproduce.
   - Tokens are read line by line, so a backtick span or a number and its unit wrapped across two lines in a child no
     longer matches.

   Suggested fixes: drop spans under three characters before matching, and join a paragraph's lines before
   tokenizing. My workarounds were to mirror those phrases on one line, and to make the reflow tool keep every
   backtick span on one line.
3. **Drop the reachability rule and `Independent of:` from Edges.** Under the corrected design, a parent is an epic
   linked to its children only by `--parent`, and every child inherits its parent's dependencies through containment.
   So every edge from a child to a plan ancestor, or to an ancestor's child, is implied, and only sibling edges order
   the work. "Prefer the child that produces your input, because finer edges allow more parallel work" no longer
   buys parallelism; say that sibling edges are what count.
4. **Name kinds for close-outs and benchmarks.** The kind list has none for either; I used `record` and `test`.
   Recommend naming them, because every partition will need both.
5. **Say whether children carry `crate:` labels.** The brief lists only `phase:`, `wp:` and `group:`; I added one
   `crate:` label per crate a child edits, which polishing rounds already expect.
6. **Give errors in a parent's lost sections a sanctioned place.** "Keep every other byte" leaves a wrong cite
   (P-1) and a stale acceptance item (P-2) in place. Since `contain` archives those sections anyway, allow a short
   "Corrections" paragraph in `## Decomposition`, or let D-round agents fix lost-section text that only the archive
   keeps.
7. **Cover evidence owned by beads outside the ancestry.** Evidence lists name BD-019, BD-059 and `fchem-vv`'s bench;
   a close-out can then be unsatisfiable in graph order (Q-1, Q-2). Recommend a rule: drop such evidence, add an edge,
   or use a stated substitute.
8. **Containment costs some parallelism.** BD-039.01 (the pin) and BD-039.04 (the PubChem fixture) need nothing from
   BD-038 but now wait for it. If that matters, the remedy is a plan-level split (a proposal), not a child edge. Their
   `Independent of:` lines remain and are harmless, as is BD-039.04's edge to BD-036.08, now implied.
9. **Set the line width.** No width is stated for child bodies; I held 118 (the plan's width) and reflowed whole
   paragraphs with the word sequence checked.
10. **Fill partition files before dispatch.** `D1_cc_d1.txt` was empty when I started and filled about a minute later.
11. **Say whether child acceptance lists may be rewritten.** For created children, only the plan bead's are protected.
    I rewrote no child acceptance list and pushed body changes only.
12. **Quote rules verbatim.** For budget lines, LOC rules and hard limits, quoting the parent's text in the owning
    child (as now in BD-035.01 and BD-036.17) is safer than paraphrase, and the brief could require it.

PASS BEADS D1 cc_d1 DONE
