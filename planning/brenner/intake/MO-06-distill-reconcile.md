# Marching order: Phase 6 distillation, reconciliation and disagreement register

Session `RS-20261127-how-should-frankenchemistry-be`. Workspace
`/Users/jemanuel/projects/franken_chemistry/planning/brenner`. Coordination: ntm-inbox. All sibling repos and
FrankenSim are read-only. Never delete files.

The session's artifacts are in `analyses/`:

| Artifacts | Content |
|---|---|
| B1–B5 | passes |
| X1–X5 | cross-exams |
| ADJ_cc2_X1_X4_X5, ADJ_cc3_X2, ADJ_cod1_X3 | adjudications |
| B6 | verification gauntlet |
| B7 | prior art |

The independent MOR analysis report is at
`/Users/jemanuel/projects/franken_chemistry/MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`. It is audited
claims C001–C152, so cite C### where you rely on it. The idea-wizard output is at
`/Users/jemanuel/projects/franken_chemistry/planning/idea_wizard/IDEA_WIZARD_30_5_15.md`.

Read verdict tables, recommended designs, disposition tables and DR registers. Do not try to read every file in
full. Files total about 900 KB; read in parts.

| Pane | Task | Output |
|---|---|---|
| cc_1 | Family distillation for **Claude** (cc) | `distillations/by_cc.md` |
| cod_1 | Family distillation for **Codex** (cod) | `distillations/by_cod.md` |
| agy_1 | Family distillation for **Gemini** (agy) | `distillations/by_agy.md` |
| cc_2 | **Reconciliation R1**: one crate map, one ID scheme, one key schema, one glossary | `analyses/R1_unified_crate_map_and_schema.md` |
| cc_3 | **Meta-synthesis.** Wait until all three `distillations/by_*.md` files exist (poll every 5 minutes with `ls`), then write the disagreement register and meta-synthesis | `distillations/disagreement_register.md` and `distillations/meta_synthesis.md` |

## Family distillation (cc_1, cod_1, agy_1)

Write your model family's own considered position. You are not summarizing for consensus. For each pivotal question
PQ-1 to PQ-5, plus B6 (verification) and B7 (prior art), give:

- the verdict your family holds after cross-exam and adjudication;
- the recommended design, in a few precise bullets with names;
- the strongest evidence;
- where your family disagrees with a verdict in the files, or with the MOR report, and why;
- the open questions with fail-closed defaults.

End with **§4 "Where I expect the other families to disagree"**, naming the decisive premise for each item, and
**§5 "Top 10 plan requirements"**: the things the final plan must contain or it will fail. Target 15–35 KB.
Print `PASS D-<family> DONE distillations/<file>`.

## Reconciliation R1 (cc_2)

The passes use inconsistent crate names, IDs and key schemas; IW notes X1 I-6 and I-2. Produce the single
canonical version the plan will use.

1. **Crate map.** For every crate give:
   - name (`fchem-*` prefix for crates owned here; upstream FrankenSim crates keep `fs-*`);
   - layer;
   - responsibility;
   - owner repo (here or an upstream ask);
   - dependencies;
   - which FrankenSim crates it consumes and how (git-rev pin, Tier A/B per the MOR report C005, C016, C057);
   - the scale rung or gym component it serves;
   - a LOC budget range.
   Honour the fs-material enumeration ratchet. Honour E006's ownership rule (fs-thermochem owns kinetics algebra),
   which MOR audit C089/C076 flags.
2. **Mapping table.** Map every crate or module name used in B1–B7, X and ADJ to its canonical name.
3. **ID scheme.** The plan's stable ID prefixes: GOAL, NONGOAL, BET, INV, NL, G (gates), KILL, ADR, OPEN, FD, M0–M6,
   BD, RISK, plus any chemistry-specific ones. Also give where each pass's local IDs map.
4. **Key schema.** Property keys, including method-keyed Tg as in MOR C122; specimen-state-qualified keys; claim
   classes and evidence rungs; Material, Formulation, Specimen, Protocol and Observation identities; pack families;
   the upstream asks for matdb (for example UA-1, typed observation method).
5. **Glossary.** About 60 terms.
6. **Contradictions R1 could not reconcile.** List them for the operator.

Target 30–50 KB. Print `PASS R1 DONE analyses/R1_unified_crate_map_and_schema.md`.

## Meta-synthesis (cc_3)

`distillations/disagreement_register.md` follows franken_mining's `planning/brenner/B7_disagreement_register.md`
format. Read that file for the format. It must contain at least 3 entries (one per family pair), plus every genuine
disagreement you find. Each row gives:

- DR id;
- topic;
- each family's position, citing sections;
- the decisive premise;
- status (RESOLVED only when a check you ran, or a cited adjudication, decides it; otherwise OPEN, with the cheapest
  test);
- plan effect.

Do not invent disagreements, and do not hide real ones.

`distillations/meta_synthesis.md`, 20–40 KB, gives:

- the session's answer to Q-001;
- the verdict per PQ;
- the recommended architecture in one screen;
- the build order;
- the bets, each with its falsifier;
- the owner decisions required;
- residual risks.

Then run
`/Users/jemanuel/.claude/skills/brennerbot-with-ntm/scripts/disagreement-register-lint.sh --workspace=/Users/jemanuel/projects/franken_chemistry/planning/brenner`
and fix any finding. Print `PASS META DONE distillations/meta_synthesis.md`.
