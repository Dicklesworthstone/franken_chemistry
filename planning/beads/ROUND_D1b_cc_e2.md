# Round D1b, agent cc_e2: decomposition

Brief: `planning/beads/DECOMPOSE_BRIEF.md`, with the plan-fidelity rules of `planning/beads/BEADS_BRIEF.md`.
Model: Claude Opus 5.5 (Claude Code). Started 2026-11-29 (afternoon, EST).

Lead correction received at the start (2026-11-29): no parent-to-child `blocks` edge is added (`br dep add <parent>
<child>` is not run); a child is linked to its plan bead only by `--parent`, inherits the parent's dependencies through
containment, and so needs no `Independent of:` line or edge to the parent's dependencies. Until `import_beads.py
verify` is updated to match, it reports "its parent ... must depend on it" for every child created here; those lines
are expected and are not fixed by adding the edge.

## Partition

`planning/beads/partitions/D1b_cc_e2.txt`, 84 plan beads in table order: BD-094, BD-095, BD-607, BD-609, BD-096,
BD-097, BD-098, BD-502, BD-099, BD-100, BD-505, BD-101, BD-102, BD-103, BD-104, BD-105, BD-106, BD-107, BD-108,
BD-109, BD-608, BD-110, BD-111, BD-112, BD-182, BD-401, BD-114, BD-350, BD-116, BD-117, BD-118, BD-119, BD-402,
BD-120, BD-451, BD-452, BD-121, BD-554, BD-555, BD-122, BD-610, BD-123, BD-124, BD-126, BD-453, BD-559, BD-560,
BD-125, BD-557, BD-127, BD-556, BD-128, BD-454, BD-129, BD-131, BD-132, BD-133, BD-134, BD-351, BD-186, BD-135,
BD-136, BD-137, BD-138, BD-139, BD-140, BD-141, BD-185, BD-193, BD-300, BD-142, BD-143, BD-144, BD-145, BD-146,
BD-147, BD-504, BD-148, BD-149, BD-150, BD-558, BD-562, BD-151, BD-455.

## Beads, appended as each is finished

BD-094: 3 children (BD-094.01–.03: fc-bd-094-99e.1–.3); coverage complete (rule 2 (a)–(e), the ten M1 dependencies, first receipt; acceptance items 1–8); contain --check passes
BD-095: 9 children (BD-095.01–.09: fc-bd-095-ln5.1–.9); coverage complete (5 of 5 clauses; acceptance items 1–12; the five gate-arm rows); contain --check passes
BD-607: 13 children (BD-607.01–.13: fc-bd-607-n0p.1–.13); coverage complete (every Done-when clause incl. G-SUB-09 production legs, restore extension and KILL-WK-03/no-runner forms; acceptance items 1–15; the eight gate-arm rows); contain --check passes
  - Note: the CLI verb `fchem store restore --verify` is BD-109's, and BD-109 is not in BD-607's plan ancestry; BD-607.11 restores through BD-675's verified-restore API, as the Done-when says ("through BD-675's verified restore"), so no wait and no proposal.
  - Question for the lead: the stalled-sync G-GYM-100 arm needs a "registered bound" for the typed pending response; the plan says it is registered but not where. Default used (BD-607.09): registered in `fchem-gate-tolerances.toml` under CGR-05 before the arm runs, as for G-SUB-09's handoff deadlines.
BD-609: 7 children (BD-609.01–.07: fc-bd-609-rj7.1–.7); coverage complete (every Done-when clause; acceptance items 1–11; the six G-GYM-101 arm rows); contain --check passes
BD-096: 7 children (BD-096.01–.07: fc-bd-096-hef.1–.7); coverage complete (4 of 4 clauses; acceptance items 1–10; the six arm rows); contain --check passes
BD-116: 13 children (BD-116.01–.13: fc-bd-116-g1o.1–.13); coverage complete (13 of 13 Done-when clauses; acceptance items 1–16; the six gate-table rows; COVERAGE_CLOSURE checked, no row owned by BD-116, §39.4's claim class cited in BD-116.11 per the WP-33 row); contain --check passes
  - Proposal: the parent's evidence says the gate records are "from M1 `fchem-ledger` entries (§50.0)", but the ledger's receipt store, BD-084 (row BD-083), is neither an ancestor nor a descendant of BD-116. BD-116.12 writes the record under `docs/delivery/`, and BD-116.13 marks the ledger entry "cited when BD-084 closes". Add the edge BD-116 → BD-084 to the §56.3 row (Dependencies "BD-115, BD-041, BD-350" → "BD-115, BD-041, BD-350, BD-084"), or state in §50.0 that an M1 gate record written before the ledger lands is a `docs/delivery/` record whose ledger entry follows. The same gap applies to every M1 gate-carrying bead outside BD-084's descendants.
  - Question for the lead: §15's outputs table lists a "dangling fraction" (and M_c), but BD-116's Done-when names neither, and no other bead names the dangling fraction. Default used: BD-116.04 emits M_c = ρ / ν_e and does not emit a dangling fraction at M1; reported here.
  - Note: no plan bead in BD-116's ancestry owns `xtask bench` (§46.4); BD-116.10 uses the D1 Q-2 ruling (`xtask bench` if present at the closing revision, else a std-only bench writing the same fields, harness recorded).
BD-129: 10 children (BD-129.01–.10: fc-bd-129-xknn.1–.10); coverage complete (5 of 5 Done-when clauses; acceptance items 1–9; the G-WEDGE-01 row 9 arm; COVERAGE_CLOSURE row TASK-J-B-01-01 → BD-129.04, task and foil files in BD-129.01; §39.4 claim class cited in BD-129.02 per the WP-33 row); contain --check passes
  - Question for the lead: the plan names no `e2e` stage tags (or owner crates) for J-B-01 stages 4–6. Default used (BD-129.01): the §39.11 stage name in kebab case, recorded in `journey.toml` and the log.
  - Question for the lead: stage 3 can evaluate the gel point and sol fraction while the bracket refuses `FCHEM-RUNG-PLATEAU-PREMISE`; the plan does not say how one `StageOutcome` encodes that. Default used (BD-129.02): the two values are emitted, no bracket value is, and the typed refusal is recorded on the receipt and in the log.
  - Question for the lead: whether BD-129 updates BD-065's checked-in `transcript.jsonl` for the M1 stages is not stated. Default used (BD-129.08): update it in the same merge, so CI's transcript run matches.
  - Question for the lead: §39.7 names TASK-J-B-01-01's foil ("ideal zero-sol network") but not its expected outcome. Default used (BD-129.04): the foil is evaluated and logged on every run, and never upgrades the task verdict.
BD-097: 8 children (BD-097.01–.08: fc-bd-097-tzg.1–.8); coverage complete (5 of 5 clauses incl. the KILL-WK-03 and no-runner forms; acceptance items 1–11; the five G-WK-03 arm rows); contain --check passes
BD-098: 9 children (BD-098.01–.09: fc-bd-098-i7f.1–.9); coverage complete (5 of 5 clauses; acceptance items 1–12; the five arm rows; COVERAGE_CLOSURE has no row owned by BD-098, GOAL-07 is owned by WP-20); contain --check passes
BD-131: 9 children (BD-131.01–.09: fc-bd-131-zhte.1–.9); coverage complete (6 of 6 Done-when clauses; acceptance items 1–7; the planted-variant arm and its honest control; COVERAGE_CLOSURE checked, no row owned by BD-131); contain --check passes
  - Question for the lead: §9.2 lists DUR0 at M0, but J-B-02's DUR0 structure screen has no owner crate before `fchem-durability` (M2, BD-146), and §39.11 gives the stage no first phase. Default used (BD-131.05): keep BD-066's declaration, `Absent` until `fchem-durability` exists, uncounted.
  - Question for the lead: J-B-02's CLI alias is not stated (`fchem journey run J-B-02 --json` in the parent is marked [U]). Default used (BD-131.01): the `INDEX.toml` id or alias (BD-018); a missing alias is reported to BD-018, never invented.
BD-117: 15 children (BD-117.01–.15: fc-bd-117-r78.1–.15); coverage complete (10 of 10 Done-when clauses, the BD-136 rerun as a recorded hand-off to a descendant; acceptance items 1–16; the five gate-table rows; the §10.5 vectors recomputed and confirmed; COVERAGE_CLOSURE checked, no row owned by BD-117); contain --check passes
  - Proposal: as for BD-116, the parent's evidence says the G-RUNG-06 records are "From M1 … `fchem-ledger` entries (§50.0)", and BD-084 is unrelated to BD-117. BD-117.14 writes the record under `docs/delivery/` and BD-117.15 marks the ledger entry "cited when BD-084 closes". Add BD-084 to BD-117's §56.3 dependencies ("BD-048, BD-091" → "BD-048, BD-091, BD-084"), or adopt the single §50.0 amendment proposed under BD-116.
  - Question for the lead: the parent's evidence names "the e2e JSON-lines log digest and its journey receipt hash (§56.7 rule 4)", but the e2e is a fixture-provider integration test, and no composing journey bead for `J0-network` (BD-129, BD-131) is an ancestor. Default used: BD-117.13 records the `run` digest of its own e2e run as the receipt hash; the journey receipt proper is cited by the journey beads.
  - Question for the lead: G-RUNG-06 arms (a) and (c), and the no-validity-record row, name no planted defect. Default used: BD-117.08 plants a cost-in-validity evaluator, BD-117.10 a tie-revokes evaluator and BD-117.11 uses the arm (a) passing record as its admitting control, each marked [U], so both directions are live (CGR-06). Arm (c)'s realization defaults to the 35/37 vector for provider and null (the plan gives no numbers).
  - Note: crates are [U] defaults where the plan names none: the validity record, the binomial contract and the evaluator in `fchem-claim` (§50.2 register owner "`fchem-claim` + the rung crate"); design admission in `fchem-arena`, which §29.6's GYM row lists as a raiser of `FCHEM-GYM-*` codes.
BD-502: 7 children (BD-502.01–.07: fc-bd-502-vy7.1–.7); coverage complete (6 of 6 clauses; acceptance items 1–10; the six G-CLM-06 arm rows); contain --check passes
  - Proposal: the parent's evidence names the G-CLM-06 gate record "in `fchem-ledger` from M1"; the ledger (BD-112) and activation (BD-136) are descendants of BD-502, so BD-502.07 writes the record in BD-063's `gate_evidence` form and records the hand-off; proposal: move the ledger-hosted G-CLM-06 record to BD-136 (§56.7 rule 3 pattern).
BD-118: 8 children (BD-118.01–.08: fc-bd-118-bam.1–.8); coverage complete (2 of 2 Done-when clauses; acceptance items 1–7; the three gate-table rows, the post-receipt arm deferred to BD-142, a descendant; COVERAGE_CLOSURE checked, no row owned by BD-118); contain --check passes
  - Proposal: the G-RUNG-10 record is "From M1 … `fchem-ledger` entries (§50.0)", and BD-084 is unrelated to BD-118; BD-118.08 marks the ledger entry "cited when BD-084 closes". Same fix as under BD-116 (one §50.0 amendment, or BD-084 added to BD-118's dependencies "BD-082, BD-117" → "BD-082, BD-117, BD-084").
  - Question for the lead: the parent leaves the check location [U] ("an `xtask` lint, a runtime check, or both"). Default used (BD-118.02): a runtime check through the single constructor of `WorkerCost`, which every publication surface must use for a worker-evaluated cost; no `xtask` lint is added unless ruled.
  - Question for the lead: the parent has no `crate:` label and the plan names "rung crates + worker" as the owner, so the children carry no crate label and the module holding `WorkerCost` is [U] (default: where `UtilityComparison.cost` is built in `fchem-arena`, BD-117.04, reached by every surface).
BD-132: 10 children (BD-132.01–.10: fc-bd-132-v9pc.1–.10); coverage complete (9 of 9 Done-when clauses; acceptance items 1–12; the five gate-arm rows; the admitted, pre-G-WK-01, KILL-WK-03 and no-runner forms; COVERAGE_CLOSURE checked, no row owned by BD-132); contain --check passes
  - Question for the lead: the Done-when puts the out-of-band refusal before evaluation, but the band check the plan names is the worker's `LoweredModel::modulus_checked` (BD-079), and no crate is named for a pre-worker band check. Default used (BD-132.05): the stage computes the shifted band from the card's declared band and shift law as `shift_lowered` defines it, before the worker call; `modulus_checked` stays as the in-worker backstop, and a disagreement fails the stage.
  - Question for the lead: G-WEDGE-01 row 3 pairs the DMA through-Tg refusal with "a virtual PROT-TACK-01" refusal; no owner of the tack half is named in BD-132's text. Default used (BD-132.08): BD-132 records only the DMA half and leaves the tack half to the exit record (BD-142).
BD-099: 9 children (BD-099.01–.09: fc-bd-099-zb2.1–.9); coverage complete (4 of 4 clauses; acceptance items 1–10; the three arm rows; COVERAGE_CLOSURE has no row owned by BD-099, GOAL-08 is owned by WP-20); contain --check passes
BD-100: 9 children (BD-100.01–.09: fc-bd-100-hqw.1–.9); coverage complete (5 of 5 clauses; acceptance items 1–11; the six G-GYM-15 arm rows); contain --check passes
  - Note: BD-556 (G-DATA-92 `Downgraded` passport) and BD-451 (`PredictiveGuarantee`) are UNRELATED to BD-100; the parent assigns both outside its scope, so BD-100.04 renders a `Downgraded` status from a fixture and BD-100.03 keeps the fail-closed empty `selection` default; no wait and no proposal.
BD-119: 10 children (BD-119.01–.10: fc-bd-119-cnj.1–.10); coverage complete (6 of 6 Done-when clauses; acceptance items 1–9; the four gate-table rows; COVERAGE_CLOSURE checked, no row owned by BD-119); contain --check passes
  - Proposal: BD-119's Scope puts "Bonded terms, electrostatics and an all-atom force field" out of scope (BD-188, M2), and BD-188's §56.5 row lists "bonded terms (bonds, angles, torsions)" as its own work, but §17.3's pilot is "one PCM-relevant n-alkane liquid … united atom", and a TraPPE-UA n-alkane chain needs bonds, angles and torsions. Either BD-119's Done-when should read "United atom (with the UA bonded terms of the chosen n-alkane), no Coulomb, …", or §17.3 should state the pilot's chain model. Default used: BD-119.02 adds no bonded term and carries the [U].
  - Question for the lead: the parent's gate table leaves PD-23 "[U whether run here]". Default used: BD-119.08 runs PD-23 as the integrator-order row's planted fixture (not as the CG1-05 register gate), so the row has both directions live (CGR-06); the Decomposition records this as an open-item default.
  - Note: probe-internal names (module paths, the provenance tag, the budget-type copy) are [U] defaults in the children; BD-119.06 copies `fchem-runtime`'s budget types locally rather than linking, since nothing may depend on the probe and the probe should add no main-workspace edge.
BD-133: 10 children (BD-133.01–.10: fc-bd-133-7mtl.1–.10); coverage complete (8 of 8 Done-when clauses; acceptance items 1–12; the three gate-arm rows; the correctness and KILL-WEDGE-02 records as separate children; COVERAGE_CLOSURE checked, no row owned by BD-133); contain --check passes
  - Question for the lead: the plan does not say which method-keyed measured Tg the holdout rows carry, and a GC Tg meets measured Tg only through a registered transfer model (INV-RUNG-10). Default used (BD-133.01): record the key BD-125's curated rows carry, label the Tg metrics with it, and report it.
  - Question for the lead: the plan does not name Spearman's tie rule. Default used (BD-133.02): average ranks, frozen in the pre-analysis before draws (DR-X3-11) and recorded.
  - Question for the lead: where the attempt-policy guard lives is not given. Default used (BD-133.03): `fchem-gym`'s study path, since `FCHEM-GYM-CLUSTER-REUSE` [844] is a gym code.
BD-505: 7 children (BD-505.01–.07: fc-bd-505-2vh.1–.7); coverage complete (8 of 8 clauses incl. the CG2-61 hand-off; acceptance items 1–11; the four G-VV-CGR-80 arm rows and PD-185's deferral); contain --check passes
  - Proposal: the "Honest stochastic algorithm" arm names the CG2-61 harmonic sampler (BD-402) and the §10.3 betting monitor at the boundary (BD-159), both descendants of BD-505; BD-505.07 uses the honest 0.01 Bernoulli stream as the recorded equivalent and hands the arm off; proposal: move the betting-monitor honest arm to BD-159 (the CG2-61 arm is already BD-402's by the Done-when).
  - Proposal: as for BD-502, the CGR-80 record "in `fchem-ledger` from M1" is written in BD-063's form; move the ledger-hosted record to BD-136.
BD-402: 10 children (BD-402.01–.10: fc-bd-402-oqq.1–.10); coverage complete (9 of 9 Done-when clauses; acceptance items 1–12; the four gate-table rows incl. PD-545 and PD-185b; COVERAGE_CLOSURE checked, no row owned by BD-402); contain --check passes
  - Question for the lead: OPEN-RUNG-17's default lets "probe engine code and unit and liveness tests (BD-119, BD-402)" land but withholds "production NVT/NPT density runs (BD-120)"; the multi-seed OC-envelope runs (500 and 200 seeds on harmonic and ideal-gas systems) are neither. Default used: BD-402.05 treats them as verification runs allowed under the default, never density runs.
  - Question for the lead: the plan names `FCHEM-RUNG-ENSEMBLE-UNVERIFIED` but not the record a consumer reads to know a sampler passed. Default used: BD-402.09 writes a per-sampler status at the convention vector beside the pilot receipt ([U] name `CG2-61-pilot-passed`, else `Unverified`), read by BD-119.05's stage gate and by BD-120.
  - Note: BD-402.03 (statistics) depends only on BD-009.01 (the probe workspace), so it can start before the samplers; the three arm children (.06–.08) run in parallel after the harness (.05).
BD-134: 12 children (BD-134.01–.12: fc-bd-134-3ny7.1–.12); coverage complete (4 of 4 Done-when clauses; acceptance items 1–12; the five gate-arm rows; the verbatim LOC budget in BD-134.01; COVERAGE_CLOSURE checked, no row owned by BD-134); contain --check passes
  - Proposal: the body says the scoring run goes "through the journey harness", but BD-096 (the harness move into `fchem-gym`) is UNRELATED to BD-134. Add the edge BD-134 → BD-096 if the run must use `fchem-gym`'s harness. Default used (BD-134.04): use whichever harness is the every-merge harness at the closing revision, and record which.
  - Question for the lead: BD-125's PolyMetriX split is scaffold-grouped; the plan does not say it is also source-grouped, while §14.3 requires a source- and scaffold-grouped split. Default used (BD-134.02): check both keys; a source on both sides blocks scoring and is reported to BD-125's owner, never re-split here.
  - Question for the lead: the shuffle property's "declared tolerance" is [U]. Default used (BD-134.01): canonical row order before the solve gives a bit-identical fit (tolerance 0); any non-zero tolerance is declared in the sealed pre-analysis plan.
BD-101: 13 children (BD-101.01–.13: fc-bd-101-250.1–.13); coverage complete (6 of 6 clauses; acceptance items 1–11; the six arm rows; the four COVERAGE_CLOSURE rows owned by BD-101: INV-GYM-10 → .03, G-VV-CGX-02 → .02, FCHEM-GYM-UNANCHORED → .05, FCHEM-RUNG-COVERAGE-GAP → .04); contain --check passes
  - Proposal: as for BD-502, the CGX-01, CGX-02 and G-GYM-03 records "in `fchem-ledger`" are written in BD-063's form by BD-101.13; move the ledger-hosted records to BD-136.
BD-351: 10 children (BD-351.01–.10: fc-bd-351-g315.1–.10); coverage complete (8 of 8 Done-when clauses; acceptance items 1–13; the three G-PROT-50 arm rows, M3 pending; the verbatim LOC budget in BD-351.01; COVERAGE_CLOSURE checked, BD-351 appears only in the §12.6 EXEMPT row and owns none); contain --check passes
  - Proposal: §43.4 rule 1 refuses a gate PASS on a continuum-backed result while the worker is unadmitted, and G-PROT-50's small-strain honest control evaluates GF-03 through BD-081's worker client, but BD-082 (G-WK-01) is UNRELATED to BD-351. Either add the edge BD-351 → BD-082, or rule that a verification fixture is not a continuum-backed claim. Default used (BD-351.06): under an unadmitted worker the strain check passes and is logged, the value refuses `FCHEM-WK-NOT-ADMITTED`, and the evaluated direction is listed deferred with the worker, cited when BD-082 closes, never PASS.
  - Question for the lead: the order of the strain check and the worker-admission refusal is [U] in the body. Default used (BD-351.02): the strain check runs first, as in BD-132, so `FCHEM-PROT-STRAIN-DOMAIN` holds whatever the worker's admission state.
  - Question for the lead: the location of the bead-owned J-A-04 fixture is not given. Default used (BD-351.08): `fchem-protocol`'s test fixtures, in `data/journeys/j-a-04/`'s schema, never inside `data/journeys/`, which is BD-186's.
BD-102: 6 children (BD-102.01–.06: fc-bd-102-x36.1–.6); coverage complete (3 of 3 clauses; acceptance items 1–10; the three G-GYM-13 arm rows); contain --check passes
  - Proposal: the parent's evidence names the G-GYM-13 record "in `fchem-ledger`" (§50.0); BD-112 (the ledger move) is UNRELATED to BD-102, so BD-102.06 writes the record in BD-063's form and marks its ledger copy "cited when BD-112 closes"; proposal: add the plan edge BD-102 → BD-112, or rule that a BD-063-form record suffices until BD-112 imports it.
  - Note: BD-608 (`machine:override`) is UNRELATED; BD-102.02 only checks the override as absent, as the parent says.
BD-120: 11 children (BD-120.01–.11: fc-bd-120-h2g.1–.11); coverage complete (6 of 6 Done-when clauses incl. the no-runner form; acceptance items 1–10; the four gate-table rows incl. PD-546; COVERAGE_CLOSURE checked, no row owned by BD-120); contain --check passes
  - Proposal: §50.0 says gate records are `fchem-ledger` entries from M1 and acceptance item 8 asks for one, but BD-084 (the ledger's receipt store) is neither an ancestor nor a descendant of BD-120. Add a BD-084 → BD-120 edge, or amend §50.0 so M1 gate records live under `docs/delivery/` until BD-084 closes. Default used: BD-120.10 writes the record under `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes" (same as BD-116, BD-117, BD-118).
  - Question for the lead: the plan does not say whether BD-120 may close while the harness selects `withheld` (OPEN-RUNG-17 unconfirmed before the month-6 end). Default used: it may not; BD-120.09 stays open and reruns the harness until confirmation or the month-6 end, when the `OperationallyBlocked` branch applies.
  - Question for the lead: "Exactly one RULE 1.1 run" plus "retries charged" leaves open whether a retry after an infrastructure failure is the same run. Default used: retries are attempts of the one run, charged cumulatively to its lineage (BD-119.06); a second production run of the same G-RUNG-07 lineage is refused (BD-120.06; OPEN-OWN-02).
  - Note: fixed BD-119.02's alkane default, which pointed forward to "the alkane BD-120 names" although BD-120 cannot start before BD-119 closes. It now names §50.2's reference criterion (an MVC-0 item-1 pure n-alkane with curated density and stated uncertainty), which BD-120.01 freezes. Re-applied BD-119 (only the BD-119.02 body changed); contain --check still passes.
Correction (BD-502, BD-101, BD-102, BD-505): the `fchem-ledger` store is BD-084's receipts-only `ReceiptStore`, not BD-112's (BD-112 only moves journey receipts). BD-084 is an ancestor of BD-502, BD-101 and BD-102, so their close-outs now commit the gate records through it directly, and the three ledger proposals above are withdrawn. BD-084 is UNRELATED to BD-505, so BD-505.07 marks the CGR-80 ledger copy "cited when BD-084 closes". Proposal: add the plan edge BD-505 → BD-084, or rule that a BD-063-form record suffices until it lands. All four re-applied, and contain --check passes.
BD-186: 12 children (BD-186.01–.12: fc-bd-186-o145.1–.12); coverage complete (11 of 11 Done-when clauses; acceptance items 1–12; the four gate-arm rows; the admitted, pre-G-WK-01, KILL-WK-03 and no-runner forms; COVERAGE_CLOSURE row TASK-J-A-04-01 in BD-186.01 (task file) and BD-186.07 (evaluation)); contain --check passes
  - Question for the lead: the plan does not state the order of the strain check and the admission check for J-A-04. Default used (BD-186.02): key, axis and strain checks first, then admission, then evaluation, as in BD-132 and BD-351.02.
  - Question for the lead: the OPEN-OWN-11 effect on TASK-J-A-04-01 is marked [U for this stage]. Default used (BD-186.07): with X unset the task is `Indeterminate` with `FCHEM-GYM-THRESHOLD-UNSET` in every form, never upgraded.
- BD-103: 9 children (BD-103.01–.09: fc-bd-103-v2k.1–.9); coverage complete (every Done-when clause; acceptance items 1–15; the gate rows G-GYM-11, G-GYM-50 qualification and feasibility, G-GYM-83 (a)–(d) and BET-15; all eight failure-mode rows); coverage closure rows NS-07 → .01 and .08, INV-GYM-15 → .06, ADR-055 → .04 and .05; gate records committed to `fchem-ledger` through BD-084 (an ancestor); contain --check passes.
  - Question for the lead: the hostile set's path and seal format are [U]. Default used (BD-103.03): `data/hostile/v1/` with a BLAKE3 manifest recorded before any discovery read.
  - Question for the lead: G-GYM-11's "reference campaign" is not defined. Default used (BD-103.07): the M1 gap-ladder campaign on the same task under RULE 1.1.
  - Note: the exploratory tranche record is BD-175's (a descendant); BD-103.05 uses a declared tranche fixture, and the parent puts G-PORT-101 out of scope, so there is no hand-off.
BD-451: 11 children (BD-451.01–.11: fc-bd-451-gpa.1–.11); coverage complete (Done-when clauses incl. the four G-CLM-71 M1 arms; acceptance items 1–11; the five gate-table rows; COVERAGE_CLOSURE row ADR-072 in BD-451.01, cited in .03 and .10); contain --check passes
  - Proposal: G-CLM-71's M1 gate record is a `fchem-ledger` entry (§50.0), but BD-084 is neither an ancestor nor a descendant of BD-451. Add the BD-084 edge or amend §50.0. Default used: BD-451.10 writes the record under `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes".
  - Note: the live-network run is BD-142's (a descendant; the Done-when names it), so BD-451.09 records the hand-off only. BD-116 and BD-129 are unrelated to BD-451; the e2e uses the fixture scoring model the Done-when names.
  - Question for the lead: the plan does not fix the seeded optimizer fixture's API or whether it ships behind a feature. Default used: BD-451.04 makes it a `#[cfg(any(test, feature = "fixtures"))]` function taking (model, frame, K, seed) [U].
BD-135: 12 children (BD-135.01–.12: fc-bd-135-qdmm.1–.12); coverage complete (7 of 7 Done-when clauses; acceptance items 1–11; the five gate-arm rows; the ordinary, KILL-WK-03 and no-runner counting forms; COVERAGE_CLOSURE checked, no row owned by BD-135); contain --check passes
  - Question for the lead: the census's home is given as "`xtask`/the gym harness". Default used (BD-135.01): `xtask`, beside BD-068's `check-journey-coverage`, recorded.
  - Question for the lead: KILL-WEDGE-06's action in §51.1 freezes "new crates and all [M] lanes", while the §39 month-6 calendar row says "all [F]/[M] lanes". Default used (BD-135.11): §51.1's wording, which the parent quotes; the discrepancy is reported here, not resolved.
  - Question for the lead: the census record's location is not given. Default used (BD-135.11): `docs/delivery/` in BD-063's `gate_evidence` form, cited by BD-142; an unreadable admission record selects KILL-WK-03 counting (BD-135.04).
- BD-104: 5 children (BD-104.01–.05: fc-bd-104-sy7.1–.5); coverage complete (all Done-when clauses; acceptance items 1–8; all four gate-arm rows; all five failure-mode rows); no coverage-closure rows; gate records committed to `fchem-ledger` through BD-084 (an ancestor); contain --check passes.
  - Proposal: BD-505 is UNRELATED to BD-104, yet the parent's default effect size for the G-GYM-10 power fixture is "the BD-505-registered OC values". BD-104.04 declares a fixture effect size and cites the BD-505 values when BD-505 closes. Either add the edge BD-104 → BD-505, or rule that a declared fixture effect size suffices at M1.
  - Question for the lead: the plan names no refusal code for statistical promotion of a deterministic sensitivity receipt [U]. Default used (BD-104.04): the request fails and names the receipt kind.
  - Correction to the sub-bullet above: the "[F]/[M] lanes" wording is in §40.3 Tripwires (the month-6 row), not §39.
  - Note (cc_e2 helper): the "Correction to the sub-bullet above" line just before this one belongs to BD-135's KILL-WEDGE-06 question, not to BD-104; it landed here because BD-104's entry was appended between the two writes. The "[F]/[M] lanes" wording is in §40.3 Tripwires (month-6 row).
- BD-105: 7 children (BD-105.01–.07: fc-bd-105-b3r.1–.7); coverage complete (every Done-when clause; acceptance items 1–14; all five gate-arm rows; all five failure-mode rows); coverage closure row G-VV-CGX-03 → .05 and .07; gate records committed to `fchem-ledger` through BD-084 (an ancestor); contain --check passes.
  - Note: BD-116 (`fchem-rung-network`) is UNRELATED to BD-105. The parent's default integration test re-evaluates on BD-116's closed forms "if BD-116 has landed, else the fixture's closed form". BD-105.06 has no edge to BD-116 and uses the fixture form by default, so nothing waits on it.
BD-452: 12 children (BD-452.01–.12: fc-bd-452-bqw.1–.12); coverage complete (all Done-when clauses; acceptance items 1–11; the five G-CLM-73 gate-table rows; COVERAGE_CLOSURE rows INV-CLM-73 in BD-452.02 and .05, ADR-073 in BD-452.01 and .11); contain --check passes
  - Proposal: G-CLM-73's gate record is a `fchem-ledger` entry (§50.0), but BD-084 is neither an ancestor nor a descendant of BD-452. Add the BD-084 edge or amend §50.0. Default used: BD-452.11 writes the record under `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes".
  - Proposal: acceptance item 9 ("e2e: J0-touch/latent budget … driven directly until BD-067's stage reruns it; P1") is stale against the Done-when (beads R1, Phase C), which drives `fchem-claim::budget` directly on the `data/journeys/j-a-01-touch/` ingredient inputs and records the `J0-touch` composition at BD-142. Append a superseding acceptance item that names item 9. Default used: the Decomposition's Corrections paragraph records it, and BD-452.10 carries the Done-when text.
  - Note: BD-067 and BD-130 are unrelated to BD-452, so neither one's stage rerun is evidence here; the `J0-touch` composition is BD-142's (a descendant), and BD-452.10 records the hand-off.
  - Note: BD-452.06 wires compiled budgets into BD-450's GR-3 contrast bands and IR-2 intervals and applies GR-0, as the parent's Purpose, Inputs (BD-450) and epistemic rules require; the Done-when does not name this wiring, so it is a child, not a new clause.
BD-136: 18 children (BD-136.01–.18: fc-bd-136-cez7.1–.18); coverage complete (11 of 11 Done-when clauses; acceptance items 1–12; all 18 Scope-table gates in producer-grouped record children, G-CLM-06, the G-RUNG-02 bundle, both live reruns, the 47-live census and the three branch forms; COVERAGE_CLOSURE checked, no row owned by BD-136); contain --check passes
  - Question for the lead: the Done-when's branch rule lists the worker arms of CG1-01/03, CG2-01/02 and CG4-03/04, but CG3-05's owner row also names a worker arm over `TemperatureShift` (M1). Default used (BD-136.07): where that arm needs the worker and the worker is unadmitted, it follows BD-136.17's branch rule (deferred, never PASS).
  - Question for the lead: BD-118's G-RUNG-10 record has no stated role in this Done-when [U]. Default used (BD-136.16): the activation report cites it but does not count it, and no arm is invented.
  - Question for the lead: the plan names no M2 bead for the M2 arms of already-live rows (CG1-01, CG1-03, CG3-05; CG0-11's kinetic-MC CI clause). Default used (BD-136.03, .04, .07): each record lists those arms as M2, not evaluated here; BD-178 may be the natural owner.
  - Note: the M1 records are grouped one child per producer bead (11 record children for 18 gates plus G-CLM-06) rather than one child per gate; each gate's owner, producer and planted defects are in its child.
- BD-106: 6 children (BD-106.01–.06: fc-bd-106-st4.1–.6); coverage complete (every Done-when clause; acceptance items 1–10; both arm rows; all four failure-mode rows); no coverage-closure rows; contain --check passes.
  - Proposal: BD-102 is UNRELATED to BD-106, although the parent lists it as a transitive input (cumulative charging, `FCHEM-GYM-CHUNKING`). That is recorded in a Corrections paragraph. BD-106.06 marks the lineage-charge reconciliation (INV-GYM-18, G-GYM-13) "cited when BD-102 closes". Add the plan edge BD-106 → BD-102.
  - Question for the lead: the red-team agent, objective, budget, task subset and report location are all [U]. Defaults used: declared in the study body before the first study (BD-106.01); `J0-touch` and `J0-network` tasks (BD-106.04); `docs/delivery/red_team_m6.md` (BD-106.05).
BD-121: 8 children (BD-121.01–.08: fc-bd-121-j4i.1–.8); coverage complete (3 of 3 Done-when clauses; acceptance items 1–8; the five G-DATA-14 gate-table rows; COVERAGE_CLOSURE checked, no row owned by BD-121); contain --check passes
  - Proposal: G-DATA-14's fixture-set record is a `fchem-ledger` entry (§50.0), but BD-084 is neither an ancestor nor a descendant of BD-121. Add the BD-084 edge or amend §50.0. Default used: BD-121.07 writes the record under `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes".
  - Note: BD-121 puts the occurrence and event identities and de-duplication out of scope for BD-555, and the lineage audit and KILL-DATA-01 out of scope for BD-122. Both owners are unrelated to BD-121. BD-121.01 leaves an optional opaque slot for BD-555's ids, and nothing waits on either bead.
  - Question for the lead: G-DATA-14's fixture-set size is not fixed [U]. Default used: BD-121.06 uses at least three pairs per planted class and three honest pairs, all synthetic or T-OPEN.
- BD-107: 3 children (BD-107.01–.03: fc-bd-107-pzd.1–.3); coverage complete (rule 2 (a)–(e) and "first receipt: all journeys"; acceptance items 1–10; all row-check arms; the four owned gates; all six failure-mode rows); no coverage-closure rows; contain --check passes.
BD-137: 11 children (BD-137.01–.11: fc-bd-137-stzf.1–.11); coverage complete (5 of 5 Done-when clauses; acceptance items 1–11; the four gate-table arms one child each; COVERAGE_CLOSURE row RISK-17 in BD-137.10, which names the CGR-08 hit count and the mutation-survivor rate as RISK-17's signals); contain --check passes
  - Note: BD-138 is UNRELATED to BD-137. The parent cites it twice: its budget ("cost is reported with the nightly battery (BD-138)") and the BET-04 KILL-VV-01 freeze that applies beside KILL-VV-05. Neither is a dep. BD-137.05 cites the KILL-VV-01 freeze when it exists and applies the stricter rule; the audit-job cost is left to BD-138's report (see BD-138.04).
  - Question for the lead: no owner bead is named for redesigning planted sets after a KILL-VV-04 fire [U]. Default used (BD-137.03): the record hands the redesign to the owners in the affected gate row.
  - Question for the lead: the plan does not fix where the audit and review records live [U]. Default used (BD-137.01/.03/.04/.05/.10): `docs/delivery/`, beside BD-063's CGR-08 records.
BD-554: 11 children (BD-554.01–.11: fc-bd-554-afx.1–.11); coverage complete (all Done-when clauses incl. the four planted defects; acceptance items 1–13; the four G-DATA-90 gate-table rows; COVERAGE_CLOSURE rows ADR-090 in BD-554.01 and .10, INV-DATA-90 in BD-554.01, .03 and .10); contain --check passes
  - Proposal: G-DATA-90's gate record is a `fchem-ledger` entry (§50.0), but BD-084 is neither an ancestor nor a descendant of BD-554. Add the BD-084 edge or amend §50.0. Default used: BD-554.10 writes the record under `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes".
  - Note: BD-554 puts the §6.7 source graph out of scope for BD-452 and the balance `MeasurementModel` out of scope for BD-453. Both owners are unrelated to BD-554. The shared balance calibration stays a local covariance in `JointLaw`, and its adoption into the graph is BD-142's (a descendant), as the Done-when says. BD-170 (a descendant) reruns the recipe e2e inside J-A-03 at M2; BD-554.09 records the hand-off.
  - Note: per the coordinator, BD-103 keeps composition tasks `FeasibilityUnknown` until BD-554, so nothing here is wired back to it.
BD-138: 11 children (BD-138.01–.11: fc-bd-138-xn2k.1–.11); coverage complete (5 of 5 Done-when clauses; acceptance items 1–9; the four gate-table arms one child each; COVERAGE_CLOSURE row RISK-16 in BD-138.03, which lists rows ungated for two phases and records the freeze as the response; row RISK-21 in BD-138.05, which names CI jobs over an envelope and records the §48.15 tiering and OPEN-VV-12); contain --check passes
  - Note: BD-137 is UNRELATED to BD-138. The parent puts the mutation audit and CGR-08 review out of scope for BD-137, yet BD-136's and BD-137's budgets route their cost to "the nightly battery (BD-138)". Default used (BD-138.04): BD-137's audit jobs are listed when they appear in the CI accounting at the report revision; the report does not wait for them.
  - Question for the lead: RISK-16's signal "rows `ungated` for two phases" has no defined window [U]. Default used (BD-138.03): `ungated` at both the M0 record (BD-063) and the M1 activation (BD-136), with the reading stated in the record.
  - Question for the lead: the plan names no source for the CI accounting and no location for the report [U]. Default used (BD-138.04/.10): the CI system's job records by digest; `docs/delivery/`.
- BD-108: 12 children (BD-108.01–.12: fc-bd-108-lhk.1–.12); coverage complete (every Done-when clause; acceptance items 1–11; all four arm rows; all seven failure-mode rows); coverage closure row FCHEM-GYM-SOURCING-UNRESOLVED → .06 (`lab.sheet`, with the synthesis-authorization arm deferred to FW-24's G-ID-40); contain --check passes.
  - Question for the lead: the child-exec entry point's selector, and its refusal when it is invoked outside the launcher, are [U]. Default used (BD-108.09): a hidden subcommand checked against the launcher's spawn token, refused with the `FCHEM-SUB-*` code BD-183 names.
  - Question for the lead: the plan does not say what the session capability is before BD-608 lands. Default used (BD-108.04): a static session record, fail-closed, with no `qual:admin` on a run session.
BD-139: 13 children (BD-139.01–.13: fc-bd-139-8gsk.1–.13); coverage complete (3 of 3 Done-when clauses; acceptance items 1–10; one ruling-record child per OPEN-OWN item (04, 05, 08, 10, 11, 12, 13 (b), 14), the DUR4 enrollment-deadline check and its late-roster arm, the month-6 register and the silence arm; COVERAGE_CLOSURE checked, no row owned by BD-139); contain --check passes
  - Note: BD-011 is UNRELATED to BD-139, but §54.13 pairs them for OPEN-OWN-14 ("with BD-011 for -14's filing"). Default used (BD-139.10): cite BD-011's filing record when it exists; do not wait for it. Proposal: an edge BD-011 → BD-139, if the lead wants the filing in the close evidence.
  - Note: the out-of-scope owners BD-071, BD-123, BD-550 and BD-608 are UNRELATED. No wait is needed; BD-139.09 and BD-139.11 restate the exclusions.
  - Question for the lead: does the planted late-roster arm run only when OPEN-OWN-08 sets 36? The parent's Evidence makes it conditional; acceptance items 8 and 10 do not. Default used (BD-139.04): it runs under every outcome on fixture rosters with the fixture H stated, and reruns with the ruled H if the owner sets 36.
  - Question for the lead: the plan names no home for the enrollment-deadline check at M1 [U] (`fchem-durability` opens at M2). Default used (BD-139.03): a standalone check with no crate claim and no durability claim until the lead names one.
  - Question for the lead: the plan names no ADR directory or register location [U]. Default used: beside the existing ADR records, cited by digest.
  - Note: the ruling children carry kind:owner-ruling, matching BD-301.01's precedent.
- BD-109: 8 children (BD-109.01–.08: fc-bd-109-2qt.1–.8); coverage complete (every Done-when clause; acceptance items 1–11; all four arm rows; all six failure-mode rows); no coverage-closure rows; contain --check passes.
  - Note: BD-607 is UNRELATED to BD-109, yet the Done-when keeps a restored store fenced until BD-607's restore extension passes, among others. The fence is a fail-closed runtime condition (BD-109.06 reads the arm status and stays fenced while any arm is absent), so BD-109 closes without BD-607's record. The arms are BD-675's, BD-607's and BD-608's, never PASS here.
BD-555: 9 children (BD-555.01–.09: fc-bd-555-r02.1–.9); coverage complete (all Done-when clauses; acceptance items 1–10, item 8 delivered as item 10 supersedes it; the four G-DATA-91 gate-table rows; COVERAGE_CLOSURE rows INV-DATA-91 in BD-555.03 and .04 (named again in .05, .06 and .08) and ADR-091 in BD-555.03 and .08); contain --check passes
  - Proposal: G-DATA-91's gate record is a `fchem-ledger` entry (§50.0), but BD-084 is neither an ancestor nor a descendant of BD-555. Add the BD-084 edge or amend §50.0. Default used: BD-555.08 writes the record under `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes".
  - Note: BD-555 puts the two-key diff and `DigitizationBound` out of scope for BD-121, which is unrelated to BD-555. BD-555.02's `ExtractionOccurrenceId` holds the two-key record's digest and the bound's bytes as opaque fields [U] until a BD-121 edge exists. The other out-of-scope owners (BD-122, BD-125, BD-557, BD-559, BD-560) are descendants, and UA-17 is an upstream ask. BD-125 reruns the census on the sealed MVC-0 manifest; BD-555.07 records the hand-off.
  - Question: the plan names neither the identities' domain tags nor the split builder's crate. Defaults used: `fchem.data.source-work.v1` and `fchem.data.measurement-event.v1` style tags (BD-555.01) [U], and the split builder in `fchem-packs`, with `fchem-vv` reading its splits (BD-555.04) [U].
  - Question: BD-555.07's committed fixture contents. Default used: locators, digests and synthetic Tg rows over parsed structure ids, with no restricted byte in git [U].
- BD-608: 8 children (BD-608.01–.08: fc-bd-608-der.1–.8); coverage complete (every Done-when clause; acceptance items 1–12; all five gate-arm rows; all five failure-mode rows; rules 1–6 of §47.7); no coverage-closure rows; the G-CLM-100 record goes in `docs/delivery/` as the parent states; contain --check passes.
  - Note: BD-607 is UNRELATED to BD-608. The Done-when's "passing this extension together with BD-675 and BD-607 satisfies BD-109's restore-activation fence lift" is recorded at BD-142 (a descendant), not as evidence for BD-608. BD-608.05 records its own arm only.
  - Question for the lead: the parent lists the conditional strong-separation slice as part of BD-608. Default used (BD-608.07): a branch child that records the OPEN-OWN-100 state. Under the cooperative default it lists the OS arm deferred and never PASS, and the second slice is built only if the owner rules for strong separation.
BD-122: 9 children (BD-122.01–.09: fc-bd-122-qdp.1–.9); coverage complete (all three Done-when clauses; acceptance items 1–7; the three gate-table rows; COVERAGE_CLOSURE rows OPEN-DATA-15 and RISK-12 in BD-122.05, with RISK-12 in its Purpose, both cited again in .07 and .08); contain --check passes
  - Proposal: G-DATA-03's audit record is a `fchem-ledger` entry (§50.0; acceptance item 6), but BD-084 is neither an ancestor nor a descendant of BD-122. Add the BD-084 edge or amend §50.0. Default used: BD-122.08 writes the record under `docs/delivery/gates/` [U] and marks the ledger entries "cited when BD-084 closes".
  - Note: RISK-12 routes licence doubt to quarantine under OPEN-OWN-13, whose owners (BD-071, BD-139, BD-174 and BD-550) are all unrelated to BD-122. BD-122.05 applies OPEN-OWN-13's defaults through BD-052.03's quarantine (an ancestor) and never resolves the item. BD-121, an out-of-scope owner (G-DATA-14), is unrelated. BD-125 and BD-134 are descendants, and UA-17 is an upstream ask.
  - Note: BD-122 has no crate of its own (budget: "Data-lead work through `fchem-pack`"). Its code children carry crate:fchem-packs, matching the e2e `crate` = `fchem-packs` and BD-121's precedent, and the audit runs as a `fchem-pack` subcommand [U: default `audit-lineage`].
  - Question: the plan names no refusal code for a sample drawn or edited after the audit starts, nor for a corpus used for ER-E1 before its audit. Default used (BD-122.01 and .04): a non-zero exit with `outcome` = `refused` and the reason, and no new FCHEM code minted [U].
  - Question: regimes, sample size and the Bicerano and van Krevelen root lists are [U]. Defaults used: the manifest's declared families (§14.3's classifier for PolyMetriX), 50 per regime as registered (C137's example), and curated root `SourceWorkId` lists recorded with the audit (BD-122.01 and .02). MD-derived labels are counted on their own line under INV-DATA-03 (BD-122.04) [U].
BD-140: 10 children (BD-140.01–.10: fc-bd-140-eoqp.1–.10); coverage complete (2 of 2 Done-when clauses; acceptance items 1–7; the six asks' status records in three fallback-family children (UA-01/-11, UA-05/-06, UA-09/-10); the KILL-SUB-05 fallback record citing BD-127's emitter receipts; the four gate-table arms one child each; COVERAGE_CLOSURE checked, no row owned by BD-140); contain --check passes
  - Question for the lead: the plan names no location for the status and KILL-SUB-05 records [U]. Default used: `docs/delivery/`, beside BD-012's ask records (BD-012.01's default).
  - Note: "two quarters" is read from BD-012.02's clock record (its default: a quarter is three calendar months). BD-140.01 does not re-derive it.
- BD-110: 6 children (BD-110.01–.06: fc-bd-110-e00.1–.6); coverage complete (every Done-when clause; acceptance items 1–12; all five arm rows; all five failure-mode rows); no coverage-closure rows; the G-WK-06 record goes in `docs/delivery/` as the parent states; contain --check passes.
  - Note: BD-082 (G-WK-01 admission) is UNRELATED to BD-110, and the parent puts it out of scope. The live-worker arm reads whether a G-WK-01 PASS record exists and fails closed: it writes a qualification receipt until one does (BD-110.04), so nothing waits on BD-082.
BD-141: 17 children (BD-141.01–.17: fc-bd-141-r7lw.1–.17); coverage complete (5 of 5 Done-when clauses; acceptance items 1–9; all 32 COVERAGE_CLOSURE rows with Owner = BD-141, each in a by-name golden-case table with its K, §29.6 and §0.3 line evidence, mapped in the Decomposition's body items); contain --check passes
  - Rows → children: FCHEM-FORM-ACHIEVED-STATE-AS-ACTION and FCHEM-PROT-METHOD-POOL → BD-141.10; FCHEM-REF-101…105 and -201…205 → BD-141.11 (10); FCHEM-REF-301, -302, -304 and -401…406 → BD-141.12 (9); FCHEM-REF-501…503, -505, -506 and -840…845 → BD-141.13 (11).
  - Note: §29.6 counts 6 named and 32 numeric aliases. BD-141 owns 2 named and 30 numeric rows; FCHEM-REF-303, FCHEM-REF-850 and the other four named aliases are named by other beads. BD-141.09's round-trip property still covers all 38.
  - Question for the lead: the generator's input form is unstated (the plan says only "generated from the §29.6 tables") [U]. Default used (BD-141.01): parse the tables read-only from the plan file at the pinned revision.
  - Question for the lead: Appendix K "is regenerated from the same tables". Default used (BD-141.02): the catalogue reports any difference from App. K, with the tables governing; regenerating App. K stays a plan-integration step, because this bead never edits the plan.
  - Question for the lead: the plan does not say which component renders `robot-docs`, where the alias parser lives, the scan scope for "emitters", or the paths of the generated files [U]. Defaults used: the `xtask` generator emits a checked-in `robot-docs` listing (BD-141.03); BD-108's typed refusal parser (BD-141.09); claim-path crates plus checked-in transcripts (BD-141.06); `docs/` (BD-141.02, BD-141.14).
  - Question for the lead: the status-document update at M1 (§0.2 item 7 is now met by `fchem --json`, no longer by `xtask journey`) is an inference [U]. Default used: stated in BD-141.14 step 5.
- BD-111: 7 children (BD-111.01–.07: fc-bd-111-p8k.1–.7); coverage complete (all four findings, each with its planted fixture and honest control; acceptance items 1–9; all four failure-mode rows); no coverage-closure rows; contain --check passes.
BD-610: 12 children (BD-610.01–.12: fc-bd-610-wug.1–.12); coverage complete (every Done-when clause; acceptance items 1–15; the six gate-table rows; no COVERAGE_CLOSURE row names BD-610 as owner (recounted)); contain --check passes
  - Proposal: G-VV-101's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names the registry and BD-084 is neither an ancestor nor a descendant of BD-610. Add the BD-084 edge or amend §50.0. Default used: BD-610.11 writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
  - Note: BD-600.03 already types the three status fields and BD-600.07 keeps `Pending` and `NotApplicable` from counting as `CriterionMet`. BD-610.02 applies both to every gate, kill and branch record and adds the `UNMEASURED-KILLED` and `MEASURED-MISS` checks, without redefining the fields.
  - Note: the out-of-scope owners BD-123, BD-143, BD-153, BD-175 and BD-311 are all descendants, so no wait is needed. BD-148, BD-169, BD-190, BD-353 and BD-400 appear only as spec records. BD-123 applies BD-610.10's output; that hand-off is recorded.
  - Question: the scope tuple's encodings, the `--consequences` event syntax, the one-law fixture's law and the rule-7 recompute tolerance are [U]. Defaults used: plain strings in the plan's own terms (BD-610.01), `dataset:<id>` or `law:<id>` (BD-610.05), a law in `plan/spec/` with at least two dependents and one adjacent non-dependent (BD-610.07), and 10⁻⁴ (BD-610.08).
BD-123: 5 children (BD-123.01–.05: fc-bd-123-9lu.1–.5); coverage complete (all three Done-when clauses; acceptance items 1–8; COVERAGE_CLOSURE row BET-05 (recounted: 1 row) in BD-123.03, with BET-05 in its Purpose and its falsifier outcome and response recorded); contain --check passes
  - Note: this is a record bead with no code, so its children are kinds record, owner-ruling and receipt. The out-of-scope owners BD-143, BD-193 and BD-155 are descendants. Re-dating slipped rows is a later owner ruling. The data searches (BD-014, BD-015, BD-073) and the owner packet (BD-001) are ancestors.
  - Question: the plan gives no `schedule.toml` change, and no per-row computation, under the "series found" and "lab funded" branches. Default used (BD-123.02 and .04): neither is made, and the record says so [U]. The ADR number and path are [U]; the default is the next free App. J number.
BD-185: 11 children (BD-185.01–.11: fc-bd-185-kj94.1–.11); coverage complete (8 of 8 Done-when clauses; acceptance items 1–11; the four gate-table arms one child each; all four failure-mode rows; no COVERAGE_CLOSURE row names BD-185 as owner (recounted)); contain --check passes
  - Note: BD-084 is UNRELATED to BD-185, but the parent names no `fchem-ledger` gate record, so no edge is needed. BD-089's rate-refusal count is read after BD-089 closes (BD-185.05); BD-089 is an ancestor.
  - Question for the lead: the lag and broadening term forms are not fixed by the plan [U]. Default used (BD-185.01): each term vanishes at zero scan rate, and its uncertainty is a named instrument source never folded into material numbers.
  - Question: the locations of the card, the pre-run registration, the rate-refusal count and the KILL-GYM-04 record, and the run harness path, are [U]. Defaults used: the card beside BD-088's DSC cards; the records in `docs/delivery/`; the harness under `fchem-protocol`'s tests.
  - Question: no journey directory is named for BET-20 [U]. Default used (BD-185.04): `journey` = null with the fixture in `stage`. The plan names no PD id for KILL-GYM-04's arms [U].
BD-112: 8 children (BD-112.01–.08: fc-bd-112-20n.1–.8); coverage complete (every Done-when clause; acceptance items 1–9; all three arm rows; all five failure-mode rows); no coverage-closure rows; contain --check passes.
  - Note: the lossless M0 import is BD-084.09's (BD-084 is an ancestor). BD-112.02 runs it at the switch and checks the digests; it does not write a second importer. BD-112.01 builds on BD-108.08's `journey run`, which BD-108 left to be canonicalized here.
BD-124: 7 children (BD-124.01–.07: fc-bd-124-5pv.1–.7); coverage complete (all three Done-when clauses; acceptance items 1–9; the PD-548 arm; COVERAGE_CLOSURE row RISK-07 (recounted: 1 row) in BD-124.05); contain --check passes
  - Proposal: G-DATA-18's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-124. Add the BD-084 edge or amend §50.0. Default used: BD-124.05 writes `gate_evidence` and marks the ledger entry "cited when BD-084 closes".
  - Proposal: RISK-07's COVERAGE_CLOSURE row asks the record to cite BD-123's month-3 branch, but BD-123 is unrelated to BD-124. Add a BD-123 → BD-124 edge or drop the citation. Default used (BD-124.05): cite BD-123's ADR by digest once it exists, and otherwise record "month-3 branch record not yet closed" [U].
  - Question: RISK-07 says to confirm the Estimated ceiling is stated "in every output", but no check over other beads' outputs is named. Default used (BD-124.05): this bead's own outputs only (the record, the alert and the JSON-lines line) [U].
  - Note: BD-559 and BD-560 (the admission path), BD-600 and BD-610 (which type the rule-7 fields) are unrelated out-of-scope owners. As the parent says, the record uses the plan's lists as written, and an item with no audit record is excluded (fail closed). BD-125 and BD-142 are descendants. The counter's crate is [U]; the default is `fchem-packs` with a `fchem-pack` subcommand, so BD-124.01–.04 carry crate:fchem-packs.
BD-126: 9 children (BD-126.01–.09: fc-bd-126-7ww.1–.9); coverage complete (all three Done-when clauses; acceptance items 1–8; the three gate-table rows; no COVERAGE_CLOSURE row names BD-126 as owner (recounted)); contain --check passes
  - Proposal: the three gate records are due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-126. Add the BD-084 edge or amend §50.0. Default used: BD-126.08 writes `gate_evidence` and marks the ledger entries "cited when BD-084 closes".
  - Question: the plan does not say where an ER-V consumer reads the lint's verdict before refusing `FCHEM-CLM-UNSTATED-UNCERTAINTY`. Default used (BD-126.03): the lint records the card as refused-for-ER-V in its pack record, and consumers call a `fchem-packs` admissibility check that returns the refusal [U]. The key registry's file location is also [U] (BD-126.02).
  - Note: BD-453 (G-ID-04's scope arms) is a descendant, and BD-453.07 extends BD-126.08's G-ID-04 entry. BD-165 and BD-191 (M2 cards) are descendants. BD-452, an out-of-scope owner, is unrelated, so a Note is all it needs.
BD-193: 10 children (BD-193.01–.10: fc-bd-193-wn2t.1–.10); coverage complete (9 of 9 Done-when clauses; acceptance items 1–11; the three gate-table rows (two planted designs and the honest design) one child each; all six failure-mode rows; no COVERAGE_CLOSURE row names BD-193 as owner (recounted)); contain --check passes
  - Note: BD-116 (the SR1b/SR2 providers) is UNRELATED to BD-193, and the parent says this bead reads none of their outputs, so no wait is needed. BD-155 (K1 at month 9) is a descendant and reads the disposition. BD-084 is UNRELATED, but the parent names no `fchem-ledger` gate record.
  - Question for the lead: the parent says only R∅/NULL-0 and NULL-1 exist at M1 (ADR-016.4). Default used (BD-193.03): the sealed record names the arms BD-155 will run, with NULL-2 and NULL-R [U] at month 6.
  - Question: the plan names no PD id for the overlap-collapse and late-delivery arms, and no location for the design and disposition records or module for the unit builder [U]. Defaults used: fixture names `all-pairs-8`, `late-delivery` and `feasible-disjoint` (BD-193.06–.08); the records beside BD-123's branch ADR; `journey` = null except the `J0-network` e2e (`J-B-01`, BD-193.09).
BD-300: 13 children (BD-300.01–.13: fc-bd-300-1dys.1–.13); coverage complete (9 of 9 Done-when clauses; acceptance items 1–11; the four gate-table arms one child each; all five failure-mode rows; no COVERAGE_CLOSURE row names BD-300 as owner (recounted)); contain --check passes
  - Note: BD-125 (MVC-0) is UNRELATED, and the parent says the trace uses no MVC-0 data (BD-300.01). BD-136 is UNRELATED, and the parent says its M1 activation does not wait for the trace. BD-451 is UNRELATED; the trace reads grants through BD-450 (an ancestor). BD-142, BD-302 and BD-309 are descendants; the contract-change arm (BD-300.09) files any forced change against the owning bead.
  - Note: BD-084 is an ancestor, but the parent names no gate record of its own; the `trace-0` receipt goes through BD-112's `fchem journey run` into `fchem-ledger` (BD-300.11).
  - Question for the lead: the plan does not list which links are worker-evaluated [U]. Default used (BD-300.03): a link is worker-evaluated if and only if its producing stage calls the worker; the list is stated in BD-300.12's branch record.
  - Question: the boundary record's home is not named [U]. Default used (BD-300.02): a view in the trace's integration-test code, building each answer from the owning contract's public API, with no new store. Per-link file names, fixture paths and the branch record's location are [U]. The plan names no runtime refusal code for PD-146 [U]; its arms fail the integration test.
BD-182: 9 children (BD-182.01–.09: fc-bd-182-xnk.1–.9); coverage complete (every Done-when clause; acceptance items 1–13; all three arm rows; all six failure-mode rows); no coverage-closure rows; the CG3-01 canonical-SMILES arm goes in BD-063's `gate_evidence` form (BD-063 is an ancestor), so BD-084, which is unrelated, is not needed; contain --check passes.
BD-453: 8 children (BD-453.01–.08: fc-bd-453-piz.1–.8); coverage complete (all five Done-when clauses; acceptance items 1–11; the four gate-table rows (same-lab vs arbitrary-lab, σ_R decomposition, shared calibration, bracket); no COVERAGE_CLOSURE row names BD-453 as owner (recounted)); contain --check passes
  - Proposal: G-ID-04's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-453. Add the BD-084 edge or amend §50.0. Default used: BD-453.07 extends the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
  - Note: BD-453.07 extends BD-126.08's G-ID-04 entry with the four scope arms, so the record combines the lint arm and the scope arms, as the parent asks. BD-126 and BD-452 (out-of-scope owners) are ancestors, so no wait is needed; BD-559, BD-560 and BD-125 (MVC-0 admission) are descendants.
  - Question: no OPEN item fixes the `SigmaSource`, `TransferCondition` and `CalibrationRegime` encodings, or how the model is made mandatory on an anchor or reference `ObservationRef` [U]. Defaults used (BD-453.01): an enum per type naming the plan's cases, with the source text kept; a constructor that requires the model.
  - Question: the bracket's form is not fixed (OPEN-ID-04) [U]. Default used (BD-453.03): the declared interval with the source of its bounds. The plan gives no rule for a σ_R < σ_r input [U]; default used (BD-453.02): refuse, since the square root is undefined. Module and test file paths are [U].
BD-559: 9 children (BD-559.01–.09: fc-bd-559-r1j.1–.9); coverage complete (all seven Done-when clauses; acceptance items 1–11; the three gate-table arms (a)–(c) one child each; no COVERAGE_CLOSURE row names BD-559 as owner (recounted)); contain --check passes
  - Proposal: G-DATA-98's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-559. Add the BD-084 edge or amend §50.0. Default used: BD-559.08 writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
  - Note: BD-453, BD-555, BD-121, BD-452 and BD-057 are ancestors, so BD-559.01 and BD-559.03 depend on their children directly. BD-560 (the `TargetAudit`, G-DATA-99) and BD-125 (the MVC-0 freeze), the out-of-scope owners, are descendants, so no wait is needed; the e2e reads a bead-owned fixture manifest in the MVC-0 schema, as the parent says (§56.0 rule 3).
  - Question: the plan names no refusal code for pooling without a registered model [U]. Default used (BD-559.03): a typed `refused` outcome naming the missing registration, with no new FCHEM code minted. No OPEN item fixes the hierarchical model's functional form [U]; default used: no pooled uncertainty is emitted unless a registered model exists.
  - Question: the plan names no PD id or fixture for arm (c) [U]; the fixture name is local (BD-559.06). B5's anchor values in the fixture manifest stay [U] until curated (§34.3; BD-559.07). Module and test file paths are [U].
BD-401: 9 children (BD-401.01–.09: fc-bd-401-tly.1–.9); coverage complete (every Done-when clause; acceptance items 1–15; all five arm rows; all eight failure-mode rows); no coverage-closure rows; contain --check passes.
  - Correction (in the parent's Decomposition): the parent puts the G-RUNG-63 and G-VV-CG2-06 gate records in `fchem-ledger` (§50.0; item 13), but BD-084 is UNRELATED to BD-401. BD-401.09 writes both records in BD-063's `gate_evidence` form under `docs/delivery/`, and their ledger entries are cited when BD-084 closes. Proposal: an edge BD-401 → BD-084, or a §50.0 amendment.
  - Note: BD-117 (G-RUNG-06) and BD-125 (MVC-0 seal) are UNRELATED and out of scope. The e2e uses a bead-owned wedge-1A fixture and computes no holdout score, so nothing waits on them.
  - Question for the lead: which second-order method the isomer fixture uses is open [U]. Default used (BD-401.06): a second-order test card the repository may hold under OPEN-OWN-13's default.
BD-114: 9 children (BD-114.01–.09: fc-bd-114-45p.1–.9); coverage complete (every Done-when clause; acceptance items 1–15; all four arm rows; all eight failure-mode rows); coverage-closure row 91 (NS-05) → BD-114.08 (the polyol screen: Rank-only beside R∅ and NULL-0, out-of-domain refused and kept in the denominator, nothing into `data/chemdb`) and BD-114.07 (the 10,000-candidate one-run TARGET), citing §5 L796, L864-875, §3 L699 and §56.4 L13944; contain --check passes.
  - Correction (in the parent's Decomposition): the gate and benchmark records go in `fchem-ledger` from M1 (§50.0), but BD-084 is UNRELATED. They are written in BD-063's `gate_evidence` form under `docs/delivery/`, and their ledger entries are cited when BD-084 closes. Proposal: an edge BD-114 → BD-084, or a §50.0 amendment.
  - Correction (NS-05 row): NULL-0 is BD-091's, and BD-091 is UNRELATED. BD-114.08's output records name the nulls they stand beside; the null scores are cited when BD-091 closes, and BD-133 (a descendant) scores the screens beside NULL-0 in `WEDGE-1A`. Proposal: an edge BD-114 → BD-091, or confirm the hand-off. NS-05's family-scoped `RankGrant` waits on G-RUNG-06 (BD-117, UNRELATED): outputs carry `PriorUse` only, and the grant is cited when BD-117 closes.
  - Question for the lead: the size of the NS-05 polyol fixture is unstated [U]. Default used (BD-114.08): a few hundred candidates, matching the scenario's "hundreds of SMILES strings"; the 10,000-candidate run is BD-114.07's throughput TARGET.
BD-560: 10 children (BD-560.01–.10: fc-bd-560-821.1–.10); coverage complete (all eight Done-when clauses; acceptance items 1–12; the four gate-table rows (Palle 2023 tautology, dependence group, shared T, leakage); all six failure-mode rows; no COVERAGE_CLOSURE row names BD-560 as owner (recounted)); contain --check passes
  - Proposal: G-DATA-99's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-560. Add the BD-084 edge or amend §50.0. Default used: BD-560.09 writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
  - Note: BD-555, BD-559, BD-452, BD-453, BD-057, BD-121, BD-018 and BD-561 (the Palle 2023 eligibility report) are ancestors. BD-456 (`ScoringTarget`, M2) and BD-125 (the MVC-0 freeze) are descendants, so no wait is needed; BD-560.05 refuses latent targets as observations until BD-456 lands, as the parent says.
  - Question: the Palle 2023 per-ratio values are "available upon request" and are not in the plan [U]. Default used (BD-560.06): the `palle-2023` fixture encodes the series' dependency graph with the §34.7 closed-form values (10 MPa at 400 K), is labelled synthetic, and never invents the paper's values.
  - Question: no OPEN item fixes the census's `stage` value [U]. Default used (BD-560.08): the J0-network stage that lists the target in `journey.toml`, and where none does, the line says so and the target stays uncounted. The month-2 desk audit's owner is [U] (a data-lead record, as the parent says); module and test file paths are [U].
BD-142: 16 children (BD-142.01–.16: fc-bd-142-vjyv.1–.16); coverage complete (12 of 12 Done-when clauses; acceptance items 1–15; rows 1–9; all nine gate-table arms (G-ID-90 (b) in BD-142.10, the other eight in BD-142.14 and BD-142.15); all four failure-mode rows; no COVERAGE_CLOSURE row names BD-142 as owner (recounted)); contain --check passes
  - Note: BD-084 is an ancestor, so BD-142.01 commits the G-WEDGE-01 record to `fchem-ledger` through BD-084's `ReceiptStore` (single writer `fchemd`, BD-109) in BD-063's `gate_evidence` form, rendered under `docs/delivery/` for §56.0 rule 1 [U: name; default `docs/delivery/G-WEDGE-01.md`].
  - Note: BD-142.11 records BD-109's restore-activation fence lift (BD-675.09 + BD-607.11's PD-485 + BD-608.05's PD-486). The lift is recorded only when all three restore arms pass; otherwise the fence stays in force, with each missing arm's owner, date and acquisition. `rel` reports the children BD-608.05, BD-110.06 and BD-111.07 as UNRELATED, because it follows plan-bead edges only. They are children of the ancestors BD-608, BD-110 and BD-111, so they are valid deps: BD-608.05 → BD-142.11, BD-110.06 → BD-142.02, BD-111.07 → BD-142.01.
  - Note: RISK-23 (owner WP-37) and the §1.6, §37.0 and §40.0 EXEMPT claim-ceiling rows are carried as notes in BD-142.13's Purpose, not as owned rows. BD-174 is UNRELATED, as the parent states; BD-400, BD-403, BD-404, BD-143, BD-180 and BD-311 are descendants.
  - Proposal: four hand-offs that ancestors' plan rows place "at BD-142" are not in BD-142's own row. Add them to BD-142's Done-when, or name another M1 owner downstream of both sides. Defaults used: each is recorded in its child.
    - BD-554's `JointLaw` adoption into `fchem-claim::budget`'s source graph (BD-142.08; [U] mechanism, listed open if absent, never PASS).
    - BD-556's `Downgraded` passport rendering under G-GYM-15 (BD-142.08).
    - BD-452's `J0-touch` composition recorded with G-CLM-73 (BD-142.08).
    - BD-118's G-RUNG-10 post-receipt cost publication (BD-142.09).
  - Proposal: F-E2's scorer is ambiguous. BD-124 puts "Scoring F-E2 … BD-142" out of its scope; BD-130.12 says BD-135 delivers row 6; BD-142's row-6 producers are BD-124, BD-130 and BD-082, and BD-142 puts re-running gates out of scope. Name the scorer in §37.5 row 6 or BD-142's row. Default used (BD-142.02): on the admitted path with ≥ 5 benchmarks, F-E2 is scored once here through BD-130's J-A-01 chain [U procedure]; otherwise it is unscored with the benchmarks sealed.
  - Question: the gate-arm fixture names, the live-check commands and the manifest-generation invocation are [U]. Defaults used: named fixtures (BD-142.10, .14, .15); the owners' own check commands at the closing revision (BD-142.08, .09); `xtask plan check` (BD-600) for the gate-ID lists (BD-142.05).
BD-143: 9 children (BD-143.01–.09: fc-bd-143-slff.1–.09); coverage complete (7 of 7 Done-when clauses; acceptance items 1–7; both gate-table rows (projection check in BD-143.07, G-SUB-05 in BD-143.03); all five failure-mode rows; no COVERAGE_CLOSURE row names BD-143 as owner (recounted)); contain --check passes
  - Note: BD-143 cites BD-142.04 (branch) and BD-142.13 (defaults), children of its ancestor BD-142. Hand-off: BD-123.04 slips the scoped rows in `schedule.toml` under the freeze branch; BD-143.02 marks slipped exactly their closure and opens the rest. BD-306, BD-178, BD-180, BD-153, BD-352 and BD-400 are descendants, so nothing waits. BD-084 is an ancestor, but the parent names `docs/delivery/` for its records and no `fchem-ledger` gate record.
  - Question for the lead: the manifest and phase-review file names are [U]. Defaults used: a deterministic, versioned name citing BD-143 and the active branches, parsed by BD-003's checker before any M2 bead starts (BD-143.05); the phase review under `docs/delivery/` (BD-143.08).
  - Question: the plan does not say what BD-143 does on the ordinary graph with no freeze. Default used (BD-143.04, BD-143.05): record that no freeze projection and no branch manifest apply; the projection check still runs on the ordinary graph. A disagreement between BD-142's and BD-123's records refuses the selection (BD-143.01) [U].
BD-350: 9 children (BD-350.01–.09: fc-bd-350-uth.1–.9); coverage complete (every Done-when clause; acceptance items 1–13; all six arm rows; all eight failure-mode rows); no coverage-closure rows; contain --check passes.
  - Correction (in the parent's Decomposition): BD-048.01 already landed the `SlotSemantics` types (with a reserved `Tensor` variant), and BD-048.04 the equal-semantics check with no registered conversions at M0. BD-350.01 makes the field mandatory and BD-350.03 adds the registered-conversion path; neither redefines the types.
  - Correction: the gate records go in `fchem-ledger` from M1 (§50.0), but BD-084 and BD-063 are both UNRELATED to BD-350. BD-350.09 writes each record under `docs/delivery/` with value, artefact, commit and date, and their ledger entries are cited when BD-084 closes. Proposal: an edge BD-350 → BD-084, or a §50.0 amendment.
  - Note: BD-450 (`grant()`), BD-117 (G-RUNG-06) and BD-115 are UNRELATED. The parent puts them out of scope or says no grant code is needed, so nothing waits on them.
BD-125: 12 children (BD-125.01–.12: fc-bd-125-6fz.1–.12); coverage complete (all five Done-when clauses; acceptance items 1–8; the two gate-table rows; all five failure-mode rows; no COVERAGE_CLOSURE row names BD-125 as owner (recounted)); contain --check passes
  - Proposal: G-DATA-09's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-125. Add the BD-084 edge or amend §50.0. Default used: BD-125.11 writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
  - Correction (in the Decomposition): acceptance item 8 says the close reason names "the CG2-02 record", but item 7 and the parent's Evidence section say this close reason never cites CG2-02 (the record is BD-136's, a dependent; §56.0 rule 1). Default used (BD-125.12, fail closed): the close reason names the sealed item 4 fixture set and its hashes instead, and says the CG2-02 record is BD-136's. Question for the lead: append a superseding acceptance item, or confirm that this default governs.
  - Note: BD-052, BD-056, BD-039, BD-073, BD-121, BD-122, BD-124, BD-453, BD-555, BD-559 and BD-560 are ancestors. BD-136 and BD-133 are descendants, so no wait is needed; BD-088 and BD-123 are unrelated, and the parent says neither is read.
  - Question: the plan names no PD id for the G-DATA-09 arms and no log of holdout reads [U]. Defaults used: fixture names `untyped-root`, `spread-as-uncertainty`, `unaudited-target`, `cut-group` and `unsealed-oracle` (BD-125.10); the seal date must precede every holdout read in the scoring logs, and a read with no log counts as before the seal (BD-125.09).
  - Question: B5's anchor values, the seal record's consumer list (`J0-touch`, `J0-network`, BD-133's coupon) and the manifest, split and record paths are [U]. Defaults used: no anchor value is written before two-key resolution (BD-125.01); all three consumers are listed, with any not yet built marked pending (BD-125.09); records are kept beside the MVC-0 manifest that BD-052.06 defines.
BD-557: 10 children (BD-557.01–.10: fc-bd-557-413.1–.10); coverage complete (all eight Done-when clauses; acceptance items 1–11; the two gate-table rows (G-DATA-02 amended, G-DATA-97); all six failure-mode rows; no COVERAGE_CLOSURE row names BD-557 as owner (recounted)); contain --check passes
  - Proposal: the G-DATA-02 amended-arm and G-DATA-97 records are due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-557. Add the BD-084 edge or amend §50.0. Default used: BD-557.09 extends BD-053.09's G-DATA-02 entry, writes the G-DATA-97 entry, and marks both ledger entries "cited when BD-084 closes".
  - Correction (in the Decomposition): the parent says `RightsRecord` purpose grants have no named owner [U], but BD-550 owns them (§33.7) and is an ancestor. Default used: BD-557.03 consults BD-550.02's purpose evaluation (`FCHEM-DATA-RIGHTS-PURPOSE`) and builds no rights logic.
  - Note: BD-053, BD-045, BD-555, BD-453, BD-452 and BD-052 are ancestors. BD-127, BD-556, BD-128 and BD-300 are descendants (out-of-scope owners and the trace-0 composer), so no wait is needed.
  - Question: the raw-DMA trace's fixtures and path, and the Prony and DSC receipts it uses, are [U] (WP-36's workflows are BD-128's, a dependent). Default used (BD-557.07): a bead-owned raw DMA fixture in the journey-directory schema, with bead-owned `FitReceipt` and `ExtractionReceipt` fixtures, and no fitter built here. Module and test file paths are [U].
BD-148: 10 children (BD-148.01–.10: fc-bd-148-uzm4.1–.10); coverage complete (every Done-when clause; acceptance items 1–8; all five arm rows; all six failure-mode rows; OPEN-OWN-14, OPEN-SUB-02, OPEN-WEDGE-07); no coverage-closure rows; contain --check passes.
  - Note: G-RUNG-61 admission of the scalar crystal-fraction reduction belongs to BD-400, which is UNRELATED. BD-148.04 fails closed (`FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`) until an admission record exists, which is cited when BD-400 closes.
  - Proposal: the cellular adapter's input `SlotSpec` IDs are registered under BD-303's Done-when, and BD-303 is UNRELATED; BD-148.03 consumes them, cited when BD-303 closes. Either add an edge BD-148 → BD-303 or confirm the fixture-id default.
BD-144: 14 children (BD-144.01–.14: fc-bd-144-h1oh.1–.14); coverage complete (9 of 9 Done-when clauses; acceptance items 1–9; all six gate-table rows (G-SUB-03 in BD-144.02, CG0-05 in BD-144.09, CG0-06 and CG2-80 in BD-144.10, CG0-07, CG0-09 (bridge) and CG2-07 in BD-144.11); all seven failure-mode rows; COVERAGE_CLOSURE: BD-144 owns 2 rows (recounted), both FCHEM-PROT-FH-NO-BRIDGE, L240 and L334 → BD-144.08 with the planted `local-fh-fit` and a χ-from-δ Rank control); contain --check passes
  - Note: BD-084 is an ancestor of BD-144, so BD-144.12 commits the six gate records through BD-084's `ReceiptStore` in BD-063's `gate_evidence` form. BD-178 (M2 activation), BD-146, BD-352 and BD-302 are descendants, so nothing waits on them; BD-301 is unrelated and is cited only for the OPEN-OWN-40 default. BD-131 is an ancestor and is a dep of the e2e (BD-144.13).
  - Question for the lead: the parent lists CG0-06 (d) ("Prony/open-system labelling") but names no test for it; §48.3 L11519 puts Prony E_i ≥ 0, τ_i > 0 with the Prony fit (§36.2 L8038) and asks open systems to use the full balance. Default used (BD-144.05 step 3): label Prony and open-system cases, never score them as closed-system passes [U].
  - Question: names the plan does not give are [U] with fail-closed defaults: the FH entry point (BD-144.08); the refusal for an unmeasured partition coefficient (a typed refusal naming the missing measurement, no new code minted; BD-144.08); module and fixture paths; the e2e card under `data/journeys/j-b-02-coating-refusal/` (BD-144.13); the simplex sampling rule (a fixed-seed uniform sample; BD-144.07).
BD-127: 11 children (BD-127.01–.11: fc-bd-127-p62.1–.11); coverage complete (all four Done-when clauses; acceptance items 1–9; the two gate-table rows; all five failure-mode rows; no COVERAGE_CLOSURE row names BD-127 as owner (recounted)); contain --check passes
  - Proposal: the G-DATA-16 and G-DATA-05 records are due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-127. Add the BD-084 edge or amend §50.0. Default used: BD-127.10 writes both registry entries (G-DATA-05 as its red OPEN-DATA-10 disposition until the BD-181 binary exists) and marks the ledger entries "cited when BD-084 closes".
  - Note: BD-052, BD-557, BD-075, BD-181, BD-016 and BD-550 are ancestors. BD-556 (`CompositeManifest`) and BD-140 are descendants, so BD-127.01 leaves `EmittedPack.manifest` empty for BD-556 to fill [U].
  - Question: the plan names no `FCHEM-*` code for a family-limit or grammar `EmitRefusal`, and no `J0-touch` stage for the cards [U]. Defaults used: a typed `EmitRefusal` variant naming the rule, with no new FCHEM code minted (BD-127.01); the `journey.toml` stage that lists the cards, and where none does, the line says so (BD-127.09). Module and test file paths are [U].
  - Fix (coordinator's log-field rule): BD-127.09's `bead` value is now its own ref, with the parent's `bead` (`BD-127`) span kept. Re-applied; contain --check passes.
BD-556: 9 children (BD-556.01–.09: fc-bd-556-dha.1–.9); coverage complete (all nine Done-when clauses; acceptance items 1–10; the three gate-table rows; all four failure-mode rows; no COVERAGE_CLOSURE row names BD-556 as owner (recounted)); contain --check passes
  - Proposal: G-DATA-92's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-556. Add the BD-084 edge or amend §50.0. Default used: BD-556.08 writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
  - Note: BD-127, BD-052, BD-557 and BD-450 (`grant()`, so a downgrade only withdraws) are ancestors. BD-142 (the passport form, G-GYM-15) is a descendant. BD-100, the passport, is unrelated, as the parent says, so BD-556.07 checks the view record only.
  - Question: the extension schema contents and the first supported schema pairs are [U]. Defaults used: each extension is an opaque, versioned payload with a schema id, digested whole (BD-556.01); only the identity pair at each extension's first schema version is listed, and every other pair refuses (BD-556.04). The Prony fixture path and the module paths are [U].
  - Fix (coordinator's log-field rule): BD-556.07's `bead` value is its own ref, with the parent's `bead` (`BD-556`) span kept.
BD-149: 12 children (BD-149.01–.12: fc-bd-149-jn56.1–.12); coverage complete (every Done-when clause, including the D-009 unopened-row form; acceptance items 1–8; all three arm rows; all six failure-mode rows; both OPEN defaults); no coverage-closure rows; contain --check passes.
  - Note: there are two close forms. BD-149.01 reads BD-143's record. On the unopened form, BD-149.02 records the D-009 deferral and BD-149.03–.11 close on that record. Each codec child (.05–.08) lands only if the naming consumer names its format, and otherwise records "not landed".
  - Question: `FCHEM-IO-*-UNSUPPORTED` is a §51.1 pattern with no minted §29.6 code [U]. Default (the parent's): refuse with the nearest registered format code, and record the KILL-PORT-03 freeze at the phase review.
BD-128: 11 children (BD-128.01–.11: fc-bd-128-22d.1–.11); coverage complete (all five Done-when clauses; acceptance items 1–12; the seven fixture-table rows ((i)–(iv), (b)–(d)); all six failure-mode rows; no COVERAGE_CLOSURE row names BD-128 as owner (recounted)); contain --check passes
  - Proposal: G-DATA-12's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-128. Add the BD-084 edge or amend §50.0. Default used: BD-128.10 writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
  - Note: BD-088, BD-052, BD-557, BD-126, BD-046 (`fchem-claim`), BD-085 (`fchem-protocol`) and BD-450 are ancestors. BD-142, BD-165, BD-132 (J-B-03's DMA stage), BD-400 and BD-506 are descendants. BD-127 (emission), an out-of-scope owner, is unrelated, so a Note is all it needs. The G-VV-CG0-06 and CG0-10 gates belong to §48.3's owners; BD-128.02 only runs their checks.
  - Question: the KK check's entry point, the TTS collapse metric and fixture (iv)'s `CompatibilityTolerance` are [U]. Defaults used: the fitter runs the §48.3 KK check on every card it emits and refuses `FCHEM-PROT-KK-FAIL` on failure (BD-128.02); with no registered metric, a TTS request refuses `FCHEM-PROT-TTS-INVALID` (BD-128.04); the fixture registers its tolerance before the fit, and a fit with no registered tolerance refuses (BD-128.07).
  - Question: the J0-touch DSC stage name, the owners of the later §36 workflows and the module and test paths are [U]. Default used (BD-128.09): the `journey.toml` stage that lists the DSC extraction. BD-128.09's `bead` value follows the log-field rule (its own ref, with the parent's `bead` (`BD-128`) span kept).
BD-150: 10 children (BD-150.01–.10: fc-bd-150-h0ds.1–.10); coverage complete (every Done-when clause; acceptance items 1–7; all four arm rows; all four failure-mode rows; OPEN-SUB-101 and both [U] defaults); no coverage-closure rows; contain --check passes.
  - Note: BD-084 is an ancestor, so BD-150.10 commits the G-SUB-104 restore receipt and the CG4-01 record directly. The FD-17 rev is [U] (App. F `7579d6a82`); the default is the parent's: pin only a rev that passes G-SUB-01, -02 and -10 through the §41.6 PR.
BD-454: 10 children (BD-454.01–.10: fc-bd-454-fmvl.1–.10); coverage complete (all seven Done-when clauses; acceptance items 1–9; the G-ID-70 table's three rows; all four failure-mode rows; both COVERAGE_CLOSURE rows owned by BD-454 (recounted: 2): FCHEM-ID-SOURCE-AMBIGUOUS → BD-454.04 and FCHEM-ID-JOINT-SUPPORT → BD-454.05, each with its planted test and the §7.6, §8.1 and §29.6 evidence); contain --check passes
  - Proposal: G-ID-70's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-454. Add the BD-084 edge or amend §50.0. Default used: BD-454.09 writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
  - Note: BD-042, BD-043, BD-053, BD-055, BD-017, BD-018, BD-450 and BD-452 are ancestors. BD-142 (it verifies the digest on `ProtocolCard`s) is a descendant. BD-086 (`ProtocolCard`), BD-453 (`MeasurementModel`) and BD-350 (`SlotSemantics`) are unrelated, so BD-454.01 holds `operator` only as a `MeasurementOperatorRef` and never dereferences it, and BD-454.02 exports the digest without touching `ProtocolCard`.
  - Note: G-ID-70's software-revision arm has no planted defect in the plan; PD-176 is the gate's only planted defect, so that arm is honest-only (BD-454.07).
  - Question: the encodings of `PopulationScale`, `InterventionSpec` and `TargetCondition` are [U]. Default used (BD-454.01): each is a closed enum or record over the plan's listed cases, and an unlisted case is refused. OPEN-ID-03 defaults to local method-named keys; OPEN-ID-01 makes `heating_rate` mandatory (BD-454.03).
  - Question: the card-selection entry point for FCHEM-ID-SOURCE-AMBIGUOUS and the meaning of "joint support" for FCHEM-ID-JOINT-SUPPORT are [U]. Defaults used: the `fchem-registry` query that resolves a key to its card (BD-454.04); only a record that holds every requested axis value together counts as joint support (BD-454.05). Module and test paths are [U] with defaults named in each child.
  - BD-454.08's `bead` value follows the log-field rule (its own ref, with the parent's `bead` (`BD-454`) span kept).
BD-558: 10 children (BD-558.01–.10: fc-bd-558-keky.1–.10); coverage complete (every Done-when clause, including the BD-143 edge; acceptance items 1–8; all five arm rows; all six failure-mode rows; OPEN-DATA-93 and the three [U] defaults); no coverage-closure rows; contain --check passes.
  - Note: the physical native+CSV parity arm (BD-558.08) is recorded deferred, with owner, date and acquisition, until licence-clean physical files are held. It is never `PASS` on the Shadow sheet. The refusal arms (BD-558.07) run on synthetic inputs either way.
  - Question: no PD ids exist for G-DATA-96 in App. K, and the vendor formats and the rescaling tolerance are [U]. Defaults (the parent's): one documented, licence-clean native format per instrument, and no looser than CG3-04's 4 ulp.
BD-145: 15 children (BD-145.01–.15: fc-bd-145-zjco.1–.15); coverage complete (11 of 11 Done-when clauses; acceptance items 1–9; all five gate-table rows (G-RUNG-04 and G-VV-CG3-08 in BD-145.10, CG0-08 and CG0-10 in BD-145.11, CG0-80 (i)/(ii) in BD-145.12); all seven failure-mode rows; no COVERAGE_CLOSURE row names BD-145 as owner (recounted)); contain --check passes
  - Note: BD-084 is an ancestor of BD-145, so BD-145.13 commits the six records (G-RUNG-04, CG3-08, CG0-08, CG0-10, CG0-80, KILL-RUNG-06) through BD-084's `ReceiptStore`. §51's G-RUNG-04 row also lists CG3-05, which is BD-165's (a descendant), so the record lists it as BD-165's. BD-094 (`fchem-gym`) is an ancestor and a dep of the row child. BD-148 is unrelated and is cited only as out of scope.
  - Proposal: the parent's J-A-03 default adopts "the directory name and `INDEX.toml` id that `BD-170` … registers", but BD-170 is a descendant and closes after BD-145, so there is nothing to adopt yet. Either name the J-A-03 foam-body directory in §37.2, or let BD-145 register it and BD-170 adopt it. Default used (BD-145.14): a bead-owned fixture in the `data/journeys/<id>/` schema, name [U], with no directory invented.
  - Question for the lead: G-RUNG-04's plants have no PD ID ([U] in the parent). Default used (BD-145.10): fixtures `enthalpy-imbalance` and `me-outside-hs` [U names]. Also [U]: the source of the J-A product density range for KILL-RUNG-06 (BD-145.04 default: declared with the query or fixture; a missing range refuses); the outcome for Onsager inputs outside scope (BD-145.09 default: a typed out-of-scope result, never a pass); slot ids and module paths.
BD-562: 9 children (BD-562.01–.09: fc-bd-562-7c7b.1–.9); coverage complete (every Done-when clause, including the BD-143 edge; acceptance items 1–7; both arm rows; all three failure-mode rows; the [U] solver default); coverage closure: row 148 (ADR-096) goes to BD-562.01, .03 and .04, citing App. J L15496, §13.4 and K L16258; contain --check passes.
  - Note: BD-460 (the general `AmbiguitySet`, G-CLM-74) is UNRELATED and out of scope per the parent. BD-562.04 applies §11.3's labelling rule to its own verdicts and waits on nothing. BD-084 is an ancestor, so BD-562.09 commits the G-ID-91 record directly.
BD-146: 13 children (BD-146.01–.13: fc-bd-146-81wy.1–.13); coverage complete (7 of 7 Done-when clauses; acceptance items 1–8; all three gate-table rows (G-DUR-01 in BD-146.08, G-RUNG-65 M2 arms in BD-146.09, G-WEDGE-02 row 6 schema part in BD-146.10); all seven failure-mode rows; COVERAGE_CLOSURE: BD-146 owns 1 row (recounted), OPEN-WEDGE-05 at L166 → BD-146.04, with every probe-tack verdict labelled "instrumental tack"); contain --check passes
  - Note: BD-084 is an ancestor of BD-146, so BD-146.11 commits the G-DUR-01 and G-RUNG-65 records through BD-084's `ReceiptStore`. G-WEDGE-02 is BD-180's and M2 activation is BD-178's, both descendants, so BD-146.11 cites the row-6 arm output for BD-180 and waits on neither. BD-094 (`fchem-gym`), BD-066 and BD-131 are ancestors; BD-145 is unrelated.
  - Question for the lead: INV-DUR-01's enforcement is "Type; xtask renderer grep" (§9.8 L2029), but no bead owns the grep. Default used (BD-146.03, crates fchem-durability and xtask): this bead adds it, failing on a `ServiceLife` type or on "service life" / "lifetime" outside refusal text [U]. Also [U]: the refusal for a perceived-stickiness request (BD-146.04 default: refuse naming the panel endpoint as a separate owner requirement, no new code minted); fixture names for the G-DUR-01 and row-6 plants (no PD IDs in the plan); slot paths and module names.
BD-151: 11 children (BD-151.01–.11: fc-bd-151-s309.1–.11); coverage complete (all six Done-when clauses; acceptance items 1–6; the gate table's three rows; all six failure-mode rows; the COVERAGE_CLOSURE row owned by BD-151 (recounted: 1): INV-DATA-11 → BD-151.05, with its planted tests and the §35.2 L7939, §29.7 L6561 and §56.5 L14080 evidence); contain --check passes
  - Note: BD-050, BD-084, BD-109, BD-150, BD-558, BD-608, BD-045, BD-453 and BD-018 are ancestors, so BD-151.10 writes the G-CLM-04 gate record to `fchem-ledger` directly (BD-084.07, BD-109.01) and no BD-084 proposal is needed. BD-455, BD-157, BD-167 and BD-191 are descendants. BD-168 (`fchem-mcp` parity) is unrelated, so the MCP-side refusal goes through the MCP principal of BD-608.03's one policy check.
  - Question: INV-DATA-11 names no refusal code for a lab observation missing its seal-bound `SpecimenRef`, `ProtocolId` or calibration reference. Default used (BD-151.05): the ingest refuses, names INV-DATA-11 and the missing field, and persists nothing. A missing raw-payload hash refuses `FCHEM-CLM-NO-RAW` (A7), and a literature value with no `ReportedEvent` or `EvaluatedReference` root refuses `FCHEM-DATA-ROLE-DESTINATION` (§36.8).
  - Question: the plan names no code for an unsealed `ObservationRef` (one of the gate table's planted defects). Default used (BD-151.04): it refuses before K-OBS with the code of the clause its seal lacks (`FCHEM-CLM-NO-RAW` or `FCHEM-CLM-SYNTHETIC-PROVENANCE`), and nothing is persisted.
  - Question: the e2e stage has no journey, and the mechanism that keeps the test-only fixture policy out of production builds, the module paths and the gate-record kind are [U]. Defaults used: the §56.0 non-journey rule with `stage` = `ingest.observation` (BD-151.09); a `#[cfg(test)]` constructor (BD-151.02); the paths named in each child; the gate-record kind §50.0 names (BD-151.10).
  - BD-151.09's `bead` value follows the log-field rule (its own ref, with the parent's `bead = "BD-151"` span kept).
BD-455: 11 children (BD-455.01–.11: fc-bd-455-159r.1–.11); coverage complete (all nine Done-when clauses; acceptance items 1–7; the gate table's row with its four planted defects; all four failure-mode rows; no COVERAGE_CLOSURE row names BD-455 as owner (recounted)); contain --check passes
  - Note: BD-151, BD-050, BD-066 (J-B-02), BD-084, BD-453, BD-558 and BD-018 are ancestors, so BD-455.10 appends the PD-122 arms to BD-151.10's G-CLM-04 `fchem-ledger` record and no BD-084 proposal is needed. BD-458 (`EvaluationThreatModel`, `G-GYM-70`) is a descendant. BD-157 (out of scope) is unrelated, so a Note is all it needs.
  - Question: the inner enum variant names of the three fields are [U], as the parent records. Default used (BD-455.01, applied in BD-455.02 and BD-455.03): every §7.2 A3/A6/A13 grade explicit, exhaustive matching, unknown variants denied. The encoding of the exposure posture in `EvaluationIndependence` is [U]. Default used (BD-455.03): a closed enum with unknown denied.
  - Question: the J-B-02 stage name for the observation ingest, the module and test paths, and the gate-record kind are [U]. Defaults used: the `journey.toml` stage that lists the ingest, else `observation-ingest`, with the line saying which (BD-455.09); the paths named in each child; the gate-record kind §50.0 names (BD-455.10).
  - BD-455.09's `bead` value follows the log-field rule (its own ref, with the parent's `bead = "BD-455"` span kept).
BD-147: 17 children (BD-147.01–.17: fc-bd-147-9kt9.1–.17); coverage complete (16 of 16 Done-when clauses; acceptance items 1–8; all six gate-table rows (G-DUR-02 in BD-147.11, G-DUR-03 and G-DUR-04 in BD-147.12, G-DUR-510 in BD-147.13, CG3-06 and CG4-02 in BD-147.14); all eight failure-mode rows; COVERAGE_CLOSURE: BD-147 owns 2 rows (recounted), FCHEM-DUR-EXTRAPOLATION at L232 and FCHEM-DUR-TOO-FEW-T at L233 → BD-147.05, with planted `above-range-ranking` and `two-point-arrhenius` fixtures and an in-range control); contain --check passes
  - Note: BD-084 is an ancestor of BD-147, so BD-147.15 commits the six records (with G-DUR-02's CGR-80 OC receipts) through BD-084's `ReceiptStore`. BD-505 and BD-029 are ancestors and are deps of BD-147.11 and BD-147.10. BD-172, BD-504 and BD-178 are descendants, so nothing waits on them. BD-156 is unrelated and is cited only for BD-172's live seal binding.
  - Proposal: the plan places `ForecastRegistrationRef`, `MechanismBankRef` and the seal-verification trait in L1 ("`fchem-claim`/`fchem-registry`", L1951), but no bead owns them, and BD-504 also cites them. Name one owner and one crate. Default used (BD-147.01, crates fchem-durability and fchem-claim): BD-147.01 defines them in `fchem-claim`, already a dependency of `fchem-durability` [U]; BD-504.01 and BD-504.02 depend on BD-147.01.
  - Question for the lead: CG4-02's plant is "`PD-35` analog for durability [U]" in the parent. Default used (BD-147.14): the same omitted-state defect on the durability checkpoint, fixture `omitted-rng-state`, with no new PD ID minted. Also [U]: the e2e fixture directory (BD-147.16 default: a bead-owned fixture in J-B-05's schema, naming left to BD-172); module names.
BD-504: 13 children (BD-504.01–.13: fc-bd-504-9l7w.1–.13); coverage complete (10 of 10 Done-when clauses; acceptance items 1–8; all five gate-arm rows ((a)/(b) and (d) in BD-504.08, (c) in BD-504.09, (e) in BD-504.10); all five failure-mode rows; no COVERAGE_CLOSURE row names BD-504 as owner (recounted)); contain --check passes
  - Note: BD-084 is an ancestor of BD-504, so BD-504.11 commits the G-DUR-80 record through BD-084's `ReceiptStore`. Deps on children of ancestors: BD-147.01 (L1 refs and types), BD-147.04 (C141 parameters), BD-147.05 (`FCHEM-DUR-BELOW-TESTED-T`), BD-146.03 (`FCHEM-DUR-SERVICE-LIFE` contract and the renderer grep the lint extends) and BD-059.03 (rule 14's structural check). BD-172 is a descendant; BD-156 and BD-178 are unrelated and are cited only.
  - Question for the lead: no bead owns detection of KILL-WEDGE-05. Default used (BD-504.03 step 4): the emission guard writes a typed Sev-0 event naming KILL-WEDGE-05 to the log and fails the run [U]. Also [U]: where the passport path's code lives (BD-504.05 default: BD-100's checker in `fchem-gym` calls `fchem-durability`'s conformance check, a downward edge; crates fchem-durability and fchem-gym); the registry data path rule 14 reads (BD-504.06); the L1 seal-trait fixture path; and the e2e fixture directory (naming left to BD-172).

## Coordinator notes

- Work split: cc_e2 decomposed its own beads directly and ran at most two subagents at once (lanes B and C), each
  given batches in table order. Each bead's line was appended as soon as it finished, so the log interleaves lanes;
  sub-bullets sit under the bead line written in the same append. The one stray line is flagged in BD-104's entry.
- Re-assignment: BD-148, BD-149, BD-150, BD-558 and BD-562 moved from lane C's queue to cc_e2, and BD-151 and BD-455
  from cc_e2's queue to lane B. Nothing was done twice.
- Log-field correction pass (DECOMPOSE_BRIEF.md "Log fields"): 17 children in 15 beads logged the parent's ref as
  `bead`. They were BD-104.02–.04, BD-105.06, BD-106.04, BD-108.11, BD-109.07, BD-110.05, BD-111.06, BD-112.07,
  BD-114.08, BD-182.08, BD-148.09, BD-350.08, BD-401.08, BD-560.08 and BD-608.06. All now log their own ref, and
  every bead was re-applied with `contain --check` passing. Lane B fixed BD-125, BD-557, BD-127 and BD-556 the same
  way. Where the parent's text has a backticked `bead = "BD-NNN"` span, the span is kept and marked as written as the
  child's own ref.
- Nothing was closed, deleted or forced. No parent-to-child `blocks` edge was added. No plan bead's id, title,
  Done-when, acceptance item 1 or plan-bead edges changed, and the plan was not edited.

## Proposals for the lead

39 entries, by bead in log order. Each is stated in full in that bead's entry above.

- BD-116: the parent's evidence says the gate records are "from M1 `fchem-ledger` entries (§50.0)", but the ledger's
  receipt store, BD-084 (row BD-083), is neither an ancestor nor a descendant of BD-116. BD-116.12 writes the record
  under `docs/delivery/`, and BD-116.13 marks the ledger entry "cited when BD-084 closes". Add the edge BD-116 →
  BD-084 to the §56.3 row (Dependencies "BD-115, BD-041, BD-350" → "BD-115, BD-041, BD-350, BD-084"), or state in
  §50.0 that an M1 gate record written before the ledger lands is a `docs/delivery/` record whose ledger entry
  follows. The same gap applies to every M1 gate-carrying bead outside BD-084's descendants.
- BD-117: as for BD-116, the parent's evidence says the G-RUNG-06 records are "From M1 … `fchem-ledger` entries
  (§50.0)", and BD-084 is unrelated to BD-117. BD-117.14 writes the record under `docs/delivery/` and BD-117.15 marks
  the ledger entry "cited when BD-084 closes". Add BD-084 to BD-117's §56.3 dependencies ("BD-048, BD-091" → "BD-048,
  BD-091, BD-084"), or adopt the single §50.0 amendment proposed under BD-116.
- BD-502: the parent's evidence names the G-CLM-06 gate record "in `fchem-ledger` from M1"; the ledger (BD-112) and
  activation (BD-136) are descendants of BD-502, so BD-502.07 writes the record in BD-063's `gate_evidence` form and
  records the hand-off; proposal: move the ledger-hosted G-CLM-06 record to BD-136 (§56.7 rule 3 pattern).
- BD-118: the G-RUNG-10 record is "From M1 … `fchem-ledger` entries (§50.0)", and BD-084 is unrelated to BD-118;
  BD-118.08 marks the ledger entry "cited when BD-084 closes". Same fix as under BD-116 (one §50.0 amendment, or
  BD-084 added to BD-118's dependencies "BD-082, BD-117" → "BD-082, BD-117, BD-084").
- BD-119: BD-119's Scope puts "Bonded terms, electrostatics and an all-atom force field" out of scope (BD-188, M2),
  and BD-188's §56.5 row lists "bonded terms (bonds, angles, torsions)" as its own work, but §17.3's pilot is "one
  PCM-relevant n-alkane liquid … united atom", and a TraPPE-UA n-alkane chain needs bonds, angles and torsions. Either
  BD-119's Done-when should read "United atom (with the UA bonded terms of the chosen n-alkane), no Coulomb, …", or
  §17.3 should state the pilot's chain model. Default used: BD-119.02 adds no bonded term and carries the [U].
- BD-505: the "Honest stochastic algorithm" arm names the CG2-61 harmonic sampler (BD-402) and the §10.3 betting
  monitor at the boundary (BD-159), both descendants of BD-505; BD-505.07 uses the honest 0.01 Bernoulli stream as the
  recorded equivalent and hands the arm off; proposal: move the betting-monitor honest arm to BD-159 (the CG2-61 arm
  is already BD-402's by the Done-when).
- BD-505: as for BD-502, the CGR-80 record "in `fchem-ledger` from M1" is written in BD-063's form; move the
  ledger-hosted record to BD-136.
- BD-134: the body says the scoring run goes "through the journey harness", but BD-096 (the harness move into
  `fchem-gym`) is UNRELATED to BD-134. Add the edge BD-134 → BD-096 if the run must use `fchem-gym`'s harness. Default
  used (BD-134.04): use whichever harness is the every-merge harness at the closing revision, and record which.
- BD-101: as for BD-502, the CGX-01, CGX-02 and G-GYM-03 records "in `fchem-ledger`" are written in BD-063's form by
  BD-101.13; move the ledger-hosted records to BD-136.
- BD-351: §43.4 rule 1 refuses a gate PASS on a continuum-backed result while the worker is unadmitted, and
  G-PROT-50's small-strain honest control evaluates GF-03 through BD-081's worker client, but BD-082 (G-WK-01) is
  UNRELATED to BD-351. Either add the edge BD-351 → BD-082, or rule that a verification fixture is not a
  continuum-backed claim. Default used (BD-351.06): under an unadmitted worker the strain check passes and is logged,
  the value refuses `FCHEM-WK-NOT-ADMITTED`, and the evaluated direction is listed deferred with the worker, cited
  when BD-082 closes, never PASS.
- BD-102: the parent's evidence names the G-GYM-13 record "in `fchem-ledger`" (§50.0); BD-112 (the ledger move) is
  UNRELATED to BD-102, so BD-102.06 writes the record in BD-063's form and marks its ledger copy "cited when BD-112
  closes"; proposal: add the plan edge BD-102 → BD-112, or rule that a BD-063-form record suffices until BD-112
  imports it.
- BD-120: §50.0 says gate records are `fchem-ledger` entries from M1 and acceptance item 8 asks for one, but BD-084
  (the ledger's receipt store) is neither an ancestor nor a descendant of BD-120. Add a BD-084 → BD-120 edge, or amend
  §50.0 so M1 gate records live under `docs/delivery/` until BD-084 closes. Default used: BD-120.10 writes the record
  under `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes" (same as BD-116, BD-117,
  BD-118).
- BD-451: G-CLM-71's M1 gate record is a `fchem-ledger` entry (§50.0), but BD-084 is neither an ancestor nor a
  descendant of BD-451. Add the BD-084 edge or amend §50.0. Default used: BD-451.10 writes the record under
  `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes".
- BD-104: BD-505 is UNRELATED to BD-104, yet the parent's default effect size for the G-GYM-10 power fixture is "the
  BD-505-registered OC values". BD-104.04 declares a fixture effect size and cites the BD-505 values when BD-505
  closes. Either add the edge BD-104 → BD-505, or rule that a declared fixture effect size suffices at M1.
- BD-452: G-CLM-73's gate record is a `fchem-ledger` entry (§50.0), but BD-084 is neither an ancestor nor a descendant
  of BD-452. Add the BD-084 edge or amend §50.0. Default used: BD-452.11 writes the record under
  `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes".
- BD-452: acceptance item 9 ("e2e: J0-touch/latent budget … driven directly until BD-067's stage reruns it; P1") is
  stale against the Done-when (beads R1, Phase C), which drives `fchem-claim::budget` directly on the
  `data/journeys/j-a-01-touch/` ingredient inputs and records the `J0-touch` composition at BD-142. Append a
  superseding acceptance item that names item 9. Default used: the Decomposition's Corrections paragraph records it,
  and BD-452.10 carries the Done-when text.
- BD-106: BD-102 is UNRELATED to BD-106, although the parent lists it as a transitive input (cumulative charging,
  `FCHEM-GYM-CHUNKING`). That is recorded in a Corrections paragraph. BD-106.06 marks the lineage-charge
  reconciliation (INV-GYM-18, G-GYM-13) "cited when BD-102 closes". Add the plan edge BD-106 → BD-102.
- BD-121: G-DATA-14's fixture-set record is a `fchem-ledger` entry (§50.0), but BD-084 is neither an ancestor nor a
  descendant of BD-121. Add the BD-084 edge or amend §50.0. Default used: BD-121.07 writes the record under
  `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes".
- BD-554: G-DATA-90's gate record is a `fchem-ledger` entry (§50.0), but BD-084 is neither an ancestor nor a
  descendant of BD-554. Add the BD-084 edge or amend §50.0. Default used: BD-554.10 writes the record under
  `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes".
- BD-555: G-DATA-91's gate record is a `fchem-ledger` entry (§50.0), but BD-084 is neither an ancestor nor a
  descendant of BD-555. Add the BD-084 edge or amend §50.0. Default used: BD-555.08 writes the record under
  `docs/delivery/gates/` [U] and marks the ledger entry "cited when BD-084 closes".
- BD-122: G-DATA-03's audit record is a `fchem-ledger` entry (§50.0; acceptance item 6), but BD-084 is neither an
  ancestor nor a descendant of BD-122. Add the BD-084 edge or amend §50.0. Default used: BD-122.08 writes the record
  under `docs/delivery/gates/` [U] and marks the ledger entries "cited when BD-084 closes".
- BD-610: G-VV-101's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names the
  registry and BD-084 is neither an ancestor nor a descendant of BD-610. Add the BD-084 edge or amend §50.0. Default
  used: BD-610.11 writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
- BD-124: G-DATA-18's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names
  `gate_evidence` and BD-084 is unrelated to BD-124. Add the BD-084 edge or amend §50.0. Default used: BD-124.05
  writes `gate_evidence` and marks the ledger entry "cited when BD-084 closes".
- BD-124: RISK-07's COVERAGE_CLOSURE row asks the record to cite BD-123's month-3 branch, but BD-123 is unrelated to
  BD-124. Add a BD-123 → BD-124 edge or drop the citation. Default used (BD-124.05): cite BD-123's ADR by digest once
  it exists, and otherwise record "month-3 branch record not yet closed" [U].
- BD-126: the three gate records are due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names
  `gate_evidence` and BD-084 is unrelated to BD-126. Add the BD-084 edge or amend §50.0. Default used: BD-126.08
  writes `gate_evidence` and marks the ledger entries "cited when BD-084 closes".
- BD-453: G-ID-04's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names
  `gate_evidence` and BD-084 is unrelated to BD-453. Add the BD-084 edge or amend §50.0. Default used: BD-453.07
  extends the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
- BD-559: G-DATA-98's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names
  `gate_evidence` and BD-084 is unrelated to BD-559. Add the BD-084 edge or amend §50.0. Default used: BD-559.08
  writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
- BD-560: G-DATA-99's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names
  `gate_evidence` and BD-084 is unrelated to BD-560. Add the BD-084 edge or amend §50.0. Default used: BD-560.09
  writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
- BD-142: four hand-offs that ancestors' plan rows place "at BD-142" are not in BD-142's own row. Add them to BD-142's
  Done-when, or name another M1 owner downstream of both sides. Defaults used: each is recorded in its child.
- BD-142: F-E2's scorer is ambiguous. BD-124 puts "Scoring F-E2 … BD-142" out of its scope; BD-130.12 says BD-135
  delivers row 6; BD-142's row-6 producers are BD-124, BD-130 and BD-082, and BD-142 puts re-running gates out of
  scope. Name the scorer in §37.5 row 6 or BD-142's row. Default used (BD-142.02): on the admitted path with ≥ 5
  benchmarks, F-E2 is scored once here through BD-130's J-A-01 chain [U procedure]; otherwise it is unscored with the
  benchmarks sealed.
- BD-125: G-DATA-09's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names
  `gate_evidence` and BD-084 is unrelated to BD-125. Add the BD-084 edge or amend §50.0. Default used: BD-125.11
  writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
- BD-557: the G-DATA-02 amended-arm and G-DATA-97 records are due at M1, when §50.0 puts gate records in
  `fchem-ledger`, but the parent names `gate_evidence` and BD-084 is unrelated to BD-557. Add the BD-084 edge or amend
  §50.0. Default used: BD-557.09 extends BD-053.09's G-DATA-02 entry, writes the G-DATA-97 entry, and marks both
  ledger entries "cited when BD-084 closes".
- BD-148: the cellular adapter's input `SlotSpec` IDs are registered under BD-303's Done-when, and BD-303 is
  UNRELATED; BD-148.03 consumes them, cited when BD-303 closes. Either add an edge BD-148 → BD-303 or confirm the
  fixture-id default.
- BD-127: the G-DATA-16 and G-DATA-05 records are due at M1, when §50.0 puts gate records in `fchem-ledger`, but the
  parent names `gate_evidence` and BD-084 is unrelated to BD-127. Add the BD-084 edge or amend §50.0. Default used:
  BD-127.10 writes both registry entries (G-DATA-05 as its red OPEN-DATA-10 disposition until the BD-181 binary
  exists) and marks the ledger entries "cited when BD-084 closes".
- BD-556: G-DATA-92's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names
  `gate_evidence` and BD-084 is unrelated to BD-556. Add the BD-084 edge or amend §50.0. Default used: BD-556.08
  writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
- BD-128: G-DATA-12's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names
  `gate_evidence` and BD-084 is unrelated to BD-128. Add the BD-084 edge or amend §50.0. Default used: BD-128.10
  writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
- BD-454: G-ID-70's record is due at M1, when §50.0 puts gate records in `fchem-ledger`, but the parent names
  `gate_evidence` and BD-084 is unrelated to BD-454. Add the BD-084 edge or amend §50.0. Default used: BD-454.09
  writes the registry `gate_evidence` entry and marks the ledger entry "cited when BD-084 closes".
- BD-145: the parent's J-A-03 default adopts "the directory name and `INDEX.toml` id that `BD-170` … registers", but
  BD-170 is a descendant and closes after BD-145, so there is nothing to adopt yet. Either name the J-A-03 foam-body
  directory in §37.2, or let BD-145 register it and BD-170 adopt it. Default used (BD-145.14): a bead-owned fixture in
  the `data/journeys/<id>/` schema, name [U], with no directory invented.
- BD-147: the plan places `ForecastRegistrationRef`, `MechanismBankRef` and the seal-verification trait in L1
  ("`fchem-claim`/`fchem-registry`", L1951), but no bead owns them, and BD-504 also cites them. Name one owner and one
  crate. Default used (BD-147.01, crates fchem-durability and fchem-claim): BD-147.01 defines them in `fchem-claim`,
  already a dependency of `fchem-durability` [U]; BD-504.01 and BD-504.02 depend on BD-147.01.

## Questions for the lead (fail-closed defaults in force)

103 entries, by bead in log order. Each is stated in full in that bead's entry above.

- BD-607: the stalled-sync G-GYM-100 arm needs a "registered bound" for the typed pending response; the plan says it
  is registered but not where. Default used (BD-607.09): registered in `fchem-gate-tolerances.toml` under CGR-05
  before the arm runs, as for G-SUB-09's handoff deadlines.
- BD-116: §15's outputs table lists a "dangling fraction" (and M_c), but BD-116's Done-when names neither, and no
  other bead names the dangling fraction. Default used: BD-116.04 emits M_c = ρ / ν_e and does not emit a dangling
  fraction at M1; reported here.
- BD-129: the plan names no `e2e` stage tags (or owner crates) for J-B-01 stages 4–6. Default used (BD-129.01): the
  §39.11 stage name in kebab case, recorded in `journey.toml` and the log.
- BD-129: stage 3 can evaluate the gel point and sol fraction while the bracket refuses `FCHEM-RUNG-PLATEAU-PREMISE`;
  the plan does not say how one `StageOutcome` encodes that. Default used (BD-129.02): the two values are emitted, no
  bracket value is, and the typed refusal is recorded on the receipt and in the log.
- BD-129: whether BD-129 updates BD-065's checked-in `transcript.jsonl` for the M1 stages is not stated. Default used
  (BD-129.08): update it in the same merge, so CI's transcript run matches.
- BD-129: §39.7 names TASK-J-B-01-01's foil ("ideal zero-sol network") but not its expected outcome. Default used
  (BD-129.04): the foil is evaluated and logged on every run, and never upgrades the task verdict.
- BD-131: §9.2 lists DUR0 at M0, but J-B-02's DUR0 structure screen has no owner crate before `fchem-durability` (M2,
  BD-146), and §39.11 gives the stage no first phase. Default used (BD-131.05): keep BD-066's declaration, `Absent`
  until `fchem-durability` exists, uncounted.
- BD-131: J-B-02's CLI alias is not stated (`fchem journey run J-B-02 --json` in the parent is marked [U]). Default
  used (BD-131.01): the `INDEX.toml` id or alias (BD-018); a missing alias is reported to BD-018, never invented.
- BD-117: the parent's evidence names "the e2e JSON-lines log digest and its journey receipt hash (§56.7 rule 4)", but
  the e2e is a fixture-provider integration test, and no composing journey bead for `J0-network` (BD-129, BD-131) is
  an ancestor. Default used: BD-117.13 records the `run` digest of its own e2e run as the receipt hash; the journey
  receipt proper is cited by the journey beads.
- BD-117: G-RUNG-06 arms (a) and (c), and the no-validity-record row, name no planted defect. Default used: BD-117.08
  plants a cost-in-validity evaluator, BD-117.10 a tie-revokes evaluator and BD-117.11 uses the arm (a) passing record
  as its admitting control, each marked [U], so both directions are live (CGR-06). Arm (c)'s realization defaults to
  the 35/37 vector for provider and null (the plan gives no numbers).
- BD-118: the parent leaves the check location [U] ("an `xtask` lint, a runtime check, or both"). Default used
  (BD-118.02): a runtime check through the single constructor of `WorkerCost`, which every publication surface must
  use for a worker-evaluated cost; no `xtask` lint is added unless ruled.
- BD-118: the parent has no `crate:` label and the plan names "rung crates + worker" as the owner, so the children
  carry no crate label and the module holding `WorkerCost` is [U] (default: where `UtilityComparison.cost` is built in
  `fchem-arena`, BD-117.04, reached by every surface).
- BD-132: the Done-when puts the out-of-band refusal before evaluation, but the band check the plan names is the
  worker's `LoweredModel::modulus_checked` (BD-079), and no crate is named for a pre-worker band check. Default used
  (BD-132.05): the stage computes the shifted band from the card's declared band and shift law as `shift_lowered`
  defines it, before the worker call; `modulus_checked` stays as the in-worker backstop, and a disagreement fails the
  stage.
- BD-132: G-WEDGE-01 row 3 pairs the DMA through-Tg refusal with "a virtual PROT-TACK-01" refusal; no owner of the
  tack half is named in BD-132's text. Default used (BD-132.08): BD-132 records only the DMA half and leaves the tack
  half to the exit record (BD-142).
- BD-119: the parent's gate table leaves PD-23 "[U whether run here]". Default used: BD-119.08 runs PD-23 as the
  integrator-order row's planted fixture (not as the CG1-05 register gate), so the row has both directions live
  (CGR-06); the Decomposition records this as an open-item default.
- BD-133: the plan does not say which method-keyed measured Tg the holdout rows carry, and a GC Tg meets measured Tg
  only through a registered transfer model (INV-RUNG-10). Default used (BD-133.01): record the key BD-125's curated
  rows carry, label the Tg metrics with it, and report it.
- BD-133: the plan does not name Spearman's tie rule. Default used (BD-133.02): average ranks, frozen in the
  pre-analysis before draws (DR-X3-11) and recorded.
- BD-133: where the attempt-policy guard lives is not given. Default used (BD-133.03): `fchem-gym`'s study path, since
  `FCHEM-GYM-CLUSTER-REUSE` [844] is a gym code.
- BD-402: OPEN-RUNG-17's default lets "probe engine code and unit and liveness tests (BD-119, BD-402)" land but
  withholds "production NVT/NPT density runs (BD-120)"; the multi-seed OC-envelope runs (500 and 200 seeds on harmonic
  and ideal-gas systems) are neither. Default used: BD-402.05 treats them as verification runs allowed under the
  default, never density runs.
- BD-402: the plan names `FCHEM-RUNG-ENSEMBLE-UNVERIFIED` but not the record a consumer reads to know a sampler
  passed. Default used: BD-402.09 writes a per-sampler status at the convention vector beside the pilot receipt ([U]
  name `CG2-61-pilot-passed`, else `Unverified`), read by BD-119.05's stage gate and by BD-120.
- BD-134: BD-125's PolyMetriX split is scaffold-grouped; the plan does not say it is also source-grouped, while §14.3
  requires a source- and scaffold-grouped split. Default used (BD-134.02): check both keys; a source on both sides
  blocks scoring and is reported to BD-125's owner, never re-split here.
- BD-134: the shuffle property's "declared tolerance" is [U]. Default used (BD-134.01): canonical row order before the
  solve gives a bit-identical fit (tolerance 0); any non-zero tolerance is declared in the sealed pre-analysis plan.
- BD-351: the order of the strain check and the worker-admission refusal is [U] in the body. Default used (BD-351.02):
  the strain check runs first, as in BD-132, so `FCHEM-PROT-STRAIN-DOMAIN` holds whatever the worker's admission
  state.
- BD-351: the location of the bead-owned J-A-04 fixture is not given. Default used (BD-351.08): `fchem-protocol`'s
  test fixtures, in `data/journeys/j-a-04/`'s schema, never inside `data/journeys/`, which is BD-186's.
- BD-120: the plan does not say whether BD-120 may close while the harness selects `withheld` (OPEN-RUNG-17
  unconfirmed before the month-6 end). Default used: it may not; BD-120.09 stays open and reruns the harness until
  confirmation or the month-6 end, when the `OperationallyBlocked` branch applies.
- BD-120: "Exactly one RULE 1.1 run" plus "retries charged" leaves open whether a retry after an infrastructure
  failure is the same run. Default used: retries are attempts of the one run, charged cumulatively to its lineage
  (BD-119.06); a second production run of the same G-RUNG-07 lineage is refused (BD-120.06; OPEN-OWN-02).
- BD-186: the plan does not state the order of the strain check and the admission check for J-A-04. Default used
  (BD-186.02): key, axis and strain checks first, then admission, then evaluation, as in BD-132 and BD-351.02.
- BD-186: the OPEN-OWN-11 effect on TASK-J-A-04-01 is marked [U for this stage]. Default used (BD-186.07): with X
  unset the task is `Indeterminate` with `FCHEM-GYM-THRESHOLD-UNSET` in every form, never upgraded.
- BD-103: the hostile set's path and seal format are [U]. Default used (BD-103.03): `data/hostile/v1/` with a BLAKE3
  manifest recorded before any discovery read.
- BD-103: G-GYM-11's "reference campaign" is not defined. Default used (BD-103.07): the M1 gap-ladder campaign on the
  same task under RULE 1.1.
- BD-451: the plan does not fix the seeded optimizer fixture's API or whether it ships behind a feature. Default used:
  BD-451.04 makes it a `#[cfg(any(test, feature = "fixtures"))]` function taking (model, frame, K, seed) [U].
- BD-135: the census's home is given as "`xtask`/the gym harness". Default used (BD-135.01): `xtask`, beside BD-068's
  `check-journey-coverage`, recorded.
- BD-135: KILL-WEDGE-06's action in §51.1 freezes "new crates and all [M] lanes", while the §39 month-6 calendar row
  says "all [F]/[M] lanes". Default used (BD-135.11): §51.1's wording, which the parent quotes; the discrepancy is
  reported here, not resolved.
- BD-135: the census record's location is not given. Default used (BD-135.11): `docs/delivery/` in BD-063's
  `gate_evidence` form, cited by BD-142; an unreadable admission record selects KILL-WK-03 counting (BD-135.04).
- BD-104: the plan names no refusal code for statistical promotion of a deterministic sensitivity receipt [U]. Default
  used (BD-104.04): the request fails and names the receipt kind.
- BD-136: the Done-when's branch rule lists the worker arms of CG1-01/03, CG2-01/02 and CG4-03/04, but CG3-05's owner
  row also names a worker arm over `TemperatureShift` (M1). Default used (BD-136.07): where that arm needs the worker
  and the worker is unadmitted, it follows BD-136.17's branch rule (deferred, never PASS).
- BD-136: BD-118's G-RUNG-10 record has no stated role in this Done-when [U]. Default used (BD-136.16): the activation
  report cites it but does not count it, and no arm is invented.
- BD-136: the plan names no M2 bead for the M2 arms of already-live rows (CG1-01, CG1-03, CG3-05; CG0-11's kinetic-MC
  CI clause). Default used (BD-136.03, .04, .07): each record lists those arms as M2, not evaluated here; BD-178 may
  be the natural owner.
- BD-106: the red-team agent, objective, budget, task subset and report location are all [U]. Defaults used: declared
  in the study body before the first study (BD-106.01); `J0-touch` and `J0-network` tasks (BD-106.04);
  `docs/delivery/red_team_m6.md` (BD-106.05).
- BD-121: G-DATA-14's fixture-set size is not fixed [U]. Default used: BD-121.06 uses at least three pairs per planted
  class and three honest pairs, all synthetic or T-OPEN.
- BD-137: no owner bead is named for redesigning planted sets after a KILL-VV-04 fire [U]. Default used (BD-137.03):
  the record hands the redesign to the owners in the affected gate row.
- BD-137: the plan does not fix where the audit and review records live [U]. Default used (BD-137.01/.03/.04/.05/.10):
  `docs/delivery/`, beside BD-063's CGR-08 records.
- BD-138: RISK-16's signal "rows `ungated` for two phases" has no defined window [U]. Default used (BD-138.03):
  `ungated` at both the M0 record (BD-063) and the M1 activation (BD-136), with the reading stated in the record.
- BD-138: the plan names no source for the CI accounting and no location for the report [U]. Default used
  (BD-138.04/.10): the CI system's job records by digest; `docs/delivery/`.
- BD-108: the child-exec entry point's selector, and its refusal when it is invoked outside the launcher, are [U].
  Default used (BD-108.09): a hidden subcommand checked against the launcher's spawn token, refused with the
  `FCHEM-SUB-*` code BD-183 names.
- BD-108: the plan does not say what the session capability is before BD-608 lands. Default used (BD-108.04): a static
  session record, fail-closed, with no `qual:admin` on a run session.
- BD-139: does the planted late-roster arm run only when OPEN-OWN-08 sets 36? The parent's Evidence makes it
  conditional; acceptance items 8 and 10 do not. Default used (BD-139.04): it runs under every outcome on fixture
  rosters with the fixture H stated, and reruns with the ruled H if the owner sets 36.
- BD-139: the plan names no home for the enrollment-deadline check at M1 [U] (`fchem-durability` opens at M2). Default
  used (BD-139.03): a standalone check with no crate claim and no durability claim until the lead names one.
- BD-139: the plan names no ADR directory or register location [U]. Default used: beside the existing ADR records,
  cited by digest.
- BD-555: the plan names neither the identities' domain tags nor the split builder's crate. Defaults used:
  `fchem.data.source-work.v1` and `fchem.data.measurement-event.v1` style tags (BD-555.01) [U], and the split builder
  in `fchem-packs`, with `fchem-vv` reading its splits (BD-555.04) [U].
- BD-555: BD-555.07's committed fixture contents. Default used: locators, digests and synthetic Tg rows over parsed
  structure ids, with no restricted byte in git [U].
- BD-608: the parent lists the conditional strong-separation slice as part of BD-608. Default used (BD-608.07): a
  branch child that records the OPEN-OWN-100 state. Under the cooperative default it lists the OS arm deferred and
  never PASS, and the second slice is built only if the owner rules for strong separation.
- BD-122: the plan names no refusal code for a sample drawn or edited after the audit starts, nor for a corpus used
  for ER-E1 before its audit. Default used (BD-122.01 and .04): a non-zero exit with `outcome` = `refused` and the
  reason, and no new FCHEM code minted [U].
- BD-122: regimes, sample size and the Bicerano and van Krevelen root lists are [U]. Defaults used: the manifest's
  declared families (§14.3's classifier for PolyMetriX), 50 per regime as registered (C137's example), and curated
  root `SourceWorkId` lists recorded with the audit (BD-122.01 and .02). MD-derived labels are counted on their own
  line under INV-DATA-03 (BD-122.04) [U].
- BD-140: the plan names no location for the status and KILL-SUB-05 records [U]. Default used: `docs/delivery/`,
  beside BD-012's ask records (BD-012.01's default).
- BD-141: the generator's input form is unstated (the plan says only "generated from the §29.6 tables") [U]. Default
  used (BD-141.01): parse the tables read-only from the plan file at the pinned revision.
- BD-141: Appendix K "is regenerated from the same tables". Default used (BD-141.02): the catalogue reports any
  difference from App. K, with the tables governing; regenerating App. K stays a plan-integration step, because this
  bead never edits the plan.
- BD-141: the plan does not say which component renders `robot-docs`, where the alias parser lives, the scan scope for
  "emitters", or the paths of the generated files [U]. Defaults used: the `xtask` generator emits a checked-in
  `robot-docs` listing (BD-141.03); BD-108's typed refusal parser (BD-141.09); claim-path crates plus checked-in
  transcripts (BD-141.06); `docs/` (BD-141.02, BD-141.14).
- BD-141: the status-document update at M1 (§0.2 item 7 is now met by `fchem --json`, no longer by `xtask journey`) is
  an inference [U]. Default used: stated in BD-141.14 step 5.
- BD-610: the scope tuple's encodings, the `--consequences` event syntax, the one-law fixture's law and the rule-7
  recompute tolerance are [U]. Defaults used: plain strings in the plan's own terms (BD-610.01), `dataset:<id>` or
  `law:<id>` (BD-610.05), a law in `plan/spec/` with at least two dependents and one adjacent non-dependent
  (BD-610.07), and 10⁻⁴ (BD-610.08).
- BD-123: the plan gives no `schedule.toml` change, and no per-row computation, under the "series found" and "lab
  funded" branches. Default used (BD-123.02 and .04): neither is made, and the record says so [U]. The ADR number and
  path are [U]; the default is the next free App. J number.
- BD-185: the lag and broadening term forms are not fixed by the plan [U]. Default used (BD-185.01): each term
  vanishes at zero scan rate, and its uncertainty is a named instrument source never folded into material numbers.
- BD-185: the locations of the card, the pre-run registration, the rate-refusal count and the KILL-GYM-04 record, and
  the run harness path, are [U]. Defaults used: the card beside BD-088's DSC cards; the records in `docs/delivery/`;
  the harness under `fchem-protocol`'s tests.
- BD-185: no journey directory is named for BET-20 [U]. Default used (BD-185.04): `journey` = null with the fixture in
  `stage`. The plan names no PD id for KILL-GYM-04's arms [U].
- BD-124: RISK-07 says to confirm the Estimated ceiling is stated "in every output", but no check over other beads'
  outputs is named. Default used (BD-124.05): this bead's own outputs only (the record, the alert and the JSON-lines
  line) [U].
- BD-126: the plan does not say where an ER-V consumer reads the lint's verdict before refusing
  `FCHEM-CLM-UNSTATED-UNCERTAINTY`. Default used (BD-126.03): the lint records the card as refused-for-ER-V in its
  pack record, and consumers call a `fchem-packs` admissibility check that returns the refusal [U]. The key registry's
  file location is also [U] (BD-126.02).
- BD-193: the parent says only R∅/NULL-0 and NULL-1 exist at M1 (ADR-016.4). Default used (BD-193.03): the sealed
  record names the arms BD-155 will run, with NULL-2 and NULL-R [U] at month 6.
- BD-193: the plan names no PD id for the overlap-collapse and late-delivery arms, and no location for the design and
  disposition records or module for the unit builder [U]. Defaults used: fixture names `all-pairs-8`, `late-delivery`
  and `feasible-disjoint` (BD-193.06–.08); the records beside BD-123's branch ADR; `journey` = null except the
  `J0-network` e2e (`J-B-01`, BD-193.09).
- BD-300: the plan does not list which links are worker-evaluated [U]. Default used (BD-300.03): a link is
  worker-evaluated if and only if its producing stage calls the worker; the list is stated in BD-300.12's branch
  record.
- BD-300: the boundary record's home is not named [U]. Default used (BD-300.02): a view in the trace's
  integration-test code, building each answer from the owning contract's public API, with no new store. Per-link file
  names, fixture paths and the branch record's location are [U]. The plan names no runtime refusal code for PD-146
  [U]; its arms fail the integration test.
- BD-453: no OPEN item fixes the `SigmaSource`, `TransferCondition` and `CalibrationRegime` encodings, or how the
  model is made mandatory on an anchor or reference `ObservationRef` [U]. Defaults used (BD-453.01): an enum per type
  naming the plan's cases, with the source text kept; a constructor that requires the model.
- BD-453: the bracket's form is not fixed (OPEN-ID-04) [U]. Default used (BD-453.03): the declared interval with the
  source of its bounds. The plan gives no rule for a σ_R < σ_r input [U]; default used (BD-453.02): refuse, since the
  square root is undefined. Module and test file paths are [U].
- BD-559: the plan names no refusal code for pooling without a registered model [U]. Default used (BD-559.03): a typed
  `refused` outcome naming the missing registration, with no new FCHEM code minted. No OPEN item fixes the
  hierarchical model's functional form [U]; default used: no pooled uncertainty is emitted unless a registered model
  exists.
- BD-559: the plan names no PD id or fixture for arm (c) [U]; the fixture name is local (BD-559.06). B5's anchor
  values in the fixture manifest stay [U] until curated (§34.3; BD-559.07). Module and test file paths are [U].
- BD-401: which second-order method the isomer fixture uses is open [U]. Default used (BD-401.06): a second-order test
  card the repository may hold under OPEN-OWN-13's default.
- BD-114: the size of the NS-05 polyol fixture is unstated [U]. Default used (BD-114.08): a few hundred candidates,
  matching the scenario's "hundreds of SMILES strings"; the 10,000-candidate run is BD-114.07's throughput TARGET.
- BD-560: the Palle 2023 per-ratio values are "available upon request" and are not in the plan [U]. Default used
  (BD-560.06): the `palle-2023` fixture encodes the series' dependency graph with the §34.7 closed-form values (10 MPa
  at 400 K), is labelled synthetic, and never invents the paper's values.
- BD-560: no OPEN item fixes the census's `stage` value [U]. Default used (BD-560.08): the J0-network stage that lists
  the target in `journey.toml`, and where none does, the line says so and the target stays uncounted. The month-2 desk
  audit's owner is [U] (a data-lead record, as the parent says); module and test file paths are [U].
- BD-142: the gate-arm fixture names, the live-check commands and the manifest-generation invocation are [U]. Defaults
  used: named fixtures (BD-142.10, .14, .15); the owners' own check commands at the closing revision (BD-142.08, .09);
  `xtask plan check` (BD-600) for the gate-ID lists (BD-142.05).
- BD-143: the manifest and phase-review file names are [U]. Defaults used: a deterministic, versioned name citing
  BD-143 and the active branches, parsed by BD-003's checker before any M2 bead starts (BD-143.05); the phase review
  under `docs/delivery/` (BD-143.08).
- BD-143: the plan does not say what BD-143 does on the ordinary graph with no freeze. Default used (BD-143.04,
  BD-143.05): record that no freeze projection and no branch manifest apply; the projection check still runs on the
  ordinary graph. A disagreement between BD-142's and BD-123's records refuses the selection (BD-143.01) [U].
- BD-125: the plan names no PD id for the G-DATA-09 arms and no log of holdout reads [U]. Defaults used: fixture names
  `untyped-root`, `spread-as-uncertainty`, `unaudited-target`, `cut-group` and `unsealed-oracle` (BD-125.10); the seal
  date must precede every holdout read in the scoring logs, and a read with no log counts as before the seal
  (BD-125.09).
- BD-125: B5's anchor values, the seal record's consumer list (`J0-touch`, `J0-network`, BD-133's coupon) and the
  manifest, split and record paths are [U]. Defaults used: no anchor value is written before two-key resolution
  (BD-125.01); all three consumers are listed, with any not yet built marked pending (BD-125.09); records are kept
  beside the MVC-0 manifest that BD-052.06 defines.
- BD-557: the raw-DMA trace's fixtures and path, and the Prony and DSC receipts it uses, are [U] (WP-36's workflows
  are BD-128's, a dependent). Default used (BD-557.07): a bead-owned raw DMA fixture in the journey-directory schema,
  with bead-owned `FitReceipt` and `ExtractionReceipt` fixtures, and no fitter built here. Module and test file paths
  are [U].
- BD-144: the parent lists CG0-06 (d) ("Prony/open-system labelling") but names no test for it; §48.3 L11519 puts
  Prony E_i ≥ 0, τ_i > 0 with the Prony fit (§36.2 L8038) and asks open systems to use the full balance. Default used
  (BD-144.05 step 3): label Prony and open-system cases, never score them as closed-system passes [U].
- BD-144: names the plan does not give are [U] with fail-closed defaults: the FH entry point (BD-144.08); the refusal
  for an unmeasured partition coefficient (a typed refusal naming the missing measurement, no new code minted;
  BD-144.08); module and fixture paths; the e2e card under `data/journeys/j-b-02-coating-refusal/` (BD-144.13); the
  simplex sampling rule (a fixed-seed uniform sample; BD-144.07).
- BD-127: the plan names no `FCHEM-*` code for a family-limit or grammar `EmitRefusal`, and no `J0-touch` stage for
  the cards [U]. Defaults used: a typed `EmitRefusal` variant naming the rule, with no new FCHEM code minted
  (BD-127.01); the `journey.toml` stage that lists the cards, and where none does, the line says so (BD-127.09).
  Module and test file paths are [U].
- BD-556: the extension schema contents and the first supported schema pairs are [U]. Defaults used: each extension is
  an opaque, versioned payload with a schema id, digested whole (BD-556.01); only the identity pair at each
  extension's first schema version is listed, and every other pair refuses (BD-556.04). The Prony fixture path and the
  module paths are [U].
- BD-149: `FCHEM-IO-*-UNSUPPORTED` is a §51.1 pattern with no minted §29.6 code [U]. Default (the parent's): refuse
  with the nearest registered format code, and record the KILL-PORT-03 freeze at the phase review.
- BD-128: the KK check's entry point, the TTS collapse metric and fixture (iv)'s `CompatibilityTolerance` are [U].
  Defaults used: the fitter runs the §48.3 KK check on every card it emits and refuses `FCHEM-PROT-KK-FAIL` on failure
  (BD-128.02); with no registered metric, a TTS request refuses `FCHEM-PROT-TTS-INVALID` (BD-128.04); the fixture
  registers its tolerance before the fit, and a fit with no registered tolerance refuses (BD-128.07).
- BD-128: the J0-touch DSC stage name, the owners of the later §36 workflows and the module and test paths are [U].
  Default used (BD-128.09): the `journey.toml` stage that lists the DSC extraction. BD-128.09's `bead` value follows
  the log-field rule (its own ref, with the parent's `bead` (`BD-128`) span kept).
- BD-454: the encodings of `PopulationScale`, `InterventionSpec` and `TargetCondition` are [U]. Default used
  (BD-454.01): each is a closed enum or record over the plan's listed cases, and an unlisted case is refused.
  OPEN-ID-03 defaults to local method-named keys; OPEN-ID-01 makes `heating_rate` mandatory (BD-454.03).
- BD-454: the card-selection entry point for FCHEM-ID-SOURCE-AMBIGUOUS and the meaning of "joint support" for
  FCHEM-ID-JOINT-SUPPORT are [U]. Defaults used: the `fchem-registry` query that resolves a key to its card
  (BD-454.04); only a record that holds every requested axis value together counts as joint support (BD-454.05).
  Module and test paths are [U] with defaults named in each child.
- BD-558: no PD ids exist for G-DATA-96 in App. K, and the vendor formats and the rescaling tolerance are [U].
  Defaults (the parent's): one documented, licence-clean native format per instrument, and no looser than CG3-04's 4
  ulp.
- BD-145: G-RUNG-04's plants have no PD ID ([U] in the parent). Default used (BD-145.10): fixtures
  `enthalpy-imbalance` and `me-outside-hs` [U names]. Also [U]: the source of the J-A product density range for
  KILL-RUNG-06 (BD-145.04 default: declared with the query or fixture; a missing range refuses); the outcome for
  Onsager inputs outside scope (BD-145.09 default: a typed out-of-scope result, never a pass); slot ids and module
  paths.
- BD-146: INV-DUR-01's enforcement is "Type; xtask renderer grep" (§9.8 L2029), but no bead owns the grep. Default
  used (BD-146.03, crates fchem-durability and xtask): this bead adds it, failing on a `ServiceLife` type or on
  "service life" / "lifetime" outside refusal text [U]. Also [U]: the refusal for a perceived-stickiness request
  (BD-146.04 default: refuse naming the panel endpoint as a separate owner requirement, no new code minted); fixture
  names for the G-DUR-01 and row-6 plants (no PD IDs in the plan); slot paths and module names.
- BD-151: INV-DATA-11 names no refusal code for a lab observation missing its seal-bound `SpecimenRef`, `ProtocolId`
  or calibration reference. Default used (BD-151.05): the ingest refuses, names INV-DATA-11 and the missing field, and
  persists nothing. A missing raw-payload hash refuses `FCHEM-CLM-NO-RAW` (A7), and a literature value with no
  `ReportedEvent` or `EvaluatedReference` root refuses `FCHEM-DATA-ROLE-DESTINATION` (§36.8).
- BD-151: the plan names no code for an unsealed `ObservationRef` (one of the gate table's planted defects). Default
  used (BD-151.04): it refuses before K-OBS with the code of the clause its seal lacks (`FCHEM-CLM-NO-RAW` or
  `FCHEM-CLM-SYNTHETIC-PROVENANCE`), and nothing is persisted.
- BD-151: the e2e stage has no journey, and the mechanism that keeps the test-only fixture policy out of production
  builds, the module paths and the gate-record kind are [U]. Defaults used: the §56.0 non-journey rule with `stage` =
  `ingest.observation` (BD-151.09); a `#[cfg(test)]` constructor (BD-151.02); the paths named in each child; the
  gate-record kind §50.0 names (BD-151.10).
- BD-455: the inner enum variant names of the three fields are [U], as the parent records. Default used (BD-455.01,
  applied in BD-455.02 and BD-455.03): every §7.2 A3/A6/A13 grade explicit, exhaustive matching, unknown variants
  denied. The encoding of the exposure posture in `EvaluationIndependence` is [U]. Default used (BD-455.03): a closed
  enum with unknown denied.
- BD-455: the J-B-02 stage name for the observation ingest, the module and test paths, and the gate-record kind are
  [U]. Defaults used: the `journey.toml` stage that lists the ingest, else `observation-ingest`, with the line saying
  which (BD-455.09); the paths named in each child; the gate-record kind §50.0 names (BD-455.10).
- BD-147: CG4-02's plant is "`PD-35` analog for durability [U]" in the parent. Default used (BD-147.14): the same
  omitted-state defect on the durability checkpoint, fixture `omitted-rng-state`, with no new PD ID minted. Also [U]:
  the e2e fixture directory (BD-147.16 default: a bead-owned fixture in J-B-05's schema, naming left to BD-172);
  module names.
- BD-504: no bead owns detection of KILL-WEDGE-05. Default used (BD-504.03 step 4): the emission guard writes a typed
  Sev-0 event naming KILL-WEDGE-05 to the log and fails the run [U]. Also [U]: where the passport path's code lives
  (BD-504.05 default: BD-100's checker in `fchem-gym` calls `fchem-durability`'s conformance check, a downward edge;
  crates fchem-durability and fchem-gym); the registry data path rule 14 reads (BD-504.06); the L1 seal-trait fixture
  path; and the e2e fixture directory (naming left to BD-172).

## Round-end checks (2026-11-29)

- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: "issues by kind:
  child 2275, fw 49, fwchild 381, plan 258, wp 41"; "plan: 258 beads, 689 edges; br: 3004 issues, 689 blocks edges
  between BD issues". It printed VERIFY FAILED only on 17 lines of the expected form "has children, so it must be an
  epic, is feature". Those beads are BD-127, BD-128, BD-144, BD-145, BD-146, BD-147, BD-148, BD-149, BD-150, BD-151,
  BD-454, BD-455, BD-504, BD-556, BD-557, BD-558 and BD-562. All were decomposed after the last `nest`, which per
  DECOMPOSE_BRIEF.md is the lead's job: the lead's `import_beads.py nest` makes them epics. No other verify line.
- `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: "lint: 258 beads; 258
  pass; 0 still skeletons; 0 with problems"; "lint (hierarchy): 303 of 258 plan beads decomposed; 2656 children; 0
  with problems". The count includes the FW containers.
- `br dep cycles --json`: `"cycles":[]`, `"count":0`.
- Partition: all 84 beads of `planning/beads/partitions/D1b_cc_e2.txt` are logged above, each once, and each passed
  `contain --check` before it was logged.

PASS BEADS D1b cc_e2 DONE
