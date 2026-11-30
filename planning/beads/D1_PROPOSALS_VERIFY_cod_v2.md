# D1 proposals · Phase C · cod_v2

## Verdict

Needs fixes. The eight changed BD Done-whens preserve their former clauses and match the §56 rows byte-for-byte in both the container section and acceptance item 1. The plan and live issue graph pass structural verification. The findings below concern remaining scope, gate, evidence or synchronization defects.

I replayed all 97 logged plan replacements from `0cda2d5^`. The result equalled the entire plan blob in `0cda2d5`, including changes with shared hunks. I checked 65 register dispositions, including 61 accepted entries, and the bookkeeping entry. I checked the 191 logged operations across 190 distinct issues with current `br show --json --no-auto-import --no-auto-flush` and cross-checked their description, title, acceptance, labels and notes against tracked JSONL. For an unchanged or summary-only operation, I checked the operative clauses rather than treating the log's paraphrase as literal bead text. The snapshot was taken after the round-4 follow-ups. The concurrent post-D1 §47.2 attribution edit is outside this review. Current findings below use the live text unless marked historical.

## High

### H1 · D1P-033 / cc_e2 Q#33 · The combined month-6 freeze loses frontier coverage

**Exact text.** Before D1, §40.2 read `Freeze new crates and all [F]/[M] lanes`. The integrated row reads `Freeze new crates, new rows and all [M] lanes (per §54.10; beads D1)`. §51.1's narrower standalone KILL-WEDGE-06 action is `Freeze new crates and all [M] lanes until the wedge gates pass with fresh receipts`. The combined rule in §54.10 also says `work only wedge rows until the ratio holds`. The integrated calendar silently drops the explicit frontier restriction and omits the wedge-only restriction it cites.

**Fix.** Restore `[F]/[M]` in the combined calendar row and keep `new rows`. State the wedge-only constraint on the combined action as well. Keep the standalone KILL-WEDGE-06 action in §51.1 separate. If dropping the frontier freeze was intended, record that change as an explicit owner ruling and reconcile the calendar and phase actions together.

### H2 · D1P-007 · The M4 cap check only requires three future kills

**Exact text.** §54.10 says ``every M5/M6 kill whose forward row does not open (`KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`)``. FW-10.10's honest test passes a `capped fixture with all three`; its added acceptance item names exactly those three. §54.7's M5 exit also names `KILL-GYM-494` and `KILL-RUNG-495`, and §56.6 row 24 now expressly dates KILL-RUNG-40's transfer arm there. A cap record can pass the current test while silently dropping applicable decisions.

**Fix.** Mark the three names as examples in §54.10. In FW-10.10, use the applicable owner/phase kill list from the closing manifest, including KILL-GYM-494, KILL-RUNG-495 and KILL-RUNG-40's transfer arm when their work never opens. For each, require the §54.0 rule-7 disposition, conclusion and action. Preserve existing measured records and all shorter-H DUR4 and OPEN-DUR-80 clauses. Plant a record missing an applicable kill outside the original three.

### H3 · D1P-049 · FW-14 still requires G-WEDGE-05 before starting

**Exact text.** FW-14's Opens on is ``G-DUR-80 green (BD-504); G-WEDGE-05; at least one DUR3 `AccelerationMapping` admitted for the endpoint and family``. FW-14.01 still says `Confirm G-WEDGE-05's exit record exists (rows 1–2)` and its first acceptance item begins `G-DUR-80 green (BD-504) and the G-WEDGE-05 exit record are confirmed or their absence recorded`. The actual edge is `FW-14.01 → FW-12.08`. §56.6 row 14 opens when the M5 checkpoint series is under way, and records OPEN-DUR-80's default at the M4 exit under the cap. FW-14.10 additionally says `if OPEN-OWN-06 caps the plan at 24 months`, assigning the cap to the funding ruling.

**Fix.** Replace the parent Opens on and the child's executable opening clauses with §56.6 row 14's new rule. Replace the close-out edge with the FW-12 child evidence for the horizon, registered running series and attempted DUR3 admission (FW-12.01/.03 and the sealed checkpoint registration, FW-12.04, as required). Keep actual DUR3 admission and the §9.5 evidence as prerequisites to any decision-grade use, and keep KILL-DUR-02 and the owner-approved amendment gate. Supersede the obsolete acceptance clause and plant a fixture with the series under way while G-WEDGE-05 is still open. Replace `OPEN-OWN-06` with `OPEN-OWN-08` in FW-14.10's cap condition.

### H4 · D1P-054 · The old FCHEMWK alternative and no-runner block still pass acceptance

**Exact text.** FW-19.02 item 1 admits `a new FCHEMWK kind with the ratchet's current raised and the ADR cited, or a capability-manifest operation with no count change`. FW-19.01 still plants `a planted state with the ADR present and no qualified runner records "row not opened"`, and its failure table says `No admitted worker on a BD-606-qualified runner | Row not opened`. §20A.5 and §56.6 row 19 require a `Describe`-declared operation under §43.6. The new row closes the missing qualified-runner arm as `Unavailable`.

**Fix.** Supersede FW-19.02 item 1 with `one Describe-declared capability operation under §43.6, no new frame kind or control verb and no change to the frame count`, retaining every request field. In FW-19 and FW-19.01 replace the old opening block with the ADR-dependent opening for worker-free work and the separate live worker qualification. The missing-host check must return the correct `Unavailable` evidence, never a worker pass. Keep the qualified worker path, exact refusal and the rest of the close-out arms.

### H5 · D1P-056 · Both G-GYM-511 gates still call an inner-grid result a set minimum

**Exact text.** The §26.6 gate table still says ``set minimum `1.49907` ``; §50.2 says ``short-time `t = 10` s (set minimum `1.49907` MPa) certifies decision invariance``. FW-21.16 quotes both the old `set minimum` and `dense τ grid gives set minima` wording. The amended derivation correctly calls `1.49907` and `1.1464` grid-restricted values. Restricting the feasible spectra to a grid can raise the minimum, so a grid minimum cannot supply the certified lower bound for the continuous set.

**Fix.** In both G-GYM-511 rows and FW-21.16 label the numeric values `grid-restricted witness values`. Require a verified continuous-set underbound of at least 1.25 MPa at 10 s using the §26.6 interval outer relaxation or a certified dual bound. Retain the required zero-assay decision, all three A/B/C containment checks, the 4,000 s and 20,000 s arms, and PD-436 and PD-482. Test a point-grid-only result with no off-grid certificate as `Sampled`, never as a pass.

### H6 · D1P-059 · GF-75 admits an orthogonal model against the easier pair only

**Exact text.** §16.8 first says world (iii) `matches (i) in retained core and crystallized fraction as well`, then requires admission by `separating GF-75's worlds (i) and (ii)`. FW-29.09 repeats `With a planted orthogonal observation, worlds (i) and (ii) separate and their DSC records still reconcile`. A retained-core-only reading separates (i) and (ii), which have retained fractions 1 and 0.60, but gives the same result for (i) and (iii), which both retain all the core while their intact fractions are 1 and 0.

**Fix.** In §16.8 and FW-29.09 require separation of (i) from both (ii) and (iii). Keep the equal-DSC and no-orthogonal-observation controls, plus the recorded `weighting`, `method`, `capsule_state` and `sampled_volume`. Plant a retained-core-only observation that passes the easier pair and fails the (i)/(iii) pair. The fixture qualifies the separating behavior and independently eligible measured orthogonal evidence is still required for the live integrity claim.

### H7 · D1P-060 · A completed powered miss is recorded as unmeasured

**Exact text.** §50.2 now says `Underpowered` `when no eligible measured pair separates from the tack-by-modulus null`; §16.9 likewise says `Underpowered` `when none separates`. FW-30.09 says ``No separating pair gives disposition `Underpowered` (conclusion `Inconclusive`; D1P-060), never `CriterionMet`.`` §54.0 rule 7 defines `CriterionNotMet` as `a measured failure to meet the registered criterion` and makes `Underpowered` an unmeasured disposition for a kill. A properly powered completed comparison can yield no separating pair.

**Fix.** Use `Unavailable` without eligible data, `Underpowered` when evidence fails the preregistered adequacy check, and `CriterionNotMet` for an eligible, adequately powered completed comparison that misses the sealed criterion. Preserve `Inconclusive` unless a registered conclusion rule applies. Update §16.9, §50.2 and FW-30.09–.11 and keep the distinct held-out transfer trigger for KILL-RUNG-60. Add an adequately powered completed negative control and a separate underpowered control.

### H8 · D1P-060 · G-RUNG-62 abbreviates the load-history energy scope

**Exact text.** The old §50.2 cell required `Kendall and JKR limits; energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history`. It now says `Kendall and JKR limits and full-history energy balance/nonnegative dissipation` before PD-626. That wording no longer identifies the constitutive quantity or states that every complete history must be checked individually.

**Fix.** Restore `energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history`, keeping PD-626 and all new and existing arms. Keep FW-30.03's separate omission and negative-dissipation witnesses and include a check where pooling histories would hide one bad history.

### H9 · cc_e1 Q#6 · The confirmed formulation-concept hash can change on re-encoding

**Exact text.** BD-552.03 defines the hash input as ``the first `FormulationId` of the lineage plus the chain of `EquivalenceMapping` records that re-encoded it``. Appending a valid link changes that byte preimage. §30.2 calls for a ``stable `FormulationConceptId` ``, and the same child's unit test says two re-encodings share one ID.

**Fix.** Use immutable root identity, such as a domain-separated digest of the founding formulation identity, for the concept ID. Keep the subsequent signed mappings in explicit append-only lineage records with their own digests. Test that appending a second and third legitimate re-encoding leaves the concept ID and all earlier receipt hashes unchanged. Preserve all existing exact recipe identities and refusal paths.

### H10 · cc_e2 Q#58 · The refusal-emitter audit excludes producers outside the claim path

**Exact text.** BD-141.06's scan default is ``every string literal and recorded transcript carrying an `FCHEM-*` token in the workspace's claim-path crates and in the checked-in transcripts``. §29.6 states that `Responses, receipts and logs carry only the canonical code`. The BD-141 §56 row requires failure for a planted emitter writing a code absent from the tables or an alias, with no claim-path restriction.

**Fix.** Define the scan over every production refusal emitter in the applicable workspaces and emitted transcripts, including worker, transport and storage diagnostics. Restrict the parser to emit sites so that registry definitions and alias parser fixtures remain legal. Keep both existing plants and add an alias or unknown-code plant in an emitter outside the claim path.

## Medium

### M1 · D1P-013/D1P-014 · The input hashes still lack a byte encoding contract

**Exact text.** §41.5 specifies ``BLAKE3 over sorted `git ls-files` relative paths + raw bytes`` and ``BLAKE3 over crates sorted by name: sorted `src/**` + `build.rs` paths/bytes and canonical TOML of `[dependencies]`/`[features]` ``. BD-004.02/.04 and BD-605.01 repeat those descriptions. Sorting alone leaves the record boundaries and TOML normalization undefined. Under concatenation, a one-file input with path `a` and bytes `bc` can serialize to the same bytes as path `ab` with bytes `c`.

**Fix.** Define one unambiguous byte serialization for both digests in §41.5 and cite it from the producing and recomputing children. Specify typed length-delimited crate, path, byte and TOML records, comparison order and the canonical TOML map/array treatment. Add the `a`/`bc` versus `ab`/`c` negative case and cross-check one digest computed by both paths. Keep all current path sets, file bytes, clean-clone checks and source rules.

### M2 · D1P-006/038/039/043/046/051/058/061/062 · Forward epic plan cells still carry the previous contract

The changed ordinary BD Done-whens are exact. Forward epics carry their §56.6 contract through `Phase`, `Work (plan text)`, `Opens on` and `Closes on`. These current excerpts still differ from the amended plan. The FW-14 and FW-19 copies are covered by H3 and H4.

| Epic | Exact stale text | Fix |
|---|---|---|
| FW-01 | `G-RUNG-05; all 74 tier gates live` | Copy the amended row 1 Work, Opens-on and Closes-on cells. Use `Core G-RUNG-05; 74 tier gates live jointly with row 36`, retain the PD-169 arm and FD-19 prerequisite, and preserve the re-run's WP-15 owner. Keep FW-36's new member receipts in the combined census. |
| FW-02 | `G-RUNG-05` in Opens on | Copy row 2's `G-RUNG-05 (and row 36's builder for network W2)` and its Work-cell condition. Preserve W3/W1 and advisory W2's two-pair limit. |
| FW-04 | `Dry and humid aging data; exposure markers` | Copy row 4's Work and Opens-on cells, including `minimum cohort and hypothesis signatures sealed before opening`. Keep the measured-rate ordinal and canonical chemical-set refusal clauses. |
| FW-08 | `MVC-2 sealed by month 24` | Copy the revised row 8 Work and Closes-on cells. Include the unfunded closure and coupon-only ER-V/rate refusal. See M3 for the child record. |
| FW-10 | `G-WEDGE-04 rows 1–4, row 4's no-ER-V fallback where needed` | Copy the revised row 10 Work and Closes-on cells, which add `unified M4 exit record`. Keep the FW-41 coordination, independent verification bundle and when-available FW-44 link. |
| FW-12 | `M5`; `Registered DUR2/DUR3 checkpoint forecasts, sealed before each checkpoint`; `G-WEDGE-05 (OPEN-WEDGE-09 default)` | Copy row 12's Phase, Work and Closes-on cells, including J-A-05 measured DUR1 at M3 on fixed original composite mass and `or M4-exit cap disposition`. In the decomposition replace `every later child checks it first and records the capped branch under 24 months, except FW-12.03's KILL-DUR-02 record` with a distinction between the M3 J-A-05 and M5 forecasts. FW-12.02 already permits either horizon branch. |
| FW-16 | `BD-352; OPEN-RUNG-50 ruling`; `G-RUNG-50 coupled-transport arm; G-RUNG-51 moving-domain arm (PD-417 fails)` | Copy the revised row 16 Opens/Closes cells. Apply worker admission and BD-606 qualification to the UA-50 route and keep the 1-D fallback worker-free. Carry the `1e-12` relative mass criterion as well as PD-417. |
| FW-24 | `BD-309; the relevant lane entries`; `G-RUNG-40 transfer arm` | Copy row 24's revised Opens/Closes cells. Distinguish the measured-data condition and unavailable flagship arms from the synthetic ones, and use the M5 transfer deadline. |
| FW-25 | `G-GYM-44 (M5), G-GYM-45` | Insert row 25's `G-GYM-510 multi-task arm (X02/A09; beads D1)` between those entries. FW-25.08/.15 already carry that arm. The heading still says `# FW-25 M4–M6: A05 blinded physical challenges` despite the expanded issue title, so synchronize it too. |
| FW-26 | `BD-553; the SR3 row open (BD-120)` | Copy row 26's new Opens-on cell with the admitted `fchem-rung-md` engine or live BD-402-passing probe and the resource-capped gas leg's `Unavailable` status. |
| FW-38 | ``The `diffusion_cell` row (BD-152); BD-175's §54.9 module table for the module record`` | Copy row 38's Opens on. The kernel is §56.6 row 3/FW-03.01 after BD-152's reservation. Keep the BD-175 module record. FW-38.01 already depends on FW-03.01. |

### M3 · D1P-046 · MVC-2's unfunded acceptance omits the new output and availability pair

**Exact text.** FW-08.08 step 3 says ``record the MVC-2 disposition `NotApplicable` with the governing default``. Its close condition echoes ``MVC-2 `NotApplicable`, the Estimated ceiling and "no L4"``. The new row 8 closure specifies an ``unfunded `NoClaim`/`Unavailable` disposition recorded when OPEN-OWN-06's default governs``.

**Fix.** In the unfunded step, close condition and superseding acceptance item, require the no-claim outcome and unavailable MVC-2 record, zero spend, Estimated ceiling and no L4. Keep any per-arm `NotApplicable` label for an arm outside the selected branch distinct from the overall unavailable corpus disposition. The funded seal, digest, expiry and gate controls survive.

### M4 · D1P-027 · The M1 kill collector still names the displaced F-E2 owner

**Exact text.** BD-142.06 says `months 4–6: KILL-WEDGE-11 (BD-130);`. In §37.5 row 6 and §56.4 BD-135, BD-135 scores F-E2 from BD-130's J-A-01 chain and records the disposition. BD-142.02 already cites BD-135.11 by hash.

**Fix.** Replace the old owner in BD-142.06 with `months 4–6: KILL-WEDGE-11, cite BD-135.11's scored or unscored F-E2 disposition by hash (BD-130 supplies the J-A-01 chain);`. Keep the measured and unmeasured branches and the no-score diagnostic rule.

### M5 · cc_d1 Q#11 · BD-035.03 does not specify its own `bead` field

**Exact text.** The integration log says `BD-035.03`, `BD-036.17` and `BD-039.06` carry `kind:receipt` and the child's own ref in `bead`. BD-035.03 has the receipt label, but its logging instructions only specify `One log per command: invocation, rch worker, closing revision (40-hex), exit code, wall time and output, plus a summary line per rule 2 criterion`. Neither commit nor current body specifies a `bead` field. The other two children name their own refs.

**Fix.** Keep the command evidence fields and add the §56.0 summary event with `bead = "BD-035.03"`, `journey = null` and a stage naming the rule 2 criterion. Check the literal child ref in the summary log. Keep D1P-012's conditional substrate check.

### M6 · D1P-059 / cc_f2 Q#10 · PROT-DSC-60 still quotes the old minimum in the acquisition child

**Exact text.** FW-29.01 says `several hold temperatures × at least two size fractions × repeated cycles`. Its later input correctly says `≥ 3 capsule size fractions`, but acceptance item 1 only says `hold temperatures × declared size fractions × repeated cycles`. §23.3 requires `≥ 3 hold temperatures × ≥ 3 capsule size fractions (≥ 2 fitted after holding one out; beads D1) × ≥ 5 cycles`.

**Fix.** Replace the old quote and add a superseding acceptance item with the explicit §23.3 minima, fixed remelt and the sealed size and protocol holdouts. Plant the two-fraction panel and assert it stays ineligible with one fitted fraction. Keep the two-specimen-mass sub-panel, induction-time distributions and other axis checks.

### M7 · D1P-058 · FW-24's M4 hand-off still appears to require the M5 final transfer work

**Exact text.** FW-24.13 says `At one closing revision every FW-24 child's tests and arms pass through rch under RULE 1.1` and requires the listed `G-RUNG-40 transfer arm` evidence. Its new step 2 correctly says ``at the M4 exit record its interim disposition without `PASS` ``. FW-24.13 depends on FW-24.10, whose transfer or unavailability deadline is the M5 exit.

**Fix.** Make the M4 hand-off directly cite a pending or available current transfer disposition, without waiting on the final M5 record. Keep the final FW-24 close-out and M5 KILL-RUNG-40 transfer decision contingent on FW-24.10's actual disposition. Append an explicit interim versus final acceptance clause and test the M4 hand-off when the eligible measurements arrive during M5.

### M8 · cc_f1 Q#42 · The deadline record has no effective exception to the epic opening rule

**Exact text.** FW-20.06 requires `At month 18, KILL-RUNG-41 is recorded with exactly one disposition`. FW-20's boilerplate says `nothing in it may start before that condition holds (§56.6)`. Its own decomposition says `FW-20.06 records KILL-RUNG-41 at month 18 whether or not the` row opens. The deadline child depends on FW-20.05, the comparison child. The confirmed default requires an unmeasured record even when the scientific row never opens.

**Fix.** Give the phase-exit record the unconditional deadline duty. If FW-20 remains its producer, explicitly exempt FW-20.06 and the minimal not-run disposition it consumes from the scientific opening condition. Test the unopened-row case without requiring completion of the actual comparison. Keep the existing sealed comparison and measured/unmeasured distinctions.

## Low

### L1 · D1P-025/D1P-064 · Bead titles contradict the operative text

**Exact text.** BD-121.07, BD-125.11, BD-126.08, BD-127.10, BD-128.10, BD-452.11, BD-453.07, BD-454.09, BD-556.08, BD-557.09, BD-559.08 and BD-560.09 titles end in `ledger when BD-084 closes`. BD-122.08 ends in `the ledger entry when BD-084 closes`. Their operative hand-offs now name BD-142. BD-141.01 still has `243 canonical codes` in the issue title. The amended §29.6 and its live generator body say 244.

**Fix.** Replace the obsolete suffixes with `BD-142 ledger ingestion`, and `243 canonical codes` with `244 canonical codes`. Keep all issue refs and operative acceptance items.

### L2 · D1P-004 · The two refusal children say the plan has no raising operation

**Exact text.** BD-454.04 ends its catalogue sentence with `and names no operation that raises` the code. BD-454.05 says ``The plan catalogues `FCHEM-ID-JOINT-SUPPORT` (§7.6 L1495, §29.6 L6414, App. K) and names no operation that raises it.`` The updated §29.6 expressly assigns registry misuse cases for both and their tests already cover them.

**Fix.** Replace those statements with citations to §29.6's card selection with multiple eligible matches and no disambiguating selector, and its comparison or model call with only disjoint marginal support, respectively. Keep their existing typed refusal and no-pooling tests.

### L3 · Integration log §5 · Some body and acceptance entries are summaries presented as exact edits

**Exact text.** The heading says ``Exact Old and New `br` Issue Changes (All 191 Operations)``. BR Op 014's new block is abbreviated to ``§41.5 `deps_clone_blake3` = BLAKE3 over sorted `git ls-files` relative paths + raw bytes (D1P-013)``. BD-004.02's actual edit starts ``Per §41.5 (beads D1, D1P-013), the lock field is `deps_clone_blake3` and is defined as the``. Many §50.0 blocks say `description+acceptance` and show one paraphrase.

**Fix.** Label these records as summaries, or supply the literal old and new excerpts separately for each affected field. Preserve the recorded source commit or live snapshot used for those excerpts.


### L4 · D1P-052 · The GF-57 child still quotes the superseded surrogate trigger

**Exact text.** FW-17.03's Purpose reads `G-PROT-50 (§23.5): "GF-57 ... runs when UA-51 or a surrogate exists (§56.6)"`. Its executable Inputs already say only the finite-strain owner runs GF-57 and a surrogate records the arm as not applicable. The live §23.5 and §50.2 agree with the Inputs.

**Fix.** Replace the obsolete quote with §23.5's finite-strain-owner condition. Keep the separate surrogate holdout PD-223 and the finite-strain failure PD-624.

## Changed §56 Done-whens

For each row, I split the commit's old and new text around the actual changed substrings, then checked the downstream obligations against the plan ancestry and live issue text. The table groups adjacent clauses with the same disposition. All eight containers have exact section and item-1 equality to the committed and live row, with items 2 and 3 preserved and in order.

| Row | Old clauses checked | Survival and live evidence |
|---|---|---|
| BD-004 | FD-01…15/18 shared pin; FD-16/20 own revs; consumed-row hashes and excluded FD-07/13/14; pins available to M0, BD-005/007/008 before BD-020; rev-less FD-17/19/21…35 until first-consumer bump; rev-less lock-source failure; root and harness patch; all admission locks and fallbacks; both non-sparse clones, five sibling clones and pinned revs; exact-source controls; authorized pre-pin bundle and digest | All persist. The lock-shape check stays here and the execution of the `Cargo.lock` negative moves to descendant BD-020, where BD-020.03 tests it. BD-005's harness hand-off is nonblocking. See M1 for the new digest format. |
| BD-088 | Every old card and foil; §30.5 CS axes and GF-03 basis; all G-GYM-01 known answers and GF-11 swapped target; GF-54 four ledgers and 10 mm plane, PD-222 and PD-154; CG2-01/02, synthetic extraction/G-GYM-02; Hongda and both G-PROT-01 arms; GF-02b e2e, worker client, no-runner, unavailable and measured-miss qualification cases | All survive. BD-088.01 adds PROT-DSC-03 on ancestor BD-087's `thermal_scan` kernel. BD-088.06 registers the common tolerance before the run and descendant BD-130.05 consumes it. |
| BD-119 | United atoms, no Coulomb, NVT then NPT; PD-10 honest control and PD-28 negative; dev-only TraPPE; at most two probes and no dependents | All survive. The extra minimal UA bond/angle/torsion terms belong here. General all-atom and electrostatic work stays with descendant BD-188. BD-119.02 now carries the terms, with per-term and missing-term controls. This child gap in the integration snapshot was repaired in R4. |
| BD-135 | Three distinct fresh PROT cards at HEAD, GC coupon excluded, KILL-WEDGE-06 on shortfall; worker-refused stages excluded; fallback counts analytic/synthetic-only tooling receipts with same three-card floor and kill | All survive. F-E2 adds the admitted-worker and eligible-benchmark conditions and explicit KILL-WEDGE-11 disposition. BD-124/125/130/082 are ancestors. BD-135.11 now supplies the scoring and unscored tests and receipt. See M4 for the exit collector. |
| BD-136 | Seventeen gates plus CGR-80, HEAD and both directions, envelope and candidate-bound evidence, G-CLM-06, G-RUNG-02 bundle, GrantSet and live G-RUNG-06 reruns; G-WK-00 branch deferrals with owners/count; no-runner worker-free, unavailable and tooling arms; measured miss never a worker PASS | All survive. CG3-05 and ancestor BD-089 join existing lists. BD-136.07/.17 now require that arm and its owner in the appropriate branches, while retaining worker-free card-boundary evidence. R4 repaired the child omission in the integration snapshot. |
| BD-142 | Rows 1–9 and fresh named fallbacks; 22 crates plus worker or branch proof, tooling downgrade and separate built/admitted counts; gated BD-078/079; manifest expected/executed/deferred IDs; named kills, OPEN-SUB-100/-170 and host statuses; all outside-wedge owners, G-CLM-71 network/passport and G-ID-70 keys, optional OS arm, G-SUB-104 write/restore arms, worked trace and G-ID-90 migration plant; review of defaults | All survive. Added §50.0 ingest and actual F-E2/ancestor hand-offs. BD-084 and BD-135 are ancestors. BD-142.02/.07 now check source/receipt identities and keep outside evidence outside the wedge tally. See M4 and L1. |
| BD-351 | Every provider declares mode and ceiling; above-boundary admitted routing or typed refusal; at/below/above tests, no linear-Prony property, basis identity; PD-157 and pending GF-57/PD-223; 50%/90% refusals, small-strain e2e and descendant BD-186 journey rerun | All survive. Added analytic GF-03 pass, separate `Unavailable` worker-backed arm until G-WK-01. No edge to unrelated BD-082 is needed. BD-351.06/.08/.09/.10 now carry the analytic and unavailable continuum branches. R4 repaired the child omission in the integration snapshot. |
| BD-450 | Private grant constructors and set, IR-1…4 and v1 policy; constructor/IR tests, IR-2 fixture and BD-075 downstream live control, compile-fail ordering test, interval and +100 K properties; G-CLM-70 and G-CLM-03 DAGs/NL-07, rule 8; e2e test-only fingerprint, rank agreement, exactly one RankGrant and logged output; downstream live plateau-bracket rerun | All survive. The M0 fixture uses ancestor BD-047's ChemClaim in BD-450.10. BD-136 still runs the live M1 SlotClaim on the plateau bracket with BD-116/117 and BD-450 as ancestors. BD-450.10's later superseding item requires its own log ref. |

## New ID inventory

```sh
git grep -n -E '(^|[^A-Z0-9])(PD-(62[0-9]|63[0-3])|FCHEM-SUB-CHECKPOINT-MISMATCH)([^A-Z0-9-]|$)|(^|[^A-Z0-9])-CHECKPOINT-MISMATCH([^A-Z0-9-]|$)' 0cda2d5^ -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
# No matches, exit 1.
```

Each listed identifier has one Appendix K row in the integration commit and remains present in the live plan. The owning gate or refusal row carries the new identifier and D1 provenance. Line numbers here refer to the integration commit.

| ID | Owning register row and line in `0cda2d5` | Appendix K line |
|---|---|---:|
| PD-620 | §50.2 G-CLM-01, 12210 | 16927 |
| PD-621 | §50.2 G-RUNG-08, 12251 | 16928 |
| PD-622 | §50.2 G-RUNG-50, 12273 | 16929 |
| PD-623 | §50.2 G-RUNG-42, 12283 | 16930 |
| PD-624 | §50.2 G-PROT-50, 12278; also §23.5 at 4941 | 16931 |
| PD-625 | §50.2 G-DUR-50, 12277 | 16932 |
| PD-626 | §50.2 G-RUNG-62, 12298 | 16933 |
| PD-627 | §50.2 G-RUNG-492, 12313 | 16934 |
| PD-628 | §50.2 G-DUR-493, 12314 | 16935 |
| PD-629 | §50.2 G-DUR-61, 12295; also §9.8 at 2051 | 16936 |
| PD-630 | §50.2 G-GYM-494, 12315 | 16937 |
| PD-631 | §50.2 G-GYM-102, 12269 | 16938 |
| PD-632 | §50.2 G-GYM-102, 12269 | 16939 |
| PD-633 | §50.2 G-GYM-103, 12270 | 16940 |
| FCHEM-SUB-CHECKPOINT-MISMATCH | §29.6 SUB, 6422; §46.8 ResumableStudy raising rule at 11077 | 17236 |

Appendix K contains 1,571 distinct first-cell IDs, including the backtick-formatted `J0-rise` and `trace-0` rows. The PD and FCHEM sections contain 219 and 282 rows, respectively. The §29.6 declaration reads 244 canonical refusals, six named aliases and 32 numeric aliases. The coverage parser's 1,569 count excludes the two backtick-formatted first cells.

## Overturned and Plan-defect questions

| Question | Compared outcome |
|---|---|
| cc_d1 Q#1 (L88) | D1P-012's eight children use the nonblocking availability check. BD-035.03 and the other originally implicated rows have no new BD-019 edge. BD-019 and CI/phase-exit enforcement remain explicit. |
| cc_d1 Q#11 (L129) | All three are `kind:receipt`. BD-036.17 and BD-039.06 log their own child IDs. BD-035.03 still needs M5. |
| cc_f1 Q#1 (L609) | FW-07.03 points to FW-47 (row 37), FW-48 (row 48) and FW-49 (row 49). All exist, with the cited row work. No other FW-01…23 child still describes these rows as skipped or unminted. |
| cc_e2 Q#33 (L586) | D1P-033 applied. The calendar lost explicit frontier scope. H1. |
| cc_e2 Q#36 (L593) | D1P-034 adds CG3-05 and BD-089 to §54.3/§56.4. The operative checks in BD-136.07/.17 now preserve each branch. |
| cc_e2 Q#93 (L758) | D1P-004's two registry refusals have raising conditions and tested live child cases. L2 flags the obsolete Purpose statements. |
| cc_e3 Q#2 (L134) | D1P-031's §37.2 paths agree with live BD-152.10 and the journey consumers. |
| cc_e3 Q#12 (L170) | D1P-032 aligns NS-08 in both §5 locations and BD-187.06; the wider D-003 fallback remains intact. |
| cc_f2 Q#10 (L179) | D1P-059's §23.3 minimum and FW-29.04 eligibility gate match. M6 addresses the stale FW-29.01 quote and acceptance. |


## Register coverage

| Entry | Check against the proposed and applied work |
|---|---|
| D1P-001 | §33.1 now cites the licence precedent RISK-12. The independent RISK-17 review-health use in BD-137.10 remains correct. |
| D1P-002 | The three §53.1 changes use BD-017's committed schedule as atlas freeze and name the operator for OPEN-VV-01. BD-017.07 cites that record. |
| D1P-003 | PROT-DSC-03 and its thermal_scan binding survive in both plan locations and BD-088.01. |
| D1P-004 | §29.6 adds the three raising conditions, with BD-041.03 and BD-454.04/.05 exercising the cases. L2. |
| D1P-005 | §36.5 distinguishes BD-152 equilibrium refusal, BD-144 bridge absence and the §56.6 row 3 workflow. The M2 child tests use the catalogued refusals. |
| D1P-006 | Row 12 moves measured J-A-05 DUR1 into M3 and carries the cap form. FW-12.02 now opens on either horizon branch when eligible cycling data exist. M2. |
| D1P-007 | §54.10 adds the cap disposition and preserves shorter-H DUR4. FW-13.06 now cites OPEN-OWN-08 and the M4 assembler. The complete kill list remains unenforced and FW-14.10 still names the wrong ruling. H2, H3. |
| D1P-008 | Rejected parent-body defects remain historical archive material. No parent rewrite was applied under this entry. |
| D1P-009 | BD-601 Purpose gives the live 7/27/42/52 chain lengths. The older numbers in its historical correction note are expressly superseded. |
| D1P-010 | BD-005.04 and BD-081.18 make downstream tests nonblocking. BD-675.09 retains the activation fence without waiting for BD-109. |
| D1P-011 | §32.4 records out-of-git raw cache and rights/hash sidecars. BD-003.03/.04 and BD-039.01 carry the ignored namespace and the raw-file destination. |
| D1P-012 | §56.0 keeps BD-019, CI and phase-exit enforcement. Eight named children now have nonblocking availability handling. See cc_d1 Q#1. |
| D1P-013 | Clone hash field installed in §41.5 and its child producers/readers. M1. |
| D1P-014 | Sorted crate/file ordering and TOML normalization title carried in §41.5 and the producer and verifier children. M1. |
| D1P-015 | The V0+ detail separates FD-08/09/10/18 metadata, FD-05 smoke, FD-06 G-GYM-08 and FD-07 consumer gating. BD-004.05 copies the differentiated gates. |
| D1P-016 | Lock-shape validation at BD-004 and descendant BD-020 enforcement. Both plan and live Done-when copies are exact. |
| D1P-017 | §41.7 preserves missing-source Unavailable, wrong-blob and changed-input failures, and the honest authorized restoration. BD-004.07 retains the gate outcomes without inventing a refusal. |
| D1P-018 | §41.5 differentiates git/path rows from transitive registry packages. BD-020.03 retains rejection for registry packages named by a dependency-ledger row, and BD-020.07 retains lock-delta enforcement. |
| D1P-019 | BD-088.06 registers the shared tolerance before GF-54. BD-130.05 reads it, with PD-222 and the 10 mm arm retained. |
| D1P-020 | BD-064 → BD-059 exists in both graphs, and BD-064.06 and BD-065.06 require the ancestor claims rows. |
| D1P-021 | BD-074 → BD-064 exists in both graphs. BD-074.05 links the executed example receipt. No extra BD-048/054 edges. |
| D1P-022 | BD-071 → BD-017 exists in both graphs. BD-071.04 uses the ancestor schedule and check only on the chosen merge path. |
| D1P-023 | The fixture ChemClaim and downstream live SlotClaim serve different phases, with all tests and grants preserved. BD-450.10's operative logging and its later superseding item agree. |
| D1P-024 | BD-106 → BD-102 exists in both graphs. BD-106.06 directly reconciles charged lineage and keeps the estimate-only branch. |
| D1P-025 | §50.0 applies candidate-bound evidence to every eligible M1 owner outside BD-084's descendants. BD-142.07 now verifies actual manifest coverage and ledger read-back. R4 closed surviving old timing instructions; L1 covers metadata remaining. |
| D1P-026 | Minimal UA bonds, angles and torsions are in §56 and BD-119.02 now tests them; BD-188 retains general all-atom work. |
| D1P-027 | §37.5/§56 give BD-135 the scoring and BD-142 the hand-offs; BD-135.11 and BD-142.02/.07 now implement the evidence split. M4. |
| D1P-028 | The GF-03 analytic pass and the distinct Unavailable continuum arm survive into BD-351's record, e2e and close-out. |
| D1P-029 | Rejected cross-WP edges remain absent. BD-124.05/BD-142.07 make the risk reconciliation nonblocking until exit. |
| D1P-030 | §56.0 rule 3 gives shared L1 ownership to the first consumer. The BD-147/504 reuse and BD-148/303 live/deferred identity paths match; the BD-187/304 labels reflect the L1 work. |
| D1P-031 | §37.2 lists all five canonical directories. BD-152.10, the stage consumers and FW-12.02 use those paths. |
| D1P-032 | Both NS-08 plan locations and BD-187.06 use the canonical chemical-set refusal in the intended branch. |
| D1P-033 | The combined calendar freeze lost the old explicit [F] scope. H1. |
| D1P-034 | CG3-05 and BD-089 preserved in the plan's two fallback forms and in the later BD-136.07/.17 child follow-up. |
| D1P-035 | Fifteen expected container label additions and BD-192 removal match. BD-606.13 explicitly reruns BD-183.10's deferred live child, subject to host qualification. |
| D1P-036 | BD-086 retains kernel ratchet order, BD-088's parity is synthetic, BD-091 retains its scoped refusal/gate ownership, and BD-310 treats §1.7 as orientation. |
| D1P-037 | Rejected renumbering stayed out. FW-07.03 names existing FW-47…49 and no residual unminted/skipped claim was found in FW-01…23. |
| D1P-038 | PD-169, FD-19, W2 network builder prerequisite and joint 74-gate record are in the plan and relevant children. M2. |
| D1P-039 | §54.9 and row 10 name the unified M4 assembler; FW-10.10 and the scoped module/workbench hand-offs carry it. M2. |
| D1P-040 | FW-01.07 has c_p and k methods, controls and acceptance beside §17.1. FW-01.09 retains CG2-08 scoring. |
| D1P-041 | §53.1 and FW-02.02 seal the charge/dipole/density thresholds before evaluation and plant a late seal. Existing W1 refusal retained. |
| D1P-042 | §30.5 and FW-03.02 agree on the three keys, FickMutual and eight axes. §50.1 and FW-03.05 use identity-partition parity. |
| D1P-043 | Row 4 and children retain measured-rate ordinal chemistry, fixed refusal and the separation from J-A-04's M1/M2 stages. M2. |
| D1P-044 | Exact binomial recomputation matched the new cutoffs and all four probabilities at stated precision. FW-05.04 uses the new counts. |
| D1P-045 | §51.1 preserves off-graph frankenjax and sealed probe reuse, plus gate PD-620/621 and their FW-06/FW-07 arms. |
| D1P-046 | Row 8 adds coupon-only refusals and unfunded closure. FW-08.05 tests the refusal; FW-08.08 still records the old unfunded disposition in close/acceptance. M2, M3. |
| D1P-047 | FW-10 uses current G-WEDGE-04 rows and nonblocking FW-44.07 format availability; FW-11 preserves the BET-10/KILL-RUNG-08 path. |
| D1P-048 | FW-12 preserves the non-vacuous row-1 rule and its pre-seal requirement is retained; FW-13 retains replay-mismatch blocking. Horizon propagation is M2/H2. |
| D1P-049 | Row 14 removes the final-gate dependency, but the opening child and graph still wait for it. H3. |
| D1P-050 | FW-15 retains pre-sealed prospective calibration, conditional MVC-1 release and GYM-VOI-GATED before physical selection. |
| D1P-051 | PD-622 and both closure tolerances carry through the FW-16 transport children; parent text remains stale. M2. |
| D1P-052 | §23.5 and §50.2 assign GF-57 and PD-624 to finite strain and keep the surrogate-specific holdout. L4. |
| D1P-053 | §50.2 and FW-18.05 register measured uncertainty before scoring and test the independent unbooked wipe-mass mutant. |
| D1P-054 | The plan names the correct capability form and no-runner closure, while FW-19 has competing criteria. H4. |
| D1P-055 | G-RUNG-42 and FW-20.05 carry PD-623 and the sealed analysis. The separate unopened-row default in the sample needs M8. |
| D1P-056 | Interval/dual correction landed in the derivation and the main child design. The gate's duplicated inner-grid minimum requires H5. |
| D1P-057 | FW-22.03 retains endpoint scope/PD-172, and FW-23 retains the common sealed analysis when clusters are shared. |
| D1P-058 | Plan cells and FW-26.04 identify the new engine and cap form. FW-24.13 recognizes M5 transfer timing in one step but retains older close language. M2, M7. |
| D1P-059 | §9.3.1 and §20.4 changes align with FW-27/28. The §16.8 cohort of worlds and old acquisition minimum need H6/M6. |
| D1P-060 | The named PDs, wet-contact limits, §39.3 rate source/refusal and held-out surface-card control survive. H7/H8 cover G-RUNG-62. |
| D1P-061 | The A05 module, PD-630 controls and FW-25.08/.15 A09 arm exist. The FW-25 close cell needs M2. |
| D1P-062 | Row 38 and FW-38.01/.12 use the actual FW-03 kernel; the epic copy still points at the reservation. M2. |
| D1P-063 | PD-631/632/633 and non-smooth refusal appear in their live FW-42/43/44 tests; FW-10's export is gated on actual availability. |
| D1P-064 | The bracket, restart reference, checkpoint refusal, mass closure and calibration firewall changes reach their cited children. New corpus count is correct; L1 covers the old generator title. |
| D1P-065 | Rejected status notes did not create a plan or bead change. |
| Bookkeeping | All four accepted plan edges are in live br, 693 total. New IDs and counts reconcile as above. |

## Default-confirmed sample

I selected approximately every tenth confirmed question within each source log, ensuring at least one per source. I compared the original question and its declared default to the cited plan and the application in the live children. This is 35 of 352 confirmed questions (9.94%).

| Source and questions | Checks and exceptions |
|---|---|
| cc_d1 Q#6 | First-owner PR activation remains distinct from the BD-063 candidate record. |
| cc_d2 Q#7 | BD-020.02 covers the MCP workspace when present under §41.5. |
| cc_e1 Q#6, #16, #26, #36, #46, #56 | Formulation-concept identity has H9. The surveyed isotope flags, serialized rights hooks, claims-registry consumer default, trusted-boundary note and rch journey invocation match their underlying defaults. |
| cc_e1 Q#66, #76, #86, #96, #106 | Checked M0 Actions without inferred discrimination, empty pre-grant sets, the 60/90 s endpoints, typed evidence edges and the worker-workspace G-SUB-02 check. |
| cc_e2 Q#6, #16, #26, #38, #48 | Checked the zero-sol foil without authority, keyed Tg comparison, cumulative retry charge, explicitly deferred M2 gate arms and the M1 enrollment check's registry-only home. |
| cc_e2 Q#58, #68, #78, #88, #99 | Emitter scope has H10. The other defaults retain design refusal fixture IDs, journey-linked census stage and uncounted unmapped rows, versioned/digested extensions and the fixture-only observation-ingest mode. |
| cc_e3 Q#7 | BD-160.07 and the parent carry the fchem-vv label and GateId work. |
| cc_f1 Q#7, #19, #30, #42 | G-ID-07's unopened-reader arm stays deferred, BET-23 keeps its named family, and CR-07 refuses a second look. KILL-RUNG-41's unopened-row default needs M8. |
| cc_f2 Q#4, #13, #21 | Decision outputs use sealed comparison bands, FW-29 supplies rather than grants integrity authority, and the crosslinking channel requires measured markers. |
| cc_f3 Q#6, #16, #26, #36 | Checked the sealed powered criterion for G-RUNG-495, BD-606 for the virtual vapour arm, BD-550 rights inputs, and declared host class and resource enforcement on SRM-QM receipts. |

## Read-only verification

I ran the repository's verify routine in process with the already exported live issue snapshot. I suppressed its JSONL flush and generated-file writes and ran the cycle query with automatic flush and import disabled.

```text
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 693 edges; br: 3052 issues, 693 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
exit 0
```

The structural verification covers the issue graph. The separate audit above covers the forward-epic cells and survival of each affected test and branch.

For D1P-044, the exact binomial checks produced `P(X>18 | n=200,p=.05)=.005823557968`, `P(X≤18 | n=200,p=.10)=.372419487075`, `P(X>38 | n=500,p=.05)=.004605743731` and `P(X≤38 | n=500,p=.10)=.039339654316`, matching the plan's rounding.

Git reports 65 plan diff hunks. The 97 targeted edits replay to the same blob. The separate plan DAG checker reported `ALL OK`.

PASS D1P VERIFY cod_v2 DONE
