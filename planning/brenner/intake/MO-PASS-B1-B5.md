# Marching order: Brenner passes B1–B5 (Phases 3–4: propose, test, self-attack)

Session `RS-20261127-how-should-frankenchemistry-be`. Workspace
`/Users/jemanuel/projects/franken_chemistry/planning/brenner`. Coordination mode: **ntm-inbox**. Agent Mail is
unavailable on this machine today; do not try to register or send mail, and do not restart or repair it.
Brenner operators in play: ◊ Paradox-Hunt, ✂ Exclusion-Test, ⊘ Level-Split, 𝓛 Recode, ⌂ Materialize,
† Theory-Kill, and the forced third alternative.

## Your assignment

Find your pane in the table and do only that pass.

| Pane | Pass | Pivotal question | Output file |
|---|---|---|---|
| cc_1 | B1 | **PQ-1 Substrate and consumption.** How exactly should FrankenChemistry build on asupersync, the franken suite and FrankenSim, given the dependency state in MOR_CASE E010–E012 and the sibling precedents E030–E032? Consider consuming fs-* crates as Cargo dependencies, lifting with provenance, upstreaming new domain-general crates into FrankenSim, or a per-crate mix. Decide the crate map (what lives in franken_chemistry and what lives upstream), how the fs-material enumeration ratchet is honoured (E009, E028), how matdb is extended (new pack families for species and molecules, polymers, formulations, kinetics beyond two-parameter Arrhenius, and corpus ownership), and how a single asupersync `Cx` is reached. | `analyses/B1_substrate_and_consumption.md` |
| cc_2 | B2 | **PQ-2 Scale ladder.** Which bottom-up rungs should be built, in which order and to what depth, and how do they hand off? Candidate rungs: periodic table, formula and molecular graph; descriptors and group contribution (van Krevelen-style polymer properties, Joback, Benson); classical force-field MD and MC; coarse-grained or DPD models; semi-empirical or tight-binding electronic structure; HF/DFT; ML interatomic potentials; network and gel statistics; phase-field and mesoscale models; FrankenSim continuum. For each rung state what it can *honestly* predict for the two flagship tasks, its pure-Rust feasibility and cost on the reference hardware, and the handoff contract (what crosses scales, and with what uncertainty). Give a numeric Fermi budget for at least the MD rung. | `analyses/B2_scale_ladder.md` |
| cc_3 | B3 | **PQ-3 The gym.** What is the unit of work of a virtual chemistry and materials "gym"? Candidates: a standard-test-method protocol (virtual DMA, DSC, TGA, rheometer, tack probe, humidity aging chamber, thermal-effusivity touch test, compression set) run on a virtual specimen; an RL environment step; a typed study IR; or something else. Specify the action space (what a design agent may change), the observation space, scoring against requirements versus training rewards, discovery and confirmation lanes, typed refusals, anti-exploitation (agents gaming simulator artefacts), budgets and determinism, and the agent surface (CLI and MCP). Use franken_robotics §23–§24 (E033) as precedent, without copying it blindly. | `analyses/B3_gym.md` |
| cod_1 | B4 | **PQ-4 Material representation and durability evidence.** How is a candidate material represented as a design variable: molecules; polymer repeat units with molecular-weight distribution; crosslink network topology; formulations or recipes over a mixture simplex; process routes such as cure schedules and foaming; aging state? How does a structure → property → performance chain carry uncertainty, validity domains and claim classes in FrankenSim's evidence types (E017, E022)? Then durability: what may the system honestly say about "will not turn sticky after years of heat, humidity and skin oils", and about PCM cycling and foam compression set, given MR47 (E007) and E041–E042? Design the evidence ladder for durability claims, including accelerated aging and mechanism-change detection. | `analyses/B4_representation_and_durability.md` |
| agy_1 | B5 | **PQ-5 Wedge, data and pre-mortem.** Which first end-to-end journey proves the system: the soft-touch coating, the cooling foam, or a smaller wedge? What data feeds calibration and validation: open datasets, their licences under matdb's provenance law, and the minimum validation corpus? What is the build order, and what kill criteria apply? Write a pre-mortem: assume it is 18 months later and the program has failed, then give the five most likely causes and the earliest observable signal of each. Count honestly what is reachable in 6, 12 and 24 months. | `analyses/B5_wedge_data_premortem.md` |

## Read first (all panes)

1. `intake/question_of_record.md` (this workspace).
2. `/Users/jemanuel/projects/franken_chemistry/MOR_CASE.md`: the neutral case file. Cite its E### IDs.
3. The FrankenSim sources relevant to your question, read directly at
   `/Users/jemanuel/projects/frankensim`:
   - `COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md`
   - `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md`
   - `COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md`
   - `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md`
   - `docs/MATURITY_LEVELS.md`
   - `docs/MATERIAL_DATA_EXPANSION_PLAN.md`
   - `crates/{fs-qty,fs-evidence,fs-matdb,fs-thermochem,fs-material,fs-porous,fs-gas,fs-tribo}/CONTRACT.md`
     (fs-material's contract is split into `contracts/part-NN.md`; never read a file over 1 MiB whole)
   - `data/matdb/` packs
   - `xtask/src/matdb_pack/`
   - `enumeration-ratchet.json`
   - `constellation.lock`

   Sibling plans:
   - `/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`
   - `/Users/jemanuel/projects/franken_accounting/COMPREHENSIVE_PLAN_FOR_FRANKEN_ACCOUNTING.md`
   - `/Users/jemanuel/projects/franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md`
4. Suite READMEs under `/Users/jemanuel/projects/` as needed (asupersync, frankenscipy, frankentorch, frankenjax,
   franken_numpy, frankenpandas, franken_networkx, frankensqlite, frankensympy, frankengraphdb, frankensearch,
   fastmcp_rust, franken_lean).

## Procedure

1. **Propose** at least four competing hypotheses (candidate designs or answers) for your pivotal question. One must
   be the status-quo or data-only baseline. One must be a **forced third alternative**, outside the obvious binary;
   label it `origin: third_alternative`. For each hypothesis give:
   - the claim;
   - the mechanism;
   - a sharp falsifier;
   - the expected evidence;
   - the cheapest discriminating test.
2. **File beads.** File each hypothesis with `br` from this workspace directory. Run
   `cd /Users/jemanuel/projects/franken_chemistry/planning/brenner` first, then:
   `br create "H-B<n>-<letter>: <one line>" --type=task --labels=hypothesis,pass-B<n> --priority=2 --external-ref=H-B<n>-<letter> --description="claim: ...\nmechanism: ...\nfalsifier: ...\nexpected_evidence: ...\ncategory: design\norigin: proposed|third_alternative\nconfidence: speculative|low|medium|high\nstate: active\nparent: Q-001"`.
   If `br` fails, record the failure in your output file and continue; do not try to repair the database.
3. **Test, refuter-first.** Try to kill each hypothesis with evidence from code, data and documents before
   gathering support. Cite `path:line`, or the command you ran and its output. Focused, bounded executions are
   encouraged. Builds must go through `rch` (plain `cargo`, which the rch shim intercepts), with
   `CARGO_TARGET_DIR="${BUILD_SSD:-$TMPDIR}/fchem-brenner-target"` so you never touch FrankenSim's own target
   directory. Bound each build with `timeout -k 10 900`. Literature you cannot verify locally is marked **[U]**.
   Never invent a citation, number or result.
4. **Self-attack.** Act as devil's advocate against the hypothesis you currently favour. Name the observation that
   would make you abandon it.
5. **Verdict table**: KILL / DOWNGRADE / SURVIVE (amended), one row per hypothesis, each with its role in the final
   design. Update each bead's description to `state: killed|downgraded|survived` and its confidence.
6. **Recommended design** for your question, as concrete as a plan section:
   - data structures, crate or module boundaries, interfaces, invariants;
   - claims labelled FACT (verified, cited), DESIGN (proposed), HYPOTHESIS (testable), TARGET (measurable goal) and
     OPEN (unresolved, each with a fail-closed default);
   - bets, each with a falsifier and the milestone where it is tested;
   - gates and kill criteria.
7. **Flagship check.** State how your answer serves the two flagship tasks (cooling viscoelastic foam; non-sticky
   soft-touch coating). Say which decisive properties in your domain have, or lack, a published quantitative model.
   This is the "malformed" falsifier in Q-001.
8. **Residuals.** List what would change your mind and what you could not check.

## Output rules

- Write only your own output file in `analyses/` and `br` beads in this workspace. Every sibling repository and
  FrankenSim is **read-only**: do not edit, format, commit, stash or build into their target directories. Do not
  delete any file anywhere.
- Signal only processes you started. Never kill other agents' processes.
- Aim for dense, decision-grade content of roughly 30–70 KB. No filler, no marketing tone, no restating these
  instructions.
- Open the file with a header block: pass ID, pivotal question, inputs read, commits checked (`git -C <repo> log -1
  --format=%h`), and the label legend. Then put a one-screen verdict table first.
- When completely done, print exactly this line in your pane: `PASS B<n> DONE analyses/<file>`.

Ship-or-surface: deliver the file, or surface one exact blocker in the pane, within about 75 minutes.
