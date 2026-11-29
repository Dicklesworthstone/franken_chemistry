# Round-2 bead proposals Phase C verification

**Verdict — changes required.** Four High, three Medium and two Low findings. The completion line records the end of the review.

Reviewed all 21 accepted entries, including all 17 accepted Claude-only entries, against the register, the 20 plan hunks in `7e951cd`, and the committed Beads issues. Also checked the disposition of rejected R2P-020. The plan in parent `948901e` is byte-identical to the plan at the logged baselines `ac59eab` and `e46bff4`. The export contains 42 issues tagged for accepted entries and two tagged for R2P-020. The five other changed parent issues and 46 added children belong to the concurrent decomposition recorded in the log and were included in the structural check.

## High

### H1 — R2P-003 extends local attribution to independently authenticated records

**Exact text.** §47.3, lines 11148–11153, opens with “Wherever this plan calls a record signed” and says it is “a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian”. BD-068's revised body repeats “every signed record in the plan”. But §7.2 A3, line 1373, requires “An authenticated record not authored by the predictor” for the acquisition commitment and separately names a “custodian-signed archive” as a legacy authenticity source. §47.7 rule 5 expressly says that for an external archive holder “the cooperative default leaves that record as it is”. The blanket definition lets an attribution-only surrogate be read as a custodian-signed archive, or makes an existing independent signature's status depend on the unrelated in-system custody ruling. R1P-023 and its Phase C H3 settled the cooperative interpretation for the suite's own equivalence records. The §47.7 strong-separation row remaining word-for-word does not limit the new universal sentence.

**Fix.** Limit §47.3 to the scope it can define. Use “Under OPEN-OWN-100's cooperative default, when FrankenChemistry produces a signed record, the attestation is an immutable content-addressed record carrying author, reviewer and rationale, refused without them. A content address gives integrity without authenticating an identity (§47.7 rule 4). Each record type retains its specified signer and reviewer requirements. Independently authenticated external evidence and archive provenance follow §7.2 A3 and §27.3. Owner-channel signatures follow the qualified strong-separation path in §47.7.” Keep the existing no-signing-keys sentence. In BD-068, replace “every signed record in the plan” with “this suite-authored invalidation record under the cooperative default”. BD-157's test-only mock and its production deny-all control can stand.

### H2 — R2P-015 drops the nominal-level control from the moved Shadow Lab replay

**Exact text.** Pre-integration BD-501's Scope says “(replayed on Shadow Lab once `BD-167` lands): run-order drift (`0.456` confounded vs `0.050` blocked), chamber design (`0.252` coupon-level vs `0.048` chamber means), and honest randomized complete blocks holding nominal level.” §25.7 G-GYM-80, lines 5357–5358, separately requires “(d) an honest randomized complete-block design with the correct strata passes at its nominal level, judged as an operating characteristic over independent seeds”. Integrated BD-180's Done-when, line 14142, and acceptance item 12 enumerate “planted-world arms (run-order drift, chamber design, swapped run)”. The e2e body likewise enumerates those three. A replay that performs exactly those cases on the live seal chain and never checks the separate nominal-level control satisfies that list. Keeping the control in BD-501's simulated tests preserves local coverage only.

**Fix.** In BD-180's Done-when, body and item 12, replace the three-case list with “BD-501's run-order drift, chamber design, honest randomized complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms”. In the replay test, require the same assertions as BD-501, including the swapped-run strategy outcomes, refusal and full enrollment. Carry the explicit honest control into BD-501's cross-reference to BD-180. Keep the recorded deferral where the selected D-003 manifest gates BD-167. BD-180 already has all four input beads in its ancestry.

### H3 — R2P-016 makes the live discrimination check optional in a shelved-input form

**Exact text.** BD-172's Done-when, line 14119, puts “and BD-506's J-B-05 discrimination step rerun inside it (beads R2), or, as its **shelved-input form** (BD-403 or BD-404 shelved; §56.7 item 5; R4 review), that slot measured-only with its refusals” before the remaining closure clauses. The `or` can select the measured-only alternative for the preceding conjunction, skipping the new BD-506 rerun even though only BD-403 or BD-404 was shelved. BD-506 is live in those projections and §56.0 rule 3 requires the composer to rerun its e2e. The committed BD-172 body, line 87, already tests the discrimination step in the live mode and all three shelved-input modes.

**Fix.** Move the BD-506 clause after the closing `fallback);` as a separate mandatory clause. Use “BD-506's J-B-05 discrimination step rerun inside the journey in both ordinary and shelved-input forms (beads R2);”. Preserve the existing slot fallbacks. Sync the Done-when section and acceptance item 1 to it. The added edge is correct.

### H4 — R2P-018 can time a newly frozen configuration after a failed drift control

**Exact text.** Old BD-188, parent line 14115, required “the energy-drift control passes at the frozen timestep without bond constraints (or with declared constraints if added to `g-rung-15.toml`; beads R1)”. Integrated BD-189, line 14122, allows a different tuple if “that control reruns at the frozen values before any timed run”. Its body, lines 136–137, refuses a mismatch “until that control reruns on the frozen case”. A case with a changed timestep or constraint set can run the control, fail it and still satisfy that literal condition. BD-188 also calls its local test configuration “the values BD-189's `g-rung-15.toml` freezes”, although BD-189 explicitly allows a different tuple after retesting.

**Fix.** In BD-189 use “timestep (with any constraint set, covered by BD-188's passing energy-drift control, or by a passing rerun of that control at the frozen values before any timed run; beads R2)”. Require the runner to deny timing after a failed or missing rerun. In BD-188 replace “the values BD-189's `g-rung-15.toml` freezes” with “BD-189 qualifies the frozen values before timing”. Update both body sections, first acceptance items and runner test text. Exercise the case where the old tuple passes and the distinct frozen tuple fails. The freeze remains BD-189's responsibility.

## Medium

### M1 — R2P-008 leaves BD-120's close evidence tied to sampler failure

**Exact text.** The new Done-when permits an `OperationallyBlocked` close “if BD-072 recorded the OPEN-RUNG-17 default (production runs withheld) and no confirmation exists by G-RUNG-07's month-6 end”. The evidence section, lines 137–138, still requires “the `OperationallyBlocked` KILL-RUNG-04 record citing BD-402's verdicts”, and acceptance item 6 only describes this status “if no pilot sampler passed BD-402”. Acceptance item 10 preserves the production guard but supplies no evidence of the new dated close. A sampler can pass while the operator has still given no confirmation.

**Fix.** Add the second basis alongside the sampler basis in item 6 and the evidence section. Use “`OperationallyBlocked` KILL-RUNG-04 record citing either BD-402's no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's month-6 end”. Add the latter case to the failure table. Keep the distinct no-runner form and the measured-miss restriction.

### M2 — R2P-007 leaves BD-125's checklist requiring its descendant's record

**Exact text.** Revised acceptance item 7 says CG2-02 executes “when BD-136 records the M1 gates at HEAD, and this close reason never cites a CG2-02 pass”. Item 8 still says “Close reason names the G-DATA-09 record, the seal hash, the attempt-policy record and the CG2-02 record (CGR-08)”. BD-125's own evidence, lines 140–141, says “The G-VV-CG2-02 record is BD-136's, a dependent; this close reason never cites it”. The integration corrected item 7 and kept the contradiction in the same list.

**Fix.** Replace the last object in item 8 with the evidence available to the bead. Use “Close reason names the G-DATA-09 record, the seal hash, the attempt-policy record and the sealed item 4 oracle-fixture hashes (CGR-08). BD-136 cites the later CG2-02 execution record.”

### M3 — R2P-010 leaves the phase acceptance shorthand ambiguous about two arms

**Exact text.** §54.3, line 12990, adds “G-CLM-100 (BD-608; OS arm after OPEN-OWN-100), G-SUB-104's M1 arms (BD-084, BD-675, BD-607, BD-608; beads R2).” §50.2 instead says “the OS arm only after OPEN-OWN-100 chooses strong separation”. BD-142's Done-when and item 15 keep that condition and allow “BD-675's recorded deferral” for restore. §54.3 mentions the deferral in the next sentence without saying how it satisfies the new list. An owner ruling for cooperative custody can be read as triggering the OS arm, and a legitimate restore deferral can be mistaken for missing acceptance evidence.

**Fix.** Make §54.3 use the same conditions as BD-142. Use “G-CLM-100 (BD-608, with the OS arm only after OPEN-OWN-100 chooses strong separation), G-SUB-104's M1 write/recovery arm (BD-084) and restore arm (BD-675, extended by BD-607 and BD-608, or BD-675's recorded restore deferral under §29.7; beads R2).” Keep the records outside the wedge rows.

## Low

### L1 — R2P-015 leaves an obsolete replay pointer in BD-501

**Exact text.** BD-501's Scope, line 24, still ends the swapped-run bullet with “wired through `ingest.observation` on Shadow Lab once `BD-151` and `BD-167` land.” Its Done-when and other body sections now name BD-180 as the owner.

**Fix.** Replace that phrase with “wired through `ingest.observation` on BD-167's Shadow Lab at BD-180 (uses BD-151 and BD-167; beads R2)”.

### L2 — R2P-019's duplicate gate summary omits the refusal detail

**Exact text.** §27.3, line 5823, adds “refuse DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`; beads R2)”. §50.2, line 12220, adds “`FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element”. BD-157's refusal-arm and design text already require that detail. §27.3 repeats the gate under the same ID with an incomplete expectation.

**Fix.** In §27.3, add “, naming the missing §9.6 element” immediately after the refusal code. Keep the same code and the full refusal in §50.2.

## Register coverage

| Entry | Phase C check |
|---|---|
| R2P-001 | §53.2 and §54.2 name (f) at month 1, with the release-specific basis or provisional-grant default. BD-001 and BD-550 already carry the deadline and recorder split. |
| R2P-002 | BD-553 → BD-018 lands in plan and export. BD-553 depends on and validates against the schema while retaining the four clean-clone cases. BD-605 and BD-192 keep their plan-field approach. |
| R2P-003 | §47.3 insertion and BD-068/157 edits landed. The test-only fingerprint and production refusal survive. The universal scope conflicts with external authentication (H1). |
| R2P-004 | Compared all six rewritten checklists. BD-450 item 12 and BD-601 item 6 survive verbatim. The rank-only fixture, both identity routes, five re-keyed rows, live allocator move and no-early-G-CLM-06 rule survive. BD-024/025 retain the additive path items. |
| R2P-005 | CGX-08 and OPEN-GYM-01 now specify canonical names with alias crosswalks. Appendix K has both locations. BD-085/089/090 already cite the canonical names. |
| R2P-006 | G-GYM-13 and BD-102 run the proposed `study.run` battery on one lineage before approval. Chunking must give the right refusal, and full retry charging and the scorecard/ledger equality survive. |
| R2P-007 | Compared all 13 lists. The four-receipt BD-118 publication requirement and its deferrals survive, and BD-137 retains the independent written proof and ≤ 1-hour audit. BD-125 still contradicts its corrected criterion (M2). |
| R2P-008 | OPEN-RUNG-17 and BD-120 get the month-6 unconfirmed form with BD-072 upstream. The old sampler, host, measured-miss and no-runner clauses survive. The close evidence needs alignment (M1). |
| R2P-009 | BD-185 → BD-089 lands in both sources. The input and item 11 wait for the same refusal producer, retain the JSON-lines field list and guard against interpreting an absent producer as zero measured refusals. |
| R2P-010 | BD-142 gains all four gate records, and the five named provider beads are upstream. Its existing wedge rows, records, fallbacks and defaults are intact. §54.3 needs the same conditions (M3). |
| R2P-011 | §12.5 and Appendix K cite the existing late-seal code. BD-117's unit, failure, OPEN and added acceptance text preserve `Prior` and the refusal. |
| R2P-012 | BD-560's initial refusal gains the code, G-DATA-99 stages `ScoringTarget` at M2, and §29.6 records co-ownership. The Appendix K correction to §§50.1 and 56.4 reflects actual occurrences. BD-456 is a downstream stage marker. |
| R2P-013 | BD-132 → BD-128 and WP-33's WP-36 draw land. The body plants both declared and undeclared two-Tg data and retains the single-Tg control. |
| R2P-014 | BD-501's owned chamber-aging fixture replaces the nonexistent J-A-03 stage. Seal, replay, allocation/deviation logs and acceptance item 8's ledger receipt survive. BD-164 is a direct consumer. |
| R2P-015 | BD-167 keeps its fixture and refusal checks with BD-104 upstream. BD-180 is the common replay owner and its widest-freeze deferral matches the graph. The moved replay misses a distinct control, and one pointer is stale (H2, L1). |
| R2P-016 | BD-172 → BD-506 lands in both sources, and BD-506's body identifies its composer. The old measured-only fallbacks survive. The Done-when needs to require the rerun when BD-506 remains live (H3). |
| R2P-017 | The CG3-05 meso arm explains the retained BD-165 → BD-145 edge in plan and body. The scoped and widest closures agree with the graph. |
| R2P-018 | BD-188 owns a local configuration and BD-189 owns the freeze. PD-28, constraint option, rigid-motion check, timing caps, receipts and no-runner form survive. Passing at the frozen settings needs to be required (H4). |
| R2P-019 | §27.3, §50.2, Appendix K and BD-157 name the existing DUR4 refusal. The §27.3 copy lacks the gate's missing-element detail (L2). |
| R2P-020 | Rejected as a plan defect. BD-154/155 remove the `[U]` marker, retain descriptive-only treatment without registered cost, and preserve the fixture-scoped cost. |
| R2P-021 | Four plan sites and BD-139/166 carry the three unpooled families, preserving all PCM chains and the owner ruling on pooling. |
| R2P-022 | All four lists preserve the unaffected clauses. BD-151 retains its other forgeries, all three prohibited transformation steps and the authenticated-extraction control. BD-175/310 apply the cap-only queue split and keep the re-entry safeguards. |

## Done-when and checker evidence

Independently compared the parent and integrated plan cells for all nine changed Done-whens. BD-120, BD-560, BD-142, BD-167, BD-172, BD-189 and BD-180 gained clauses without losing old wording apart from punctuation or provenance. The added clauses can still change whether an old guard or a live check is required (H3–H4). BD-501's two Shadow replay pointers and its e2e stage were replaced as registered. Its local typed outputs, numerical fixtures, failure arms and logs survive. H2 concerns coverage at the receiving bead. BD-188's freeze reference moved to BD-189, with the lost pass requirement identified in H4. Each of the 258 plan Done-when cells equals its committed issue body's dedicated section and its first acceptance item's text after removing checklist markup and surrounding whitespace.

`check_beads_dag.py` returned `ALL OK` with 258 beads, 689 edges and 75/75 projections. The four added plan edges match the export exactly, WP-33's Draws-on cell adds WP-36, and the four exit chain lengths remain 7, 27, 42 and 52. `check_plan_ids.py` returned 0 with no duplicate Appendix K rows, cycle or topological violation, and the 21 reported provenance references. I reran the `7e951cd` importer's `verify` and `lint` logic against the committed export in memory because the live CLI path flushes the issue store and writes generated files. An independent cycle check covered the committed `blocks` graph. Results were `VERIFY OK` for 391 issues and 689 plan-bead edges, 258/258 lint pass, and zero hierarchy problems. Both generated artifacts matched the committed bytes. This verifies the committed snapshot; the working copy had later Beads activity during the review.

PASS R2P VERIFY cod_v1 DONE
