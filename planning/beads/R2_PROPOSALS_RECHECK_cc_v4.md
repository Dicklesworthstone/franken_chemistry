# Round-2 Phase C re-check of the cod_f1 fixes (cc_v4)

**Verdict: changes required.** There is one High, one Medium and two Low findings. The nine fixes remove the defects
cod_v1 named in the plan and in the dedicated Done-when sections. But five containers still carry the old, defective
Done-when as acceptance item 1. And the §47.3 rescoping dropped the explicit "never an authenticated signature" rule.

## What was checked

- **Plan.** The word-level diff of `8fe3fd8^` → `8fe3fd8` for `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. It has
  eight changed regions: §27.3 G-GYM-09, §47.3, §54.3 Acceptance, and the §56 rows of BD-501, BD-172, BD-188, BD-189
  and BD-180. Each one equals the log's quoted New text, and none of the log's Old text survives.
- **Beads.** The 32 issues the log names, its 22 children and their 10 containers. Each was compared as it stood at
  `d975edc` (cod_v1), `ad30c71`, `319f96a`, `8fe3fd8`, `130f19b` and in live `br show <id> --json`. Some fix edits
  landed inside `ad30c71` together with the R3 lane-2 polish. So each child was checked against the log's Old/New
  pairs, not against a single parent commit. Every logged New block and appended item is present in the live text.
  One exception is BD-125.12 item 4: agy_i1's D1P-025 edit, included in `8fe3fd8`, later rewrote "(ledger entry when
  BD-084 closes)" in items 1 and 4. No fix text was lost there. BD-068.07 changed again in `130f19b` (R3 cc_p1 added
  two tests). It keeps the H1 text.
- **Done-when equality.** For all 10 containers, each §56 row (parsed with `plan_beads_parse.load`) was compared
  with the body's `## Done when (plan text, verbatim)` section and with acceptance item 1, ignoring whitespace. All 10
  sections match the committed plan. Item 1 fails for five containers (H1).
- **Checkers on the committed plan.** `check_beads_dag.py` returned `ALL OK`. `check_plan_ids.py` returned
  `defined=1853`, `dup_in_K=0`, `beads=258 edges=689`, `cycles=0` and `topo_order_violations=0`, with the 21 known
  provenance references. I did not run `import_beads.py verify` or `lint`, because they write generated files
  (cod_v1's note). Their logged outputs stand: `VERIFY OK`, 689 edges, and 258/258 lint passes. Lint checks only the
  body section, not item 1.

## High

### H1 — Five containers keep the superseded Done-when as acceptance item 1

**Exact text.** The R1 brief's Phase B, which round 2 inherits, says: "set acceptance item 1 to the new Done-when,
keeping every other item unchanged and in order". cod_v1's H4 fix says: "Update both body sections, first acceptance
items". The fix log's final checks say instead: "For each changed container, the superseding criterion names item 1
and the dedicated Done-when section matches the §56 row". The live item 1 still holds the old text:

| Container | Live acceptance item 1 still reads | §56 row now reads |
|---|---|---|
| BD-172 (`fc-bd-172-ecl2`) | "and BD-506's J-B-05 discrimination step rerun inside it (beads R2), or, as its **shelved-input form**" (the optional `or` that cod_v1 H3 found) | "…KILL-DUR-60's fallback); BD-506's J-B-05 discrimination step rerun inside the journey in both ordinary and shelved-input forms (beads R2);" |
| BD-189 (`fc-bd-189-ryba`) | "equal to those BD-188's energy-drift control passed at, else that control reruns at the frozen values before any timed run" (cod_v1 H4) | "covered by BD-188's passing energy-drift control, or by a passing rerun of that control at the frozen values before any timed run" |
| BD-180 (`fc-bd-180-i327`) | "BD-501's planted-world arms (run-order drift, chamber design, swapped run) replayed through it" (cod_v1 H2) | "BD-501's run-order drift, chamber design, honest randomized complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms replayed through it" |
| BD-188 (`fc-bd-188-4gc3`) | "the values BD-189's `g-rung-15.toml` freezes (beads R2)" | "BD-189 qualifies the frozen values before timing (beads R2)" |
| BD-501 (`fc-bd-501-s1p3`) | "chamber design 0.252 vs 0.048, under CGR-80 envelopes" | "chamber design 0.252 vs 0.048, and the honest randomized complete-block design at nominal level over independent seeds, under CGR-80 envelopes" |

Each container also has an appended item 4 that begins "Supersedes item 1's …". Read together, the items lose no
requirement. But the first criterion of each container is no longer its plan Done-when. Three of them still state
the exact defect that cod_v1 H2–H4 recorded, and no checker catches this.

**Fix.** On each of the five containers, replace item 1 with its §56 Done-when verbatim. Write the whole list to a
file and run `br update <id> --acceptance-criteria "$(cat <file>)"` with `RUST_LOG=error`, `--lock-timeout 60000`
and no `--force`. Keep items 2 and 3 unchanged and in order. Then drop item 4 where all its content is now in the
new item 1 (BD-172, BD-188, BD-189 and BD-501). On BD-180, keep item 4's "with the same assertions as BD-501", since
the new item 1 lacks it, and reword the item to begin "Clarifies item 1:". Append `beads R2 Phase C re-check: cc_v4
H1` to each container's notes.

## Medium

### M1 — The §47.3 rescoping (cod_v1 H1) dropped the "never an authenticated signature" rule

**Exact text.** Old §47.3: "a content address gives integrity, not identity (§47.7 rule 4), so under OPEN-OWN-100's
cooperative default it is a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling
names an external custodian". New §47.3 keeps the cooperative-default scope and the integrity sentence ("A content
address gives integrity without authenticating an identity (§47.7 rule 4)"). It no longer states what the record
is. After this change the plan states the rule only at §30.8 (line 6798), and only for `EquivalenceMapping`.
Revocation, supersession, expiry, `RightsRecord` and check records lost it.

BD-068.07 lost it too. Its body sentence "under OPEN-OWN-100's cooperative default nothing is accepted as an
authenticated cryptographic signature" was deleted. Its new item 4 says: "Supersedes only the signing scope in item
1". Item 1's signing scope is "(§47.3; §47.7 rule 4; OPEN-OWN-100: nothing accepted as an authenticated cryptographic
signature)". Item 4 does not restate that guard. It adds "Independently authenticated external evidence and archive
provenance follow §7.2 A3 and §27.3", which concerns no suite-authored invalidation record.

cod_v1's H1 asked only to narrow the scope to suite-produced records. Dropping the in-scope rule is a loss. The log
has no clause-survival table for §47.3 or for BD-068.07. The rule is still implied by "no signing keys", so this is a
Medium.

**Fix.** In §47.3, replace "A content address gives integrity without authenticating an identity (§47.7 rule 4)."
with "A content address gives integrity without authenticating an identity (§47.7 rule 4), so such a record is a
recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian." In
the BD-068.07 body, after "gives integrity without authenticating an identity (§47.7 rule 4).", add "Nothing in it is
accepted as an authenticated cryptographic signature." Reword item 4 to begin "Clarifies item 1's signing scope,
whose 'nothing accepted as an authenticated cryptographic signature' stands:". Keep the rest of item 4 unchanged.

## Low

### L1 — BD-501's Decomposition table still quotes the old Done-when clause

**Exact text.** In the BD-501 container body, the `## Decomposition` row for BD-501.05 quotes: "run-order drift FPR
0.456 confounded vs 0.050 blocked, chamber design 0.252 vs 0.048, under CGR-80 envelopes"; honest blocks hold
nominal level. That quote is no longer a substring of the §56 row. The fix updated the numbered clause map and
BD-501.05, but not this table.

**Fix.** Replace the quoted text with "run-order drift FPR 0.456 confounded vs 0.050 blocked, chamber design 0.252
vs 0.048, and the honest randomized complete-block design at nominal level over independent seeds, under CGR-80
envelopes". Then delete the trailing "; honest blocks hold nominal level".

### L2 — Child checklists keep superseded items as live criteria

**Exact text.** The fix appended "Supersedes item N …" items and did not rewrite the items they replace. Some stale
items still state the defects cod_v1 found:

- BD-189.02 item 2: "The runner refuses a timed run whose frozen timestep or constraint set differs from the one
  BD-188's drift control last passed at, until that control reruns on the frozen case" (H4).
- BD-180.05 item 2: "run-order drift … chamber design … under CGR-80 envelopes, and the swapped-run fixture", with no
  nominal-level control (H2).
- BD-188.07 item 2: "the values BD-189's `g-rung-15.toml` freezes".

The same pattern appears in BD-068.07, BD-120.07, BD-125.12, BD-142.07, BD-157.06, BD-172.06, BD-189.01 and BD-501.10.
Each supersession is explicit, and the items taken together are not weaker. So this is the same kind of
contradiction as cod_v1's M2, kept in the same list.

**Fix.** In each named child, rewrite the superseded item in place with the superseding item's text, using the
full-list `--acceptance-criteria` form. Then drop the "Supersedes …" item, keeping every other item unchanged and in
order. BD-068.07 follows M1's wording.

## Per-finding status

| cod_v1 | Defect gone? | Clauses kept? | Notes |
|---|---|---|---|
| H1 (R2P-003) | Yes: §47.3 is limited to suite-produced records; BD-068.07 is limited to its own record; BD-157 is unchanged as directed | No | M1 |
| H2 (R2P-015) | Yes in the §56 rows of BD-180 and BD-501, the bodies, BD-180.05 step 2 (all four cases and BD-501.08's assertions, matching BD-501.05's nominal `0.05` and its CGR-80 envelope) and BD-501.05/.08/.10 | Yes | Container item 1 is stale (H1); L1, L2 |
| H3 (R2P-016) | Yes: the rerun is a separate, mandatory clause after the slot fallback. "Inside the journey" is §56.0 rule 3's own wording, not a narrowing. BD-172.06/.11/.13 require the step in all four modes | Yes | Container item 1 is stale (H1) |
| H4 (R2P-018) | Yes: BD-189.02 denies launch and any eligible receipt after a failed or missing rerun, and tests the case where the old tuple passes and a distinct frozen tuple fails. BD-188 hands off qualification | Yes | Container item 1 was not updated as the finding required (H1); L2 |
| M1 (R2P-008) | Yes: both `OperationallyBlocked` bases appear in BD-120's evidence, in .07 (with a failure-table row), .10 and .11. The no-runner form and "never as BET-09's measured miss" survive | Yes | — |
| M2 (R2P-007) | Yes: BD-125.12 cites the oracle-fixture hashes. Citing the CG2-02 record keeps the parent open | Yes | L2 |
| M3 (R2P-010) | Yes: §54.3 equals cod_v1's text. §29.7 holds BD-675's deferred form. The working-copy plan keeps the sentence | Yes | — |
| L1 (R2P-015) | Yes: no live BD-501 issue still has "once BD-151 and BD-167 land" | Yes | — |
| L2 (R2P-019) | Yes: §27.3 matches §50.2 ("naming the missing §9.6 element"). BD-157.04/.06 updated | Yes | — |

**Survival tables.** Every row of the logged tables (BD-501, BD-125.12, BD-142.07, BD-188, BD-189, BD-189.02,
BD-172, BD-172.06/.11, BD-180 and BD-180.05) is true as stated. For example, the BD-180 row diff has exactly one
replaced span, so its "Verbatim" rows hold. The tables cover only the dedicated Done-when sections, not acceptance
item 1 (H1). No table exists for §47.3 or BD-068.07 (M1). The final-checks statement that "Child checklists retain
every pre-existing item" is true: every child's earlier items are a prefix of its live list. The item-text changes in
BD-120.10, BD-120.11 and BD-125.12 are agy_i1's D1P-025 edits.

**Out of scope, for the lead.** The working-copy plan has uncommitted D1 edits by another agent, including the §54.3
Artifacts row and the BD-142 row ("all M1 `docs/delivery/` `gate_evidence` records … ingested into `fchem-ledger`").
BD-142's br Done-when section does not yet match that working row. This is pending D1 sync, not a cod_f1 defect.

PASS R2P RECHECK cc_v4 DONE
