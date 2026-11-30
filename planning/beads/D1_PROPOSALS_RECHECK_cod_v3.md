# D1 Phase C fix re-check · cod_v3

**Verdict.** Follow-up required. Five High, eight Medium and two Low findings. The completion line records that the re-check is finished.

Reviewed all 22 cod_v2 findings and all 26 cod_v2b findings handed to cc_f5. Compared the 21 plan hunks in 98e7921 with the original findings and the two fix logs. The working plan matched that commit. Queried all 241 issues named by cc_f5 through read-only br list; their titles, descriptions, notes and acceptance text matched the current JSONL. Where later polishing changed a child, the live text controlled.

Attributed the four refusal numbers 950–953, their Appendix K rows and the KILL-PORT-03 change to cod_f2. The shared DATA row includes cod_f2’s 952 and cc_f5’s 954–957, and the final catalogue count incorporates both passes. The 16 findings retained by cod_f2 are outside this re-check.

No ordinary §56 Done-when changed in 98e7921. All 258 live BD containers match their plan cell in both the verbatim section and acceptance item 1. All four standard plan cells match §56.6 in the 15 changed forward containers. Those forward containers carry their completion clause in Closes on and have no separate acceptance item 1.

## High

### H1 · The combined month-6 freeze still has two scopes

cc_f5 restored frontier coverage in §40.2, but the §54.10 row it cites still allows [F] work. The calendar also says “and” where the controlling conditional path fires on either tripwire. The repeated rule permits a narrower reading.

Exact current text

~~~text
| Month 6 | KILL-WEDGE-06 (< 3 protocols green) and KILL-VV-01 (< half the wedge rows green) | Freeze new crates, new rows and all [F]/[M] lanes; work only wedge rows until the ratio holds (per §54.10; beads D1) |
| KILL-VV-01 or KILL-WEDGE-06 fires | Month 6 | Freeze new crates, new rows and all [M] lanes; work only wedge rows until the ratio holds |
~~~

**Fix.** In §40.2 replace 

~~~text
) and KILL-VV-01 (
~~~
with 

~~~text
) or KILL-VV-01 (
~~~
In §54.10 replace 

~~~text
Freeze new crates, new rows and all [M] lanes; work only wedge rows until the ratio holds
~~~
with 

~~~text
Freeze new crates, new rows and all [F]/[M] lanes; work only wedge rows until the ratio holds
~~~
Keep the separate §51.1 predicates and actions, including the standalone KILL-WEDGE-06 fresh-receipt requirement.

### H2 · FW-14.01 still uses the DUR3 result to deny roadmap opening

The G-WEDGE-05 wait is gone and FW-12.04 reaches FW-12.01 and FW-12.03. Row 14 requires an attempt. The new item 1 leaves a fired KILL-DUR-02 as a roadmap-opening veto and retained item 2 and the property test also veto opening on a holdout failure. §9.8 denies the affected DUR3 mapping and permits DUR2 only where admitted. It does not add a second scientific result to the roadmap’s opening condition.

Exact current text

~~~text
   pending its holdout. A pair with no attempt, a pair whose KILL-DUR-02 fired, or whose mapping "returns to DUR2
   with the reason", is not open.

- [ ] A DUR2 mapping, a fired KILL-DUR-02, a holdout interval crossing a material bound, or a G-DUR-80 arm not PASS leaves the pair or the row unopened
- A planted pair whose §9.5 holdout interval crosses a material bound is not open: "A missing marker, an empty holdout
  or an interval crossing a bound leaves the claim at DUR2 with the reason".
~~~

**Fix.** Replace the pair-opening policy in Inputs, step 3, the property test, Done when and items 1, 2 and 4 with 

~~~text
Once G-DUR-80 is green and the registered M5 checkpoint series is under way, record the roadmap open for the endpoint and family on FW-12.03’s recorded DUR3 admission attempt, without awaiting G-WEDGE-05. Record any KILL-DUR-02 disposition and DUR2-only result separately. A fired KILL-DUR-02 or failed §9.5 holdout bars the affected DUR3 mapping and every decision-grade use. Only an admitted DUR3 mapping with its §9.5 evidence and the owner-approved amendment gate can support such use.
~~~
Plant a recorded attempt with a holdout that crosses the material bound: the roadmap opens, with the affected claim held to the KILL-DUR-02 fallback. Keep the 24-month-cap record and the missing-attempt and G-DUR-80 failure controls.

### H3 · FW-30.09 can still treat a completed measured miss as Underpowered

The amended plan retains each transfer and energy arm. The claim that the live bead was already correct misses the title, two operative checklist items, and a missing-adequacy alias in step 4. A checklist consumer can still use items 1 and 2 to record a powered completed miss as Underpowered. Without a sealed adequacy rule there is no basis to score an arm or assert that it failed that rule.

Exact current text

~~~text
FW-30.09 G-RUNG-62 measured equal-G′ discrimination arm, recorded Underpowered (Inconclusive) when no eligible pair separates
- [ ] Every eligible measured equal-G′ pair checked for agreement within the sealed contrast tolerance and sign above the combined-error threshold; separation decided against the sealed modulus-only bound plus the larger tolerance; criterion met only if a pair separates and all agree, else Underpowered (conclusion Inconclusive, never a pass; D1P-060) or CriterionNotMet; through rch under RULE 1.1
- [ ] Unit: separation threshold boundary; no separating pair gives Underpowered (conclusion Inconclusive; D1P-060)
- [ ] Supersedes items 1 and 2 on the no-separation outcome: with no separating pair the arm records Unavailable (no eligible measured data), Underpowered (fails the adequacy check sealed in FW-30.07, or none sealed) or CriterionNotMet (eligible, adequately powered completed comparison), never a pass, conclusion Inconclusive unless a registered conclusion rule applies (§16.9, §50.2, §54.0 rule 7); unit controls for all three pass
  `Underpowered` when the evidence fails the adequacy check sealed in FW-30.07 (none sealed → `Underpowered`), and
~~~

**Fix.** Rename the issue and body heading to 

~~~text
FW-30.09 G-RUNG-62 measured equal-G′ discrimination and its scoped disposition
~~~
Rewrite items 1 and 2 in place and remove the duplicate superseding item 5 once incorporated. Keep current items 3 and 4 and the step-2 contrast and sign tests. In the opening precondition, step 4, failure table and Done when use 

~~~text
Before holdout access, require the sealed FW-30.07 design and adequacy rule. Missing registration blocks access and scoring: Pending before the cut, OperationallyBlocked at the cut. With a valid seal, no eligible data is Unavailable, failure of the preregistered adequacy check is Underpowered, and an eligible, adequately powered completed miss is CriterionNotMet. Preserve Inconclusive unless a registered conclusion rule applies. Never count any of these outcomes as a pass.
~~~
Keep the separate held-out KILL-RUNG-60 transfer trigger. Test all three no-separation classes and the missing-registration case, and carry the reason through FW-30.11.

### H4 · The CGX-07 collector still permits a wire-only gate record

BD-081.16 now owns the real-worker re-import and the wire and pack children point to it. But the actual collector runs only PD-50 and can stamp a candidate-bound result without the §48.9 NL-08 re-import proof. A pointer written in the wire producer does not bind the collector. BD-081 and BD-053 already precede BD-136.

Exact current text

~~~text

- **BD-077**: CGX-07 and PD-50.
1. Re-execute CGX-06's arms (PD-49) and CGX-07's (PD-50) at HEAD through BD-136.01.
- Planted: PD-49 fails CGX-06; PD-50 fails CGX-07. Honest: each contract's honest round trip passes. Each planted test
- [ ] Each gate this child covers has a candidate-bound gate_evidence record at HEAD, planted arm failing (PD-49 fails CGX-06; PD-50 fails CGX-07) and honest control passing, re-executed through the activation run under RULE 1.1; the both-directions check passes
- [ ] No planted test #[ignore]d; a stale or missing receipt leaves the row ungated
- [ ] Arm log lines with the §56.0 fields (journey null, bead BD-136.11); close reason specific to BD-136.11 (§56.0 rule 1; CGR-08)
~~~

**Fix.** In BD-136.11 Inputs, step 1, tests and the acceptance item require 

~~~text
CGX-07 at HEAD binds BD-077.08’s PD-50 wire and honest-response arms, BD-053.02’s NL-08 pack-side proof, and BD-081.16’s real-worker trace re-import refusals for observation, holdout and positive endpoint, plus its measured-pack control. Require matching candidate and input digests. A missing or stale applicable re-import record fails the gate record even with PD-50 green. When the live worker path is unavailable, retain the worker-free wire and pack results and record the real trace arm as unavailable/deferred with owner and acquisition condition, never PASS.
~~~
Preserve CGX-06 and both existing CGX-07 directions. Plant a wire-green record with the applicable re-import digest missing.

### H5 · The no-data ceiling proof ends at M1 while the rule remains in force

The local BD-124 checks and broader M1 inventory are present. The new acceptance item explicitly confines the only downstream proof to M1. §§52.1 and 52.2 trigger on missing eligible data and contain no phase cutoff. A later affected output can miss the ceiling while RISK-07 remains open.

Exact current text

~~~text
| F3 | …nothing could be scored: open data lacked raw metrology and stated uncertainty, or agents scraped restricted tables | Month 2: searches return zero; month 4: < 5 PCM coupon benchmarks | Licence firewall from commit 1; the month-3 branch (D-003); the Estimated ceiling stated in every output | RISK-03, RISK-07 |
| RISK-07 | No flagship data exist. No licence-aware survey existed (C003); seed-v1 polymer, foam and coating packs carry no stated uncertainty (C025); PolyMetriX's 123 PU entries are all linear | meta §7 | Month-2 searches; month-4 tripwire | Month-3 branch; Estimated ceiling in every output | High |
   output the M1 candidate produces in that branch: journey receipts and passports, `--json` CLI and API artefacts,
- [ ] Estimated ceiling in every output (§52.1 F3; §52.2 RISK-07): in the no-data branch, every M1 output (journey receipts, passports, --json CLI/API artefacts, alerts, gate records, logs) is inventoried and states the ceiling; a planted affected journey or API artefact missing it fails the exit; independently authorized model-free statements stay under their own rule
~~~

**Fix.** Keep BD-142.13’s M1 exit inventory as its candidate proof. Bind affected output producers to the operative no-data branch record for as long as it governs, and require each applicable later exit to check its own candidate’s output inventory with the same ceiling. Add a later affected journey or API control with the branch still active and the ceiling omitted, and retain the exemption for independently authorized model-free arithmetic. The M1 bead need not wait on later receipts.

## Medium

### M1 · FW-19.01 reports the same refusal for an unadmitted worker and an unqualified host

The ADR opens worker-free work and the manifest-only frame contract is in place. The retained failure row applies HOST-UNQUALIFIED even when the runner is qualified and worker admission is the missing prerequisite. §29.6 and §43.4 give those causes distinct meanings.

Exact current text

~~~text
| No admitted worker on a BD-606 runner | Opens; live measurements `Unavailable` (`FCHEM-SUB-HOST-UNQUALIFIED`) |
~~~

**Fix.** Replace that row with 

~~~text
| No BD-606-qualified runner for the live measurement | ADR opens worker-free work; live measurement Unavailable; scheduling on the unqualified host refuses FCHEM-SUB-HOST-UNQUALIFIED |
| Runner qualified, worker unadmitted | ADR opens worker-free work; live measurement Unavailable; continuum evaluation refuses FCHEM-WK-NOT-ADMITTED |
~~~
Plant each case and check its refusal and no live PASS. Keep the no-ADR closure and qualified, admitted control.

### M2 · The hash framing is exact but the TOML payload still lacks exact bytes

The tag and u64 little-endian length remove the a/bc collision. An independent producer and recomputer can still choose different table-header quoting, whitespace, escape spellings or line endings and both satisfy the text. Running the same command twice cannot find this interoperability failure.

Exact current text

~~~text
order. `normal_build_inputs_blake3` holds, per crate in package-name order, a crate record (tag `0x10`, the package
name), the file pairs of its `src/**` and `build.rs` paths in path order, then one TOML record (tag `0x11`) holding the
canonical TOML of its `[dependencies]` and `[features]`: inline, dotted and standard tables normalized to one standard
table form, keys sorted byte-wise at every level, arrays in their written order, strings as TOML basic strings, no
comments, and one fixed separator layout. The producer (BD-004) and every recomputing check (BD-020, BD-605) use this
one encoding; a test asserts the `a`/`bc` and `ab`/`c` inputs give different digests, and that both paths compute one
~~~

**Fix.** In §41.5 replace the vague layout clause with a normative byte grammar for the supported Cargo dependency and feature values and give expected payload bytes in a fixture. Use UTF-8 without a BOM, LF line endings, byte-sorted decoded key components, one prescribed basic-string escaping for keys and values, one space on each side of the equals sign, comma-space in arrays, deterministic quoted table paths, and a stated final-newline and absent-table rule. Require BD-004.04, BD-020 and BD-605.01 to consume the same grammar. Assert identical bytes for reordered, dotted, inline and standard table spellings and string escape variants, and different bytes for changed array order. Keep the file sets, record framing, clean-clone checks and the existing collision test.

### M3 · BD-035.03 still requires an upstream check before it exists

The literal child log-field fix survives in the body. The full list was rewritten when that test was added, but item 1 still requires check-substrate green while items 3 and 5 expressly provide the missing-at-HEAD branch. This is a live closure contradiction under §56.0 rule 2 and D1P-012.

Exact current text

~~~text
- [ ] At one closing revision check-schedule, check-contracts, check-layers, check-substrate, xtask loc and the --locked build are green through rch; each of rule 2 (a)-(e) is matched to its evidence; CONTRACT.md names J0-network stoichiometry and the crate-creation date is recorded; the close reason names the check logs and build log with digests
- [ ] check-substrate run if present at HEAD (BD-019); if BD-019 is not yet landed, recorded and enforced at BD-019 and CI/M0 exit per §56.0 rule 2 (D1P-012, overturning Q-1)
- [ ] Supersedes item 1's check-substrate clause: at the closing revision check-substrate is green if BD-019 has landed it at HEAD, else logged unavailable at HEAD; it is enforced at BD-019 and the CI and M0 exits and never waited on here (§56.0 rule 2); the other five checks stay required green
~~~

**Fix.** Rewrite item 1 in place so all five other checks remain required green at one closing revision, and check-substrate is green if landed at HEAD or recorded unavailable at that revision and enforced at BD-019 and CI/M0 exit. Fold items 3 and 5 into that criterion and keep the separate literal BD-035.03 summary assertion, command evidence and close reason.

### M4 · The M4 hand-off still lives behind FW-24’s M5 close-out

The interim and final record fields and the test exist. Yet FW-24.13 still blocks on FW-24.10, its first step requires the closing-revision rerun, and FW-10.10 points to FW-24 among epics cited when they close. No edge blocks FW-10.10, so it can finish on that placeholder without recording the available M4 disposition.

Exact current text

~~~text
1. At one closing revision, through rch under RULE 1.1, rerun every child's tests and gate arms.
FW-24.13 → FW-24.10 (blocks)
- Later FW epics, cited when each closes (no edge): FW-11 (KILL-WEDGE-13, KILL-RUNG-08); FW-12 (KILL-DUR-02 under a
  24-month cap); FW-13 (a qualifying shorter-H DUR4 under the cap, §54.10, from FW-13.03–.04); FW-24 (G-GYM-40 (p)
  and KILL-GYM-40, G-GYM-43 (b), G-ID-40, G-RUNG-40's transfer arm, G-GYM-45
~~~

**Fix.** In FW-10.10 require the M4 exit to cite the candidate-bound interim record by digest directly from its producer when available, or record the arm pending or unavailable with its reason, never PASS. Do not make that branch depend on completion of FW-24.10 or FW-24.13. Keep FW-24.13’s dependency for the final rerun, the M5 decision and the distinct M4 cap disposition. Run the M4 hand-off test with the FW-24 close-out still open and eligible measurements arriving in M5.

### M5 · The KILL-RUNG-41 deadline path still crosses unconditional science criteria

The parent grants the early exception and FW-20.06 correctly consumes a not-run result. But FW-20.06 blocks on FW-20.05, and the chain through FW-20.02–.05 still has live acceptance items that require the actual measured bindings, design, predictions or scores before closing. A recorder can still be held past month 18 when the scientific row never opens.

Exact current text

~~~text
FW-20.06 → FW-20.05 (blocks)
FW-20.02 item 1
- [ ] Every compared interface binds the measured interface-resistance card's value and interval as its own slot, origin Measured; a law folding it into bulk k is refused, and a layer k slot never carries it
FW-20.03 item 1
- [ ] The constraint record (mass, latent capacity, raw-material budget, one contact and load boundary) is fixed; the uniform design (equal to None) and each layered or graded design meeting every constraint are built and sealed by digest before any objective is computed
FW-20.04 item 1
- [ ] Each design's contact (PROT-TOUCH-01/02 transient), recharge (§16.8) and compliance objectives are predicted under the declared contact load (never the unloaded coupon), with per-interface measured resistance and uncertainty; layered conduction matches GF-45 at early time and departs as t approaches d²/α_top
FW-20.05 item 1
- [ ] The pre-analysis plan (objectives, family, minimum useful improvement, decision rule, α, power) is sealed before any objective is read; each layered or graded design is scored against the uniform one with measured interface resistance, the zero-resistance gain is reported beside it, and the mechanical trade-off is recorded
~~~

**Fix.** Rewrite the operative lists of FW-20.02–.05 in place. Keep all science, thresholds, the measured interface-resistance requirement, both PD-623 forms and the sealed effect, power and units on the opened branch. Add an explicit alternative for an unopened row in each issue: its branch-specific dated not-open or not-run record, citing FW-20.01 and listing deferred scientific arms, satisfies the predecessor receipt without comparison execution or a PASS. Keep FW-20.06’s unconditional deadline, its three fields and fallback. Verify the whole chain in the unopened-row control, including the actual predecessor acceptance lists.

### M6 · The new dangling-fraction result is absent from the journey test

The new named result, definition, Prior-only scope and unit/property tests are in BD-116.04. Its e2e pointer still names both old keys. BD-116.11 proves only the old output set, so an omitted or mislabelled dangling fraction at the public output boundary can still pass.

Exact current text

~~~text
- The e2e (BD-116.11) reports ν_e, μ_e and both keys on `J0-network`; BD-116.08 plants PD-65 against this code.
1. An integration test reads `data/journeys/j-b-01-network/`, computes the gel point, the sol inventory, ν_e, μ_e and
   the bracket (with the plateau premise), and writes one §56.0 JSON-lines object per event.
~~~

**Fix.** Update BD-116.04’s e2e pointer and BD-116.11’s steps, log checks, Done when and acceptance to assert 

~~~text
On the above-gel J0-network fixture, the public network output carries dangling_fraction in its checked enclosure, labeled Estimated with PriorUse only. On the below-gel fixture the key has explicit no-network absence and no numerical value or grant. Log both cases; omitting the above-gel key or substituting a zero for the below-gel absence fails.
~~~
Keep ν_e, μ_e, the sol inventory, plateau premise and the refused G_N → e_inf fill.

### M7 · The comfort close-out cannot accept its new missing-tolerance disposition

Step 2 and the unit controls now distinguish an unregistered tolerance from a measured miss. FW-38.10’s Done when, evidence and acceptance item 1 still allow only a scored comparison or Unavailable. FW-38.11 also omits the unset tolerance in its unmeasured-input list, so the OperationallyBlocked record added by the fix can be rejected or lost before the M4 action.

Exact current text

~~~text
G-GYM-60's virtual-arm record exists for M4: either virtual R_et and R_ct were compared with held-out measured foams
against a tolerance declared before access, on a qualified host with an admitted vapour path, or the arm is recorded
`Unavailable` with its date; all runs through rch under RULE 1.1.
- [ ] G-GYM-60 virtual-arm record for M4: virtual R_et and R_ct compared with held-out measured foams against a tolerance declared before access, on a qualified host with an admitted fs-porous vapour path; or the arm recorded `Unavailable` with its date; runs through rch under RULE 1.1
   `MEASURED-MISS` only for a measured miss of the registered criterion; a missing series, host, path, decision or
   measurement records `UNMEASURED-KILLED` with its status (E036).
~~~

**Fix.** In FW-38.10 item 1 and closure evidence retain the dated Unavailable host/data/path branch and add the dated OperationallyBlocked record when a missing preregistered tolerance reaches the cut, with Pending before then and no scoring. In FW-38.11 use the missing-tolerance record as an unmeasured input under the existing M4 fallback conditions, never as proof of a measured miss. Keep both current controls and add a cut-to-recorder assertion that carries the OperationallyBlocked status and applicable fallback.

### M8 · A replayed dispatch capability emits the wrong registered refusal

The attempt binding, runner verification and cooperative caveat are in place. FW-48.05 explicitly models a BD-608 capability record, but its new step, test and item 1 send a used nonce to the ordinary unauthorized-principal code. §29.6 and §47.7 reserve CAPABILITY-STALE for an expired, replayed or widened capability.

Exact current text

~~~text
   attempt, the candidate invocation digest and the admitted runner, single-use by nonce (a BD-608 capability
   record). A missing, invalid or replayed authorization refuses `FCHEM-SUB-PRINCIPAL-DENIED` and no work starts; a
   caller-supplied attestation field is never accepted alone. Under OPEN-OWN-100's cooperative default the proof is
- Dispatch authorization: an attempt with no authorization, one whose authorization is bound to another attempt or
  invocation, and one replaying a used nonce each refuse `FCHEM-SUB-PRINCIPAL-DENIED` before any work; a
  caller-written attestation field without the runner's authorization is refused; honest attempts dispatched through
- [ ] Campaigns start only on a valid unexpired approval; attempts run only through DSR and rch, each on a verified runner-produced dispatch authorization bound to campaign, attempt, invocation and runner (missing, invalid or replayed refused FCHEM-SUB-PRINCIPAL-DENIED; cooperative default stated); an exhausted budget refuses FCHEM-SUB-CAMPAIGN-BUDGET; expiry and the stopping criterion stop the campaign; every attempt keeps its RULE 1.1 preflight; tests pass through rch under RULE 1.1
~~~

**Fix.** In the step, refusal tests, failure/evidence wording and item 1 use 

~~~text
A missing, unverified or wrong-principal dispatch authorization refuses FCHEM-SUB-PRINCIPAL-DENIED. An expired, replayed or widened capability refuses FCHEM-SUB-CAPABILITY-STALE. Both checks precede any work or attempt effect. Verify and durably consume the bound nonce once.
~~~
Keep the honest DSR and rch controls, budget, expiry, stop rule and cooperative boundary.

## Low

### L1 · FW-30.10 still lists two owners for the same month-24 entry

The live step correctly hands the decision to FW-10.10. The earlier month-24 recorder obligation is still a live clause in item 1 alongside the item that supersedes it.

Exact current text

~~~text
- [ ] KILL-RUNG-60 decided at the M4 exit from the transfer record in exactly one state with status, conclusion, action and re-open trigger; fallback shipped if fired (probe tack measured-only, FCHEM-PROT-NO-ADHESION-LAW, UA-60 filed); debond module row written and handed to the M4 exit record; tests through rch under RULE 1.1
- [ ] Supersedes item 1's 'debond module row written and handed to the M4 exit record': the module state record and KILL-RUNG-60 decision are handed to FW-10.10, which records the decision in the unified M4 exit record and the month-24 entry in BD-175's table (§54.9 recorder rule as amended, D1P-039)
~~~

**Fix.** Fold item 5 into item 1 by replacing 

~~~text
debond module row written and handed to the M4 exit record
~~~
with 

~~~text
debond module state and KILL-RUNG-60 decision handed to FW-10.10, which records them in the unified M4 exit record and the month-24 entry in BD-175’s table
~~~
Keep the independent transfer trigger, three fields, re-open trigger, fallback, tests and all other items.

### L2 · The M3 calendar still calls the SRP capability a worker kind

FW-19’s revised plan cells and operation checklist prohibit a new frame kind. The §54.5 exit shorthand can still be read as requiring the superseded frame extension.

Exact current text

~~~text
SRP's 1-D path if OPEN-RUNG-40 adds the worker kind
~~~

**Fix.** In §54.5 replace that exact phrase with 

~~~text
SRP's 1-D path if OPEN-RUNG-40 adds the Describe-declared capability operation (§43.6; no new frame kind)
~~~
Retain the subsequent architecture and lane clauses.

## Coverage and dispositions

| cod_v2 | Evidence and disposition |
|---|---|
| H1 | §40.2 restored frontier scope and wedge-only work. §54.10 still conflicts. See H1. |
| H2 | §54.10 uses examples. FW-10.10 inventories applicable manifest kills, keeps measured records, shorter H and OPEN-DUR-80, and plants an omission outside the old three. |
| H3 | FW-14 uses row 14. The .01 → .04 edge reaches FW-12.01/.03 and no longer reaches .08. FW-14.10 uses OPEN-OWN-08. The veto on the result of the attempt remains. See H2. |
| H4 | FW-19 and .01 distinguish ADR opening from live qualification. .02 retains all request fields and the seven-verb ratchet. See M1 and L2. |
| H5 | §26.6, §50.2 and FW-21.16 require the continuous certificate and reject point-grid-only results. A/B/C, zero assays, both longer times, OC coverage, PD-436 and PD-482 survive. cc_p7 had already updated the child. |
| H6 | §16.8 and FW-29.09 require both separations and all four axes. Equal DSC, absent orthogonal evidence, retained-core-only rejection and the independent measured-evidence guard survive. |
| H7 | §16.9, §50.2 and §56.6 preserve distinct outcomes and held-out transfer. FW-30.10 and .11 take the separate transfer record. FW-30.09 still has stale criteria. See H3 and L1. |
| H8 | Both §16.9 and §50.2 restore per-history constitutive scope. FW-30.03 independently plants omitted dwell, negative dissipation and hidden-by-pooling failure. Kendall/JKR, GF-74, PD-420, reversible limit and transfer survive. |
| H9 | BD-552.03 hashes the immutable root and appends signed mapping records. Second/third re-encodings preserve the concept ID and earlier hashes. Exact identities and refusals retained. §30.2 already says stable. |
| H10 | BD-141.06 scans production emit sites and transcripts across main, worker and MCP. Out-of-claim diagnostic plants fail, legal alias definitions/parsers pass, and both original plants remain. |
| M1 | §41.5 and the producing/recomputing children use the same framing, comparison order and input sets. Collection and collision controls remain. The TOML payload is still underspecified. See M2. |
| M2 | All 15 checked forward epics (including H3/H4/H7/M8 containers) have exact Phase, Work, Opens and Closes cells. FW-12 preserves early J-A-05 on either horizon, and FW-25’s heading is synchronized. |
| M3 | FW-08.08 requires the unfunded NoClaim/Unavailable pair, zero spend, Estimated and no L4. Arm-level NotApplicable is separate. Funded digest, expiry and both-direction reruns survive. |
| M4 | BD-142.06 cites BD-135.11 by hash, with BD-130 as producer of the chain. Measured/unmeasured status and diagnostic non-scoring survive in the connected records. |
| M5 | BD-035.03 emits the literal child ref, null journey and rule-2 stage. The later cc_p8 edit keeps those obligations. Old substrate acceptance remains. See M3. |
| M6 | §16.8 and FW-29.01 carry 3 × 3 × 5, fixed remelt, two fitted after holding one out, and both sealed holdouts. The two-fraction plant, two-mass panel, induction distributions and mandatory axes remain. |
| M7 | FW-24.10/.13 carry interim/final state and the delayed-measurement control. The actual M4 reader still hangs the citation on eventual epic closure. See M4. |
| M8 | FW-20 and .06 state the unconditional deadline and test no comparison. Predecessor criteria still require science that cannot run. See M5. |
| L1 | All 13 ledger titles now point to BD-142 and their parent tables agree. The count title and criteria use the final combined count of 253. 244 was correct before the nine new registrations, so this adjudication is sound. |
| L2 | BD-454.04/.05 now cite the §29.6 raising operations. Exact refusals, honest selection and no-pooling controls survive. |
| L3 | The fix log explicitly marks the paraphrases as summaries and identifies the tracked-history replay. Leaving the original integration file unchanged was sound under the fix-phase write scope. Both cited commits exist. |
| L4 | FW-17.03 already quotes the finite-strain-owner trigger. GF-57 never runs on a surrogate, and PD-624 and the separate PD-223 arm survive. |

| cod_v2b handoff | Evidence and disposition |
|---|---|
| 1 | BD-130.07 asserts SUPERCOOL-UNMODELLED before any law or worker call on both forms; the wrong-code plant and no recharge score remain. |
| 2 | BD-048.05 independently enumerates public output and registration boundaries; unmarked, unmapped, unresolved and empty controls remain in the merge lint. |
| 3 | BD-054.09 owns the command-level guard with BD-052.04 as the upstream entry point. Standalone and stale-digest plants write no seal. Merge/data triggers and both kills survive. |
| 4 | BD-550.03 conjoins scope predicates by purpose, treats AnyUse as identity and denies unrepresentable intersections. Commercial/noncommercial pair and recorded counsel basis survive. |
| 5 | BD-550.04 requires a live redistribution grant and share-alike conditions, with documented distributable facts for T-FACTS. The stale label and valid grant controls remain. |
| 6 | BD-550.08 latches before record persistence. Prior/provisional, one-attribution and non-counsel attempts stay denied; counsel re-signing alone clears it. |
| 8 | BD-059.03 derives proxy status from target and tested-subject provenance, rejects omitted/mislabelled tags and unresolved provenance, and preserves journey/family coverage. |
| 10 | BD-064.08 stages the fixture into a scratch runner layout with index/tree immutability, native child log ref and all three outcomes. |
| 11 | BD-065.07 and residues BD-066.08/BD-067.09 require every commit in the window, including unrelated merges and rejecting stale or missing receipts. Build evidence and BD-068 hand-off survive. |
| 12 | §40.1 and BD-067.09 distinguish declared M0 Absent stages and M1 typed refusal. BD-130.02 already covers the implemented path and correct reason. |
| 15 | Wire and pack proofs remain. BD-081.16 runs the three real re-import destinations with candidate evidence. The collector can still omit them. See H4. |
| 16 | §15 and BD-116.04 name the mass-weighted output, applicability, scope and tests without losing M_c. The public journey proof is incomplete. See M6. |
| 18 | BD-135.04 rejects corrupted/absent authority with three otherwise countable receipts. Missing, stale or mismatched records stay Pending. The unchanged refusing/shelved siblings confer no fallback gate credit. |
| 21 | BD-122.04 emits 954 on missing, invalid or late ER-E1 proof with digest and repair. BD-122.01’s internal late-edit audit check correctly retains nonzero status. |
| 23 | BD-124.05 and BD-142.13 cover their local and M1 surface evidence, with journey/API plants and model-free exemption. See H5 for the later affected surface gap. |
| 25 | BD-559.03 emits 955 with missing-registration repair and no pooled value; unit/log proofs and existing transfer/covariance cases remain. |
| 26 | BD-144.05 retains both closed-system and open-system work. It reruns PD-16 and checks Prony constraints, labelled σ, full open balances, missing flux and closed-score substitution. |
| 27 | BD-144.08 maps unmeasured coefficients to 958, with measured repair and independent FH-NO-BRIDGE control. Entry point, placement and simplex seed retained. |
| 28 | BD-127.01 keeps both internal variants, maps to 956/957 with the bad rule and repair, and asserts both public/log outcomes. AXES-MISSING and fixture logging stay. |
| 33 | FW-02.01 blocks all slots on a core-only receipt, adds the graph-first builder condition for network W2 and preserves the FW-01/FW-36 joint record without reverse edges. |
| 34 | FW-06.07 binds the whole scoring path, witness, policy, configuration, data and dependency lock. Gym-only mutation stales it. Both modes and the test-only-fingerprint rejection remain. |
| 35 | FW-19.08 records and justifies the synthetic GF-76 zero bound/error and tests the missing declaration. Known values and FW-19.06’s production declared-kinematics path remain. |
| 36 | FW-28.08 separates discovery selection/internal validation from terminal scoring, seals comparator/design before access, and plants contaminated selection. |
| 37 | FW-25.05/.07/.11 and FW-34.03/.07 block access and scoring with missing registrations and distinguish Pending, OperationallyBlocked and measured misses. Later R5 edits address FW-34’s second occurrence. |
| 40 | FW-38.10 separates scoring and disposition in steps/tests. Closure and downstream recorder still have stale criteria. See M7. |
| 42 | FW-48.05 verifies runner authorization before attempts and preserves cooperative attribution, budget, expiry and honest runners. See M8 for replay code. |

## Refusal registrations

| No. | Canonical code | §29.6 register line | App. K line |
|---|---|---:|---:|
| 954 | FCHEM-DATA-LINEAGE-AUDIT-MISSING | 6426 | 17027 |
| 955 | FCHEM-DATA-POOLING-UNREGISTERED | 6426 | 17028 |
| 956 | FCHEM-DATA-EMIT-FAMILY-LIMIT | 6426 | 17029 |
| 957 | FCHEM-DATA-EMIT-GRAMMAR | 6426 | 17030 |
| 958 | FCHEM-PROT-PARTITION-UNMEASURED | 6421 | 17141 |

Each number appears once in the register and once in App. K. Git grep on the parent of 98e7921 found no matches for the five number markers, their numeric aliases or bracketed tags. All five canonical names are also absent in the parent plan. The register has 173 entries beside the first table’s 80, for 253 canonical codes, 6 named aliases and 32 numeric aliases.

## Read-only structural checks

- import_beads.py verify — VERIFY OK; 258 plan beads, 693 plan edges, 3,052 issues, no cycles.
- import_beads.py lint --decomposed — 258/258 pass; 2,704 children, zero problems.
- check_beads_dag.py — ALL OK.
- check_plan_ids.py — 1,877 defined, 1,806 referenced, 21 existing provenance references flagged, zero duplicate Appendix K rows, zero cycles and zero topological violations.

PASS D1P RECHECK cod_v3 DONE
