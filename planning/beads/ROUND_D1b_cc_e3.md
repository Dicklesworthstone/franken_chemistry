# Round D1b, agent cc_e3: decomposition

Brief: `planning/beads/DECOMPOSE_BRIEF.md` (including the lead's updates of 2026-11-29: no parent-to-child edge,
close-out `kind:receipt`, quote rules verbatim, evidence owned outside the ancestry, and process step 1's
`planning/beads/COVERAGE_CLOSURE.md` rows), with the plan-fidelity rules of `planning/beads/BEADS_BRIEF.md`.
Model: Claude Opus 5.5 (Claude Code). Started 2026-11-29.

Method: one spec file per plan bead, applied by a scratch helper (adapted from cc_e1's) that, before any write,
checks child numbering, the Decomposition table both ways, the starred headings, the acceptance count, the kind
labels (close-out `kind:receipt`), every edge against the parent's ancestry, the close-out's direct edges to every
sibling, wrapped code spans, and the lead's `contain_missing` on the parent as it will be. It then creates the
children with `br create --parent` (no parent-to-child edge), inserts the Decomposition section above the verbatim
Done-when with `br update --description-file` (never `--force`), appends the notes line, and runs `contain --check`,
`verify` and `lint`. `verify` reports "has children, so it must be an epic" for each decomposed parent until the
lead runs `import_beads.py nest`; that line is expected.

Baseline before any write: verify OK (258 beads, 689 edges, 426 issues); lint 258 pass; 10 of 258 decomposed, 81
children.

## Partition

`planning/beads/partitions/D1b_cc_e3.txt`, 61 plan beads in table order: BD-152, BD-153, BD-154, BD-501, BD-460,
BD-155, BD-156, BD-157, BD-458, BD-459, BD-158, BD-500, BD-456, BD-159, BD-160, BD-161, BD-503, BD-162, BD-506,
BD-163, BD-164, BD-457, BD-165, BD-166, BD-167, BD-168, BD-400, BD-169, BD-170, BD-171, BD-353, BD-190, BD-191,
BD-352, BD-354, BD-403, BD-404, BD-172, BD-173, BD-188, BD-189, BD-174, BD-175, BD-176, BD-187, BD-184, BD-177,
BD-178, BD-179, BD-301, BD-306, BD-302, BD-303, BD-304, BD-305, BD-307, BD-308, BD-309, BD-310, BD-311, BD-180.

Work split (at most two subagents at once): slice A, rows 1–21 (BD-152 … BD-164), cc_e3 itself; slice B, rows 22–41
(BD-457 … BD-189), subagent cc_e3b; slice C, rows 42–60 (BD-174 … BD-311), subagent cc_e3c; row 61 (BD-180, the M2
exit) cc_e3 last. Lines below are appended as each bead finishes, so they are in finishing order, tagged by slice.

## Beads, appended as each is finished

BD-152: 11 children (BD-152.01–.11; fc-bd-152-ukt7.1–.11); coverage complete (6 of 6 clauses; COVERAGE_CLOSURE rows PROT-AGE-04, PROT-SORP-02, FCHEM-PROT-NOT-EQUILIBRATED carried in .05, .07, .03/.07); contain --check passes
BD-457 [B]: 8 children (BD-457.01–.08; fc-bd-457-enya.1–.8); coverage complete (9 of 9 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-174 [C]: 11 children (BD-174.01–.11; fc-bd-174-9162.1–.11); coverage complete (7 of 7 clauses; COVERAGE_CLOSURE rows W5, §21.1 carried in .06); contain --check passes
BD-153 [A]: 12 children (BD-153.01–.12; fc-bd-153-snyv.1–.12); coverage complete (9 of 9 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-165 [B]: 10 children (BD-165.01–.10; fc-bd-165-gulq.1–.10); coverage complete (7 of 7 clauses; WP-32 §38.4 G′-row routing cited in .05); contain --check passes
BD-154 [A]: 9 children (BD-154.01–.09; fc-bd-154-wqel.1–.9); coverage complete (6 of 6 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-175 [C]: 10 children (BD-175.01–.10; fc-bd-175-zoev.1–.10); coverage complete (8 of 8 clauses; COVERAGE_CLOSURE rows §18.2, NONGOAL-06 carried in .03, .06); contain --check passes
BD-166 [B]: 6 children (BD-166.01–.06; fc-bd-166-0gvm.1–.6); coverage complete (5 of 5 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-501 [A]: 10 children (BD-501.01–.10; fc-bd-501-s1p3.1–.10); coverage complete (10 of 10 clauses; COVERAGE_CLOSURE row ADR-081 is owned by BD-503 and names BD-501 only as an arm owner, noted in the Decomposition); contain --check passes
BD-167 [B]: 9 children (BD-167.01–.09; fc-bd-167-w62m.1–.9); coverage complete (7 of 7 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-176 [C]: 10 children (BD-176.01–.10; fc-bd-176-wn9y.1–.10); coverage complete (3 of 3 clauses; no COVERAGE_CLOSURE rows); contain --check passes
BD-460 [A]: 7 children (BD-460.01–.07; fc-bd-460-snrh.1–.7); coverage complete (6 of 6 clauses; COVERAGE_CLOSURE rows naming BD-460 are owned by BD-456 (ADR-074) and FW-21 (PD-436); the G-GYM-511 deferral is recorded in .07); contain --check passes
BD-168 [B]: 12 children (BD-168.01–.12; fc-bd-168-ypcv.1–.12); coverage complete (7 of 7 clauses; COVERAGE_CLOSURE row OPEN-GYM-07 carried in .03, .10); contain --check passes
BD-187 [C]: 8 children (BD-187.01–.08; fc-bd-187-ca5r.1–.8); coverage complete (7 of 7 clauses; COVERAGE_CLOSURE rows NS-08 carried in .06, §38.4 cited in .03, .04, .06); contain --check passes
BD-155 [A]: 7 children (BD-155.01–.07; fc-bd-155-f3cp.1–.7); coverage complete (8 of 8 clauses; COVERAGE_CLOSURE rows OPEN-RUNG-14, RISK-08 carried in .03, RISK-08 also in .07); contain --check passes
BD-156 [A]: 8 children (BD-156.01–.08; fc-bd-156-ygmj.1–.8); coverage complete (6 of 6 clauses; COVERAGE_CLOSURE rows BET-23, RISK-15, FCHEM-CLM-NO-TIME-WITNESS carried in .03/.04, .04, .04); contain --check passes
BD-184 [C]: 11 children (BD-184.01–.11; fc-bd-184-4zq5.1–.11); coverage complete (7 of 7 clauses; COVERAGE_CLOSURE rows naming BD-184 are EXEMPT orientation rows); contain --check passes
BD-400 [B]: 13 children (BD-400.01–.13; fc-bd-400-3n6m.1–.13); coverage complete (17 of 17 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-157 [A]: 8 children (BD-157.01–.08; fc-bd-157-zgfm.1–.8); coverage complete (6 of 6 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-169 [B]: 11 children (BD-169.01–.11; fc-bd-169-nw70.1–.11); coverage complete (6 of 6 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-177 [C]: 9 children (BD-177.01–.09; fc-bd-177-metf.1–.9); coverage complete (8 of 8 clauses; COVERAGE_CLOSURE row §40.1 carried in .05); contain --check passes
BD-458 [A]: 8 children (BD-458.01–.08; fc-bd-458-bmgs.1–.8); coverage complete (8 of 8 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-170 [B]: 11 children (BD-170.01–.11; fc-bd-170-sodp.1–.11); coverage complete (5 of 5 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-178 [C]: 10 children (BD-178.01–.10; fc-bd-178-yugb.1–.10); coverage complete (5 of 5 clauses; COVERAGE_CLOSURE row naming BD-178 is an EXEMPT orientation row); contain --check passes
BD-459 [A]: 8 children (BD-459.01–.08; fc-bd-459-53py.1–.8); coverage complete (9 of 9 clauses; COVERAGE_CLOSURE row ADR-071 carried in .01 and .06); contain --check passes
BD-171 [B]: 11 children (BD-171.01–.11; fc-bd-171-uo4t.1–.11); coverage complete (5 of 5 clauses; COVERAGE_CLOSURE rows OPEN-GYM-09, RISK-10 carried in .06, .03/.07); contain --check passes
BD-179 [C]: 8 children (BD-179.01–.08; fc-bd-179-soh4.1–.8); coverage complete (3 of 3 clauses; no COVERAGE_CLOSURE rows); contain --check passes
BD-301 [C]: 3 children (BD-301.01–.03; fc-bd-301-jian.1–.3); coverage complete (3 of 3 clauses; no COVERAGE_CLOSURE rows); contain --check passes
BD-158 [A]: 8 children (BD-158.01–.08; fc-bd-158-t4eh.1–.8); coverage complete (4 of 4 clauses; COVERAGE_CLOSURE row FCHEM-CLM-COMPILATION-CAP carried in .04 with its gate arm in .06); contain --check passes
BD-353 [B]: 11 children (BD-353.01–.11; fc-bd-353-vjpn.1–.11); coverage complete (13 of 13 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-500 [A]: 8 children (BD-500.01–.08; fc-bd-500-mbts.1–.8); coverage complete (8 of 8 clauses; no COVERAGE_CLOSURE rows; projected edge BD-180 → BD-500 recorded in .08, not added); contain --check passes
BD-306 [C]: 10 children (BD-306.01–.10; fc-bd-306-kcoq.1–.10); coverage complete (12 of 12 clauses; COVERAGE_CLOSURE row §1.6 naming BD-306 is an EXEMPT orientation row, noted in .07, .08); contain --check passes
BD-190 [B]: 9 children (BD-190.01–.09; fc-bd-190-88by.1–.9); coverage complete (9 of 9 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-456 [A]: 9 children (BD-456.01–.09; fc-bd-456-2c15.1–.9); coverage complete (8 of 8 clauses; COVERAGE_CLOSURE row ADR-074 carried in .07 with BD-457/BD-458/BD-460 named); contain --check passes
BD-191 [B]: 11 children (BD-191.01–.11; fc-bd-191-it56.1–.11); coverage complete (11 of 11 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-352 [B]: 8 children (BD-352.01–.08; fc-bd-352-p1rh.1–.8); coverage complete (10 of 10 clauses; COVERAGE_CLOSURE row ADR-054 carried in .01, .02); contain --check passes
BD-159 [A]: 10 children (BD-159.01–.10; fc-bd-159-xeae.1–.10); coverage complete (9 of 9 clauses; COVERAGE_CLOSURE rows INV-CLM-16 and OPEN-CLM-06 carried in .03; freeze form recorded in .10, no edge added); contain --check passes
BD-302 [C]: 12 children (BD-302.01–.12; fc-bd-302-yntd.1–.12); coverage complete (16 of 16 clauses; COVERAGE_CLOSURE rows §1.3, §1.7, §12.1 naming BD-302 are EXEMPT orientation rows); contain --check passes
BD-354 [B]: 9 children (BD-354.01–.09; fc-bd-354-akf3.1–.9); coverage complete (10 of 10 clauses; COVERAGE_CLOSURE row ADR-051 carried in .01, .03); contain --check passes
BD-160 [A]: 9 children (BD-160.01–.09; fc-bd-160-hvtp.1–.9); coverage complete (6 of 6 clauses; no COVERAGE_CLOSURE rows; .07 carries crate:fchem-vv for GateId::GGym07, Q-A-07); contain --check passes
BD-303 [C]: 9 children (BD-303.01–.09; fc-bd-303-akup.1–.9); coverage complete (11 of 11 clauses; COVERAGE_CLOSURE row §1.3 naming BD-303 is an EXEMPT orientation row); contain --check passes
BD-403 [B]: 12 children (BD-403.01–.12; fc-bd-403-dquj.1–.12); coverage complete (16 of 16 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-404 [B]: 12 children (BD-404.01–.12; fc-bd-404-97le.1–.12); coverage complete (14 of 14 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-304 [C]: 6 children (BD-304.01–.06; fc-bd-304-f8a3.1–.6); coverage complete (11 of 11 clauses; COVERAGE_CLOSURE row §39.4 carried in BD-304.05); contain --check passes
BD-161 [A]: 9 children (BD-161.01–.09; fc-bd-161-m2i3.1–.9); coverage complete (6 of 6 clauses; no COVERAGE_CLOSURE rows; worker-projection gated form recorded in .09, no edge added); contain --check passes
BD-305 [C]: 8 children (BD-305.01–.08; fc-bd-305-8evv.1–.8); coverage complete (7 of 7 clauses; no COVERAGE_CLOSURE rows); contain --check passes
BD-172 [B]: 13 children (BD-172.01–.13; fc-bd-172-ecl2.1–.13); coverage complete (10 of 10 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-503 [A]: 8 children (BD-503.01–.08; fc-bd-503-hrir.1–.8); coverage complete (7 of 7 clauses; COVERAGE_CLOSURE row ADR-081 carried in .06 with BD-501/BD-502/BD-506 named; .06 carries crate:fchem-vv for GateId::GGym81, as Q-A-07); contain --check passes
BD-173 [B]: 9 children (BD-173.01–.09; fc-bd-173-g32d.1–.9); coverage complete (3 of 3 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-188 [B]: 10 children (BD-188.01–.10; fc-bd-188-4gc3.1–.10); coverage complete (11 of 11 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-189 [B]: 10 children (BD-189.01–.10; fc-bd-189-ryba.1–.10); coverage complete (8 of 8 clauses; no COVERAGE_CLOSURE rows owned); contain --check passes
BD-162 [A]: 9 children (BD-162.01–.09; fc-bd-162-lltt.1–.9); coverage complete (15 of 15 clauses; no COVERAGE_CLOSURE rows; D-003 projected edge BD-180 → BD-162 recorded in .09, not added); contain --check passes
BD-307 [C]: 10 children (BD-307.01–.10; fc-bd-307-kj58.1–.10); coverage complete (10 of 10 clauses; COVERAGE_CLOSURE row GOAL-40 carried in BD-307.07 and BD-307.10; row §1.6 is an EXEMPT orientation row); contain --check passes
BD-308 [C]: 9 children (BD-308.01–.09; fc-bd-308-5mdw.1–.9); coverage complete (10 of 10 clauses; COVERAGE_CLOSURE row §1.7 naming BD-308 is an EXEMPT orientation row); contain --check passes
BD-309 [C]: 9 children (BD-309.01–.09; fc-bd-309-jhca.1–.9); coverage complete (10 of 10 clauses; COVERAGE_CLOSURE rows §1.3, §1.6 naming BD-309 are EXEMPT orientation rows); contain --check passes
BD-506 [A]: 8 children (BD-506.01–.08; fc-bd-506-g88i.1–.8); coverage complete (11 of 11 clauses; no COVERAGE_CLOSURE rows; D-003 widest-manifest gated form recorded in .08, no edge added); contain --check passes
BD-310 [C]: 4 children (BD-310.01–.04; fc-bd-310-v5sh.1–.4); coverage complete (6 of 6 clauses; COVERAGE_CLOSURE row RISK-41 carried in BD-310.02 and BD-310.01; rows §1.3, §1.7 are EXEMPT orientation rows); contain --check passes
BD-163 [A]: 6 children (BD-163.01–.06; fc-bd-163-wn6x.1–.6); coverage complete (3 of 3 clauses; no COVERAGE_CLOSURE rows; D-003 freeze forms recorded in .06, no edge added); contain --check passes
BD-311 [C]: 11 children (BD-311.01–.11; fc-bd-311-ejre.1–.11); coverage complete (7 of 7 clauses; COVERAGE_CLOSURE rows §1.3, §1.6, §1.7 naming BD-311 are EXEMPT orientation rows); contain --check passes
BD-164 [A]: 7 children (BD-164.01–.07; fc-bd-164-9ntp.1–.7); coverage complete (5 of 5 clauses; no COVERAGE_CLOSURE rows; GateId::GGym10 pre-exists from BD-104, so no crate:fchem-vv label); contain --check passes
BD-180 [A]: 11 children (BD-180.01–.11; fc-bd-180-i327.1–.11); coverage complete (9 of 9 clauses; no COVERAGE_CLOSURE rows; projected D-003 edges and BD-193 recorded in .01, not added; children carry no crate labels, as the parent has none); contain --check passes

## Proposals for the lead

- **P-B-01 (BD-191.09).** BD-191's Design places the store-level receipt isolation in `fchem-admit` / `fchem-ledger`,
  but the parent carries only crate:fchem-gym, crate:fchem-packs and crate:fchem-protocol. Proposal: add
  crate:fchem-admit and crate:fchem-ledger to BD-191 (and BD-191.09). Default used: BD-191.09 carries crate:fchem-gym
  and treats the guard as BD-157's existing isolation, adding only the fixture arms.
- **P-C-01 (BD-187.06; plan text §5 L913).** NS-08 names `FCHEM-PROT-NO-ADMITTED-RUNG` for the chemical part of
  compression set, but BD-187's Done-when (§56.5 L14126) names `FCHEM-DUR-CHEMICAL-SET` on every form except the widest
  D-003 freeze form. Proposed plan edit: NS-08 reads "refused with `FCHEM-DUR-CHEMICAL-SET` (or
  `FCHEM-PROT-NO-ADMITTED-RUNG`, naming the coupon test, where no `fchem-durability` exists)". §5 L799's table row would
  gain `FCHEM-DUR-CHEMICAL-SET`.
- **P-C-02 (BD-187.04).** No bead names the change that registers `FCHEM-DUR-CHEMICAL-SET` in shared L1 `fchem-claim`
  (§29.6), which §56.5 relies on to keep BD-187 off BD-146. BD-187.04 carries crate:fchem-claim and adds that one entry
  if absent; the lead may prefer to route it to the fchem-claim registry bead instead.
- **P-C-03 (BD-177.01, .06, .07).** BD-177 carries no crate label and "No new crate created", yet its body has
  unit-tested code: a CLI/MCP battery comparator, a KILL-GYM-06 evaluator and a KILL-GYM-01 manifest freezer. Defaults
  used: the runner and comparator extend BD-168's parity harness under `adapters/mcp/` (crate:fchem-mcp); the evaluator
  and freezer live in `fchem-gym` (crate:fchem-gym). The lead may prefer `xtask`.
- **P-C-04 (BD-302.02).** BD-302's Done-when has the opening PR add "`fchem-gym`'s downward edge to `fchem-process`
  (§44.3 rule; R4 review)", which edits `crates/fchem-gym/Cargo.toml`, but BD-302 carries only `crate:fchem-process`.
  BD-302.02 carries `crate:fchem-process, crate:fchem-gym`. Proposed: the lead confirms the extra label (or moves the
  edge to a `fchem-gym` bead).
- **P-C-05 (BD-304.04).** BD-304's Done-when has `fchem-durability::coating::initial_water`'s consumer `SlotSpec`
  "registered in L1 `fchem-claim`", but no bead in slice C names the change that adds it. BD-304.04 adds it if absent
  and carries `crate:fchem-claim` beside `crate:fchem-process`. Proposal: the lead confirms, or points at the bead
  (BD-048 or BD-354 lineage) that already registers it, in which case BD-304.04 only checks it resolves.
- **P-C-06 (BD-310).** COVERAGE_CLOSURE's EXEMPT §1.7 row names BD-310 as owner of "the §28A.3 earned extension path",
  while BD-310's Scope puts "§28A.3's extension-path records (later rounds)" out of scope. Nothing was carried (the row
  is EXEMPT). Proposal: the closure round names the later bead that owns §28A.3, or amends the row.

## Questions for the lead

Each question has the fail-closed default that the children use until the lead rules.

- **Q-A-01 (BD-153.06; Low).** CG0-02's honest control is "Robertson at rtol 1e-8" (§48.3), but
  `fchem-rung-network` has no ODE integrator; its kMC conserves A·c exactly in integer counts. Default used: the
  CG0-02 audit harness runs on a Robertson integration at rtol 1e-8 (integrator recorded in the evidence), and the
  closed-volume kMC runs are a second honest arm.
- **Q-A-02 (BD-152.10, BD-153; Low).** The J-A-02 and J-B-05 journey directory names are not given by the plan (it
  gives `data/journeys/j-a-*` and `j-b-*`). Default used: `data/journeys/j-a-02/` and `data/journeys/j-b-05/`,
  recorded in the evidence so BD-169 and BD-172 adopt or rename them. BD-503.07 (`j-b-04/`) and BD-506.07 (`j-b-05/`)
  follow the same default.
- **Q-A-03 (BD-459.01; Low).** BD-459's Scope names two `EndpointValidation` fields `risk_contract: RiskContractRef`
  and `policy_version: PermissionPolicyFingerprint`, while its Design struct has `risk_contract: RiskContractDigest`
  and `policy_fingerprint: Blake3`. Default used: the Design struct's names govern; the Scope names are read as the
  types they resolve to.
- **Q-A-04 (BD-501.07, BD-156.02–.04; Low).** `lab.sheet` and the `predict.*` verbs are CLI verbs, but the parents
  carry no `crate:fchem-cli` label. Default used: BD-501.07 carries `crate:fchem-cli` (it extends BD-108's
  `lab.sheet` verb); the `predict.*` handlers are placed in `fchem-gym` and registered through the §29.2 verb
  registry, so BD-156's children carry only the parent's crate labels.
- **Q-A-05 (BD-500.02, BD-500.03; Low).** BD-500 names its selection types `FdrControlledSelection` /
  `FwerControlledSelection` in Scope and Tests but `FdrSelection` / `FwerSelection` in its Design signatures, and
  places the endpoint verifier in "`fchem-claim` / `fchem-admit`" without an `fchem-admit` label. Defaults used: the
  long names are the types and the short names are aliases; the verifier lives in `fchem-claim` and `fchem-admit`
  reaches it through BD-050's existing refusal path.
- **Q-A-06 (BD-159.03; Low).** INV-CLM-16 says an open AN freezes promotion in its family, but the plan names no
  refusal code for a promotion attempted while an AN is open. Default used: the request is refused fail-closed, the
  log names the open AN id, and no new `FCHEM-*` code is minted.
- **Q-A-07 (BD-160.07; Low).** BD-160 registers G-GYM-07 as `GateId::GGym07` in `fchem-vv` but carries only the
  `crate:fchem-gym` label. Default used: BD-160.07 carries `crate:fchem-vv` as well, because it adds the `GateId`
  variant.
- **Q-A-08 (BD-503.06; Low).** BD-503 registers G-GYM-81 as `GateId::GGym81` in `fchem-vv` but carries only the
  `crate:fchem-gym` label. Default used, as Q-A-07: BD-503.06 carries `crate:fchem-vv` as well. BD-164.05 needs no such
  label, because `GateId::GGym10` already exists from BD-104.
- **Q-B-01 (BD-168.10; Low).** OPEN-GYM-07 is resolved by "Benchmark" at M2 (§53.1 L12661) with no metric or
  threshold. Default used: the benchmark records latency, bytes and the per-call copy charge; the default transport
  stays in force; any change needs an owner ruling.
- **Q-C-01 (BD-174.03, .04, .08; Low).** The plan gives PD ids for none of G-RUNG-15's planted rows except PD-550
  (eligibility). The missing-receipt, band-gating and OPEN-OWN-13 (a) silence arms are planted rows without a PD id.
  Default used: the arms run live and are named by their row, with "no PD id [U]".
- **Q-C-02 (BD-175.02–.05; Low).** §54.9 and §18 give no dated continuation decision per SRM lane, though the
  Done-when requires "a dated continuation decision". Default used: each lane records the date of its own entry review
  (SRM-QM the month-12 offline-test outcome, SRM-CG the M3 entry review, SRM-PF the M4 entry review, SRM-MLIP the
  KILL-WEDGE-07 decision at months 12–14), marked [U].
- **Q-C-03 (BD-187.06; Medium).** NS-08's chemical-part code vs BD-187's Done-when (see P-C-01). Default used: the
  Done-when governs; the NS-08 arm expects `FCHEM-DUR-CHEMICAL-SET`, or `FCHEM-PROT-NO-ADMITTED-RUNG` under the widest
  D-003 form, and names the coupon test in both.

## Final checks (2026-11-29, after the last bead)

- `import_beads.py contain … --check` over all 61 parents in one run: "contain --check: 61 pass; 0 refused by the
  drop-nothing check".
- `import_beads.py verify`: "issues by kind: child 1992, fw 46, fwchild 272, plan 258, wp 41"; "plan: 258 beads, 689
  edges; br: 2609 issues, 689 blocks edges between BD issues"; VERIFY FAILED, and every one of its 128 problem lines is
  "has children, so it must be an epic" (decomposed parents are still features until the lead runs
  `import_beads.py nest`). There is no other problem line. The 689 blocks edges between plan beads equal the baseline.
- `import_beads.py lint`: "lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems"; "lint (hierarchy): 263 of
  258 plan beads decomposed; 2264 children; 0 with problems".
- `br dep cycles --json`: `{"cycles":[],"count":0,"active_count":0,...}`.

## Summary

All 61 plan beads of the partition are decomposed, with 563 children in total:
- slice A (cc_e3): 22 beads, 190 children, including BD-180;
- slice B (cc_e3b): 20 beads, 205 children;
- slice C (cc_e3c): 19 beads, 168 children.

Each parent carries a Decomposition section with full clause coverage. Each close-out is `kind:receipt`, depends on
every sibling, and quotes the Done-when and the RULE 1.1 and Determinism lines verbatim. Where a parent has no
Determinism line (BD-180), the close-out says so.

Every COVERAGE_CLOSURE row owned by a bead decomposed after the lead's note is carried in the delivering child, and the
bead's line above names the row and the child. Freeze-form and projected edges between plan beads are recorded in
close-outs and never added.

What was not done or changed:
- No plan bead's Done-when, acceptance item 1, id, title or edges between plan beads were changed.
- No issue was closed or deleted, no command used `--force`, no file was deleted, and the plan was not edited.
- No parent-to-child blocks edge was added.

For the lead:
- Run `import_beads.py nest` so the decomposed parents become epics.
- Rule on P-B-01 and P-C-01 to P-C-06.
- Answer Q-A-01 to Q-A-08, Q-B-01 and Q-C-01 to Q-C-03; their defaults stay in force until then.
- Note that cc_e3b's completion report said 210 children for slice B, but its own per-bead table sums to 205, which
  matches the lines above.

PASS BEADS D1b cc_e3 DONE
