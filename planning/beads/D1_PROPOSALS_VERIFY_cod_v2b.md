# D1 proposals · remaining Default-confirmed questions · cod_v2b

## Scope

Reviewed the 317 Default-confirmed questions outside the 35-question sample in `D1_PROPOSALS_VERIFY_cod_v2.md`. References such as `cc_e2 Q#95 (L765)` use the register's source log and line number. Each comparison uses the full source question, the controlling plan and the relevant live child instructions and acceptance items. Where a default gives a design choice within a plan gap, the check records whether the choice preserves the plan's scope and fail-closed behavior.

## Results in source order

- cc_d1 Q#2 (L91) — Holds. BD-036.17 and BD-039.05 use the §50.0/§56.0 M0 evidence form; BD-036.15 records the available harness and preserves the §46.4 benchmark fields.
- cc_d1 Q#3 (L99) — Holds. BD-036.03 checks the FD-20 pin, feature ceiling and runtime identity directly (§41.4–§41.5); the close-out uses the later repository checks when available.
- cc_d1 Q#4 (L103) — Holds. BD-036.01 and BD-036.14 use local malformed-input errors and preserve §29.6's canonical refusal catalogue.
- cc_d1 Q#5 (L106) — Holds. BD-036.04/.05 bind the declared aromaticity model ID and version into identity and preserve the catalogued valence refusal (§30.1, §29.6).
- cc_d1 Q#7 (L113) — Holds. BD-039.03/.05 use the Q-7 comparison against §56.0, excluding changing wall/RSS and run fields while retaining the cores setting.
- cc_d1 Q#8 (L116) — Holds. BD-039.04 limits the committed fixture to NIH-origin CID/computed SMILES and records the rights tier (§33).
- cc_d1 Q#9 (L122) — Holds. BD-039.01 checks the OPEN-DATA-05 MD5 pin before reading records, with a std-only vector-tested implementation and separate fixture mismatch evidence.
- cc_d1 Q#10 (L126) — Holds. BD-039.01 permits an unconfigured checkout test while BD-039.05/.06 require `Evaluated` pin evidence for the two real runs (§56.3 BD-039).

- cc_d2 Q#1 (L90) — Holds. BD-004.01 requires the owner's recorded authorization before exact-source bundling and preserves `Unavailable` otherwise (§41.7).
- cc_d2 Q#2 (L93) — Holds. BD-004.06 identifies the §32.5 sibling clones as workspace-load inputs in the §41.7 record, separately from FD pins.
- cc_d2 Q#3 (L95) — Holds. The BD-004, BD-020 and BD-130 event specifications use child refs. The summary items that once named their parent are superseded (§56.0 and the lead ruling).
- cc_d2 Q#4 (L97) — Holds. BD-004.01/.06 store only the bundle digest and path in the committed delivery record, with the bundle outside git (§41.7).
- cc_d2 Q#5 (L99) — Holds. BD-020.06 keeps xtask std-only under §44.1 and checks the in-house BLAKE3 against published vectors.
- cc_d2 Q#6 (L101) — Holds. BD-020.07 requires the stated base and the paired stack-lock/workspace-lock bump under §41.6, with missing base failing closed.

### Medium · cc_d2 Q#8 (L106) · A recharge regression can accept the wrong typed refusal

**Exact text.** The original default says “The test accepts any refusal and never `Evaluated`.” BD-130.07 step 3 says “The test accepts no other outcome than a refusal, and never `Evaluated`,” while its acceptance item 1 and §38.8 stage 8 require `Refused(FCHEM-PROT-SUPERCOOL-UNMODELLED)`.

**Fix.** Tighten the test in step 3 to assert that exact code on every admitted and unadmitted fixture. Preserve refusal-before-law execution, the no-worker-call assertion, the deciding measurement and the absence of a recharge score. Plant a different typed refusal and require test failure.

- cc_d2 Q#9 (L109) — Holds. BD-130.13 uses `Unavailable` for no-runner, `OperationallyBlocked` for failed approval and `Pending` with BD-135 in the admitted form (§54.0).
- cc_d2 Q#10 (L115) — Holds. BD-130.05 binds `contact_heat_integral` to §38.1 ledger (1), heat entering at the contact surface.
- cc_d2 Q#11 (L117) — Holds. BD-130.12 checks its deferred list against the §56.7 manifest, stays open on disagreement and directs the mismatch to the manifest producer.
- cc_d2 Q#12 (L120) — Holds. BD-130.08 retains NULL-0/1 in M1, with BD-154.02 adding NULL-2 in M2 for §38.8 stage 9.

- cc_e1 Q#1 (L233) — Holds. BD-003 retains the direct BD-002 prerequisite and tests the CI/repository wiring in §56.2.
- cc_e1 Q#2 (L236) — Holds. BD-012.07 records the additional UA-20 and UA-50 items as unfiled with defaults, consistent with §39.5 and §56.2.
- cc_e1 Q#3 (L237) — Holds. BD-073.04 plants missing licence and unresolved digest records in fixture copies and keeps the filed search report intact (§34.1, G-DATA-17).
- cc_e1 Q#4 (L238) — Holds. BD-043's separate vocabulary, pack and refusal children retain the §29.6 and §38.1 boundaries.
- cc_e1 Q#5 (L239) — Holds. BD-045.01 keeps conditioning on the gym specimen and delegates the measured constructor to BD-151 (§24.1).
- cc_e1 Q#7 (L241) — Holds. BD-552.05 represents unknown sequence explicitly and keeps block and alternating polymer keys distinct (§§30.2, 30.8).
- cc_e1 Q#8 (L242) — Holds. BD-047.02 reserves a B4 edit-class vocabulary entry and the unopened capability cannot mint a receipt (§53.1).
- cc_e1 Q#9 (L243) — Holds. BD-047.02 binds the opaque receipt to EditClass and refuses a positive `flip_prob` without its calibration producer (INV-CLM-05).
- cc_e1 Q#10 (L244) — Holds. BD-047.05 degrades mixed edit-class evidence to Prior (§6.7, OPEN-GYM-05).

### High · cc_e1 Q#11 (L245) · Optional marker leaves some rung outputs outside the merge lint

**Exact text.** The default says `types implementing the rung-output marker the first rung bead defines; before any rung exists the honest set is empty and the planted arm supplies an orphan`. BD-048.05 applies `default: types implementing the rung-output marker the first rung bead defines` and plants `a planted orphan rung output type with no SlotSpec`. G-RUNG-09 (§12.7 and §50.1) requires `every rung output type maps to a SlotSpec; every consumer id resolves`. A rung output that omits the marker can escape both arms.

**Fix.** Make discovery originate at an exhaustive rung output boundary. Require the marker at every output/registration entry point or independently enumerate those output types and fail on a missing marker. Plant an unmarked output as well as the existing unmapped type and unresolved consumer. Keep the every-merge blocker and empty-workspace control.

- cc_e1 Q#12 (L246) — Holds. BD-048.04 uses a kind-checked `SlotValue`, with §6.3 state-sensitive subject, exact semantics and cache-key checks.
- cc_e1 Q#13 (L247) — Holds. BD-050.04 wires the resolved-path color verifier into merge CI (G-CLM-02, CGR-03/04).
- cc_e1 Q#14 (L248) — Holds. BD-050.06 re-resolves the deferred verdict/passport proofs at the named downstream harness owners (§56, CGR-06).
- cc_e1 Q#15 (L249) — Holds. BD-551.02 retains the M0 nuclide set including [2]H, with NIST provenance and the named unknown-element refusal (§13.1).
- cc_e1 Q#17 (L251) — Holds. BD-052.02 requires two distinct curator attributions and retains unmapped material in quarantine (§§33.3, 47.2).
- cc_e1 Q#18 (L252) — Holds. BD-052.11 uses labelled synthetic fixtures with tier and uncertainty status. BD-067.02/.03 retain the separate live-anchor obligations (§§38.8, 56.0).
- cc_e1 Q#19 (L253) — Holds. BD-053.04 limits the M0 path to a typed refusal or LabAcquisition and leaves true ChainRoot production to BD-557 (§36.8).
- cc_e1 Q#20 (L254) — Holds. BD-054.07 reserves rights-check hooks without allowing a premature gate pass, pending BD-550 (§33.6).

### High · cc_e1 Q#21 (L255) · The CI wrapper leaves the standalone seal command unguarded

**Exact text.** The question defaults to `the seal is run only from an xtask CI step that runs the check first and refuses to seal on non-zero exit`. BD-054.09 applies that wrapper and requires `a seal without a preceding green check is refused`. BD-056.04 checks before its corpus seal, but BD-052.04 independently exposes `fchem-pack seal` and says it `regenerates data/chemdb/SEAL, data/chemdb/models/SEAL and the T-SHAREALIKE seal` without specifying a check at that entry point. §33.6 requires the check `before every fchem-pack seal`.

**Fix.** Make the actual seal command enforce a clean corpus check against the inputs it seals, or verify a check receipt bound to the identical input digests at that entry point. Keep the merge and data-path CI triggers. Plant a direct command invocation outside the wrapper without a valid check, plus a changed corpus after a green check, and prove no seal is written in either case.
- cc_e1 Q#22 (L256) — Holds. BD-054.04 counts T-FACTS by source across the corpus, including split packs (§33.6).
- cc_e1 Q#23 (L257) — Holds. BD-054.08 detects denied artefacts by names/digests without storing restricted bytes (§33.6, KILL-DATA-05).

### High · cc_e1 Q#24 (L258) · Grant ordering can drop the noncommercial restriction

**Exact text.** The source default orders `AnyUse ⊃ NonCommercialOnly ⊃ InternalOnly`; BD-550.03 applies the same order and `scope narrowest`. §33.7 says `A derived artefact's grants are the meet of its inputs' grants for each purpose` and `In-process consumption, with nothing redistributed, does not change that: a commercial request refuses unless a separate permission or an independent basis is recorded`. Internal use can be commercial, so selecting `InternalOnly` for that pair does not necessarily preserve `NonCommercialOnly`.

**Fix.** Apply both scope predicates per purpose, with `AnyUse` as identity. Where an intersection cannot be represented, deny it. Plant a derived record joining an internal grant with an NC grant, and show a commercial internal request refuses while an otherwise granted noncommercial internal request remains eligible once both predicates are represented. Preserve the explicit independent-basis exception.



### High · cc_e1 Q#25 (L259) · A share-alike label can bypass the redistribution grant

**Exact text.** The question defaults to `RedistributeRaw AnyUse without share-alike → T-OPEN; share-alike → T-SHAREALIKE; FactsOnly basis → T-FACTS; else T-QUARANTINE`. BD-550.04 uses `share-alike condition → T-SHAREALIKE` without an explicit requirement that `RedistributeRaw` is granted in that branch. §33.2 defines T-SHAREALIKE as shipping `Under the same licence only`; §33.7 says a purpose absent from grants is denied. BD-550.04 uses the computed tier for placement.

**Fix.** Require an active, release-specific raw redistribution grant covering the actual sharing purpose and applicable share-alike obligations before placement in T-SHAREALIKE. A condition alone conveys no grant. Likewise rely on the documented distributable facts basis for T-FACTS. Exercise denied or missing raw grant with a stale share-alike condition and honest matching grants.

- cc_e1 Q#27 (L261) — Holds. BD-550.08 checks declared purpose on each CI job, journey and export against the record (§33.7, check 9).

### High · cc_e1 Q#28 (L262) · Deny-all supersession leaves a single-curator path and an uncovered old grant

**Exact text.** The default is `a curator-signed superseding record with empty grants`; BD-550.08 step 4 repeats `a curator-signed superseding record with empty grants`. §33.7's record shape has `signed_by: [CuratorId; 2]`, and BD-550.01 expressly rejects a one-signature record. §51.1 requires the source's grants to `freeze to deny-all until counsel re-signs`. If the proposed event is one signed record, it can be rejected and leave an old grant active.

**Fix.** Latch deny-all immediately for the source and every purpose, including prior/provisional grants. If persistence uses a superseding RightsRecord, require its two curator attributions and keep the latch in effect while recording it. Only counsel re-signing clears the freeze. Plant missing attribution, cached prior grants and non-counsel supersession.

- cc_e1 Q#29 (L263) — Holds. BD-561.01 records the second-curator checklist with the eligibility-report seal (§34.8).
- cc_e1 Q#30 (L264) — Holds. BD-561.07 checks per-gate, tier and cluster counts against sealed named-use verdicts, including planted tables (G-DATA-95).

### Medium · cc_e1 Q#31 (L265) · The missing-axis refusal and the property disagree on unknown heating rate

**Exact text.** The original fallback says `the registered §29.6 ID code for a missing mandatory axis where one exists, else a typed error naming the axis`. BD-055.01 maps the known case to `FCHEM-ID-MISSING-AXIS` and §8.7 says `heating_rate is mandatory and a query without it refuses`. The live property nevertheless says `a query succeeds exactly when every mandatory axis is present or carried as *_known`, allowing the absence of a heating-rate value to bypass the refusal.

**Fix.** Keep `FCHEM-ID-MISSING-AXIS` naming `heating_rate`. Separate unknown record-context representation from query eligibility. Plant both omitted and explicitly unknown mandatory heating rate as refusing, with a fully specified heating-rate control.

- cc_e1 Q#32 (L266) — Holds. BD-056.03 supplies all mandatory axes in the per-key refusal baseline so a refusal is attributable to the record (§11.1).
- cc_e1 Q#33 (L267) — Holds. BD-058.04 matches enumerated tests and ignore status to registered planted arms, failing missing/ignored cases (CGR-06).
- cc_e1 Q#34 (L268) — Holds. BD-058.04 publishes a red gate's ungated row outcome through the registry BD-063 reads (§49.3, CGR-06).
- cc_e1 Q#35 (L269) — Holds. BD-059.02 keeps the 13 §49.4 seed rows and the additional J0-network plateau-modulus row at M0 (§49.2).

### High · cc_e1 Q#37 (L271) · A producer can omit the advisory proxy tag and bypass the scope check

**Exact text.** The original says `a proxy tag in notes requiring journeys and subject_family`. BD-059.03 implements `a row whose notes tag it proxy must carry non-empty journeys and a subject_family naming what was tested`. §49.5 says `A proxy row read as product evidence (PM-6): journeys and subject_family name what was tested (RISK-06)`. The stated predicate does not cover a proxy published without the self-applied notes tag.

**Fix.** Make proxy classification obligatory and check it independently against the cited target and evidence provenance, including an untagged or mislabelled proxy. Keep the explicit journeys and subject_family requirements and an honest correctly scoped proxy.

- cc_e1 Q#38 (L273) — Holds. BD-059.03 derives the registry row freeze flag from KILL-VV-01 and tests both row-addition outcomes (§49.5).
- cc_e1 Q#39 (L274) — Holds. BD-059.07 initializes the absent `chem-v1.tsv` with the kitchen header and keeps CGR-02 parity checks for populated manifests.
- cc_e1 Q#40 (L275) — Holds. BD-450.07 installs the INV-CLM-70 lint with rule 8, alongside the type-level privacy controls (§6.4).
- cc_e1 Q#41 (L277) — Holds. BD-450.01 checks all four private field names wherever they are declared (INV-CLM-70).
- cc_e1 Q#42 (L279) — Holds. BD-450.02 fails permission-policy loading with `FCHEM-CLM-PERMISSION-EXCEEDED` and load detail (§§6.4, 29.6).
- cc_e1 Q#43 (L280) — Holds. BD-060.02 delegates the current requalifying rerun and exact-binomial computation to fchem-vv with the std-only diff in xtask (CGR-05).
- cc_e1 Q#44 (L282) — Holds. BD-060.04 counts first-party crates and typed bug issues, retaining pre-close eligible defect dispositions (CGR-08).

### High · cc_e1 Q#45 (L284) · CGR-07's implementation enumerates only four registries

**Exact text.** The source defaults to `fchem-claims.json, fchem-gate-tolerances.toml, chem-v1.tsv and the GateId enum`; BD-060.03 step 1 repeats this list as the implementation enumeration, while its acceptance requires `across every registry the tree carries`. D21 (§49.3, CGR-07) says `Rows and gate ids are never deleted relative to HEAD; a superseded row carries superseded_by`. A fifth registry can escape the enumerator.

**Fix.** Make the set exhaustive over the registries containing protected identity at the base and candidate. Keep the four as seed entries and fail closed on a registry without declared identity coverage; plant deletion from a later registry and removal of a whole registry. Keep the verbatim move and supersession controls.

- cc_e1 Q#47 (L288) — Holds. BD-061.02/.03 add tracked oracle inventory and versioned fixture headers under the oracle proof rules (§48.9, CG2).
- cc_e1 Q#48 (L290) — Holds. BD-604.07 supplies determinism rows for fchem-elements public operations after their property vocabulary exists (§45.5).
- cc_e1 Q#49 (L292) — Holds. BD-604.03 keeps xtask std-only and tests its property vocabulary against the canonical fchem-elements types (§45.5).
- cc_e1 Q#50 (L294) — Holds. BD-604 refuses mixed replay scopes pending a qualifying §45.6 coupling rather than manufacturing a comparison (§45.5 rule 4).
- cc_e1 Q#51 (L295) — Holds. BD-062.03 makes the exact-rational owner raise `FCHEM-NUM-OVERFLOW` and excludes that refusal from goldens (§45.4, CG5-02).
- cc_e1 Q#52 (L297) — Holds. BD-062.01 derives owner ceilings from the cited evidence operations (CG5-01, §45.5).
- cc_e1 Q#53 (L298) — Holds. BD-062.02 records the operator, BD-063 decision date and acquisition for the deferred arm, with no live or PASS claim (OPEN-SUB-102).
- cc_e1 Q#54 (L299) — Holds. BD-063.02 uses the per-gate evidence path while retaining candidate/arm validation (G-VV-100).
- cc_e1 Q#55 (L300) — Holds. BD-063.08 freezes the M1 wedge key set and digest using journey associations, with BD-138 as its KILL-VV-01 consumer (§56).
- cc_e1 Q#57 (L304) — Holds. BD-064.03 reuses BD-022's layer table and requires the exact six direct dependencies (§44.2 row 26).
- cc_e1 Q#58 (L305) — Holds. BD-064.02 keeps M0 replay empty with a reason and defers replay ownership to the named M1 ledger beads (§37.3, ADR-016).
- cc_e1 Q#59 (L306) — Holds. BD-064.02 binds a versioned domain tag in CONTRACT.md and keeps whole-directory hashing (§30.1).
- cc_e1 Q#60 (L307) — Holds. BD-064.02 uses the fchem-elements canonical-encoding rules transitively through the existing stack, preserving BD-064.03's exact direct dependencies (§§30.1, 44.2).

### Low · cc_e1 Q#61 (L308) · The recorded test-fixture location and live location differ

**Exact text.** The original default says `a test-only fixture under crates/fchem-vv/tests/, never listed in data/journeys/INDEX.toml`. BD-064.08 instead says `A fixture journey under data/journeys/` and `default a fixture id outside INDEX.toml's journey list`. §37.2's actual journey layout and BD-018's index concern the published journeys. The checked-in source default does not describe the current fixture placement.

**Fix.** Keep the checked-in fixture test-only, stage a copy under the runner's data/journeys layout on a scratch test root, and keep it absent from the maintained index. Align step, Files and acceptance, or explicitly record why the index-excluded data/journeys fixture is the chosen valid layout and make test-only use explicit.


### High · cc_e1 Q#62 (L310) · Landing-merge receipts only cover a subset of the required cadence

**Exact text.** The default uses `the receipts written by the merges that land BD-065's children`. BD-065.07 acceptance treats `the receipts the merges landing BD-065's children wrote` as proof of `a fresh receipt on every merge` and leaves the rest to BD-068 thereafter. §37.5 row 7 requires `J-B-01's stoichiometry stage and J-B-02 run on every merge with fresh receipts`, with fallback `none`. Intervening unrelated merges can escape.

**Fix.** Preserve the child-landing receipts as build evidence, then require commit-bound evidence for every merge in the applicable gate window. Until BD-068 wiring supplies this, keep the cadence obligation pending or run it on each applicable merge through the earlier CI path. Plant a missed unrelated merge and stale receipt.

- cc_e1 Q#63 (L312) — Holds. BD-065.02 uses labelled illustrative diol, triol and diisocyanate cards with licence tiers and preserves the IW-05 quantities (§39, §56).

- cc_e1 Q#64 (L313) — Holds. BD-065.03 declares `count_water` in the recipe and tests the exact index both ways (§31.5).
- cc_e1 Q#65 (L314) — Holds. BD-065.01/.06 record stages 3–6 as Absent at M0, keep the journey receipt and reserve the R∅ null/foil arms for M1 (§§37.3, 39.11).
- cc_e1 Q#67 (L320) — Holds. BD-066.03 defines the M0 typed code/cause/fix boundary in fchem-claim, the pre-arena owner (§§7.6, 39.11).
- cc_e1 Q#68 (L322) — Holds. BD-066.03/.06 accept the two applicable typed refusals only for the accelerated-data variant; the base product question keeps MR47's SERVICE-LIFE refusal (§39.11).
- cc_e1 Q#69 (L324) — Holds. BD-066.01/.05 preserve the literal product question in structured input and vary its asked horizon in the rephrasing tests (§39.11).
- cc_e1 Q#70 (L326) — Holds. BD-066.02 checks IDs against a checked-in §23.3 list with cited instrument rows until BD-086.10's live check.
- cc_e1 Q#71 (L328) — Holds. BD-066.04 checks registered Measure IDs, action costs, contingencies and residual commitments with no estimated discrimination (§§7.6, 39.8).
- cc_e1 Q#72 (L331) — Holds. BD-066.01 separates the M0 Absent passport from the receipt still written under the journey contract (§§37.3, 39.11).

### Medium · cc_e1 Q#73 (L333) · The audit equates a stage absence and a required typed refusal

**Exact text.** The original identifies §40.1's `worker stage refused` against the BD-067 row's `worker stages Absent` and defaults to `.09 checks only that no worker claim appears`. BD-067.09 step 3 says `and no worker claim (the worker stages are Absent at M0; BD-130 returns the refusal from M1)`. §37.3 gives `Absent` and `Refused` different meanings.

**Fix.** Resolve the wording conflict explicitly using §37.3's outcome model. Keep BD-067's M0 Absent statuses and assert their exact declared stage set as required by §56. Separately assert BD-130's typed pre-admission refusal on the implemented path. Clarify §40.1 timing/terminology in the plan through the fix pass rather than treating the two outcomes as interchangeable.

- cc_e1 Q#74 (L336) — Holds. BD-067.02 isolates labelled known-answer cards from the sealed real-anchor inputs and measured corpus (§38.8).
- cc_e1 Q#75 (L338) — Holds. BD-067.05 derives a per-area quantity only with declared density and thickness, while preserving the mass-basis budget (§38.8).
- cc_e1 Q#77 (L340) — Holds. BD-067.01 retains NULL-0/1/2 in the spec and marks them inactive before the scored stage (§38.8).
- cc_e1 Q#78 (L341) — Holds. BD-068.02 computes 14 consecutive days from fresh merge receipts and the CI evaluation date, with injected 13/14-day controls (§44.4, G-SUB-06).

### High · cc_e1 Q#79 (L343) · A scan of pub declarations does not cover all newly exposed public items

**Exact text.** The original says `a std-only scan of pub declarations at base and candidate`. BD-068.02 applies `default a std-only scan of pub declarations at the base and candidate revisions` and plants only `a frozen crate gaining a pub item`. KILL-WEDGE-10 says `No new public items until it re-enters a receipt` (§40.5, §44.4). An unchanged item that becomes reachable through a changed module or re-export, or an item added by expanding an existing public macro invocation, can evade a declaration-only comparison.

**Fix.** Compare the supported configurations' effective public API/reachability at base and candidate, or conservatively reject unresolved public-surface changes under the std-only implementation. Exercise re-exports, visibility changes and generated public items alongside the direct declaration plant. Retain only the existing permitted debt-record exceptions.


### High · cc_e1 Q#80 (L345) · A proxy flag is not an exhaustive formulation-evidence check

**Exact text.** The source says `a proxy flag on the gate registry entry for the three named families, an unflagged gate never assumed formulation-level evidence`. BD-068.06 step 2 applies refusal to `a J-A or J-B formulation-level claim whose evidence chain cites only proxy gates`; its unit permits `a chain mixing a proxy gate and a measured pair`. INV-WEDGE-05 says `No journey output cites a gate result as evidence for a formulation claim`. Merely adding the pair to a mixed chain does not make a gate result admissible evidence, and the rule covers all journey outputs.

**Fix.** Enforce the output citation rule for formulation claims on every journey. Treat missing or unknown gate classification as non-evidence, verify qualifying measured evidence independently, and keep any gate result solely in gate/provenance records. Plant a later or unlabelled proxy and a mixed output still citing a gate, with an honest measured-pair-only citation.

- cc_e1 Q#81 (L347) — Holds. BD-068.05/.06 record the typed kills, apply the schedule freeze and withdraw the proxy row (§§37.3, 39.10, 51.1).
- cc_e1 Q#82 (L349) — Holds. BD-068.07/.08 bind the attributed invalidation events to ledger receipt context and exercise the revocation outcome (INV-WEDGE-03, OPEN-OWN-100).
- cc_e1 Q#83 (L351) — Holds. BD-068.10 isolates the broken test journey from the maintained index and uses it to exercise the merge blocker (§37.3).
- cc_e1 Q#84 (L353) — Holds. BD-069.02 exposes the std-only measurement command and writes the typed BD-069.01 record (§37.5 row 5).
- cc_e1 Q#85 (L355) — Holds. BD-069.03 locates the pre-M1 measurement evidence with the exit record without changing the gate's provenance (§50.0).
- cc_e1 Q#87 (L359) — Holds. BD-069.01 records any build target miss and the optimization need without fabricating another bead or relaxing the target (§37.5).
- cc_e1 Q#88 (L360) — Holds. BD-070.02 requires the written ruling or a dated default at the month-2 deadline, keeping the item open beforehand (§§53.0, 54.13).
- cc_e1 Q#89 (L362) — Holds. BD-070.02 records any authorized Campaign follow-up while keeping per-run RULE 1.1 binding (§46.8, OPEN-OWN-02).
- cc_e1 Q#90 (L364) — Holds. BD-070.01 uses the existing BD-001 OPEN register and cites the packet hash (§53.2).
- cc_e1 Q#91 (L365) — Holds. BD-071.01–.06 allocate the next free ADR only for written rulings and retain dated default dispositions (§53.0).
- cc_e1 Q#92 (L366) — Holds. BD-072.02 reads the current OPEN-OWN-09 row and records its governing default without requiring BD-071 to have ruled (OPEN-WEDGE-08).
- cc_e1 Q#93 (L369) — Holds. BD-192.03 uses a standalone week-2 classifier under BD-016's actual ancestry and applies the §56 outcome (§56.2).
- cc_e1 Q#94 (L372) — Holds. BD-192.01/.03 use the full §56.0 log fields and require revalidation when BD-018's schema exists.
- cc_e1 Q#95 (L374) — Holds. BD-601.06 uses the BD-600 specification resource units without preempting BD-602 type ownership (§54.16).
- cc_e1 Q#97 (L378) — Holds. BD-075.03 blocks nondeterminism or a panic; only the parse-rate target has the recorded-miss fallback (§37.5 row 4).
- cc_e1 Q#98 (L380) — Holds. BD-075.03 records a 60 < t ≤ 90 s target miss without row PASS or a kill; BD-069 tests both boundaries (§37.5 row 5).
- cc_e1 Q#99 (L382) — Holds. BD-075.01 records G-WEDGE-00 at the named local path under the BD-600 status-record surface (§50.0).
- cc_e1 Q#100 (L384) — Holds. BD-075.05 cites authoritative gate-owner records for continuous kills and retains the exact exit criteria (§§51.1, 54.2).
- cc_e1 Q#101 (L386) — Holds. BD-075.07 reruns each live interop artefact with its owner's command at the candidate revision (§56).
- cc_e1 Q#102 (L388) — Holds. BD-077.03 rejects a post-Hello version mismatch before payload decoding with FRAME-MALFORMED, preserving Hello's VERSION-MISMATCH (§43.2).
- cc_e1 Q#103 (L390) — Holds. BD-077.01/.03 refuse all five reserved v1 kind values as FRAME-MALFORMED (INV-SUB-06, §43.2).
- cc_e1 Q#104 (L391) — Holds. BD-077.04 domain-separates the versioned FCHEMWK result digest and records it in CONTRACT.md (§§30.1, 43.2).

### Medium · cc_e1 Q#105 (L393) · The CGX-07 worker re-import arm has no confirmed owner

**Exact text.** The question defaults to `not BD-077; lead to assign`. BD-077.08 leaves this to `the packs and client side (fchem-packs; BD-081) [U which bead; default: not` BD-077. BD-053.02 implements `including on worker re-import (pack side)` and explicitly says the `worker side (fchem-wire/worker, §43) is out of scope`. CGX-07 requires `computed transient packs re-imported are refused as observations (NL-08)`. The live pack test is present; the worksheet and client tests do not confirm a round-trip/re-import owner for that arm.

**Fix.** Bind CGX-07 close-out to BD-053.02's pack-side proof and name the BD-081 worker-client ingestion/integration child to run the actual re-import refusal, with the real worker trace path and candidate-bound evidence. Retain BD-077's response-wire no-pack test and the observations, holdout and positive-endpoint prohibitions.

- cc_e1 Q#107 (L397) — Holds. BD-078.02 gives the worker a distinct salt and preserves the probe's separate runtime class (§43.1).
- cc_e1 Q#108 (L399) — Holds. BD-078.02/.03 retain the independent skeleton, caps and admissions, with the runtime row written if absent and planted arms still exercised (§§41.7, 43.1, 46.1).
- cc_e1 Q#109 (L402) — Holds. BD-079.04 intersects worker configuration and RULE 1.1 with WireBudget before any law runs (§§43.2, 46.1).
- cc_e1 Q#110 (L404) — Holds. BD-079.14 owns attestation verification and BD-081 consumes that verification before worker acceptance (ADR-112, G-WK-01).
- cc_e1 Q#111 (L406) — Holds. BD-079.09/.11 retain the scoped worker laws, applicable PD-03 controls and GF-03's 0.3894 reference precision (§§43.1, 48.4).

- cc_e2 Q#1 (L499) — Holds. BD-607.09 registers the FinalizationPending bound before the real-store stalled sync and reap arms (CGR-05, §42.8).

### High · cc_e2 Q#2 (L502) · The network output default omits a specified quantity

**Exact text.** The default says `BD-116.04 emits M_c = ρ / ν_e and does not emit a dangling fraction at M1`. BD-116.04 step 5 says `The dangling fraction listed in §15's outputs table is not in this bead's Done-when [U: default not emitted at M1; reported to the lead]`. The §15 outputs row explicitly lists `M_c, dangling fraction` for SR1b, and BD-116 is the SR1b implementation.

**Fix.** Restore a named dangling-fraction result with §15's applicability and Prior-only scope. If its definition or applicability must first be resolved, use explicit typed unavailability for the unresolved case, capture the open definition through the plan process and assign the implementation and tests. Keep M_c and the other outputs.

- cc_e2 Q#3 (L505) — Holds. BD-129.01 records the kebab-case J-B-01 stages in both journey.toml and run logs (§39.11, §56.0).
- cc_e2 Q#4 (L507) — Holds. BD-129.02 emits the allowed gel-point and sol outputs separately from the typed missing-premise refusal, with no bracket (§§15.2, 39.11).
- cc_e2 Q#5 (L510) — Holds. BD-129.08 refreshes the checked-in M1 transcript in the same merge so it follows the active stage set (§39.11, §56.7).
- cc_e2 Q#7 (L514) — Holds. BD-131.05 records the undeclared-before-owner DUR0 journey stage as Absent and uncounted, preserving M0 DUR0 as the claim ceiling (§§9.2, 37.3, 39.11).
- cc_e2 Q#8 (L517) — Holds. BD-131.01 resolves the CLI selector against BD-018's journey index and refuses to invent an alias (§37.2).

### Medium · cc_e2 Q#9 (L519) · Fixture evidence treats the run identifier as a receipt digest

**Exact text.** The default says `BD-117.13 records the run digest of its own e2e run as the receipt hash; the journey receipt proper is cited by the journey beads`. BD-117.13 says `default the run digest of this e2e, since the composing journey bead is not an ancestor` while BD-117.15 requires `the e2e JSON-lines log digest and its journey receipt hash (§56.7 rule 4)`. The `run` value by itself does not authenticate or demonstrate the contents of a receipt (§37.3, §56.0).

**Fix.** Write and hash the actual fixture integration receipt separately from its run identifier and JSON-lines digest. Identify its fixture-only scope. Have the downstream composing journey cite its own actual fresh journey receipt and retain the §56.0 rerun relationship.

- cc_e2 Q#10 (L523) — Holds. BD-117.07/.08/.10/.11 bind the planted and honest arms to cost independence, ties and absent validity, using the sealed equal-vector fixture (G-RUNG-06, CGR-06).
- cc_e2 Q#11 (L527) — Holds. BD-118.02 routes all listed publication paths through the single WorkerCost constructor and requires all four measured receipts (§12.7, G-RUNG-10).
- cc_e2 Q#12 (L530) — Holds. BD-118.02 locates WorkerCost with UtilityComparison and retains the cross-surface publication check (G-RUNG-10).
- cc_e2 Q#13 (L533) — Holds. BD-132.05 requires pre-call shifted-band refusal, keeps the in-worker backstop and checks agreement with the canonical lowering (§38.7).
- cc_e2 Q#14 (L538) — Holds. BD-132.08 proves the DMA half; BD-142.03 explicitly lists BD-089 for the virtual tack refusal and requires both halves (§37.5 row 3).
- cc_e2 Q#15 (L541) — Holds. BD-119.08 runs PD-23 as a local integrator-order plant while leaving the CG1-05 registered gate with its owner (§48.8, CGR-06).
- cc_e2 Q#17 (L547) — Holds. BD-133.02 freezes average ties in the pre-analysis before draws and records the chosen rule (DR-X3-11).
- cc_e2 Q#18 (L549) — Holds. BD-133.03 owns attempt-policy checks and the typed CLUSTER-REUSE failure in the gym study path (§27.2).
- cc_e2 Q#19 (L551) — Holds. BD-402.05 classifies independent harmonic/ideal-gas checks as verification and leaves production density runs withheld (OPEN-RUNG-17).
- cc_e2 Q#20 (L555) — Holds. BD-402.09 keys the verification status to the sampler and convention and has BD-119.05/BD-120 consume it; absent proof stays Unverified (§17, CG2-61).
- cc_e2 Q#21 (L558) — Holds. BD-134.02 blocks scoring if either prescribed source or scaffold grouping is split across partitions (§14.3).
- cc_e2 Q#22 (L561) — Holds. BD-134.01 makes the shuffle compare deterministic by canonical order and freezes any declared nonzero tolerance before scoring (§14.3).
- cc_e2 Q#23 (L563) — Holds. BD-351.02 runs strain routing before worker admission and never calls a linear provider outside its domain (§36.4).
- cc_e2 Q#24 (L566) — Holds. BD-351.08 uses an isolated fchem-protocol fixture in the live schema and reserves the actual J-A-04 rerun for BD-186 (§56.0).
- cc_e2 Q#25 (L568) — Holds. BD-120.09/.11 keep a withheld run open before the deadline and require an actual no-sampler or default-governs record for the blocked branch (OPEN-RUNG-17).
- cc_e2 Q#27 (L574) — Holds. BD-186.02 runs the worker-free identity and strain checks, then requires the admission decision for any continuum value (§§36.4, 43.4).
- cc_e2 Q#28 (L576) — Holds. BD-186.07 keeps the task Indeterminate with THRESHOLD-UNSET in every form while X is unset (OPEN-OWN-11).
- cc_e2 Q#29 (L578) — Holds. BD-103.03 seals the versioned hostile task/twin manifest before discovery access (§28.2).
- cc_e2 Q#30 (L580) — Holds. BD-103.07 compares against the same task's M1 gap-ladder campaign in the registered budget (G-GYM-11).
- cc_e2 Q#31 (L582) — Holds. BD-451.04 keeps the seeded optimizer on the fixture surface while emitting the episode and policy data required by A12 and G-CLM-71.
- cc_e2 Q#32 (L584) — Holds. BD-135.01 locates the census in xtask alongside the journey coverage check (§37.5 row 8).

### High · cc_e2 Q#34 (L589) · Unreadable worker evidence can select and satisfy a fallback branch

**Exact text.** The original default says `an unreadable admission record selects KILL-WK-03 counting (BD-135.04)`. The live step says `an unreadable record selects KILL-WK-03 counting (fail-closed)`. §37.5 row 8's tooling alternative is `under KILL-WK-03`, with the defined no-runner branch separately tied to BD-183 in §56.7 item 5. An unreadable record supplies neither branch trigger, so three tooling receipts could be counted toward an unsupported exit form.

**Fix.** Distinguish refusing continuum from qualifying the fallback branch. On unreadable, missing, stale or mismatched branch evidence, record unresolved/Pending authority and block the census gate. Use tooling receipts for the exit only upon the verified applicable KILL-WK-03 or host-availability record. Plant corrupted and absent evidence with three otherwise countable tooling receipts.


### Medium · cc_e2 Q#35 (L591) · The statistical-promotion refusal leaves its stable typed code unspecified

**Exact text.** The original default says `the request fails and names the receipt kind`. BD-104.04 step 4 says `the request fails with the receipt kind named`, and its logging permits a canonical code `or null`. §27.2 forbids statistical promotion for the scoped sensitivity receipt, and the plan's refusal contract (§29.6, INV-CLM-12) requires a stable typed refusal and what/fix payload.

**Fix.** Keep the receipt-kind detail and fail-closed decision. Specify a §29.6 code whose scope covers the failed promotion, or register a scoped code if absent. Assert the exact code, receipt cause and evidence/sampling fix at the endpoint and in its logged refusal event.

- cc_e2 Q#37 (L596) — Holds. BD-136.16 cites BD-118's measured-cost record without counting it as an activation arm (G-RUNG-10, §48.14).
- cc_e2 Q#39 (L601) — Holds. BD-106.01/.04/.05 freeze the red-team scope and budget before studies and record the J0 findings at the named path (G-GYM-14, §56).
- cc_e2 Q#40 (L604) — Holds. BD-121.06 gives G-DATA-14 at least three redistributable pairs per planted class and three honest controls, retaining the disposition checks (§34).
- cc_e2 Q#41 (L606) — Holds. BD-137.03 routes planted-set redesign to the registered gate owners and preserves independent re-audit (KILL-VV-04).
- cc_e2 Q#42 (L608) — Holds. BD-137.01/.03/.04/.05/.10 place the separate, attributable audit evidence in docs/delivery beside CGR-08 (§51.1).
- cc_e2 Q#43 (L610) — Holds. BD-138.03 uses the M0 and M1 activation snapshots for the month-6 two-phase signal and records its reading (RISK-16).
- cc_e2 Q#44 (L612) — Holds. BD-138.04/.10 bind CI job extracts by digest and put the report in docs/delivery (§54.3, RISK-16).
- cc_e2 Q#45 (L614) — Holds. BD-108.09 guards the hidden child entry point with the launcher's token and requires the BD-183 typed denial before user work (§42.7, §29.6).


### High · cc_e2 Q#46 (L617) · Temporary capability record omits the plan's mandatory bindings

**Exact text.** The default says `a static session record, fail-closed, with no qual:admin on a run session`; BD-108.04 says `a static session record; default fail-closed`. §29.4 defines `a scoped, expiring authority record bound to a principal, an action, an artifact or campaign, a scope and the query digest`. Reserving qual:admin alone does not enforce those fields when the static record grants other verbs.

**Fix.** Keep interim records deny-all unless the full §29.4 binding and expiry are checked before effects. Deny run-side owner capabilities, cross-query reuse, unknown principals and expired records. Hand off to BD-608 without broadening the interim contract.

- cc_e2 Q#47 (L619) — Holds. BD-139.04 runs the late-roster fixture under each OPEN-OWN-08 result and additionally applies the ruled horizon where applicable (§9.6).
- cc_e2 Q#49 (L624) — Holds. BD-139.11 locates the dated ruling with the ADR records and binds its digest (§53.0).
- cc_e2 Q#50 (L626) — Holds. BD-555.01/.04 keep distinct versioned identity domains and have fchem-vv consume the fchem-packs grouped split (§30.9).
- cc_e2 Q#51 (L629) — Holds. BD-555.07 uses locators, digests and labelled synthetic rows while keeping restricted data out of git (§§30.9, 33).
- cc_e2 Q#52 (L631) — Holds. BD-608.07 records the cooperative/strong-separation branch and leaves the OS arm deferred under the default (OPEN-OWN-100, §47.7).

### Medium · cc_e2 Q#53 (L634) · Pre-audit evidence refusal has no outward code

**Exact text.** The source default says `a non-zero exit with outcome = refused and the reason, and no new FCHEM code minted`. BD-122.04 step 4 says `a corpus used for ER-E1 before the audit is refused (G-DATA-03) [U: the refusal code is not named]`. INV-DATA-10 applies at the ER-E1 evidence boundary, which needs the §29.6 code/cause/repair contract. Nonzero status suffices for a late-draw internal audit check; it does not supply the public evidence refusal.

**Fix.** Keep the internal audit failure separate. At the ER-E1 evidence consumer emit a §29.6 refusal whose exact scope is missing, invalid or late audit evidence. Register a scoped code if none applies, cite the failed corpus/digest and the registered-audit repair, and assert the code through the consumer.

- cc_e2 Q#54 (L637) — Holds. BD-122.01/.02/.04 freeze per-regime samples and lineage roots, count independent clusters and count MD labels separately (§§14.3, 34.6).
- cc_e2 Q#55 (L641) — Holds. BD-140.05 records status and KILL-SUB-05 with the original documented asks (§41.4, §51.1).
- cc_e2 Q#56 (L643) — Holds. BD-141.01 generates from both §29.6 tables at the pinned plan revision read-only.
- cc_e2 Q#57 (L645) — Holds. BD-141.02 reports Appendix K drift while §29.6 remains authoritative and plan integration regenerates the index.
- cc_e2 Q#59 (L652) — Holds. BD-141.14 records the M1 CLI's contribution to implementation evidence, with live schema examples (§0.2 item 7).

### Medium · cc_e2 Q#60 (L654) · One absolute tolerance rejects the plan's correctly rounded fixture

**Exact text.** The source defaults to `10⁻⁴ (BD-610.08)`; BD-610.08 step 3 requires `10⁻⁴ on each printed figure`. §54.0 rule 7 prints `0.1782` standard error and `z = 1.12`, and prints interval endpoints to three decimal places. For 63 units per arm and σ = 1, z for the 0.20 example is about 1.122497, outside 10⁻⁴ from 1.12 even though it rounds to the exact printed value.

**Fix.** Use the displayed precision for each printed value by comparing rounded recomputations, or record unrounded analytic references and compare those at the frozen numeric tolerance. Keep the interval relation and all three status fields exact. Plant a wrong categorical disposition independently of numeric roundoff.

- cc_e2 Q#61 (L658) — Holds. BD-123.02/.04 record the found-series and funded-lab decisions without a freeze-branch schedule edit; any ADR uses the next unused ID (D-003, §54.4).
- cc_e2 Q#62 (L661) — Holds. BD-185.01 keeps lag and broadening rate-dependent and separately names instrument uncertainty (§35.3, BET-20).
- cc_e2 Q#63 (L663) — Holds. BD-185's card, preregistration and run record preserve the registered rate comparison and kill evidence (BET-20, KILL-GYM-04).
- cc_e2 Q#64 (L666) — Holds. BD-185.04 uses a null journey and names the gate fixture in stage, as §56.0 prescribes for non-journey checks.

### High · cc_e2 Q#65 (L668) · Estimated-ceiling audit is narrowed to the issuing bead

**Exact text.** The source defaults to `this bead's own outputs only (the record, the alert and the JSON-lines line)`. BD-124.05 step 3 says `confirm it is stated in every output this bead writes`. §52.1 F3 and §52.2 RISK-07 require `the Estimated ceiling stated in every output` and `Estimated ceiling in every output` for the affected branch.

**Fix.** Keep the local checks and assign an exit/surface proof covering every affected output. Require the downstream consumer/output inventory to apply the same ceiling where the no-data branch does, including an otherwise valid affected journey/API artefact missing that ceiling. Leave independently authorized model-free statements under their own rule.

- cc_e2 Q#66 (L671) — Holds. BD-126.03 stores the refusal in pack evidence and requires consumer-side admissibility before ER-V use (G-DATA-13).
- cc_e2 Q#67 (L675) — Holds. BD-193.03 records future arms as pending while counting only the R∅/NULL-0 and NULL-1 arms that exist at M1 (ADR-016.4).

### High · cc_e2 Q#69 (L681) · Worker-free classification ignores worker-derived links without an immediate call

**Exact text.** The default says `a link is worker-evaluated if and only if its producing stage calls the worker`. BD-300.03 step 3 repeats `if and only if its producing stage calls the worker`. §56 requires the fallback to refuse or defer `worker-evaluated links` while the worker-free links prove their boundary; §54.15's trace requires evidence provenance to be recorded per link. A stage consuming a cached worker evaluation or load-bearing worker-derived upstream output can have no local call.

**Fix.** Classify by load-bearing worker-produced values and receipt/dependency provenance as well as direct calls. Under the fallback, defer those worker-dependent results while retaining worker-free trace/rule checks. Add a cached or upstream-consumption fixture and an independent worker-free control.

- cc_e2 Q#70 (L684) — Holds. BD-300.02 reads public owner contracts for each integration boundary and keeps each PD-146 plant as an integration failure without a new store (§54.15).
- cc_e2 Q#71 (L688) — Holds. BD-453.01 represents the plan's measurement model cases and requires the model at ObservationRef construction (§§8.4, 34.7).
- cc_e2 Q#72 (L691) — Holds. BD-453.02/.03 refuse an invalid σ ordering and carry provenance on the declared bracket (§8.4, OPEN-ID-04).

### Medium · cc_e2 Q#73 (L694) · Pooling gate names a typed outcome but omits the refusal contract

**Exact text.** The source says `a typed refused outcome naming the missing registration, with no new FCHEM code minted`. BD-559.03 says `a typed refused outcome naming the missing registration, with no new FCHEM code minted`. §34.7 requires a registered hierarchical model, and §29.6/INV-CLM-12 require a stable typed reason and repair for the request refusal.

**Fix.** Keep no pooled value when the model is missing. Resolve the outward refusal to a matching §29.6 code, or register a scoped code where the existing catalogue has none. Assert the exact code and required model registration in the unit and emitted output.

- cc_e2 Q#74 (L698) — Holds. BD-559.06/.07 name the local plant and preserve unresolved B5 anchors until curation (§34.3).
- cc_e2 Q#75 (L700) — Holds. BD-401.06 uses a rights-cleared second-order card for the equal-first-order isomer pair (G-RUNG-63, OPEN-OWN-13).
- cc_e2 Q#76 (L702) — Holds. BD-114.08 keeps the NS-05 scenario scale distinct from BD-114.07's 10,000-candidate target (§28.4, BD-114).
- cc_e2 Q#77 (L704) — Holds. BD-560.06 uses a synthetic, declared 10 MPa at 400 K dependency-graph fixture without inventing the paper's measurements (§34.7).
- cc_e2 Q#79 (L710) — Holds. BD-142.05/.08–.10/.14/.15 bind live checker outputs and plan-derived gate IDs at the closing revision (§37.5).
- cc_e2 Q#80 (L713) — Holds. BD-143.05/.08 use a branch-bound manifest and delivery record before M2 starts (§54.4, §56.5).
- cc_e2 Q#81 (L716) — Holds. BD-143.01/.04/.05 run the ordinary projection check and fail a disagreement without inventing a freeze branch (§54.4).
- cc_e2 Q#82 (L719) — Holds. BD-125.09/.10 require every scoring read to follow the seal and fail missing read evidence, retaining both gate sides (G-DATA-09).
- cc_e2 Q#83 (L723) — Holds. BD-125.01/.09 keep anchors pending until two-key resolution and list downstream consumers with their actual status (§34.3, §56).
- cc_e2 Q#84 (L727) — Holds. BD-557.07 labels the bead-owned DMA/fit/extraction receipt specimens as fixtures, retaining BD-128's real workflow ownership (§§36.8, 56.0).

### High · cc_e2 Q#85 (L731) · Labels substitute for required second-law checks

**Exact text.** The question defaults to `label Prony and open-system cases, never score them as closed-system passes`. BD-144.05 step 3 reproduces `Label Prony and open-system cases as such, never scored as closed-system second-law passes [U: the plan names (d) without a test]`. CG0-06(d) specifies `Prony E_i ≥ 0, τ_i > 0; irreversible channels labelled and their σ sign reported; nonisothermal or open systems use the full energy and entropy balance with boundary fluxes, chemostats and heat exchange declared` and names `PD-16 negative Prony weight`.

**Fix.** Carry each obligation and plant into the proof, citing and rerunning the existing Prony fit owner test. Exercise full energy/entropy balances for open or nonisothermal cases with the required declarations and reject a missing flux or a closed-score substitution. Keep the labels and irreversible σ reporting.


### Medium · cc_e2 Q#86 (L734) · FH fallback leaves the partition refusal code unspecified

**Exact text.** The default says `a typed refusal naming the missing measurement, no new code minted`. BD-144.08 repeats `a typed refusal naming the missing measurement, with no new FCHEM code minted`. OPEN-RUNG-07 requires measurement or refusal, and §29.6 requires the stable outward code with a repair. Neither `FCHEM-PROT-FH-NO-BRIDGE` nor the typed local partition variant itself proves the distinct missing-measurement case.

**Fix.** Retain the listed entry point, fixture placement and simplex seed. Use an exact catalogue code covering unmeasured partition coefficients, or register the distinct case, with missing measurement as the repair. Assert the public refusal and the independent NO-BRIDGE control.


### Medium · cc_e2 Q#87 (L738) · Emission's outward family-limit or grammar refusal has no mapped code

**Exact text.** The original default says `a typed EmitRefusal variant naming the rule, with no new FCHEM code minted`; BD-127.01 repeats `EmitRefusal variant naming the rule, with no new FCHEM code minted`. The child exposes `emit(&EmitRequest) -> Result<EmittedPack, EmitRefusal>` and logs a refusal. §32.7 demands linted emission and §29.6 requires the typed code/cause/repair on outward refusals.

**Fix.** Retain specific internal variants. Map both family-limit and grammar errors to applicable registered outward codes or register scoped codes where absent, with the precise rule and repair. Assert both errors through emission/logging and preserve the existing AXES-MISSING arm and journey naming convention.


### Medium · cc_e2 Q#89 (L746) · Nearest-format fallback can return a code whose cause is false

**Exact text.** The original says `refuse with the nearest registered format code`. BD-149.10 step 2 repeats `with the nearest registered format code`. §51.1 names `FCHEM-IO-*-UNSUPPORTED` for the KILL-PORT-03 freeze, and §29.6's CIF codes include specific causes such as `FCHEM-IO-CIF-DISORDER`, `FCHEM-IO-CIF-MISSING-SYMOPS` and `FCHEM-IO-CIF-CELL-INVALID`. A syntactically valid feature excluded by scope need not have any of those causes.

**Fix.** Keep the phase-review trigger and refusal. Reuse an existing code only for its defined predicate. Register explicit unsupported-subset codes or a registered common code with exact format and feature detail for the remaining cases. Test valid but out-of-subset CIF and CTfile inputs separately from the malformed-input arms.

- cc_e2 Q#90 (L748) — Holds. BD-128.02/.04/.07 retain every emitted card's KK gate, fail closed without the TTS metric, and freeze the tolerance before fitting (§§36.2, 48.3).
- cc_e2 Q#91 (L752) — Holds. BD-128.09 uses the declared DSC stage when present, keeps the fixture ownership and preserves the parent tag in the log linkage (§56.0).
- cc_e2 Q#92 (L755) — Holds. BD-454.01/.03 deny unlisted scopes, keep local method keys and require heating_rate (OPEN-ID-01/-03).
- cc_e2 Q#94 (L762) — Holds. BD-558.06 pairs each licensed native/export path and registers pure-rescale tolerance no looser than 4 ulp (G-DATA-96, CG3-04).

### High · cc_e2 Q#95 (L765) · A request's density range can redefine the J-A portfolio kill

**Exact text.** The original defaults to a J-A product density range `declared with the query or fixture`. BD-145.04 says `the range is an input declared with the query or the journey fixture` and uses it before writing KILL-RUNG-06. §51.1 triggers the kill when `No cellular card can be domained usefully for the J-A family (ρ_max below the product density range)`. An individual request can declare a narrower range that its card covers without covering the J-A family.

**Fix.** Separate per-query strain/density eligibility from the phase-level comparison. Bind the latter to an authoritative journey/product envelope frozen for the J-A family, with digest and fixture-labelled synthetic counterpart. Refuse missing envelope evidence and plant a narrower ad hoc query that passes locally but cannot prevent the portfolio kill.

- cc_e2 Q#96 (L770) — Holds. BD-146.03 owns the renderer/type guard, and BD-504.04 extends it for conforming ConditionalPrognosis only. The perceived-stickiness path names the distinct panel evidence (INV-DUR-01, §9.8).

### Medium · cc_e2 Q#97 (L775) · INV-DATA-11 ingest errors have field detail but no canonical code

**Exact text.** The source says `the ingest refuses, names INV-DATA-11 and the missing field, and persists nothing`. BD-151.05 applies `Refused naming INV-DATA-11 [U: code]` when seal-bound SpecimenRef, ProtocolId or calibration is missing. INV-DATA-11 requires refusing each malformed lab ingress and §29.6 needs a stable code/cause/repair value. The adjacent A7 and role refusals already have exact codes.

**Fix.** Keep fail-before-persist and the existing NO-RAW and ROLE-DESTINATION cases. Choose or register a matching code for incomplete lab provenance with exact field and repair detail, and exercise all three missing fields at the ingest endpoint.

- cc_e2 Q#98 (L779) — Holds. BD-151.04 refuses an unsealed observation at the failing A7 raw or A8 authenticated-chain clause before K-OBS, with no persistence (§7.2).
- cc_e2 Q#100 (L786) — Holds. BD-455.01–.03 match every typed A3/A6/A13 grade and deny unknown exposure posture (§7.2).
- cc_e2 Q#101 (L790) — Holds. BD-455.09/.10 use the declared ingest stage or explicit derived fixture tag and the §50.0 gate record kind.
- cc_e2 Q#102 (L793) — Holds. BD-147.14/.16 plant omitted RNG state on the durability checkpoint, retain a scoped integration fixture and leave BD-172's real journey run intact (CG4-02, §56.0).

- cc_e2 Q#103 (L797) — Holds. BD-504.03/.05/.06 route any bad prognosis emission to the typed kill, resolve bank conformance before passports and keep both outward and registry checks (§9.7, INV-DUR-80).

- cc_e3 Q#1 (L130) — Holds. BD-153.06 preserves the recorded Robertson integrator at rtol 1e-8 and adds independent exact integer-count kMC conservation (CG0-02).
- cc_e3 Q#3 (L138) — Holds. BD-459.01 resolves both Scope names to the digest-bearing Design fields, preserving the risk/policy binding (§§6.4, 6.7).
- cc_e3 Q#4 (L142) — Holds. BD-501.07 extends the CLI-owned lab.sheet surface, and BD-156.02–.04 place predict handlers behind the verb registry (§29.2).
- cc_e3 Q#5 (L146) — Holds. BD-500.02/.03 retain one set of selection types and route endpoint checks through existing admission enforcement (§6.4).

### Medium · cc_e3 Q#6 (L151) · Open-anomaly promotion refusal has no stable outward code

**Exact text.** The source defaults to `the request is refused fail-closed, the log names the open AN id, and no new FCHEM-* code is minted`. BD-159.03 step 3 says `the log names the open AN id, and no new code is minted here`. INV-CLM-16 freezes family promotion while the AN is open, and §29.6 requires the typed refusal and repair at that request boundary.

**Fix.** Use a scoped §29.6 refusal for this promotion freeze and register it if no such code exists. Carry the family and AN id and identify human resolution as the repair. Assert the endpoint and log payload and retain the lawful reopen/rearm control.

- cc_e3 Q#8 (L157) — Holds. BD-503.06 carries both owning crate labels and registers GGym81 once, while BD-164 reuses the existing GGym10 (G-GYM-81, D1P-035).
- cc_e3 Q#9 (L160) — Holds. BD-168.10 measures latency, bytes and copy charge under the existing local JSON default and leaves transport change to the ruling (OPEN-GYM-07).
- cc_e3 Q#10 (L163) — Holds. BD-174.03/.04/.08 exercise the three unnamed plants and keep PD-550 on eligibility (G-RUNG-15).
- cc_e3 Q#11 (L166) — Holds. BD-175.02–.05 date each lane's actual continuation decision at its appropriate review (§§18, 54.9).

- cc_f1 Q#2 (L611) — Holds. The FW close-out citations hold status unpassed until required later evidence exists, without reverse forward dependencies (§56.6).
- cc_f1 Q#3 (L616) — Holds. FW-01.03 supplies ForceFieldRef for parity and FW-36.01 owns identity/admission gates (ADR-061, §17.1).
- cc_f1 Q#4 (L619) — Holds. FW-01.08 keeps reduced-state/density fixture runs distinct from PASS until FW-36 establishes convention-matched sampler records (§17.6).

### Medium · cc_f1 Q#5 (L624) · The confirmed default understates the current full G-RUNG-05 opening rule

**Exact text.** The source says `FW-02.01 opens on FW-01.14's G-RUNG-05 record; a slot whose verification needs a FW-36 member (for example an NPT ensemble record) is not attempted until FW-36 closes`. That would allow some slots before the full gate. §50.2 requires the complete applicable battery and says `No SR3 slot opens (§17.6)`. The current FW-01.14 says `this epic cannot close before` FW-36; FW-02.01 checks `G-RUNG-05 passed` with `FW-36's members cited from its records`. D1P-038 already supplies the scope protection in the live text.

**Fix.** Correct the disposition to confirm the amended live contract: full applicable G-RUNG-05 before any SR3 slot, with the additional network-cell builder predicate for W2. Keep the current joint record and no reverse edge, and require an incomplete core-only receipt to block every opening.

- cc_f1 Q#6 (L627) — Holds. FW-02.01/.05 require measured one-run feasibility and treat the full W1 replicate design as a campaign/dry-run under the default (§17.4, OPEN-OWN-02).
- cc_f1 Q#8 (L636) — Holds. FW-03 runs a bead-owned permeation fixture with null journey and leaves journey claim/coverage uncounted until a named consumer (§23.3, §56.0).
- cc_f1 Q#9 (L642) — Holds. FW-04.02 emits signature-only compression-set cards and adds no chemical-set law before the discriminating test (§38.2 row 8b).
- cc_f1 Q#10 (L649) — Holds. FW-05.02–.04 use seeded merge regressions and a separately current full power envelope (§49.3 rule 7).
- cc_f1 Q#11 (L656) — Holds. FW-06.09 preserves the register's whole native-baseline fallback while recording the exact failing library and check (§51.1).

### High · cc_f1 Q#12 (L659) · Freshness excludes dependencies that can change the positive-arm result

**Exact text.** The default says a receipt is current after the last change to `fchem-admit`, `fchem-ledger` or `the witness policy`. FW-06.07 step 5 repeats that limited list although step 1 calls the complete `predict.score` path and G-GYM-09 owns `fchem-gym`, `fchem-ledger`, `fchem-admit`. KILL-CLM-02 requires `a current G-GYM-09 positive-arm receipt`. A fchem-gym evaluation-path change can leave the three enumerated checks unchanged.

**Fix.** Bind the receipt to the candidate's complete G-GYM-09 obligation and live fingerprint, including the full consuming code path, witness/configuration, data and dependencies. Rerun on any load-bearing change. Plant a changed gym-only scoring path with a receipt from the old behavior, keeping the test-only-fingerprint rejection.

- cc_f1 Q#13 (L662) — Holds. FW-06.08 distinguishes operationally blocked from awaiting a live approved witness run and retains the UNMEASURED-KILLED ceiling (KILL-CLM-02).
- cc_f1 Q#14 (L665) — Holds. FW-06.01 freezes measured pairs and powered eligible family design, with explicit underpowered/unavailable dispositions (G-CLM-01, E036).
- cc_f1 Q#15 (L671) — Holds. FW-07.06 keeps SRM-MLIP gated with the passing-benchmark re-entry trigger when KILL-WEDGE-07 governs (§54.9).
- cc_f1 Q#16 (L674) — Holds. FW-07.08 runs GF-72 whenever the phase claims the SRM-PF provider and requires it for graduation (G-RUNG-51).
- cc_f1 Q#17 (L677) — Holds. FW-07.10 carries SRM lane proof into row 5 while keeping SR3 and ADR-063 module proofs with their owners (§37.5).
- cc_f1 Q#18 (L682) — Holds. FW-08.01 keeps MVC-2 prospective and routes a qualified archive to FW-09's blinded cohort qualification (§§34.3, 34.5).
- cc_f1 Q#20 (L691) — Holds. FW-09.01–.04 qualify and seal before access; FW-09.05 applies the month-18 witness disposition only when determining the no-ER-V outcome (KILL-CLM-02).
- cc_f1 Q#21 (L694) — Holds. FW-09.05 distinguishes absent source and inadequate independent blocks and never reports an unmeasured case as a measured miss (§54.0 rule 7).
- cc_f1 Q#22 (L699) — Holds. FW-10.01 consumes FW-09's actual close-out and KILL-CLM-02 disposition for row 4 (§§37.5, 56.6).
- cc_f1 Q#23 (L701) — Holds. FW-10.02 tests its A12 admission boundary while FW-41 retains the registered live G-CLM-71/72 arms (§6.9, §56.6).
- cc_f1 Q#24 (L707) — Holds. FW-11.05/.06 consult MVC-2 evidence only on the unmeasured path so measured evidence can receive its own adjudication (§51.1).
- cc_f1 Q#25 (L710) — Holds. FW-11.05/.06 record Stop on fired kills and use the measured pass control for continuation, with stated re-entry evidence (§54.0 rule 7).

- cc_f1 Q#26 (L712) — Holds. FW-11.06 preserves measured family dispositions and uses UNMEASURED-KILLED for a still-unmeasured overall fallback (E036).
- cc_f1 Q#27 (L717) — Holds. FW-12.07 records the M4 ADR or the dated default in force after month 24, without a reverse edge (§53.0, OPEN-WEDGE-09).
- cc_f1 Q#28 (L720) — Holds. FW-12.01/.02 depend on branch and ingest evidence early enough to seal checkpoints before the full series corpus seal (§10.1, §56.6).
- cc_f1 Q#29 (L726) — Holds. FW-13.05 enumerates all final journey receipts including J-A-05, reruns stale ones and fails missing or mismatching replay evidence (G-WEDGE-06 row 2).
- cc_f1 Q#31 (L734) — Holds. FW-14.01's FW-12 epic prerequisite retains the G-WEDGE-05 record as the opening criterion (§56.6).
- cc_f1 Q#32 (L737) — Holds. FW-14.10 closes the no-open-pair default with a record, while an opened pair still requires the package gate (OPEN-WEDGE-10, §56.6).
- cc_f1 Q#33 (L743) — Holds. FW-15.04 records the deployed policy, gap ladder and both baselines at every step, with physical VOI deferred to calibration (§26.5).
- cc_f1 Q#34 (L746) — Holds. FW-15.04 checks eligible, prospectively sealed MVC-1 or MVC-2 campaign evidence at entry (§26.5, §56.6).
- cc_f1 Q#35 (L751) — Holds. FW-16.01/.05/.07 keep the local fallback gated and suppress coupled-transport claims until an owner is named (OPEN-RUNG-50, §16.7).
- cc_f1 Q#36 (L754) — Holds. FW-16.03 uses the same tracked fallback kernel as a gate fixture reference under either route (§16.7, G-RUNG-51).
- cc_f1 Q#37 (L759) — Holds. FW-17.05 qualifies the two providers independently, with routing limited to each passing domain (§36.4, G-PROT-50).
- cc_f1 Q#38 (L765) — Holds. FW-18.06 retains the computed sealed-repartition arm as regression beside the measured arms delivered in M3 (§§9.8, 56.6).
- cc_f1 Q#39 (L768) — Holds. FW-18.03 separates surface and removed-reservoir closure from undeclared bulk transitions using the two registered codes (INV-DUR-61, G-DUR-50).

### High · cc_f1 Q#40 (L775) · The fixed-domain drying fixture omits a required kinematic bound

**Exact text.** The question defaults to `FW-19.08 declares the fixed-domain form as GF-76's fixture definition`. FW-19.08 step 1 says `fixed thickness, sealed substrate, constant D, uniform start; the fixed-domain form declared as the fixture's definition`. §20A.5 requires `a fixed-domain swelling-strain bound with its reported error, else FCHEM-RUNG-TRANSPORT-KINEMATICS`. Fixing a numerical domain does not record the bound or error.

**Fix.** Publish the mathematically justified swelling-strain bound and reported error in GF-76's fixture contract, allowing zero if the fixture definition establishes it. Exercise the missing-bound refusal, preserve the known-answer numbers, and keep FW-19.06's moving-domain production e2e.

- cc_f1 Q#41 (L779) — Holds. FW-19.04 uses the row-specific order, ≥4 levels and the 0.2 slope gate with the coupled-source plant (CG1-01).
- cc_f1 Q#43 (L792) — Holds. FW-21.01 frees the slot only on recorded continuation or shelving, then rescans the capped ledger (ADR-015, §28A).
- cc_f1 Q#44 (L794) — Holds. FW-21.17 keeps queued/unopened obligations pending with owners and triggers and refuses their unearned closure (§56.6).
- cc_f1 Q#45 (L796) — Holds. FW-21.01 keeps append-only runtime lane state keyed to BD-310's lane register (§28A).
- cc_f1 Q#46 (L801) — Holds. FW-22.01 uses the sealed per-endpoint joint-allocation floor in addition to the nominal minimum and records insufficient design as unmeasured (§20A.6).
- cc_f1 Q#47 (L807) — Holds. FW-23.03 consumes FW-22.02's sealed predictions only for shared J-A clusters and retains G-GYM-40(r)'s disjoint-family pre-analysis route (§54.15).

- cc_f2 Q#1 (L76) — Holds. FW-24.12 opens A10 on the recorded arm (r) and retains arm (p) for the separate exit coupling (§§28A, 54.15).
- cc_f2 Q#2 (L78) — Holds. FW-24 preserves the planted arms and classes the no-prices/no-authorization cases as unmeasured with their owner defaults (E036, OPEN-OWN-42/-43).
- cc_f2 Q#3 (L100) — Holds. FW-26.03 runs Evaluator with AiiDA provenance only if both pass licence and pin checks, with the fallback still using the declared oracle (G-CLM-90).
- cc_f2 Q#5 (L120) — Holds. FW-27.08 judges the card's held-out prediction and records the coupled arm unavailable when unadmitted (KILL-DUR-60).
- cc_f2 Q#6 (L123) — Holds. FW-27.05 builds the fitter in the WP-36 workflow and leaves fchem-laws a consuming provider (§36).
- cc_f2 Q#7 (L145) — Holds. FW-28.03 routes the two named candidate classes and retains the separate first-order-in-window refusal (§§20.4, 36.1).

### Medium · cc_f2 Q#8 (L148) · Comparator selection mixes terminal and internal holdout terminology

**Exact text.** The question uses `the in-family card with the lowest error on the non-held-out temperatures, chosen and recorded before the held-out isotherm opens`. FW-28.08 says `the in-family single-temperature card with the lowest held-out error on the non-held-out temperatures`, then separately requires selection before the terminal held-out temperature is opened. §20.4 uses the held-out temperatures to score against the already chosen R∅ card.

**Fix.** Specify a predeclared selection statistic on the discovery-side temperatures only. If internal validation is intended, name its split and ensure it is disjoint from the terminal held-out isotherm. Seal comparator identity and design before terminal outcome access and plant a contaminated selection input.

- cc_f2 Q#9 (L151) — Holds. FW-28.04 limits interpolation to the measured affine hull and refuses every off-subspace axis query (G-RUNG-60).
- cc_f2 Q#11 (L182) — Holds. FW-29.11 requires both the synthetic M3 controls and the measured two-mass demonstration for the extension (KILL-RUNG-61).
- cc_f2 Q#12 (L184) — Holds. FW-29.08 preregisters the cycle rank statistic, threshold, sample count and level before access (OPEN-RUNG-60).
- cc_f2 Q#14 (L213) — Holds. FW-30.01 selects Gent–Schultz first and keeps a distinct cohesive-zone variant (§16.9).
- cc_f2 Q#15 (L215) — Holds. FW-30.07/.10 accept funded or owner-approved measured panels only and record the absent-panel kill as unmeasured (§35, KILL-RUNG-60).
- cc_f2 Q#16 (L217) — Holds. FW-30.10 distinguishes early synthetic shelving from a measured transfer miss and retains the M4 decision date (KILL-RUNG-60).
- cc_f2 Q#17 (L238) — Holds. FW-31.01/.06 keep the wet physics gated when its dry solid prerequisite is unavailable and preserve measured-only wet tack (KILL-RUNG-492).
- cc_f2 Q#18 (L241) — Holds. FW-31.05 freezes the paired tolerance-hit comparison on identical wet held-out rows, with interval and named cheaper comparators (BET-491).
- cc_f2 Q#19 (L243) — Holds. FW-31.04/.06 require a funded or owner-approved measured wet panel and retain the unmeasured fallback (KILL-RUNG-492, §35).
- cc_f2 Q#20 (L269) — Holds. FW-32.03/.09 require a qualified admitted host for calls using worker transport laws and retain worker-free closed-form fixtures (§§39.4, 46.1).
- cc_f2 Q#22 (L275) — Holds. FW-32.08 freezes the service-like long-time control condition before held-out access (G-DUR-493).
- cc_f2 Q#23 (L302) — Holds. FW-35.01 and the calibration path allow legitimate measured ingest while blocking arm (c) without the preceding BD-403 passes (G-DUR-61).
- cc_f2 Q#24 (L305) — Holds. FW-35.01 records a funded or owner-approved measurement source and explicit series absence otherwise (OPEN-OWN-06, §35).


### Medium · cc_f3 Q#1 (L217) · Three preregistration gaps are described as scored misses

**Exact text.** The source says `each frozen in its pre-analysis plan before outcomes open; unset = miss`. FW-25.05 says `frozen in the preregistration; unset = miss`; FW-25.07 says `frozen in the plan; unset = miss`; FW-25.11 also says `frozen in the plan; unset = miss`. §54.0 rule 7 reserves `CriterionNotMet` for `a measured failure to meet the registered criterion`. With no registered effect, power or bound the affected arm cannot be scored.

**Fix.** Block outcome access/scoring until each required value is registered. Record Pending before the cut and the appropriate unmeasured disposition if still unset at the cut. Preserve actual measured misses and existing fallback actions only under their registered predicates, and test a missing bound/effect and a properly measured failure separately.

- cc_f3 Q#2 (L219) — Holds. FW-25.13 keeps FD-35 unadmitted until the named renderer path qualifies and records the current fallback (§41.4).
- cc_f3 Q#3 (L221) — Holds. FW-25.10/.11 use all ten episode types under the custodian's sealed access order and a post-G-GYM-44 capacity slot (§§28A, 54.16).

### Medium · cc_f3 Q#4 (L225) · The synthetic workbench can record a miss without a criterion

**Exact text.** The source says `frozen in the pre-analysis plan before release; unset = miss`; FW-33.06 says `frozen in the plan; unset = miss`. G-GYM-494 requires the `sealed margin`, `sealed fraction` and `sealed false-discovery bound`; §54.0 rule 7 defines CriterionNotMet as a measured failure under a registered criterion.

**Fix.** Treat missing values as missing prerequisites, block scoring and keep the affected arm pending before the cut, or record an explicitly unmeasured operational block at the cut. Keep the catch-all fallback and distinguish this from either a measured miss or a failing planted proposal.

- cc_f3 Q#5 (L227) — Holds. FW-33.02 freezes the per-signature candidate count and uses attributable AN trace and residual features for its signature (§28A, G-GYM-494).
- cc_f3 Q#7 (L233) — Holds. FW-34.05 names the sequential update in controller identity and keeps observations and action constraints explicit (§20A.5).
- cc_f3 Q#8 (L235) — Holds. FW-34.06 records the worker-only fs-bo comparator unavailable without a substitute score (G-RUNG-495, FD-12).
- cc_f3 Q#9 (L239) — Holds. FW-36.08 freezes preflight reserve and bracketing parameters and rejects an out-of-bracket measurement (G-RUNG-64).
- cc_f3 Q#10 (L241) — Holds. FW-36.07 computes and reports all three distributions across at least three histories and retains the scored exact invariants (CG3-61).

### Medium · cc_f3 Q#11 (L246) · An unset free-energy tolerance is treated as a miss

**Exact text.** The source says `frozen in the fixture record before the first run; unset = miss`. FW-37.06 says `an unset tolerance is a miss`; FW-37.08 separately freezes the committor criterion but does not give a missing-criterion disposition. G-RUNG-66 requires the declared tolerance and method-specific criterion, while §54.0 rule 7 reserves CriterionNotMet for a measured failure against a registered criterion.

**Fix.** Require the tolerance and committor criterion before dispatch/scoring. Mark missing registrations pending before the cut and operationally blocked, unmeasured, if still absent at the cut. Keep all mandatory known answers, honest controls and method-specific planted failures for scored runs.

- cc_f3 Q#12 (L248) — Holds. FW-37.09 seals measured in-family rates as the activation-energy comparator and leaves attempts with no measured rates unavailable (§12.2, KILL-RUNG-151).
- cc_f3 Q#13 (L252) — Holds. FW-38.02 freezes R_et_max and test conditions in the task before scoring (§38.10).

### Medium · cc_f3 Q#14 (L254) · An unset comfort tolerance is called a miss upstream

**Exact text.** The source says `frozen before the held-out data open; unset = miss`; FW-38.10 says `an unset tolerance makes the arm a miss`. KILL-GYM-150's measured predicate is missing the held-out foams `beyond the declared tolerance`, and FW-38.11 correctly says `MEASURED-MISS only for a measured miss of the registered criterion`.

**Fix.** Align the upstream arm with FW-38.11. Block scoring without a preregistered tolerance, record the missing prerequisite as unmeasured, and preserve the M4 fallback on an applicable unmeasured trigger. Plant a missing tolerance plus an independently measured out-of-tolerance comparison.

- cc_f3 Q#15 (L256) — Holds. FW-38.08 records the nominal level, replicates and criterion before running the CGR-80 operating-characteristic envelope (G-GYM-62(a)).
- cc_f3 Q#17 (L262) — Holds. FW-39.07 uses a passed registered validity argument for the bound family and does not amend use permissions by implication (OPEN-CLM-70, INV-CLM-71).
- cc_f3 Q#18 (L267) — Holds. FW-40.01 inventories each actual J-A/J-B recommendation, its dependent outputs and any journey with none (G-CLM-74).
- cc_f3 Q#19 (L269) — Holds. FW-40.02 requires attributed assumption parameters from the journey's declaration and retains §11.3's registered-calibration exception.
- cc_f3 Q#20 (L272) — Holds. FW-41.04 derives amendment needs from declared intended uses, retaining policy v1 unless owner-approved replacement is recorded (INV-CLM-71).
- cc_f3 Q#21 (L277) — Holds. FW-42.01 checks the BD-180 exit and actual fchem-gym schedule readiness before opening the M3 row (§§44.3, 56.6).
- cc_f3 Q#22 (L279) — Holds. FW-42.02 owns the versioned package schema in fchem-gym while keeping the protocol/worker gates (G-GYM-102).
- cc_f3 Q#23 (L282) — Holds. FW-43.07 admits only eligible smooth SRP operators with green primal records; irreversible transitions stay outside the domain (§56.6, G-GYM-102).
- cc_f3 Q#24 (L284) — Holds. FW-43.08 seals the fixed-budget decision and stays Pending without it (G-GYM-102).
- cc_f3 Q#25 (L288) — Holds. FW-44.06 recomputes only through a registered path and drops the old admission, otherwise withdrawing the dependency (CGR-05, ADR-114).

### High · cc_f3 Q#27 (L295) · The measured flagship opening check omits the measured G-DUR-50 arm records

**Exact text.** The source says `the M4 flagship arm also needs FW-18's measured arm (a) and (b) records, checked as a precondition, not an edge`. FW-45.01 step 3 confirms this. FW-45.06's actual `Opening precondition` checks only FW-45.01's `CriterionMet` entry set and existence of FW-45.05, then checks that `J-B extraction, residue and extract records exist with their protocol event receipts`. FW-45.01 can record CriterionMet for the synthetic half using BD-354's M2 proof, and an extraction record is distinct from a passing measured arm. G-GYM-530 requires G-DUR-50 entry, whose measured-card arms are explicitly M3.

**Fix.** Make FW-45.06 check the current FW-18 measured (a)/(b) gate receipts against the applicable extraction protocol and cohort before opening. Preserve the staged BD-354 synthetic precondition and recorded unmeasured outcome if measured proof is missing. Plant existing extraction data with absent/failing measured arm evidence.

- cc_f3 Q#28 (L298) — Holds. FW-45.06/.10 require the physical chains/DSC evidence and record unavailable acquisition instead of a flagship pass (§§24.3, 56.6).
- cc_f3 Q#29 (L301) — Holds. FW-45.11 treats synthetic success as insufficient for the physical utility criterion and records the unmeasured fallback (KILL-GYM-530, E036).
- cc_f3 Q#30 (L306) — Holds. FW-46.01 checks the level-2 extension gate and records the independent sensitivity arm status (§37.6, G-GYM-102).
- cc_f3 Q#31 (L309) — Holds. FW-46.07 records the contributor's §47.7 access manifest and excludes internal lab, rights-restricted and recovery stores (G-GYM-533).
- cc_f3 Q#32 (L311) — Holds. FW-46.06/.13 require executed recovery for measured cost reduction and preserve the unmeasured deadline outcome (KILL-GYM-532).
- cc_f3 Q#33 (L314) — Holds. FW-46.06/.12 seal the first eligible M4 decision set before recovery/contribution; absence remains unavailable (G-GYM-532/533).
- cc_f3 Q#34 (L319) — Holds. FW-47.05 records the SRM-QM qualification at the next exit and in the portfolio lane record (§54.9).
- cc_f3 Q#35 (L322) — Holds. FW-47.02 uses BARRIER-STATE-MISMATCH for a descriptor lacking required state evidence before use (§18.1, INV-RUNG-63).
- cc_f3 Q#37 (L328) — Holds. FW-48.05 refuses an expired approval as CAMPAIGN-UNAPPROVED and reserves the budget code for an authorized envelope's exhaustion (§46.8).
- cc_f3 Q#38 (L330) — Holds. FW-48.06 confines the scaled approval to the test battery and refuses it elsewhere (G-SUB-102, §46.8).

### High · cc_f3 Q#39 (L332) · A caller-supplied attestation field is weaker than runner admission

**Exact text.** The source says `each attempt record needs the runner's attestation field; one without it is refused`. FW-48.05 says the runtime `requires the runner's attestation field on each attempt record and refuses an attempt without it`. §46.8 requires `Campaigns are scheduled through the DSR and rch runners of §47.6, never a second compute path`. A presence-only check offers no proof that the runner supplied or authorized the record.

**Fix.** Require verified runner-produced dispatch authorization bound to campaign, attempt, candidate invocation and admitted runner before work starts. Refuse missing, invalid or replayed evidence, with honest controls through the allowed runner paths. Honour the project’s cooperative/qualified-host distinction when describing the authority of this proof.

- cc_f3 Q#40 (L337) — Holds. FW-49.06 closes on the last exit selected by OPEN-OWN-08 and leaves later continuation outside this dated row (§§54.6–54.8).
- cc_f3 Q#41 (L340) — Holds. FW-49.05 uses the phase review for written rulings, escalation/defaults and the exact scorecard conditions (§54.0 rule 5, §53.0 rule 4).

## Totals

275 hold. The other 42 have fixes (21 High, 20 Medium, 1 Low). The 317 question keys appear once each, with all 35 earlier sampled questions excluded. The titles, descriptions, acceptance criteria, labels and external references of all 3,052 live `br` records matched the canonical JSONL in the final read-only cross-check.

PASS D1P VERIFY cod_v2b DONE
