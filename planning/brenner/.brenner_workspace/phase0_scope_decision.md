# Phase 0 Scope Decision — RS-20261127-how-should-frankenchemistry-be

**Created at:** 2026-11-27T18:56:48Z
**Workspace:** /Users/jemanuel/projects/franken_chemistry/planning/brenner
**Question or target:** How should FrankenChemistry be architected on frankensim
**Mode:** fresh-question
**Roster:** squad
**Model mix:** cc:3,cod:1,agy:1
**Robot mode:** on
**Coordination:** ntm-inbox
**Resume from:** (fresh start)

## Roster

(Filled in during Phase 2 by dispatch_onboarding step. Updated here as roster_changes occur.)

## Skill inventory

See `phase0_skill_inventory.json` for installed/missing helper skills + active fallbacks.

## Phase plan

Standard 10-phase loop per references/PHASES.md, adjusted for mode:
- All 10 phases

## Roster changes log

(Append entries here when panes are killed, restarted, or re-roled mid-session.)

## Fallbacks active

(Auto-populated from phase0_skill_inventory.json fallbacks_active.)

## Roster (actual, 2026-11-27T19:00Z)

tmux session `franken_chemistry--brenner` (ntm spawn franken_chemistry --label brenner --cc=3 --cod=1 --agy=1):
pane 1 cc_1 (SilverTiger) B1 substrate/consumption; pane 2 cc_2 (MistyLake) B2 scale ladder; pane 3 cc_3 (TanRidge)
B3 gym; pane 4 cod_1 (MaroonMouse) B4 representation/durability; pane 5 agy_1 (CreamFalcon) B5 wedge/data/premortem.
Operator: lead Claude Code session (not a pane).

## Fallbacks active

- Coordination: Agent Mail `am health` timed out twice at 18:51Z (retried once per ~/projects/AGENTS.md; service not
  touched). Coordination = ntm-inbox + bead assignees. ntm spawn later reported registering identities with Agent
  Mail; panes were nonetheless told ntm-inbox mode to avoid a half-working mail path.
- Pipeline: `brennerbot-squad-no-mail.yaml` elides steps after Phase 3 and `brennerbot-squad.yaml` hard-depends on
  mail-mediated acks, so phases are driven by manual dispatch of marching orders (skill's documented fallback "Or:
  dispatch marching orders manually"). No pipeline run id exists; causality is reconstructed from pane captures and
  this log. Phases 3+4 are merged per pass (propose → refuter-first test → self-attack) as in franken_mining's B1–B7.
- Phase 1 falsifier "already answered": checked, did not fire (MOR_CASE E046).
