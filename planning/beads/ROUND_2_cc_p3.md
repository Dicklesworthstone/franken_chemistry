# Beads round 2 (polishing): cc_p3

Agent cc_p3 applied BEADS_BRIEF.md's polish prompt to its partition, checking each bead against the current plan (after the round-1 proposal passes). Changes were made only with `br update --description-file`, `--add-acceptance` and `--append-notes` (every write with `--lock-timeout 60000`, `RUST_LOG=error`). No issue was created, closed, deleted or reopened, no status, edge, title prefix or external_ref changed, the plan was not edited, `--force` was not used, and no file was deleted. Each bead's notes carry an `R2 cc_p3:` line. The slice was split three ways: the parent took BD-143…BD-160 and the BD-455…BD-460, BD-500…BD-504, BD-558 and BD-562 rows interleaved with them; fork A took the BD-161…BD-172 stretch with its interleaved rows; fork B took BD-173…BD-180 with its interleaved rows. Pending fix N3 (R2_PENDING_FIXES.md, for BD-160) was applied before that bead was polished.

## Partition

`planning/beads/partitions/R2_cc_p3.txt`, 74 beads, all M2 (§56.5), in table order:

- BD-143	fc-bd-143-slff
- BD-144	fc-bd-144-h1oh
- BD-145	fc-bd-145-zjco
- BD-146	fc-bd-146-81wy
- BD-147	fc-bd-147-9kt9
- BD-504	fc-bd-504-9l7w
- BD-148	fc-bd-148-uzm4
- BD-149	fc-bd-149-jn56
- BD-150	fc-bd-150-h0ds
- BD-558	fc-bd-558-keky
- BD-562	fc-bd-562-7c7b
- BD-151	fc-bd-151-s309
- BD-455	fc-bd-455-159r
- BD-152	fc-bd-152-ukt7
- BD-153	fc-bd-153-snyv
- BD-154	fc-bd-154-wqel
- BD-501	fc-bd-501-s1p3
- BD-460	fc-bd-460-snrh
- BD-155	fc-bd-155-f3cp
- BD-156	fc-bd-156-ygmj
- BD-157	fc-bd-157-zgfm
- BD-458	fc-bd-458-bmgs
- BD-459	fc-bd-459-53py
- BD-158	fc-bd-158-t4eh
- BD-500	fc-bd-500-mbts
- BD-456	fc-bd-456-2c15
- BD-159	fc-bd-159-xeae
- BD-160	fc-bd-160-hvtp
- BD-161	fc-bd-161-m2i3
- BD-503	fc-bd-503-hrir
- BD-162	fc-bd-162-lltt
- BD-506	fc-bd-506-g88i
- BD-163	fc-bd-163-wn6x
- BD-164	fc-bd-164-9ntp
- BD-457	fc-bd-457-enya
- BD-165	fc-bd-165-gulq
- BD-166	fc-bd-166-0gvm
- BD-167	fc-bd-167-w62m
- BD-168	fc-bd-168-ypcv
- BD-400	fc-bd-400-3n6m
- BD-169	fc-bd-169-nw70
- BD-170	fc-bd-170-sodp
- BD-171	fc-bd-171-uo4t
- BD-353	fc-bd-353-vjpn
- BD-190	fc-bd-190-88by
- BD-191	fc-bd-191-it56
- BD-352	fc-bd-352-p1rh
- BD-354	fc-bd-354-akf3
- BD-403	fc-bd-403-dquj
- BD-404	fc-bd-404-97le
- BD-172	fc-bd-172-ecl2
- BD-173	fc-bd-173-g32d
- BD-188	fc-bd-188-4gc3
- BD-189	fc-bd-189-ryba
- BD-174	fc-bd-174-9162
- BD-175	fc-bd-175-zoev
- BD-176	fc-bd-176-wn9y
- BD-187	fc-bd-187-ca5r
- BD-184	fc-bd-184-4zq5
- BD-177	fc-bd-177-metf
- BD-178	fc-bd-178-yugb
- BD-179	fc-bd-179-soh4
- BD-301	fc-bd-301-jian
- BD-306	fc-bd-306-kcoq
- BD-302	fc-bd-302-yntd
- BD-303	fc-bd-303-akup
- BD-304	fc-bd-304-f8a3
- BD-305	fc-bd-305-8evv
- BD-307	fc-bd-307-kj58
- BD-308	fc-bd-308-5mdw
- BD-309	fc-bd-309-jhca
- BD-310	fc-bd-310-v5sh
- BD-311	fc-bd-311-ejre
- BD-180	fc-bd-180-i327

## Bead lines (table order)

- BD-143 (fc-bd-143-slff): verified gated/released/added counts, producers and planted manifests against §56.1/§56.5/§56.7 item 5 (all match); added the R5 projection matrix with the composed counts it must reproduce, and §56.0 log fields (journey null) for checker runs.
- BD-144 (fc-bd-144-h1oh): unchanged: Done-when clauses all tested; every number (ξ_eq, ΔA/ΔG, 0.9855, PD residuals, p°/RT), refusal code and source path checked against §19, §48.3, §48.5 and §29.6.
- BD-145 (fc-bd-145-zjco): unchanged: every Done-when arm has a named test; PD-08/19/66/130/180 values, refusal codes, KILL-RUNG-06 and the CG3-05 split to BD-165 (§48.6 owner row) checked against §16, §48.3, §50.2, §51.1.
- BD-145 (fc-bd-145-zjco), follow-up from the final path scan: the J-A-03 [U] item's stale three-directory §37.2 list updated to the current layout; the invented example path data/journeys/j-a-03-foam-body/ removed; e2e reads a bead-owned fixture in the journey schema until BD-170 (descendant) registers the J-A-03 id.
- BD-146 (fc-bd-146-81wy): corrected the rate-ratio refusal source (the §50.2 G-RUNG-65 row names FCHEM-RUNG-BARRIER-STATE-MISMATCH; §29.6's RUNG row names only the owner crates); stated the widest-D-003 gated form (row 6 deferred, row 4 on BD-066's M0 path) in Inputs.
- BD-147 (fc-bd-147-9kt9): unchanged: every Done-when arm (G-DUR-02 a–d, G-DUR-03, G-DUR-04 regression and parameterized, G-DUR-510 a–e, CG3-06, CG4-02, the three refusals, e2e) has a test; §9.6 counts/powers, DUR codes and PDs checked against §9.6–§9.8, §29.6, §48.7.
- BD-504 (fc-bd-504-9l7w): unchanged: §9.7 fields, refusal precedence (SERVICE-LIFE first, then PROGNOSIS-NOT-QUALIFIED, no kill), all three enforcement paths, G-DUR-80 (a)–(e) and the L1 seal-trait fixture / BD-172 live check all match the plan.
- BD-148 (fc-bd-148-uzm4): source-line refs, refusal codes and gated form checked; Design now ties the cellular adapter to the L1-registered fchem-laws::fchem-cellular-<model>::* consumer slots that BD-303 emits to (R1P-140), so the two beads use one slot set.
- BD-149 (fc-bd-149-jn56): stale pre-R1 text fixed against the current row and §44.2 row 4: M0 FCHEM-IO-* constants stay in molgraph/polymer and are re-exported (not moved); the D-009 deferral close form replaces the [U] P-BD149-1/-2 notes; added re-export-identity and unopened-form tests, the KILL-PORT-03 -UNSUPPORTED pattern [U] with default; +2 acceptance items (9).
- BD-150 (fc-bd-150-h0ds): verified ancestry (BD-675/607/608/109/029), CG4-01's 12 oracles and FD-17 posture; Evidence now names G-SUB-105's integrity check on the FD-17 pin bump and G-SUB-104's separate restore receipt for the M2 fsqlite rebuild (§50.1 G-SUB-104 row).
- BD-558 (fc-bd-558-keky): G-DATA-96 honest parity arm restated as one physical DMA and one physical DSC test (§35.5 table, §50.1 row; the Shadow sheet does not satisfy it), with the deferred-never-PASS default [U] for the file source; tolerance marked as the registered one (4 ulp only a [U] default); +1 acceptance item (8).
- BD-562 (fc-bd-562-7c7b): numbers and G-ID-91 arms checked against §13.4/§13.5; colour rule tightened to the plan (α_c/w_sol/ν_e ranges are model outputs, Estimated; Verified only for a model-free moment bound via fchem-admit), §11.3/G-CLM-74 labelling noted, colour unit test added.
- BD-151 (fc-bd-151-s309): corrected A8 to §7.2's text (refuses chains rooted in a RunReceipt, virtual specimen or Shadow world or carrying ConstitutiveFit/LatentStateInference/ForwardPrediction steps; an extraction receipt on an authenticated-root chain is not refused, R4 review); added the honest A8 control; clause codes checked against §7.2; +1 acceptance item (7).
- BD-455 (fc-bd-455-159r): unchanged: three-field split, authorized uses, legacy-attestation mode (deny-all kept), every PD-122 arm and the G-CLM-04 regressions match §7.1–§7.2 (A3, A6, A13) and the row.
- BD-152 (fc-bd-152-ukt7): OPEN-GYM-03 default restated from §53.1 (was an invented [U] wording); PROT-TGA-01 placed on the M1 thermal_scan kernel's mass channel, not mass_tracking (§23.2 kernel table, §23.3 TGA row); kernels, stages, key axes and codes otherwise match.
- BD-153 (fc-bd-153-snyv): values checked (PD-185 double well, CG5-04 partitions, 23–76 % AR(1) note, codes); PD-05/PD-06 re-labelled as CG3-09's MD defects (§48.1) with no kMC counterpart, the network CG3-09 planted defect marked unnumbered [U].
- BD-154 (fc-bd-154-wqel): e2e now covers the Done-when's cost-registered NULL-R cohort selection (fixture cost and no-cost runs, partition counts logged, full §56.0 fields); removed the invented OPEN-OWN-11 attribution of the cost (§25.5 names no owner, [U] with default); stated §25.5's undecidable-subset definition.
- BD-501 (fc-bd-501-s1p3): every §25.7 number checked (0.456/0.050, 0.252/0.048, 0.926→0.355, ED-05 SEs and df, ED-22 0.3230→0.9184, RMSE 1.0/0.0, PD-183a/b, PD-484); e2e fixture form stated (bead-owned in the journey schema; no J-A-03 directory; BD-170 not downstream; proposal P-BD501-1); full §56.0 log fields.
- BD-460 (fc-bd-460-snrh): §11.3 worked case (e = 3), PD-178 0⁺ arm, nested-set property, FCHEM-CLM-AMBIGUITY-UNDECLARED and the BD-180 citation (§56.1) checked; e2e log fields completed to the §56.0 list.
- BD-155 (fc-bd-155-f3cp): K1 arithmetic (0.5⁴ = 0.0625, ≥ 5 units, 28 pairs one unit), KILL-RUNG-01 scope, KILL-DATA-04, the freeze form and §56.5's gated-never-dropped rule checked; run log fields completed (journey null, cohort in stage, freeze form never PASS).
- BD-156 (fc-bd-156-ygmj): the Done-when's live custody clause (only in the gate table before) now carried through Purpose, Scope, Inputs (BD-608 as ancestor), Epistemic (§47.7 rule 5), OPEN-OWN-100 default (§53.2/§54.13), a unit test, the e2e and Evidence; e2e pinned to the J0-touch fixture (j-a-01-touch) with full §56.0 fields; +1 acceptance item.
- BD-157 (fc-bd-157-zgfm): sections reordered to the template; Tests split into the four subsections (property tests added; gate-arm table; gate log journey null with full §56.0 fields); the DUR4 refusal code for a retrospective cohort marked [U] (the plan names none; default FCHEM-DUR-INSUFFICIENT-UNITS, question Q-P3); §47.7 custody vocabulary and OPEN-OWN-100 default; transitive inputs BD-050/BD-608/BD-505; stale plan line number removed.
- BD-458 (fc-bd-458-bmgs): sections reordered to the template; Tests split into the four subsections with a G-GYM-70 arm table (PD-179, memorizer, shared weights, clean cohort); e2e pinned to the J0-touch fixture (j-a-01-touch) with full §56.0 fields; PD-62 transcriber-signed check arm; BD-309's EP-24 precondition consumer noted from its row; transitive inputs; stale plan line number removed.
- BD-459 (fc-bd-459-53py): sections reordered to the template; Tests split into the four subsections with a gate-arm table (G-CLM-72 PD-172, G-CLM-03 NL-70, §20A.6 boundary, production deny-all); e2e stages corrected to §37.4's J-A-01 chain (the body had invented fchem-rung-gc/SR1a and SR2 stages), worker refusal before G-WK-01 kept visible under GR-0, full §56.0 fields; OPEN-CLM-04 restated from §6.9 (was a mislabelled 'L4 maturity' item); stale plan line number removed.
- BD-158 (fc-bd-158-t4eh): sections reordered to the template; Tests split into the four subsections with a gate-arm table; added G-DATA-04's asymmetric and discrete truths and the 0.51-vs-0.99 pairwise case (§50.1 row); e2e pinned to the Done-when's J0-touch fixture (the body sealed an unnamed synthetic family) with full §56.0 fields; numbers checked (Brier values, Clopper–Pearson [0.15811, 1]); stale plan line number removed.
- BD-500 (fc-bd-500-mbts): sections reordered to the template; Tests split into the four subsections (§10.5 numbers checked: e-BH 10 vs 0, FWER 0.1189, FDR 0.0205; subset-chain reason stated; e2e journey null, full §56.0 fields); freeze note corrected from §56.3 to §56.5's widest-freeze projected edge BD-180 → BD-500; OPEN-CLM-02 default restated from §53.1; stale plan line number removed.
- BD-456 (fc-bd-456-2c15): sections reordered to the template; Tests split into the four subsections with a gate-arm table (PD-432, representation, PD-177, PD-430); every §10.2 number checked (CRPS 0.269/0.313/0.295, ED-10 2.57023/5.91894/2.65432, IPCW 0.2511, ED-02 bounds); the J-B checkpoint fixture stated as bead-owned with journey null (the plan names no J-B directory for it); transitive inputs BD-156/BD-058/BD-453/BD-452; stale plan line number removed.
- BD-159 (fc-bd-159-xeae): sections reordered to the template; Tests split into the four subsections with a G-CLM-07 arm table (PD-185b, restart spending, PD-431/PD-497, PD-433/PD-481, registration); every §10.3 number checked; widest-D-003 freeze form added (§56.5: gated, released edge BD-180 → BD-159, G-CLM-07 moves with fchem-durability); invented TypedCoverageClaim name and the OPEN-CLM-02 attribution of §10.3's spending default corrected; e2e journey null with full §56.0 fields; stale plan line number removed.
- BD-160 (fc-bd-160-hvtp): pending fix applied (N3: custody test and evidence lines); polish: custody rule (§47.7 r5), OPEN-OWN-100 default, BD-608 input, Tests split into template subsections with property tests, IDEMPOTENCY-CONFLICT (§29.4), §56.0 log fields; +2 acceptance items (7).
- BD-161 (fc-bd-161-m2i3): KILL-WK-03 branch text replaced by the plan's gated form on either worker projection (R1P-128 rejected; BD-178 edge released); INV-WK-01 meaning corrected; BD-105 hole definition, §43.4 fail-closed rule, G-WK-04 row added; invented field lists and step count marked [U]; Tests in template subsections with §56.0 log fields; +2 acceptance items (8).
- BD-503 (fc-bd-503-hrir): INV-GYM-40 meaning corrected; mechanism-discriminating actions routed to BD-506 (§26.5 order); G-GYM-530/531 timing and §56.6 M3 row sourced; G-GYM-81 failure consequence, RULE 1.1 step rule and FCHEM-GYM-EXCEEDS-MACHINE-LAW default for the [U] lookahead cap; receipt type marked [U]; Tests in template subsections (stopping, proposal/choice, INV-GYM-81 property, §56.0 log fields); +2 acceptance items (8).
- BD-162 (fc-bd-162-lltt): Shadow Lab planted campaigns and X4 §2 F sourced; G-GYM-101 cited at §45.6; KILL-GYM-02 register fallback (§51.1) and GF-10 physical-VOI rule added; X05 IdentifiedResult decision-invariance note; wrong §56.3 reference fixed to §56.5; Tests in template subsections (firewall property, §56.0 log fields); +1 acceptance item (8).
- BD-506 (fc-bd-506-g88i): consumers corrected (BD-163/BD-180 descendants; BD-172 is not: proposal A-P1); invented operator fields and the 'Confounded' variant marked [U]; J-B-05 pre-marker refusal (§37.4) added; Tests in template subsections (best_next None, single IdentifiedResult owner, permutation metamorphic, §56.0 log fields); +1 acceptance item (6).
- BD-506 (fc-bd-506-g88i), second update: D-003 freeze forms added (scoped default runs unchanged; widest manifest gated, never closed as dropped, G-GYM-05 moves with fchem-durability).
- BD-163 (fc-bd-163-wn6x): D-003 scoped/widest freeze forms added (widest: gated, BD-180 edge released, G-GYM-05 moves with fchem-durability); §39.6 kernel form of the pair and BD-152 non-ancestry noted; VOI-unadmitted separated from gate failure; Clopper–Pearson and seed scheme marked [U]; GateKind (INV-VV-80) sourced; Tests in template subsections with §56.0 log fields; +2 acceptance items (7).
- BD-164 (fc-bd-164-9ntp): L9 wrongly mapped to FCHEM-GYM-SEALED-LINEAGE/CLUSTER-REUSE corrected (plan names no code: [U]); INV-GYM-04 restated from §22.5 and L9/L11 cited at §7.5; §50.2 failure consequence added; Tests in template subsections (cluster-invariance and denominator properties, §56.0 log fields); +1 acceptance item (6).
- BD-457 (fc-bd-457-enya): OPEN-DATA-03 default corrected to §10.6's text (lineage never split; design effect for planning only); G-DATA-71 evidence/fallback sourced; Rust sketch marked [U]; A9/G-CLM-71 cited; Tests in template subsections (lineage unit, target-level metamorphic, data/journeys/j-a-01-touch inputs, §56.0 log fields); +1 acceptance item (7).
- BD-165 (fc-bd-165-gulq): e2e realigned to the plan's J-B-03/DMA fixture (data/journeys/j-b-03-coating-dma/); §56.5's BD-165→BD-145 check done (only CG3-05's rung-meso arm needs BD-145: proposal A-P2, edge kept); D-003 freeze forms added; invented single-T tolerance/marker marked [U]; PCL/PTMO [U] restored; Tests in template subsections (vertical-shift plateau, CG3-06, WLF re-reference property); +1 acceptance item (7).
- BD-166 (fc-bd-166-0gvm): OPEN-OWN-11 (tack thresholds) wrongly cited as the two-key threshold, corrected to OPEN-DATA-750 with its default; INV-CLM-14 (forecast registration) misattribution replaced by §27.1; OPEN-OWN-06/-10 defaults sourced (OPEN-OWN-10 §39 vs §53.2 text difference: question A-Q1); Tests in template subsections for a data bead (planted controls, reproducible packs, seal transcript with §56.0 fields); +1 acceptance item (6).
- BD-167 (fc-bd-167-w62m): inputs corrected (BD-156 live seals and BD-501 AllocationPlan are not ancestors; seal/score ends run on BD-104's fixture-local records; BD-501 Shadow replay claim removed: proposal A-P3); D-003 freeze forms (widest: gated via BD-165, moves with BD-165) and §50.1 failure consequence added; Tests in template subsections (tag invariance, determinism, §56.0 log fields); +1 acceptance item (7).
- BD-168 (fc-bd-168-ypcv): refusal roles corrected (FCHEM-GYM-CAPABILITY is the session refusal, §29.3/§29.5; FCHEM-SUB-PRINCIPAL-DENIED is fchemd's one policy check, §47.7 rule 3); §29.1 never-over-MCP verb list (incl. machine:override) and UA-19 in-process condition added; fastmcp's nightly-08-25 FACT separated from ADR-013's nightly-08-31 pin; G-WEDGE-02 row 8 left to BD-177; OPEN-OWN-100 default; Tests in template subsections (registry-generated tools property, §56.0 log fields with transport); +1 acceptance item (6).
- BD-400 (fc-bd-400-3n6m): D-003 forms (scoped live; widest gated via BD-145, BD-180 edge released), worker-projection forms (live; BD-180 and BD-303 routes; orphan control) and ADR-063 record/science edge rules added; shelved form kept verbatim; IdentifiedResult sourced to BD-128 (X05); BD-145 input corrected (G-RUNG-04 closure, CG2-02 extended); struct names [U]; Tests in template subsections (bead-owned J-A-02-schema fixture, §56.0 log fields, shelved-form refusals); +1 acceptance item (7).
- BD-169 (fc-bd-169-nw70): KILL-WK-03 'fallback' replaced by the plan's gated form on either worker projection (row 2's FCHEM-WK-NOT-ADMITTED runs in BD-177's run); D-003 forms (scoped live; widest gated, BD-177 returns rows 1–3's refusals) and science-edge shelved-input rule added; 26 °C supercooling re-sourced to C080; journey path [U]; OPEN-OWN-05/-11 defaults quoted (§38.9, §25.4); Tests in template subsections (live/shelved metamorphic, §56.0 log fields); +1 acceptance item (5).
- BD-170 (fc-bd-170-sodp): INV-GYM-04/INV-CLM-14 misattributions replaced (FCHEM-GYM-NULL-MISSING, §49.3 rule 13, §25.7 FCHEM-GYM-NO-PREANALYSIS [502]); INV-RUNG-05 re-sourced to §12.7; refusal narrowed to FCHEM-RUNG-CELLULAR-OUT-OF-DOMAIN; radiation caveat to §16.2; KILL-RUNG-06 trigger/fallback and D-003 forms (scoped live; widest gated, BD-176/177 edges released) added; journey path and Unscored type [U]; Tests in template subsections (shortfall metamorphic, §56.0 log fields); +1 acceptance item (5).
- BD-171 (fc-bd-171-uo4t): D-003 item corrected (scoped default gates BD-171 with BD-155; row 3 exits on tooling via BD-177's FCHEM-PROT-NO-ADMITTED-RUNG and KILL-WEDGE-12 moves with J-B-04, so no freeze-time UNMEASURED-KILLED here); KILL-WEDGE-12 re-sourced to §40.5/§51.1, BET-08 to §2/§39.9; §54.0 rule 7 three-field disposition mapping; journey path [U]; Tests in template subsections (exclusion metamorphic, three disposition fixtures, §56.0 log fields); +1 acceptance item (5).
- BD-353 (fc-bd-353-vjpn): invented names (kinematic-form enum, convert_self_to_fick, SpinodalDiagnostic, AdmittedFreeEnergy, FickTransportOutput) marked [U] against §16.4's forms; OPEN-RUNG-09 default quoted; D-003 forms (scoped live; widest gated) added; §16.4 declared-face rule added (code [U]); Tests in template subsections (bead-owned J-B-05-schema fixture, §56.0 log fields, M3/M4 arms not claimed); +1 acceptance item (6).
- BD-353 (fc-bd-353-vjpn), second update: undeclared-face refusal corrected to FCHEM-RUNG-SOURCE-UNRESOLVED (§29.6 RUNG row; beads R1) instead of [U].
- BD-190 (fc-bd-190-88by): invented face, report and flag type names marked [U] against §16.4's FaceBehaviour/Outputs; CG0-02/CG0-03 bounds restated (1e-11 closed volume; reject-and-retry else typed refusal); INV-RUNG-13 meaning given; time scheme marked a bead choice; OPEN-RUNG-09 default quoted; D-003 forms (scoped live; widest gated) added; Tests in template subsections (MMS PD-03 p = 1.015, mirror metamorphic, §56.0 log fields); +1 acceptance item (5).
- BD-191 (fc-bd-191-it56): PD-442 meaning corrected (§23.3); §30.5 axes completed (surface keys add temperature, relative_humidity; recovery_time_to_fraction's five axes); OPEN-CLM-01 default quoted; D-003 form (live; widest projected edge BD-180 → BD-191) and dark-control repair added; code-level names [U]; Tests in template subsections (no-physics property, bead-owned J-B-05-schema fixture, §56.0 log fields); +1 acceptance item (7).
- BD-352 (fc-bd-352-p1rh): OPEN-RUNG-50/-07 defaults quoted in full (no absolute swelling or uptake claim before G-RUNG-50; χ from δ as Rank screen only; deadline M2 exit); D-003 forms (scoped: live, not a seed per §56.5; widest: gated) added; Design type names and invented per-path determinism classes marked [U]; Tests in template subsections (bead-owned J-B-05-schema fixture, §56.0 log fields); +1 acceptance item (6).
- BD-354 (fc-bd-354-akf3): OPEN-DUR-01/-02 defaults quoted from §53.1 (three state variables from the first schema, moisture first as engineering order, no ranking before markers; no local rate-law algebra); D-003 forms (scoped live; widest gated, row 6 deferred with fchem-durability) added; invented MigrantLedger/LedgerStepReceipt/SpeciesId::Water marked [U]; Tests in template subsections (bead-owned J-B-05-schema fixture, §56.0 log fields); +1 acceptance item (6).
- BD-403 (fc-bd-403-dquj): shelved form kept verbatim; KILL-DUR-61 trigger/fallback and G-DUR-61 failure consequence quoted; D-003 forms (scoped live; widest gated), ADR-063 science-edge rule (BD-172 → BD-403) and §54.4 never-blocks-the-exit rule added; invented friction/adhesion and EvaluationArea names [U]; Tests in template subsections (bead-owned J-B-05-schema fixture, §56.0 log fields, arm (c) not claimed); +1 acceptance item (5).
- BD-404 (fc-bd-404-97le): shelved form kept verbatim (FCHEM-DUR-AGING-UNSEPARATED kept as one of erase-and-retest's refusals per KILL-DUR-60's fallback); J-B Tg fact restated from §9.3.1/§39.1; KILL-DUR-60 and UA-61 quoted; D-003 forms (scoped live; widest gated), ADR-063 science-edge rule and §54.4 rule added; invented type names and glass_in_window inequality [U]; Tests in template subsections (G-ID-01 order property, §56.0 log fields, arms (b)–(d) not claimed); +1 acceptance item (5).
- BD-172 (fc-bd-172-ecl2): shelved-input forms kept verbatim; D-003 forms (scoped live, row 4 on its MR47 battery; widest gated, BD-177's row-4 form on J-B-02's M0 path) added; OPEN-OWN-12/OPEN-DUR-80 defaults quoted (unsourced 'beyond observed horizon' dropped); BD-156 sourced as transitive ancestor via BD-191; BD-506 non-ancestry noted (A-P1); journey path [U]; row-6 receipt left to BD-146; Tests in template subsections (live/shelved metamorphic, §56.0 log fields); +1 acceptance item (5).
- BD-173 (fc-bd-173-g32d): OPEN-SUB-04 default (carries OPEN-WK-01), KILL-WK-02 earliest month 15 and measured-records-only, pre-admission no-worker state, §50.0 desk check PENDING; [U] on illustrative names and unnamed harness home; Tests in template subsections with streak property/metamorphic tests and §56.0 log fields; +3 acceptance items (7).
- BD-188 (fc-bd-188-4gc3): C1/C2 mode unit tests and gate row (the Done-when's BET-18 clause had no test); frozen-timestep seam with downstream BD-189 stated with fail-closed default [U] and filed as proposal P-B1; +2 acceptance items (14).
- BD-188, BD-189 (follow-up update): log rule corrected to §56.0 (journey null, stage names the fixture; was all null [U]).
- BD-189 (fc-bd-189-ryba): unit tests and gate rows for the Done-when's own-run-per-configuration (C2 reuse) and cap-before-window clauses, which had none; frozen-timestep default tied to BD-188's drift control [U] (proposal P-B1); +2 acceptance items (12).
- BD-188, BD-189 (follow-up update): log rule corrected to §56.0 (journey null, stage names the fixture; was all null [U]).
- BD-174 (fc-bd-174-9162): PD-550 named for the eligibility arm (body said no PD id); §54.9 K2 row's 'UA crate still builds at M3 if BET-09 passed' added; stale round-1 P-01 seam note replaced by the Done-when's M3 fold rule, interim state [U]; log stage names the fixture per §56.0; +1 acceptance item (11).
- BD-175 (fc-bd-175-zoev): residue fixed: body and acceptance item 4 still said every unentered lane is CAP-QUEUED, against the beads-R1 Done-when's two forms (CAP-QUEUED only when cap-held; design (unfunded/gated) otherwise); module M2-entry states scheduled/gated (was in-progress/scheduled); stale P-02 notes replaced; two gate rows and §56.0 log added; +2 acceptance items (10), item 4 left in place (question Q-B1).
- BD-176 (fc-bd-176-wn9y): OPEN-OWN-100 corrected (the OS-principal arm is BD-608's second slice under a strong-separation ruling, not this bead's); custody-label row added to the gate table (§47.7 rule 5); rest checked against §28.1, §37.5 row 5, §51.1 and the freeze projections, unchanged.
- BD-187 (fc-bd-187-ca5r): NULL-0/NULL-1 corrected to §25.5's definitions (nearest seed card; additive rule of mixtures), null-arm application to a recovery series marked [U] with default; rest checked against §23.3, §36.4, §38.7, §43.4, the D-003 and worker/no-runner forms, unchanged.
- BD-184 (fc-bd-184-4zq5): unit check and evidence line for the Done-when's emitter-in-its-own-earlier-change clause (J-C change touches only data/; emitter present at its parent), which had none; ancestry of named crates checked (BD-145/BD-190 correctly non-ancestors); +1 acceptance item (8).
- BD-177 (fc-bd-177-metf): unchanged: checked against §22.5/§51.1 (KILL-GYM-06's three conjunctive arms, KILL-GYM-01 manifests with VOI excluded), §37.5 rows 4 and 8, §56.5's scoped and widest producer lists, §43.4 and §29.5/§29.6 codes; all match.
- BD-178 (fc-bd-178-yugb): 17-gate list, owners and branch deferrals re-checked against §48.14's M2 row and §56.5's freeze manifests (all match); only the e2e log line changed (journey null, stage names gate and arm, per-arm outcomes; §56.0).
- BD-179 (fc-bd-179-soh4): BD-141's one generator and its xtask docs --check named as the CI diff gate (MCP tool docs joining it is a [U] default); §56.0 log fields completed (journey null, stage names the example); codes and OPEN-GYM-02 re-checked, otherwise unchanged.
- BD-301 (fc-bd-301-jian): unchanged: OPEN-OWN-40 options and default (§53.2, §54.13), UA-40/UA-41 App. F rows and the non-blocking rule (BD-301 not an ancestor of BD-302) all match the current plan.
- BD-306 (fc-bd-306-kcoq): re-checked against the Phase C Done-when (BD-561 verdict clause, RouteEvaluationPlan in fchem-arena, bounds 146/18/5 and the α-wiring vector) and ancestry (all cited inputs are ancestors); only the stale P2 LOC note resolved to fchem-arena and the harness log given the §56.0 journey-null/stage/crate fields.
- BD-302 (fc-bd-302-yntd): explicit unit tests for the Done-when's vitrification clause (fixture Tg(p) SlotClaim; FCHEM-PROT-NO-ADMITTED-RUNG while SR1b Tg(p) is unadmitted) and Castro-Macosko events, which were only in Design; rest re-checked (GF-40/41/43/76/77 values, PD-141/143/144/424/425, pin-bump PR) and unchanged; +1 acceptance item (21).
- BD-303 (fc-bd-303-akup): the Phase C gated-consumer clause (BD-148 gated, G-RUNG-09 deferred links, relative_density as SeedPrior) given a unit test and a gate row; BD-148 noted as not an ancestor; e2e on a bead-owned fixture in the j-a-rise schema, logged journey J-A-03 and stage J0-rise (was journey J0-rise, invented stage gas-morphology); +1 acceptance item (10).
- BD-304 (fc-bd-304-f8a3): e2e log journey corrected (was J-B-03, which is the coating DMA stage of BD-132; now the j-b-film-cure journey.toml id, [U] as §37.2 gives none); GF-76 values, ancestry (BD-302, BD-190, BD-144, BD-353, BD-048, BD-143) and every Done-when clause re-checked, otherwise unchanged.
- BD-305 (fc-bd-305-8evv): e2e log journey J-A-03 with stage J0-rise, per §37.2 (was journey J0-rise); §31.6 recipe and route values (45.73 pphp, [0.0933, 0.0938]), OPEN-OWN-11, never-a-wedge-row (§37.4) and ancestry re-checked, otherwise unchanged.
- BD-307 (fc-bd-307-kj58): the Phase C ClusterAccessLog clause (missing history counts as opened, so ineligible) added to Design step 4, a unit test and a planted access-check row; §56.0 log given journey null, stage naming the fixture and crate; the §54.0 rule 7 status mapping and ancestry re-checked; +1 acceptance item (14).
- BD-308 (fc-bd-308-5mdw): e2e log given journey J-A-01 (§37.2's j-a-01-touch) and a named stage; ancestry (BD-040/041/043/048/350/018/021; BD-145 not an ancestor), §30.2's identity row, §44.2 rows 6 and 9, PD-231's 4 vs 2.5 fixture and the no-shelved-form rule re-checked, otherwise unchanged.
- BD-309 (fc-bd-309-jhca): invented path docs/delivery/beads_graph.json replaced by the §56 bead graph; a unit test for the Done-when's EP-24 precondition (no seal without exposure_screening_contract; BD-458 executes it); §56.0 log given journey null, stage naming the fixture, crate and refusal; PD-266, OPEN-OWN-06, KILL-GYM-40 and FCHEM-GYM-PANEL-INCOMPLETE re-checked.
- BD-310 (fc-bd-310-v5sh): CAP-QUEUED residue in Scope and the record checks fixed to the Done-when's two forms (eligible cap-held lanes CAP-QUEUED; gate-blocked or unfunded lanes design (unfunded/gated) under G-PORT-101), with a planted misclassification check; +1 superseding acceptance item (9); item 5 left in place (Q-B2).
- BD-311 (fc-bd-311-ejre): invented docs/delivery/beads_graph.json references replaced by the §56 bead graph (ancestor and not-ancestor lists re-checked with anc.py, all correct); stale Round 1 pointer resolved to §56.5 BD-311; xtask source file marked [U]; §56.0 log given journey null, stage naming the report, crate and refusal; decision rows 1, 3, 7 and the xtask G-SUB-06 exemption confirmed.
- BD-180 (fc-bd-180-i327): Phase C ADR-063 module clause (G-DUR-60 (a)/G-DUR-61 shelving records via BD-172's shelved-input form, deferred only under widest D-003) added to Scope, Design and acceptance; invented beads_graph.json, PLAN_R7 and R1P-134/R1P-142 references removed; §37.5 freeze row's widest-manifest scope and no-series-crate rule added; §56.0 log for the verification runs; rows 1-8 by branch, the 26 blockers, the scoped and widest producer edges (BD-193; BD-154/158/162/191/500) and the §54.4 kill list re-checked (match); +1 acceptance item (11).

Log corrections appended during the round (kept as written):

- Fork A acceptance-count correction (counts in parentheses above undercounted the verbatim Done-when item): BD-506 7, BD-168 7, BD-169 6, BD-170 6, BD-171 6, BD-353 7, BD-190 6, BD-352 7, BD-354 7, BD-403 6, BD-172 6 (verified with br show).

## Proposals

### From parent slice (cc_p3: BD-143…BD-160, BD-455…BD-460, BD-500/501/504/558/562)
- **P-BD501-1 (BD-501, fc-bd-501-s1p3): e2e names a J-A-03 aging comparison, but J-A-03 is the foam-body journey with no aging stage, and its composing bead BD-170 is not a descendant of BD-501.** Plan text (§56.5 BD-501 Done-when): "e2e: a J-A-03 aging comparison sealed and replayed with JSON-lines allocation and deviation-strategy logs". §37.4 / §37.6 J-A-03 "Foam body | Cellular scaling, composite k bounds, foam-layer effusivity, Prony comfort at skin temperature"; §37.2 lists no J-A-03 directory (only `j-a-rise/` for its J0-rise stage). §56.0 rule 3 has the composing journey bead re-run the check, but no journey bead downstream of BD-501 composes J-A-03 (BD-170 deps: BD-145, BD-154, BD-166). Reason: the e2e stage named does not exist as a journey stage and nothing re-runs it. Suggested fix (lead's choice): name a chamber-aging comparison on the J-A-04 compression-set series (BD-187, §38.6) or the J-B-05 aging schema (PROT-AGE-01…07), or state that the fixture is bead-owned and composed by BD-164 (G-GYM-10), which is downstream. Default used in the bead: a bead-owned fixture in the journey schema, foam-body specimens under a chamber-aging factor, claiming no J-A-03 stage.
- **Cross-reference (BD-501):** fork A's A-P3 covers the other BD-501 seam: its Done-when replays the planted-world arms "on Shadow Lab once BD-167 lands" and wires them "through `ingest.observation` on Shadow Lab once BD-151 and BD-167 land", but BD-501 is not an ancestor of BD-167, so no bead owns that replay. The BD-501 body keeps the fail-closed default (full contract on simulated `fchem-vv` fixtures, typed hook exposed, no replay claimed); P-BD501-1 and A-P3 can be resolved together.

### From fork A (BD-161…BD-172 slice)
### A-P1 (edge or wording; Low): BD-506's e2e is "the J-B-05 discrimination step", but BD-172 (the J-B-05 journey bead) is not a descendant of BD-506
- **Reason.** §56.0 rule 3: "The journey bead that composes the stage reruns the same check inside the journey, and the
  crate must appear in `crates_exercised` within 14 days of crate creation". BD-506 (§56.5, WP-20; deps BD-147, BD-502,
  BD-503) ends "e2e: the J-B-05 discrimination step logs structural classes, confusion graph, incremental information
  and best next action in JSON-lines". BD-172 (WP-33; deps BD-147, BD-131, BD-190, BD-191, BD-352, BD-354, BD-504,
  BD-403, BD-404) has no path to BD-506, and its Done-when does not name the discrimination step. §37.4 lists J-B-05's
  MechanismDiscrimination as M2–M5. Adding the edge makes no cycle (BD-506 and BD-172 are unrelated in the graph), keeps
  row order (BD-506's row is above BD-172's) and does not change §55.1 (WP-33 already draws on WP-20).
- **Exact plan text it would change (option a, edge).** §56.5 row BD-172, Depends-on cell:
  `BD-147, BD-131, BD-190, BD-191, BD-352, BD-354, BD-504, BD-403, BD-404` → append `, BD-506`, and add to its Done-when
  after "PROT-AGE-60 plan rerunning their J-B-05 e2e checks inside the stage (§56.0 rule 3)": "and BD-506's J-B-05
  discrimination step".
- **Option b (wording only).** State in BD-506's row that the J-B-05 discrimination step is composed into the journey
  after M2 (§37.4: M2–M5), so its rerun belongs to a later-phase journey bead.
- **Default used.** BD-506's body flags the gap; BD-172's body does not claim the rerun. No edge changed.

### A-P2 (edge; Medium): resolve §56.5's open check "whether BD-165 needs BD-145"
- **Reason.** §56.5 (D-003 freeze paragraph): "The polishing round checks whether BD-165 needs BD-145 and, if not, drops
  that edge so WLF/TTS (NS-03) survives the widest freeze too." BD-165's Done-when ("G-DATA-13 on generated cards;
  `FCHEM-PROT-TTS-INVALID` … `first-order-in-window` …; the `vertical_shift` axis declared and recorded; the
  single-temperature Prony card path, which refuses `FCHEM-PROT-OUT-OF-BOX` off its temperature; CG3-05 relations;
  e2e: `J-B-03`/DMA fixture …") sits in `fchem-protocol` (§36.1 workflows; CG3-05's M1 owner at the TTS card boundary)
  and `fchem-packs` (G-DATA-13). The only clause that needs `fchem-rung-meso` (BD-145's crate) is CG3-05's M2 arm there
  (§48.6 owners: "`fchem-protocol` (TTS card boundary, M1); worker over `TemperatureShift` (M1); `fchem-rung-meso` (M2;
  beads R1)"). BD-145's Done-when does not name CG3-05. BD-128 (the other dep) supplies the Prony fitter.
- **Proposed plan text (option a: drop the edge).** §56.5 row BD-165, Depends-on `BD-128, BD-145` → `BD-128`; append to
  BD-145's Done-when "; CG3-05's `fchem-rung-meso` arm on its `TemperatureShift` path (§48.6)"; and replace the §56.5
  sentence "The polishing round checks whether BD-165 needs BD-145 and, if not, drops that edge so WLF/TTS (NS-03)
  survives the widest freeze too." with "BD-165 does not depend on BD-145, so WLF/TTS (NS-03) survives the widest freeze
  too; CG3-05's `fchem-rung-meso` arm is BD-145's." Rerun the §56.1 graph check: BD-165 leaves the widest gated closure,
  and BD-167 (deps BD-151, BD-165) still reaches it only if BD-151's path is live; recompute.
- **Option b (keep the edge).** Replace the same sentence with "BD-165 keeps its edge to BD-145 for CG3-05's
  `fchem-rung-meso` arm, so under the widest freeze WLF/TTS waits with `fchem-rung-meso`."
- **Default used.** Edge kept; BD-165's body records both D-003 forms and names the single dependency on BD-145.

### A-P3 (missing dependency; Medium): BD-167's Shadow round trip needs live seals (BD-156), and BD-501's Shadow replay has no owner
- **Reason.** §35.1's kit is "`predict.seal` → `lab.sheet` → physical run → `ingest.observation` → fitter (§36) →
  `predict.score`", and §50.1 G-DATA-10 is "Full Shadow round trip: the kit runs". `predict.seal/list/score` are BD-156's
  (§56.5: "`predict.seal/list/score`; the seal chain replays …"), and §55.1 WP-35's entry is "Seals (WP-22)". Yet BD-156
  is not an ancestor of BD-167 (deps BD-151, BD-165; BD-151 reaches BD-150 but not BD-156). Separately, BD-501's row
  says its planted-world arms are "simulated `fchem-vv` fixtures, replayed on Shadow Lab once BD-167 lands", and §35.1
  puts the sealed `AllocationPlan` on the lab sheet, but BD-501 is not an ancestor of BD-167 either, and no bead names
  the replay. Both edges are cycle-free (BD-167 is not an ancestor of BD-156 or BD-501) and keep row order (both rows are
  above BD-167's).
- **Exact plan text (option a).** §56.5 row BD-167, Depends-on `BD-151, BD-165` → `BD-151, BD-165, BD-156, BD-501`;
  append to its Done-when "; the kit runs on BD-156's live seal chain, and BD-501's planted-world arms (run-order drift,
  chamber design, swapped run) are replayed through Shadow Lab"; and add WP-22 and WP-19 to §55.1 WP-35's "Draws on"
  cell (`WP-03, WP-06, WP-18, WP-34, WP-36`). Rerun check_beads_dag.py; BD-167 is in the widest D-003 gated closure
  already, so the projection should not change.
- **Option b.** Keep the graph and amend BD-501's "replayed on Shadow Lab once BD-167 lands" to name the bead that
  replays it (e.g. BD-180's exit record, which has both as ancestors), and state in BD-167's row that its seal ends use
  BD-104's fixture-local records until BD-156.
- **Default used.** BD-167's body runs the seal ends on BD-104's fixture-local `PredictionSeal` records and claims no
  BD-501 replay.

### From fork B (BD-173…BD-180 slice)
### P-B1 (plan defect, Low): BD-188's drift control runs "at the frozen timestep" that only BD-189 freezes
- **Reason.** BD-188's Done-when says "the energy-drift control passes at the frozen timestep without bond
  constraints (or with declared constraints if added to `g-rung-15.toml`; beads R1)". `g-rung-15.toml` is frozen by
  BD-189, which depends on BD-188, so BD-188 cannot close on evidence that cites the frozen file. No edge change is
  needed; the text should say which timestep BD-188 tests and bind BD-189's freeze to it.
- **Exact plan text (§56.5, row BD-188):** `PD-28 (a planted Newton's-third-law violation) fails and the energy-drift
  control passes at the frozen timestep without bond constraints (or with declared constraints if added to
  \`g-rung-15.toml\`; beads R1)`
- **Suggested replacement:** `... passes at the timestep (and any constraints) declared in the probe configuration
  that BD-189's \`g-rung-15.toml\` freezes unchanged; a different frozen timestep or constraint set reruns the drift
  control before any timed run ...`, with the matching clause in BD-189's row.
- **Default used in the beads:** exactly that reading, marked [U], in BD-188 and BD-189.

## Questions for the lead (each with the fail-closed default used)

### From parent slice (cc_p3: BD-143…BD-160, BD-455…BD-460, BD-500/501/504/558/562)
- **Q-P1 (BD-149, fc-bd-149-jn56): stale acceptance item 6.** It reads "M0 FCHEM-IO-* codes (SMILES syntax/valence/stereo-ambig, SMARTS unsupported, BigSMILES desc) migrate from molgraph and polymer unchanged with regression tests green", against the current Done-when ("shared M0 `FCHEM-IO-*` constants stay in molgraph and polymer unchanged and are re-exported by `fchem-io`", §44.2 row 4). The brief bars `--acceptance-criteria`, so the item cannot be edited in this round. Appended item 9 states the correct rule. Fail-closed default used: item 9 and item 1 govern; item 6's "migrate" is read as "stay and are re-exported". Lead: replace item 6's "migrate from molgraph and polymer unchanged" with "stay defined in molgraph and polymer unchanged and are re-exported by fchem-io".
- **Q-P2 (BD-151, fc-bd-151-s309): loose acceptance item 3.** It lists a "synthetic/Shadow/RunReceipt/LatentStateInference chain" as refused on A8, which reads broader than §7.2 A8 (refuses chains *rooted* in a RunReceipt, virtual specimen or Shadow world, or carrying a ConstitutiveFit / LatentStateInference / ForwardPrediction step; an extraction receipt on an authenticated-root chain is not refused, R4 review). Appended item 7 states the exact rule. Fail-closed default: items 1 and 7 govern. Lead: align item 3's wording with item 7.
- **Q-P3 (BD-157, fc-bd-157-zgfm): DUR4 refusal code.** G-GYM-09's refusal arm (§27.3, §50.2) refuses DUR4 for a retrospective cohort lacking §9.6 enrollment/ascertainment design but names no FCHEM code. Default used: `FCHEM-DUR-INSUFFICIENT-UNITS` (§7.6; no unit counts toward DUR4 without a §9.6 roster), with the missing §9.6 element named in the refusal. Lead: confirm or name a dedicated code in §29.6.
- **Q-P4 (BD-154, fc-bd-154-wqel; also BD-155): NULL-R registered decision cost has no owner.** §25.5 prices defer-and-assay against wrong choices "at a registered cost" but names no OPEN item, owner or deadline for registering it. Default: no registered cost; NULL-R deferrals reported descriptively, no decision-loss win claimed (§25.5, G-GYM-12); e2e fixtures register a fixture-only cost. Lead: name the owner/OPEN item if a production cost is intended.

### From fork A (BD-161…BD-172 slice)
### A-Q1 (Low): OPEN-OWN-10's default reads differently in §39 and in §53.2 / §54.13
- §39 requirement table (line ~9302): "| OPEN-OWN-10 | Polyol and crosslinker class of the owner's target (C092) | Ester,
  ether and polycarbonate as separate families |". §53.2 (line ~12751) and §54.13 (line ~13215): "Ester and ether as
  separate families; all PCM chains carried" / "Ester and ether as separate families; all PCM chains".
- Default used (BD-166): keep ester, ether and polycarbonate unpooled, which satisfies both readings. The lead may want
  one wording in all three places.

### From fork B (BD-173…BD-180 slice)
### Q-B1: BD-175 acceptance item 4 contradicts the current Done-when
- `fc-bd-175-zoev` item 4 reads "every unentered lane recorded CAP-QUEUED with its re-open trigger, never dropped".
  The beads-R1 Done-when records `CAP-QUEUED` only for a lane held back strictly by the cap, and
  `design (unfunded/gated)` for an entry-gate-blocked or unfunded lane. The brief forbids replacing the list, so the
  item stays. **Default used:** a new item (11) states the two forms and says it supersedes item 4's wording; the lead
  may want to rewrite item 4 when the acceptance lists are next regenerated.

### Q-B2 (BD-310, stale acceptance item 5; same pattern as Q-B1)
- `fc-bd-310-v5sh` item 5 reads "Every capped lane not entered recorded CAP-QUEUED with its re-open trigger".
  The beads-R1 Done-when splits that into CAP-QUEUED (eligible, held back by the cap) and design (unfunded/gated)
  (entry-gate-blocked or unfunded, G-PORT-101). **Default used:** superseding item 9 added; the lead may rewrite item 5.

## Check outputs

```
$ python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
plan: 258 beads, 685 edges; br: 258 issues, 685 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id
(exit 0)

$ python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
(exit 0)

$ br dep cycles --json
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
(exit 0)
```

PASS BEADS R2 cc_p3 DONE
