# D1 proposals · Phase C fixes · cod_f2

## Scope

Source is `D1_PROPOSALS_VERIFY_cod_v2b.md`. Finding numbers below follow its order. The ownership check used explicit family refs and paired slash abbreviations anywhere in `D1_PROPOSALS_VERIFY_cod_v2.md`. A read-only evidence dependency does not transfer ownership of a finding whose only edit is in a different family.

## Handed to cc_f5

Neither issue nor plan changes for these findings were made by cod_f2. The source report supplies their exact text and fixes.

- 1. Medium · cc_d2 Q#8 (L106) · A recharge regression can accept the wrong typed refusal (BD-130).
- 2. High · cc_e1 Q#11 (L245) · Optional marker leaves some rung outputs outside the merge lint (BD-048).
- 3. High · cc_e1 Q#21 (L255) · The CI wrapper leaves the standalone seal command unguarded (BD-054 (abbreviated BD-048/054 in D1P-021)).
- 4. High · cc_e1 Q#24 (L258) · Grant ordering can drop the noncommercial restriction (BD-550).
- 5. High · cc_e1 Q#25 (L259) · A share-alike label can bypass the redistribution grant (BD-550).
- 6. High · cc_e1 Q#28 (L262) · Deny-all supersession leaves a single-curator path and an uncovered old grant (BD-550).
- 8. High · cc_e1 Q#37 (L271) · A producer can omit the advisory proxy tag and bypass the scope check (BD-059).
- 10. Low · cc_e1 Q#61 (L308) · The recorded test-fixture location and live location differ (BD-064).
- 11. High · cc_e1 Q#62 (L310) · Landing-merge receipts only cover a subset of the required cadence (BD-065).
- 12. Medium · cc_e1 Q#73 (L333) · The audit equates a stage absence and a required typed refusal (BD-130 (paired live boundary with BD-067)).
- 15. Medium · cc_e1 Q#105 (L393) · The CGX-07 worker re-import arm has no confirmed owner (BD-081 (worker hand-off alongside BD-053/077)).
- 16. High · cc_e2 Q#2 (L502) · The network output default omits a specified quantity (BD-116).
- 18. High · cc_e2 Q#34 (L589) · Unreadable worker evidence can select and satisfy a fallback branch (BD-135).
- 21. Medium · cc_e2 Q#53 (L634) · Pre-audit evidence refusal has no outward code (BD-122).
- 23. High · cc_e2 Q#65 (L668) · Estimated-ceiling audit is narrowed to the issuing bead (BD-124 and BD-142).
- 25. Medium · cc_e2 Q#73 (L694) · Pooling gate names a typed outcome but omits the refusal contract (BD-559).
- 26. High · cc_e2 Q#85 (L731) · Labels substitute for required second-law checks (BD-144).
- 27. Medium · cc_e2 Q#86 (L734) · FH fallback leaves the partition refusal code unspecified (BD-144).
- 28. Medium · cc_e2 Q#87 (L738) · Emission's outward family-limit or grammar refusal has no mapped code (BD-127).
- 33. Medium · cc_f1 Q#5 (L624) · The confirmed default understates the current full G-RUNG-05 opening rule (FW-01, FW-02 and FW-36).
- 34. High · cc_f1 Q#12 (L659) · Freshness excludes dependencies that can change the positive-arm result (FW-06).
- 35. High · cc_f1 Q#40 (L775) · The fixed-domain drying fixture omits a required kinematic bound (FW-19).
- 36. Medium · cc_f2 Q#8 (L148) · Comparator selection mixes terminal and internal holdout terminology (FW-28 (abbreviated FW-27/28 in D1P-059)).
- 37. Medium · cc_f3 Q#1 (L217) · Three preregistration gaps are described as scored misses (FW-25).
- 40. Medium · cc_f3 Q#14 (L254) · An unset comfort tolerance is called a miss upstream (FW-38).
- 42. High · cc_f3 Q#39 (L332) · A caller-supplied attestation field is weaker than runner admission (FW-48).

For cc_f5's L1 count reconciliation, §29.6 now has 248 canonical codes after the four registrations documented below. BD-141.01 is in cc_f5's scope.

## Findings applied or adjudicated

### 7. Medium · cc_e1 Q#31 (L265) · The missing-axis refusal and the property disagree on unknown heating rate

Preserved the historical unknown-context encoding and made query eligibility require an actual heating rate.

#### BD-055.01 (`fc-bd-055-74o.1`)

```diff
--- description (old)
+++ description (new)
@@ -38,6 +38,7 @@
    Unknown context is `*_known [0,0]`, never absent or zero (INV-ID-03). State is a card axis, never in a key
    (INV-ID-02). PU systems are outside anchor scope (C117).
-2. **OPEN-ID-01:** there is no default DSC heating rate; `heating_rate` is mandatory and a query without it refuses
-   `FCHEM-ID-MISSING-AXIS` (§29.6: a query missing a declared axis), naming the axis.
+2. **OPEN-ID-01:** there is no default DSC heating rate. A query must supply a known `heating_rate`; omission or an
+   explicitly unknown heating rate refuses `FCHEM-ID-MISSING-AXIS` (§29.6), naming `heating_rate`. The
+   `*_known [0,0]` encoding still preserves unknown historical record context under INV-ID-03.
 3. Determinism row: key lookup is exact (C0, `cross-isa`).
 
@@ -49,7 +50,10 @@
 - Key registry: each §8.2 key exists with exactly its mandatory axes; a `tg_dsc_midpoint` query without `heating_rate`
   refuses `FCHEM-ID-MISSING-AXIS` naming the axis (OPEN-ID-01 default); keys are `snake_case` with no `fchem_` prefix.
-- A missing axis is represented as `*_known [0,0]`, never as zero or absent.
+- Historical records preserve unknown context as `*_known [0,0]`, never as zero or absent.
+- A `tg_dsc_midpoint` query with `heating_rate_known [0,0]` refuses the same code naming `heating_rate`; a query
+  with a supplied in-domain heating rate and all other mandatory axes passes this check.
 ### Property and metamorphic
-- For random axis subsets, a query succeeds exactly when every mandatory axis is present or carried as `*_known`.
+- For random axis subsets of otherwise eligible queries, the mandatory-axis check succeeds only with every
+  mandatory axis supplied as a known value. An explicitly unknown mandatory axis has the missing-axis disposition.
 ### End-to-end and logging
 - Exercised by BD-055.06. One JSON line per case (`bead` `BD-055.01`, `journey` null, `stage` `keys/tg/<case>`,
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,5 +1,5 @@
 - [ ] The key registry holds the §8.2 Tg keys tg_dsc_midpoint, tg_dsc_onset, tg_dma_tan_delta_peak, tg_dma_loss_modulus_peak, tg_dma_storage_onset, tg_tma and the legacy glass_transition_temperature (method unstated, test_method_known [0,0], never an anchor), each with exactly its mandatory axes; keys are snake_case, a matching seed-v1 key is reused verbatim, and no key has an fchem_ prefix (OPEN-ID-03: local method-named keys); unknown context is *_known [0,0], never absent or zero (INV-ID-03); state is a card axis, never in a key (INV-ID-02); a tg_dsc_midpoint query without heating_rate refuses (OPEN-ID-01: no default heating rate); unit tests green through rch; determinism row in CONTRACT.md
 - [ ] Unit: each §8.2 key exists with exactly its mandatory axes; snake_case; no fchem_ prefix
-- [ ] Unit: a tg_dsc_midpoint query without heating_rate refuses; a missing axis is never read as zero or absent
+- [ ] Unit: omitted and explicitly unknown heating_rate each refuse FCHEM-ID-MISSING-AXIS naming heating_rate; the fully supplied in-domain control passes the axis check; unknown historical record context is preserved as *_known [0,0], never zero or absent
 - [ ] Test log with digest; close reason specific to this child (CGR-08)
 - [ ] Unit: a tg_dsc_midpoint query without heating_rate refuses FCHEM-ID-MISSING-AXIS (§29.6) naming the axis (OPEN-ID-01: no default DSC heating rate)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1,2 +1,3 @@
 R3 cc_p2: e2e section lists the full §56.0 field set
 R4 cc_p5: OPEN-ID-01 refusal named: FCHEM-ID-MISSING-AXIS (§29.6), replacing the [U]
+beads D1 fixes: cod_f2 finding 7
```


### 9. High · cc_e1 Q#45 (L284) · CGR-07's implementation enumerates only four registries

Made CGR-07 compare the full inventory at both revisions, including a registry removed outright.

#### BD-060.03 (`fc-bd-060-qlc.3`)

```diff
--- description (old)
+++ description (new)
@@ -18,6 +18,9 @@
 
 ## Design and steps
-1. Enumerate the registries with rows and gate ids [U: which files; default `fchem-claims.json`,
-   `fchem-gate-tolerances.toml`, `chem-v1.tsv` and the closed `GateId` enum].
+1. Enumerate the union of every registry containing protected row or gate identity at the base and candidate,
+   including the four seeds `fchem-claims.json`, `fchem-gate-tolerances.toml`, `chem-v1.tsv` and `GateId`. Check
+   the tracked registry definitions, producers and table/enum paths at both revisions against a covered inventory
+   with an identity extractor per registry. A protected registry without declared, resolvable coverage (or one
+   removed from the coverage inventory while present at the base) fails closed.
 2. Compare HEAD with the base; any removed row or gate id fails; a row marked `superseded_by` passes.
 3. For each `CONTRACT.md`, fail a cut below 80 % unless the text moved [U: how a move is detected; default the removed
@@ -29,6 +32,7 @@
 ## Tests
 ### Unit
-- CGR-07: a deleted row, a deleted gate id, and a `CONTRACT.md` cut below 80 % each fail; a moved text passes; a
-  superseded row with `superseded_by` passes.
+- CGR-07: a deleted row, a deleted gate id, a row removed from a later non-seed registry, a whole removed registry
+  and a protected registry without coverage each fail. A `CONTRACT.md` cut below 80 % without a verbatim move fails;
+  a moved text and a superseded row with `superseded_by` pass.
 ### Property and metamorphic
 - Adding rows never fails CGR-07; removing any one always does.
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,4 +1,4 @@
 - [ ] CGR-07 (G-VV-CGR-07, non-deletion and contract shrink) in xtask: D21, rows and gate ids never deleted relative to HEAD across every registry the tree carries, and no CONTRACT.md cut below 80 % unless the text moved (FrankenSim check-contracts, main.rs:8-12); a mis-declared gate is corrected, never deleted, and a superseded row with superseded_by passes; check-chem-claims rule 1 (row non-deletion in fchem-claims.json) stays BD-059's and CGR-07 is the xtask-wide check; unit tests green through rch
-- [ ] Unit: a deleted row, a deleted gate id, and a CONTRACT.md cut below 80 % each fail
+- [ ] Unit: a deleted row, a deleted gate id, a row deleted from a later registry, a removed whole registry, a protected registry without declared identity coverage, and a CONTRACT.md cut below 80 % without a move each fail
 - [ ] Unit: a moved text passes; a superseded row with superseded_by passes
 - [ ] Test log with digest; close reason specific to this child (CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p2: e2e section lists the full §56.0 field set
+beads D1 fixes: cod_f2 finding 9
```


### 13. High · cc_e1 Q#79 (L343) · A scan of pub declarations does not cover all newly exposed public items

Retained the declared freeze exceptions and required evidence over the effective public surface in all supported build configurations.

#### BD-068.02 (`fc-bd-068-lyv.2`)

```diff
--- description (old)
+++ description (new)
@@ -25,8 +25,9 @@
 2. The day count needs a clock [U: the date source is not stated]; default: the CI-supplied UTC evaluation date
    (BD-021) against each receipt's merge date, 14 consecutive days.
-3. A frozen crate gets no new public items [U: how new public items are detected; default a std-only scan of `pub`
-   declarations at the base and candidate revisions]; only deletions, test fixes, net-LOC ≤ 0 refactors and
-   correctness, security or data-integrity fixes (each with a `DEBT-nnn` record) merge until it reappears or its row
-   is merged or deleted (BET-03).
+3. A frozen crate gets no new public items. Keep `xtask` std-only and compare the effective public API (including
+   reachability and expansion) at base and candidate across all supported configurations. Fail closed on a
+   public-surface change if the check cannot rule out a newly exposed item. Only deletions, test fixes, net-LOC ≤ 0
+   refactors and correctness, security or data-integrity fixes (each with a `DEBT-nnn` record) merge until it
+   reappears or its row is merged or deleted (BET-03); none permits a new public item.
 4. Register the check in `cargo xtask ci`.
 
@@ -37,5 +38,7 @@
 ### Unit
 - Synthetic receipt histories with injected dates: a crate absent 14 days freezes; 13 days does not; a re-exercising
-  receipt unfreezes it; an exempt crate never freezes; a frozen crate gaining a `pub` item fails.
+  receipt unfreezes it; an exempt crate never freezes. A frozen crate gaining a new declaration, a re-exported or
+  newly reachable existing item, or a macro-generated public item under a supported configuration fails. A proven
+  no-new-item test fix with its `DEBT-nnn` record passes.
 ### Property and metamorphic
 - BD-068.04's.
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
-- [ ] xtask check-journey-coverage (G-SUB-06; INV-SUB-15) finds for each product crate the latest fresh receipt whose crates_exercised names it, never counting crates_linked, with xtask and fchem-vv exempt; a crate with none within 14 consecutive days is frozen (no new public items; only deletions, test fixes, net-LOC ≤ 0 refactors and correctness, security or data-integrity fixes, each with a DEBT-nnn record, merge) until it reappears or its row is merged or deleted (BET-03; KILL-WEDGE-10); unit tests over synthetic receipt histories with injected dates: absent 14 days freezes, 13 days does not, a re-exercising receipt unfreezes; xtask stays std-only
+- [ ] xtask check-journey-coverage (G-SUB-06; INV-SUB-15) finds for each product crate the latest fresh receipt whose crates_exercised names it, never counting crates_linked, with xtask and fchem-vv exempt; a crate with none within 14 consecutive days is frozen (no new public items; only deletions, test fixes, net-LOC ≤ 0 refactors and correctness, security or data-integrity fixes, each with a DEBT-nnn record, merge) until it reappears or its row is merged or deleted (BET-03; KILL-WEDGE-10); unit tests over synthetic receipt histories with injected dates: absent 14 days freezes, 13 days does not, a re-exercising receipt unfreezes; compare effective public APIs across supported configurations and refuse unresolved public-surface changes; plants include a direct item, re-export, visibility change and generated public item; an allowed debt-record test fix with no new public item passes; xtask stays std-only
 - [ ] Unit-test output and the check's report on the repository
 - [ ] Close reason specific to this child (CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p2: e2e section lists the full §56.0 field set
+beads D1 fixes: cod_f2 finding 13
```


### 14. High · cc_e1 Q#80 (L345) · A proxy flag is not an exhaustive formulation-evidence check

Applied INV-WEDGE-05 at publication across journeys and preserved KILL-WEDGE-14's existing trigger and response.

#### BD-068.06 (`fc-bd-068-lyv.6`)

```diff
--- description (old)
+++ description (new)
@@ -20,16 +20,19 @@
 
 ## Design and steps
-1. Mark gate results that are proxies [U: how a gate is classed as a proxy is not stated; default a `proxy` flag on
-   the gate's registry entry for the three named families (homopolymer Tg, pure PCM, synthetic oracles), so an
-   unflagged gate is never assumed formulation-level evidence either].
-2. In `fchem-claim`, refuse `FCHEM-CLM-PROXY-TRANSFER` for a J-A or J-B formulation-level claim whose evidence chain
-   cites only proxy gates; one formulation-level measured pair in the chain lets it pass.
+1. Verify the cited evidence provenance and its measured formulation scope independently of a gate's registry tag.
+   Treat every gate result as non-evidence for this purpose, including the homopolymer Tg, pure PCM and synthetic
+   oracle proxies and later, unlabelled or unknown classes. Gate results may remain in gate/provenance records.
+2. In `fchem-claim`, on every journey enforce INV-WEDGE-05 before publishing a formulation claim. The proxy-only
+   claim refuses `FCHEM-CLM-PROXY-TRANSFER`. Block an attempted output that still cites a gate as formulation
+   evidence even when an eligible measured pair exists. The honest control cites only the independently eligible
+   formulation-level measured pair.
 3. On refusal, fire KILL-WEDGE-14 [U: how it fires at M0; default a KILL-WEDGE-14 event in the JSON-lines log and
    the kill register, with the row withdrawn].
-4. No journey output cites a gate result as evidence for a formulation claim.
+4. No journey output cites a gate result as evidence for a formulation claim; keep the gate result only on the
+   audit/provenance side of the boundary.
 
 | Check | Planted (must be refused) | Honest (must pass) |
 |---|---|---|
-| KILL-WEDGE-14 | Formulation-level claim citing only proxy gates → `FCHEM-CLM-PROXY-TRANSFER` | The same claim with one formulation-level measured pair |
+| KILL-WEDGE-14 / INV-WEDGE-05 | Proxy-only claim refuses; mixed output still citing a gate is blocked | The same claim citing only the independently eligible formulation-level measured pair |
 
 ## Files
@@ -38,8 +41,9 @@
 ## Tests
 ### Unit
-- The planted claim refuses with the code and a KILL-WEDGE-14 event; the honest claim passes; a chain mixing a proxy
-  gate and a measured pair passes.
+- The proxy-only claim refuses with the code and a KILL-WEDGE-14 event, including a later unlabelled proxy. A mixed
+  output with a gate citation and a valid measured pair is blocked. The measured-pair-only output passes.
 ### Property and metamorphic
-- Adding proxy gates to a chain never turns a refusal into a pass; adding one measured pair always does.
+- Adding a gate citation cannot make a refused formulation output pass. Moving gate metadata to audit-only
+  provenance leaves an otherwise eligible measured-pair-only citation unchanged.
 ### End-to-end and logging
 - Each test emits one JSON line (`bead` `BD-068.06`, `stage` `proxy-transfer`, `crate` `fchem-claim`, `refusal`,
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
-- [ ] fchem-claim refuses FCHEM-CLM-PROXY-TRANSFER for a J-A or J-B formulation-level claim whose evidence chain cites only proxy gates (homopolymer Tg, pure PCM, synthetic oracles) and fires KILL-WEDGE-14 (INV-WEDGE-05; §39.10); the same claim with one formulation-level measured pair passes; no journey output cites a gate result as evidence for a formulation claim; the refusal is a claim-integrity defect that withdraws the row, and from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts; the refusal is in scope here (default for the parent's [U]); unit tests pass through rch
+- [ ] fchem-claim refuses FCHEM-CLM-PROXY-TRANSFER on every journey for a formulation-level claim whose evidence chain cites only proxy gates (homopolymer Tg, pure PCM, synthetic oracles and later or unlabelled proxies) and fires KILL-WEDGE-14 (INV-WEDGE-05; §39.10); the same claim with one independently eligible formulation-level measured pair as its only evidence citation passes; every attempted journey output citing a gate result as formulation evidence is blocked, including a mixed output also citing a valid measured pair; gate results are retained only as gate/provenance metadata; the refusal is a claim-integrity defect that withdraws the row, and from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts; the refusal is in scope here (default for the parent's [U]); unit tests pass through rch
 - [ ] Unit-test output with the planted and honest claims
 - [ ] Close reason specific to this child (CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p2: e2e section lists the full §56.0 field set
+beads D1 fixes: cod_f2 finding 14
```


### 17. Medium · cc_e2 Q#9 (L519) · Fixture evidence treats the run identifier as a receipt digest

Separated the fixture integration receipt from the run and log identities. The downstream J0-network owner BD-129.08 already writes its own fresh canonical JourneyReceipt on every merge. BD-136 retains the live rerun.

#### BD-117.13 (`fc-bd-117-r78.13`)

```diff
--- description (old)
+++ description (new)
@@ -31,4 +31,9 @@
 5. `fchem-claim` and `fchem-arena` count in a journey receipt's `crates_exercised` only through consumed
    public-operation outputs, never a link or a span alone (§56.0 rule 3; G-SUB-06; §37.3; ADR-118).
+6. Write a canonical fixture-only integration receipt binding the candidate revision, journey spec hash, fixture
+   inputs, and the validity/utility event digests. Hash the receipt bytes and record that digest separately from the
+   `run` identifier and JSON-lines log digest. Check the receipt hash against its bytes; a run id substituted for
+   that hash fails. BD-129.08 writes and cites the composing journey's own fresh `JourneyReceipt`; this fixture
+   cannot stand in for it or for BD-136's live provider rerun.
 
 ## Files
@@ -60,6 +65,6 @@
 
 ## Evidence required to close
-- The e2e JSON-lines log digest and the run's receipt digest [U: see the parent's "journey receipt hash"; default the
-  `run` digest of this e2e, since the composing journey bead is not an ancestor].
+- The actual fixture integration receipt's path and BLAKE3, `run` identifier and JSON-lines log digest, each
+  recorded separately. The composing journey's receipt is downstream and is not a prerequisite to the fixture.
 - A close reason specific to this child (CGR-08).
 
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
 - [ ] The e2e reads data/journeys/j-b-01-network/, runs a fixture Rank-slot provider through sealing, evaluation and the comparison, and writes validity and utility as separate complete §56.0 JSON-lines events with no colour written and NULL-R Absent; schema check passes; through rch under RULE 1.1
-- [ ] Log digest and run receipt digest recorded
+- [ ] Record fixture integration receipt path and its byte digest separately from the run identifier and JSON-lines log digest; a run identifier in the receipt-digest field fails; BD-129.08 supplies its own fresh JourneyReceipt and the BD-136 live rerun stays required
 - [ ] Close reason specific to this child (CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -0,0 +1 @@
+beads D1 fixes: cod_f2 finding 17
```

#### BD-117.15 (`fc-bd-117-r78.15`)

```diff
--- description (old)
+++ description (new)
@@ -35,6 +35,6 @@
    sums over n ≤ 100 and cost little. Every run goes through rch under RULE 1.1." Run `xtask loc` at the closing
    revision.
-7. Write the close reason: the test names, the G-RUNG-06 record, the e2e log digest and its receipt hash, the BD-136
-   hand-off.
+7. Write the close reason: the test names, the G-RUNG-06 record, the e2e JSON-lines log digest and actual
+   fixture integration receipt hash (BD-117.13), and the BD-136 hand-off. Keep the run identifier separate.
 
 ## Files
@@ -71,5 +71,6 @@
   entries ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)), each with value, artefact, commit
   and date.
-- The named unit and property tests; the e2e JSON-lines log digest and its journey receipt hash (§56.7 rule 4).
+- The named unit and property tests; the e2e JSON-lines log digest and actual fixture integration receipt hash
+  (§56.7 rule 4). The live journey cites its own fresh `JourneyReceipt` and remains subject to §56.0 rule 3.
 - A close reason specific to BD-117 (§56.0 rule 1; CGR-08, PD-59), with no gate cited before its record exists.
 
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
-- [ ] At one closing revision every sibling's tests, the arm suites, the property suite and the e2e pass through rch under RULE 1.1; every Done-when clause matched to evidence; every planted arm fails and honest control passes (CGR-06), deferred arms listed with owner and date; BD-136 hand-off recorded; xtask loc within budget for both crates; G-RUNG-06 record under docs/delivery/ and its ledger entry cited once BD-084 closes; close reason names tests, records and receipt hash
+- [ ] At one closing revision every sibling's tests, the arm suites, the property suite and the e2e pass through rch under RULE 1.1; every Done-when clause matched to evidence; every planted arm fails and honest control passes (CGR-06), deferred arms listed with owner and date; BD-136 hand-off recorded; xtask loc within budget for both crates; G-RUNG-06 record under docs/delivery/ and its ledger entry cited once BD-084 closes; close reason names tests, records, e2e log digest and the actual fixture integration receipt hash, separate from the run identifier
 - [ ] Clause-by-clause summary written
 - [ ] BD-117's close reason is specific to it (CGR-08, PD-59)
```

```diff
--- notes (old)
+++ notes (new)
@@ -3,2 +3,3 @@
 R4 cod_p1: Align the executable close-out and acceptance criterion with the integrated §50.0 rule.
 R5 agy_p2: fixed garbled D1P-025 Failure-modes sentence ('keeps the\ncloses on...') and reflowed >118-col lines in BD-117.15.
+beads D1 fixes: cod_f2 finding 17
```


### 20. High · cc_e2 Q#46 (L617) · Temporary capability record omits the plan's mandatory bindings

Gated every interim capability on the full §29.4 binding before effects, with the original owner-only constraints and BD-608 hand-off.

#### BD-108.04 (`fc-bd-108-lhk.4`)

```diff
--- description (old)
+++ description (new)
@@ -14,8 +14,12 @@
 
 ## Design and steps
-1. Each verb's registry entry names its required capability; the session holds a capability set.
-2. Missing capability: refuse `FCHEM-GYM-CAPABILITY` with `need` and `have`.
-3. Admin verbs are owner-CLI only; a run session never holds `qual:admin` [U: until BD-608, the session capability is
-   a static session record; default fail-closed].
+1. Each verb names its required capability. Interim session records are deny-all unless trusted CLI authority
+   supplies a §29.4 grant binding a known principal, the exact action and artifact or campaign, the allowed scope,
+   the canonical query digest and finite expiry. Check every binding and the active expiry before effects; an
+   unverified, expired, mismatched or absent record satisfies no capability. Client-supplied self-authorization
+   is never proof. BD-608 replaces the interim record under the same contract.
+2. Missing a valid capability refuses `FCHEM-GYM-CAPABILITY` with `need` and `have` (§29.5).
+3. Admin verbs remain owner-CLI only; run sessions can neither hold nor mint owner capabilities such as
+   `qual:admin`, `ingest:admin` and `machine:override`.
 
 ## Files
@@ -25,7 +29,9 @@
 ### Unit
 - A run-session call to `campaign.open` refuses `FCHEM-GYM-CAPABILITY` with `need: qual:admin`.
-- A read verb with a read capability succeeds.
+- A read verb with a fully bound, unexpired read grant succeeds; the same grant on a second query digest,
+  different scope, artifact/campaign, principal or action refuses before effects. Plant an unknown principal,
+  an expired and a missing record and a run session presenting an owner grant.
 ### Property and metamorphic
-- For random sessions and verbs, a verb succeeds only if its required capability is in the session's set. Seeds
+- For random sessions and verbs, a verb succeeds only with a valid exact binding for its required capability and an active expiry. Seeds
   logged.
 ### End-to-end and logging
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,2 +1,2 @@
-- [ ] A verb without its capability refuses FCHEM-GYM-CAPABILITY with need and have; admin verbs owner-CLI only; property passes; tests pass through rch
+- [ ] A verb without its capability refuses FCHEM-GYM-CAPABILITY with need and have; admin verbs owner-CLI only and run sessions cannot hold or mint owner grants; verify known principal, action, artifact or campaign, scope, query digest and expiry before effects; fail closed on a cross-query replay, expired or missing record or unknown principal; property passes; tests pass through rch
 - [ ] JSON-lines per check; close reason specific to this child (CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p3: e2e field set
+beads D1 fixes: cod_f2 finding 20
```


### 22. Medium · cc_e2 Q#60 (L654) · One absolute tolerance rejects the plan's correctly rounded fixture

Used the precision published for each fixture figure and kept categorical and decision-bound checks exact.

#### BD-610.08 (`fc-bd-610-wug.8`)

```diff
--- description (old)
+++ description (new)
@@ -20,6 +20,8 @@
    `CriterionNotMet`, `Inconclusive`, `Stop`.
 2. Twin: observed −0.10 (interval [−0.449, 0.249], wholly below 0.3). Expected: `EvidenceOfNoMaterialBenefit`.
-3. Recompute in the test, in exact or f64 arithmetic with stated tolerance [U: default 10⁻⁴ on each printed figure]:
-   SE, z, both intervals, the power, and the rule's firing probability, 0.0010 at a true 0.5 and 0.0250 at 0.3.
+3. Recompute in exact or f64 arithmetic: SE, z, both intervals, the power, and the rule's firing probabilities
+   0.0010 at true 0.5 and 0.0250 at 0.3. Compare each recomputed value rounded to its own displayed precision in
+   §54.0 rule 7 (z to two decimals, interval endpoints to three, SE/power/probabilities to four). Compute the
+   interval relation from the unrounded endpoints and check all three status fields exactly.
 4. Register both in the G-VV-101 meta-test, none `#[ignore]`d.
 
@@ -29,5 +31,6 @@
 ## Tests
 ### Unit
-- The recomputed figures match the plan's within tolerance.
+- The recomputed figures match the plan at their displayed precision. A record with the same numeric values but
+  with a false `EvidenceOfNoMaterialBenefit` conclusion for the 0.20 case fails the exact status check.
 - The fixture record is `CriterionNotMet`, `Inconclusive`, `Stop`; the twin's conclusion is
   `EvidenceOfNoMaterialBenefit`.
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
-- [ ] The rule-7 fixture (63 per arm, observed 0.20) records CriterionNotMet, Inconclusive, Stop and its observed −0.10 twin records EvidenceOfNoMaterialBenefit, with every figure (SE, z, intervals, power 0.8013, firing probabilities 0.0010 and 0.0250) recomputed and matching; both registered, none #[ignore]d; through rch under RULE 1.1
+- [ ] The rule-7 fixture (63 per arm, observed 0.20) records CriterionNotMet, Inconclusive, Stop and its observed −0.10 twin records EvidenceOfNoMaterialBenefit, with every figure (SE, z, intervals, power 0.8013, firing probabilities 0.0010 and 0.0250) recomputed and matching at its displayed precision; unrounded interval relation and the three status fields checked exactly; wrong categorical disposition fails even with all numeric values correct; both registered, none #[ignore]d; through rch under RULE 1.1
 - [ ] JSON-lines per fixture with digest
 - [ ] Close reason specific to this child (CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p3: e2e field set
+beads D1 fixes: cod_f2 finding 22
```


### 24. High · cc_e2 Q#69 (L681) · Worker-free classification ignores worker-derived links without an immediate call

The trace's fallback now uses worker provenance transitively, including a load-bearing cached result.

#### BD-300.03 (`fc-bd-300-1dys.3`)

```diff
--- description (old)
+++ description (new)
@@ -39,7 +39,8 @@
    - Under KILL-WK-03, each worker-evaluated link returns `Refused(FCHEM-WK-NOT-ADMITTED)` and is listed deferred.
    - Under no-runner, each worker-evaluated link is `Unavailable` and deferred.
-3. Which links are worker-evaluated [U]: the plan does not list them. Default: a link is worker-evaluated if and only
-   if its producing stage calls the worker (for example, BD-132's DMA stage). The list is stated in BD-300.12's
-   record.
+3. Classify links from their canonical receipt/dependency evidence. A direct worker call (for example, BD-132's
+   DMA stage) or any transitively load-bearing worker-produced value, cached or live, makes the link worker-
+   dependent for the fallback. Unresolved dependency provenance cannot prove a link worker-free. State the list
+   and the producing receipt/input digests in BD-300.12's record.
 4. OPEN-SUB-100 / OPEN-SUB-170: the no-runner form governs where BD-183's record says no host qualifies.
 
@@ -56,4 +57,7 @@
     passports pass, and no deferred link reads `PASS`.
 ### Property and metamorphic
+- **Worker provenance:** a link that has no direct worker call but consumes a cached worker-derived stage output
+  is refused/deferred in the fallback, as is a worker-backed upstream result. An independent worker-free link still
+  passes its own arms. Strip the provenance and verify that the input cannot qualify as worker-free.
 - **Interval:** narrowing the declared conversion interval never widens the network bracket.
 ### End-to-end and logging
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
-- [ ] Links (1)–(3) stage through their public APIs with boundaries 1→2 and 2→3 recorded; the branch selector applies the KILL-WK-03 (Refused FCHEM-WK-NOT-ADMITTED, deferred) and no-runner (Unavailable, deferred) forms, worker-free arms passing and no deferred link PASS; link, branch-form and interval checks pass through rch under RULE 1.1
+- [ ] Links (1)–(3) stage through their public APIs with boundaries 1→2 and 2→3 recorded; the branch selector applies the KILL-WK-03 (Refused FCHEM-WK-NOT-ADMITTED, deferred) and no-runner (Unavailable, deferred) forms, worker-free arms passing and no deferred link PASS; check direct worker calls and transitively load-bearing cached or upstream worker provenance, failing closed on unresolved provenance; link, branch-form and interval checks pass through rch under RULE 1.1
 - [ ] Conversion is a declared interval (OPEN-RUNG-10); network outputs are a Rank-only bracket (OPEN-RUNG-03)
 - [ ] Stage log lines with journey trace-0 and the §56.0 fields; close reason specific to BD-300.03 (§56.0 rule 1; CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p3: failing-run line; e2e failing-run line
+beads D1 fixes: cod_f2 finding 24
```

#### BD-300.12 (`fc-bd-300-1dys.12`)

```diff
--- description (old)
+++ description (new)
@@ -16,6 +16,7 @@
 ## Design and steps
 1. Cite the BD-016, BD-082 or BD-183 record that selected the branch.
-2. List each worker-evaluated link (BD-300.03's list) with its status (`Refused(FCHEM-WK-NOT-ADMITTED)` deferred, or
-   `Unavailable` deferred), owner, date and acquisition.
+2. List each worker-dependent link (BD-300.03's list) with its status (`Refused(FCHEM-WK-NOT-ADMITTED)` deferred, or
+   `Unavailable` deferred), owner, date and acquisition, and the load-bearing dependency and producing receipt
+   digests, including when the link consumes cached or upstream worker output.
 3. State that the worker-free boundary records, `PD-146`, `TransformRole`s, the contract-invalidation check and the
    passports passed end to end.
@@ -29,5 +30,6 @@
 None, because this is a record. Its check follows.
 ### Property and metamorphic
-- **Never PASS:** no deferred link reads `PASS`.
+- **Never PASS:** no deferred link reads `PASS`. Reject a branch record that omits a load-bearing cached worker
+  dependency from the deferred list; an independent worker-free control stays in its own set.
 ### End-to-end and logging
 - One JSON-lines object per deferred link, with the §56.0 fields: `ts`, `run`, `bead` = `"BD-300.12"`, `journey` =
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
-- [ ] The branch record cites BD-016, BD-082 or BD-183 and lists each deferred worker-evaluated link with status, owner, date and acquisition, worker-free arms passing; on the ordinary graph it records no form applies; never-PASS check passes
-- [ ] No deferred link reads PASS (§56.0 rule 4)
+- [ ] The branch record cites BD-016, BD-082 or BD-183 and lists each deferred worker-dependent link with status, owner, date, acquisition and the producing receipt/dependency digests (direct, upstream or cached), worker-free arms passing; on the ordinary graph it records no form applies; never-PASS check passes
+- [ ] No deferred link reads PASS (§56.0 rule 4); omitting a load-bearing cached worker dependency fails; independent worker-free link passes
 - [ ] Log lines with the §56.0 fields; close reason specific to BD-300.12 names the branch (§56.0 rule 1; CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p3: failing-run line; e2e failing-run line
+beads D1 fixes: cod_f2 finding 24
```


### 30. High · cc_e2 Q#95 (L765) · A request's density range can redefine the J-A portfolio kill

Kept individual query-domain checks separate from the candidate-bound J-A portfolio envelope used by KILL-RUNG-06.

#### BD-145.04 (`fc-bd-145-zjco.4`)

```diff
--- description (old)
+++ description (new)
@@ -17,10 +17,13 @@
 
 ## Design and steps
-1. Compare each candidate cellular card's `ρ_max` against the declared J-A foam density range. If no card covers the
-   product range, foam modulus from scaling refuses (`FCHEM-RUNG-CELLULAR-OUT-OF-DOMAIN` / measured foam data only).
-2. **Range source [U].** The plan names no record holding the J-A product density range. Default: the range is an
-   input declared with the query or the journey fixture; a missing range refuses rather than passes.
-3. When a family's cards all have `ρ_max` below product density, write the `KILL-RUNG-06` refusal record (committed in
-   BD-145.13).
+1. Check each query's strain and density against the proposed provider's declared domain. A query with no
+   declared range or with `ρ* > ρ_max` refuses; a valid query can demonstrate local coverage only.
+2. For the M2 portfolio decision, freeze the applicable J-A family product envelope in the authoritative journey
+   or product requirement before evaluating provider coverage. The decision binds the envelope, family and
+   candidate digests; caller-supplied or fixture ranges cannot substitute for it. A missing or mismatched
+   envelope refuses gate qualification. A synthetic labelled envelope is usable only in the gate fixture.
+3. Compare each candidate cellular card's `ρ_max` with the frozen product range. When no card covers it, write
+   the `KILL-RUNG-06` refusal record with the envelope digest (committed in BD-145.13); foam modulus from scaling
+   refuses `FCHEM-RUNG-CELLULAR-OUT-OF-DOMAIN` and J-A uses measured foam data only.
 
 ## Files
@@ -33,7 +36,10 @@
   refusal record.
 - **Covered range:** a family with one card covering the range passes.
-- **Missing range:** a query with no declared range refuses.
+- **Missing range:** a query with no declared range refuses; a missing or mismatched authoritative envelope does
+  not qualify the portfolio check.
+- **Scope separation:** a narrow query passes within a card's domain but cannot prevent the portfolio kill when
+  the frozen J-A product envelope is uncovered. Test the converse covered-envelope control with its digest.
 ### Property and metamorphic
-- **Monotone in range:** narrowing the product range never turns a pass into the kill.
+- Narrowing the query range cannot change the portfolio decision or the recorded product-envelope digest.
 ### End-to-end and logging
 - One JSON line per check: `bead` = `"BD-145.04"`, `"journey": null`, `stage` = `"kill-rung-06"`, `crate` =
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
-- [ ] The KILL-RUNG-06 domain check compares each card's ρ_max with the declared J-A foam density range: ρ* > ρ_max refuses FCHEM-RUNG-CELLULAR-OUT-OF-DOMAIN / FCHEM-RUNG-ENDPOINT, an all-below family writes the KILL-RUNG-06 refusal record, a covered family passes; through rch under RULE 1.1
-- [ ] A query without a declared range refuses, never passes
+- [ ] The KILL-RUNG-06 domain check compares each card's ρ_max with the independently frozen, digest-bound J-A product envelope; an individual query with ρ* > ρ_max refuses FCHEM-RUNG-CELLULAR-OUT-OF-DOMAIN / FCHEM-RUNG-ENDPOINT; an all-below family writes the KILL-RUNG-06 refusal with the envelope digest, a covered family passes, and a locally passing narrow query cannot alter the kill; through rch under RULE 1.1
+- [ ] A query without a declared range refuses, never passes; missing or mismatched authoritative envelope fails portfolio qualification; labelled synthetic envelope stays fixture-only
 - [ ] Log lines (journey null, bead BD-145.04); close reason specific to BD-145.04 (§56.0 rule 1; CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p3: failing-run line; e2e field set, failing-run line
+beads D1 fixes: cod_f2 finding 30
```

Follow-up within finding 30 kept the original product-range monotonicity control as a separate sealed fixture.

```diff
--- description (old)
+++ description (new)
@@ -1 +1,3 @@
 - Narrowing the query range cannot change the portfolio decision or the recorded product-envelope digest.
+- At fixed cards, a separately sealed synthetic product envelope contained in a passing envelope also passes
+  the coverage comparison. This monotonicity control does not treat a narrower request as a new envelope.
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1 +1 @@
-- [ ] A query without a declared range refuses, never passes; missing or mismatched authoritative envelope fails portfolio qualification; labelled synthetic envelope stays fixture-only
+- [ ] A query without a declared range refuses, never passes; missing or mismatched authoritative envelope fails portfolio qualification; labelled synthetic envelope stays fixture-only; a nested separately sealed synthetic envelope retains the coverage pass at fixed cards
```

#### BD-145.13 (`fc-bd-145-zjco.13`)

```diff
--- description (old)
+++ description (new)
@@ -27,4 +27,7 @@
 ## Files
 - The six `fchem-ledger` records.
+
+The KILL-RUNG-06 record carries BD-145.04's frozen J-A product-envelope digest, checked against the
+candidate-bound input before the ledger commit.
 
 ## Tests
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
-- [ ] Records for G-RUNG-04, CG3-08, CG0-08, CG0-10, CG0-80 (arms (i) and (ii)) and the KILL-RUNG-06 domain check are committed to fchem-ledger through BD-084's ReceiptStore in BD-063's gate_evidence form, both directions live and candidate-bound (CGR-06; §49.3 rule 2)
+- [ ] Records for G-RUNG-04, CG3-08, CG0-08, CG0-10, CG0-80 (arms (i) and (ii)) and the KILL-RUNG-06 domain check (including the frozen J-A product-envelope digest) are committed to fchem-ledger through BD-084's ReceiptStore in BD-063's gate_evidence form, both directions live and candidate-bound (CGR-06; §49.3 rule 2)
 - [ ] G-RUNG-04's CG3-05 entry is BD-165's; BD-178 activates the gates; nothing here waits on either
 - [ ] Log lines (journey null, bead BD-145.13); close reason specific to BD-145.13 (§56.0 rule 1; CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p3: failing-run line; e2e field set, failing-run line
+beads D1 fixes: cod_f2 finding 30
```

### Refusal catalogue changes for findings 19, 29, 31 and 32

The existing catalogue had no code covering these four predicates exactly. The D1 allocation uses refusal numbers 950–953 and does not mint additional aliases. The pre-edit grep exited 1 with no matches for any new code, D1 refusal number, bracketed number or FCHEM-REF alias. Other bare 950–953 matches were source coordinates, an elapsed-time value or ordinary numeric data.

```sh
rg -n '\b(FCHEM-(GYM-SENSITIVITY-NOT-STATISTICAL|IO-FORMAT-SUBSET-UNSUPPORTED|DATA-LAB-PROVENANCE-INCOMPLETE|CLM-ANOMALY-OPEN|REF-95[0-3])|refusal no\. 95[0-3])\b|\[95[0-3]\]' COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
```

```diff
-register 164: 244 canonical codes, with 6 named aliases and 32 numeric ones.
+register 168: 248 canonical codes, with 6 named aliases and 32 numeric ones.
```

```diff
-| CLM use | `fchem-claim`; `fchem-vv` with `fchem-claim` (-ERROR-TARGET-MISMATCH, -MONITOR-UNREGISTERED); `fchem-arena` with `fchem-claim` (-AMBIGUITY-UNDECLARED; beads R1) | §6.7, §6.9, §7.6, §10.3, §10.5, §11.3 | FCHEM-CLM-PERMISSION-EXCEEDED (a use outside the scope of every held grant of its kind, §6.4; R3X review, EP-02) · -COMPILATION-CAP · -FLIP-UNCALIBRATED · -NO-MONOTONE-MAP · -RUN-DERIVED-ANCHOR · -MISSING-ANCHOR · -UNSTATED-UNCERTAINTY · -OUT-OF-REGIME · -NO-USEFUL-BOUND · -NO-IMPLICATION (one grant kind requested on the strength of another without an IR rule, §6.4; EP-02) · -ENDPOINT-SCOPE (an endpoint receipt reused outside its pipeline, endpoint, population or selection, §6.7; EP-03, S22) · -SOURCE-DOUBLE-COUNT (a source counted twice in a budget, §6.7; EP-04) · -PERCEPTION-UNQUALIFIED (a perception statement without a G-CLM-40 qualification for its sensory model, population and protocol; §28A, INV-CLM-40; R3X review, A06) · -ERROR-TARGET-MISMATCH (a result controlled under one error target, such as e-BH's FDR, offered for an endpoint that requires another, such as FWER; §10.5, INV-CLM-80; R3X review, EP-05) · -MONITOR-UNREGISTERED (a monitor without a registered forecast population, family, event, `ObservationFiltration`, clock, α share and restart spending, or one using resolution order without a filtration-valid guarantee or recycling α at a fresh start; §10.3, INV-CLM-81; EP-06; R6X review, ED-03) · -AMBIGUITY-UNDECLARED (a robustness label emitted without its declared `AmbiguitySet`; §11.3, G-CLM-74; beads R1) · -UNIT-SENSITIVITY (`fchem-claim::budget`: unit or sensitivity mis-scaling in a joint uncertainty budget, §6.7, §6.9, G-CLM-73; beads R1) |
+| CLM use | `fchem-claim`; `fchem-vv` with `fchem-claim` (-ERROR-TARGET-MISMATCH, -MONITOR-UNREGISTERED, -ANOMALY-OPEN); `fchem-arena` with `fchem-claim` (-AMBIGUITY-UNDECLARED; beads R1) | §6.7, §6.9, §7.6, §10.3, §10.5, §11.3, §11.4 | FCHEM-CLM-PERMISSION-EXCEEDED (a use outside the scope of every held grant of its kind, §6.4; R3X review, EP-02) · -COMPILATION-CAP · -FLIP-UNCALIBRATED · -NO-MONOTONE-MAP · -RUN-DERIVED-ANCHOR · -MISSING-ANCHOR · -UNSTATED-UNCERTAINTY · -OUT-OF-REGIME · -NO-USEFUL-BOUND · -NO-IMPLICATION (one grant kind requested on the strength of another without an IR rule, §6.4; EP-02) · -ENDPOINT-SCOPE (an endpoint receipt reused outside its pipeline, endpoint, population or selection, §6.7; EP-03, S22) · -SOURCE-DOUBLE-COUNT (a source counted twice in a budget, §6.7; EP-04) · -PERCEPTION-UNQUALIFIED (a perception statement without a G-CLM-40 qualification for its sensory model, population and protocol; §28A, INV-CLM-40; R3X review, A06) · -ERROR-TARGET-MISMATCH (a result controlled under one error target, such as e-BH's FDR, offered for an endpoint that requires another, such as FWER; §10.5, INV-CLM-80; R3X review, EP-05) · -MONITOR-UNREGISTERED (a monitor without a registered forecast population, family, event, `ObservationFiltration`, clock, α share and restart spending, or one using resolution order without a filtration-valid guarantee or recycling α at a fresh start; §10.3, INV-CLM-81; EP-06; R6X review, ED-03) · -AMBIGUITY-UNDECLARED (a robustness label emitted without its declared `AmbiguitySet`; §11.3, G-CLM-74; beads R1) · -UNIT-SENSITIVITY (`fchem-claim::budget`: unit or sensitivity mis-scaling in a joint uncertainty budget, §6.7, §6.9, G-CLM-73; beads R1) · -ANOMALY-OPEN (promotion blocked by an open AN in the claim's family; name the family and AN and require its human resolution; INV-CLM-16, §11.4; beads D1, refusal no. 953) |
```

```diff
-| GYM | `fchem-gym`, `fchem-arena`, `fchem-ir` (-EXPLICIT-MISSING, -OPCODE-UNKNOWN); `fchem-vv` with `fchem-gym` (-COUPLING-UNDECLARED, -SALVAGE-UNREGISTERED, -EXTENSION-GAP, -REPLAY-INCOMPLETE, -SCORING-TARGET; beads R2); `fchem-claim` with `fchem-gym` (-TACK-BY-FRICTION) (beads R1) | §12.5, §15.4, §20A.1, §20A.6, §23.5, §25.7, §27.4, §28A, §29.3, §29.7, §31.4, §37.6, §38.5, §39.2, §42.8, §45.6, §54.15 | FCHEM-GYM-HYPOTHETICAL-AS-ROUTE (a hypothetical achieved state presented as a manufacturable-recipe prediction; INV-RUNG-40; R3X review, S01) · -WITNESS-SCOPE (a feasibility witness quoted outside its premises; INV-GYM-41; A02) · -COST-AS-ACCEPTANCE (an economic input relaxing or trading a requirement; INV-GYM-40; A08) · -SOURCING-UNRESOLVED (a `lab.sheet` with no `SourcingRecord` for an ingredient, a precursor chain that does not end in `Catalogue` records, or a synthesis-route sheet without OPEN-OWN-42's authorization; §31.4, G-ID-40; A04) · -COUPLING-UNDECLARED (a paired or common-random-number contrast without a declared `CouplingId`, §45.6; AR11) · -SALVAGE-UNREGISTERED (an incomplete study's partial results used without a registered salvage rule, §42.8; AR07) · -EXTENSION-GAP (a capability no admitted extension supplies, naming its contract, §37.6; AR20) · -REPLAY-INCOMPLETE (a replay capsule missing a declared dependency, naming it, §29.7; AR24) · -TASK-UNSATISFIABLE (a task certified infeasible under stated premises, `InfeasibilityCertified`, never a merely unwitnessed one; §23.5, §38.5, G-GYM-50; S07; R6X review, R03) · -EVALUATOR-UNQUALIFIED (a task whose requirement and counters no synthetic or known control card qualifies; §38.5, G-GYM-50; R6X review, R03) · -FEASIBILITY-UNWITNESSED (a `policy-benchmark` task without a feasibility witness; §38.5, G-GYM-50; R6X review, R03) · -TACK-BY-FRICTION (friction offered as, or converted into, normal adhesion or tack; §39.2; S15) · -NO-ALLOCATION-PLAN (a sealed comparison without an `AllocationPlan` sealed with its analysis model; §25.7, INV-GYM-80; EP-07) · -PSEUDOREPLICATION (a tested contrast whose error stratum sits below the randomization stratum supporting its factor terms, such as coupons counted for a chamber-level factor; §25.7; EP-07; R6X review, ED-05) · -DEVIATION-STRATEGY (post-hoc exclusion or reassignment of deviated runs, fitting an unmeasured swap to match predictions without a registered `DeviationStrategy` and independently measured achieved state, or scoring a contrast under a strategy its `ContrastAnalysis` did not seal; §25.7, §35.1, INV-GYM-80; R6X review, ED-06; R7 review) · -UNOBSERVABLE (an assay or marker offered as identifying a state or mechanism its forward operator cannot separate, such as a surface assay for a bulk state; §27.4, G-GYM-82; EP-22) · -EXPLICIT-MISSING (`fchem-ir`: an op missing one of the mandatory Five Explicits — `units`, `seeds`, `budgets`, `versions` or `capabilities`, naming the missing Explicit; `FCHEM-GYM-CAPABILITY` stays §29.5's session-capability refusal, §29.3; beads R1, Phase C) · -DESIGN-INELIGIBLE (a pre-analysis or admission design refused before running because it is underpowered for its registered contract or its outcomes cannot arrive before the registered cut; resolves to §12.5 `Pending` / `UnmeasuredKilled`, §12.5, §15.4; beads R1) · -PANEL-INCOMPLETE (a retrospective assay-count comparison over a logged history missing any assay a compared policy can request, listing missing `(candidate_id, assay_id)` pairs; §54.15, G-GYM-40; beads R1) · -BASELINE-INPUT-LEAK (a restricted or formulation-only baseline given a forbidden input such as a process route; §20A.6, G-RUNG-40, PD-221; beads R1). Every other GYM code is in the table above |
+| GYM | `fchem-gym`, `fchem-arena`, `fchem-ir` (-EXPLICIT-MISSING, -OPCODE-UNKNOWN); `fchem-vv` with `fchem-gym` (-COUPLING-UNDECLARED, -SALVAGE-UNREGISTERED, -EXTENSION-GAP, -REPLAY-INCOMPLETE, -SCORING-TARGET; beads R2); `fchem-claim` with `fchem-gym` (-TACK-BY-FRICTION) (beads R1) | §12.5, §15.4, §20A.1, §20A.6, §23.5, §25.7, §27.2, §27.4, §28A, §29.3, §29.7, §31.4, §37.6, §38.5, §39.2, §42.8, §45.6, §54.15 | FCHEM-GYM-HYPOTHETICAL-AS-ROUTE (a hypothetical achieved state presented as a manufacturable-recipe prediction; INV-RUNG-40; R3X review, S01) · -WITNESS-SCOPE (a feasibility witness quoted outside its premises; INV-GYM-41; A02) · -COST-AS-ACCEPTANCE (an economic input relaxing or trading a requirement; INV-GYM-40; A08) · -SOURCING-UNRESOLVED (a `lab.sheet` with no `SourcingRecord` for an ingredient, a precursor chain that does not end in `Catalogue` records, or a synthesis-route sheet without OPEN-OWN-42's authorization; §31.4, G-ID-40; A04) · -COUPLING-UNDECLARED (a paired or common-random-number contrast without a declared `CouplingId`, §45.6; AR11) · -SALVAGE-UNREGISTERED (an incomplete study's partial results used without a registered salvage rule, §42.8; AR07) · -EXTENSION-GAP (a capability no admitted extension supplies, naming its contract, §37.6; AR20) · -REPLAY-INCOMPLETE (a replay capsule missing a declared dependency, naming it, §29.7; AR24) · -TASK-UNSATISFIABLE (a task certified infeasible under stated premises, `InfeasibilityCertified`, never a merely unwitnessed one; §23.5, §38.5, G-GYM-50; S07; R6X review, R03) · -EVALUATOR-UNQUALIFIED (a task whose requirement and counters no synthetic or known control card qualifies; §38.5, G-GYM-50; R6X review, R03) · -FEASIBILITY-UNWITNESSED (a `policy-benchmark` task without a feasibility witness; §38.5, G-GYM-50; R6X review, R03) · -TACK-BY-FRICTION (friction offered as, or converted into, normal adhesion or tack; §39.2; S15) · -NO-ALLOCATION-PLAN (a sealed comparison without an `AllocationPlan` sealed with its analysis model; §25.7, INV-GYM-80; EP-07) · -PSEUDOREPLICATION (a tested contrast whose error stratum sits below the randomization stratum supporting its factor terms, such as coupons counted for a chamber-level factor; §25.7; EP-07; R6X review, ED-05) · -DEVIATION-STRATEGY (post-hoc exclusion or reassignment of deviated runs, fitting an unmeasured swap to match predictions without a registered `DeviationStrategy` and independently measured achieved state, or scoring a contrast under a strategy its `ContrastAnalysis` did not seal; §25.7, §35.1, INV-GYM-80; R6X review, ED-06; R7 review) · -UNOBSERVABLE (an assay or marker offered as identifying a state or mechanism its forward operator cannot separate, such as a surface assay for a bulk state; §27.4, G-GYM-82; EP-22) · -EXPLICIT-MISSING (`fchem-ir`: an op missing one of the mandatory Five Explicits — `units`, `seeds`, `budgets`, `versions` or `capabilities`, naming the missing Explicit; `FCHEM-GYM-CAPABILITY` stays §29.5's session-capability refusal, §29.3; beads R1, Phase C) · -DESIGN-INELIGIBLE (a pre-analysis or admission design refused before running because it is underpowered for its registered contract or its outcomes cannot arrive before the registered cut; resolves to §12.5 `Pending` / `UnmeasuredKilled`, §12.5, §15.4; beads R1) · -PANEL-INCOMPLETE (a retrospective assay-count comparison over a logged history missing any assay a compared policy can request, listing missing `(candidate_id, assay_id)` pairs; §54.15, G-GYM-40; beads R1) · -BASELINE-INPUT-LEAK (a restricted or formulation-only baseline given a forbidden input such as a process route; §20A.6, G-RUNG-40, PD-221; beads R1) · -SENSITIVITY-NOT-STATISTICAL (statistical promotion of a scoped sensitivity receipt from a deterministic grid or a battery without a justified sampling law; name the receipt kind and obtain evidence under a registered sampling design; §27.2; beads D1, refusal no. 950). Every other GYM code is in the table above |
```

```diff
-| IO | `fchem-molgraph`, `fchem-polymer`, `fchem-io`, `fchem-thermo-bridge`; `fchem-cli` (-VIEW-UNBOUND); `fchem-protocol` (-ANALYTICAL-CONVENTION) | §13, §19, §28A, §35.5, App. I.3 | FCHEM-IO-SMILES-SYNTAX · -SMILES-VALENCE · -SMILES-STEREO-AMBIG · -SMARTS-UNSUPPORTED · -BIGSMILES-DESC · -SDF-V2000-OVERFLOW · -SDF-QUERY-FEATURE · -SDF-SGROUP-UNMAPPED · -CIF-DISORDER · -CIF-MISSING-SYMOPS · -CIF-CELL-INVALID · -XYZ-UNIT-AMBIG · -XYZ-COLUMN-MISMATCH · -XYZ-PBC-MISMATCH · -OPTIMADE-LIC · -OPTIMADE-DISORDER · -CANTERA-UNSUPPORTED (§19) · -VIEW-UNBOUND (a workbench view without a sealed snapshot digest, or one altering a value; owned by `fchem-cli`; §28A, INV-IO-40; R3X review, A07) · -ANALYTICAL-CONVENTION (an analytical-record conversion that needs a missing or mismatched convention; reasons `sign`, `time-base`, `geometry`, `units`, `calibration`; §35.5; R3X review, D09) · -MWD-INVALID (`fchem-polymer`: invalid MWD — Mn ≤ 0, Mw < Mn, Đ < 1 or missing basis, §13.4, CG0-12; beads R1) · -GRAPH-SIZE-CAP (`fchem-molgraph`: molecule exceeding the canonicalization heavy-atom size cap, default 200 heavy atoms, §13.3, §46.4; beads R1) |
+| IO | `fchem-molgraph`, `fchem-polymer`, `fchem-io`, `fchem-thermo-bridge`; `fchem-cli` (-VIEW-UNBOUND); `fchem-protocol` (-ANALYTICAL-CONVENTION) | §13, §19, §28A, §35.5, §51.1, App. I.3 | FCHEM-IO-SMILES-SYNTAX · -SMILES-VALENCE · -SMILES-STEREO-AMBIG · -SMARTS-UNSUPPORTED · -BIGSMILES-DESC · -SDF-V2000-OVERFLOW · -SDF-QUERY-FEATURE · -SDF-SGROUP-UNMAPPED · -CIF-DISORDER · -CIF-MISSING-SYMOPS · -CIF-CELL-INVALID · -XYZ-UNIT-AMBIG · -XYZ-COLUMN-MISMATCH · -XYZ-PBC-MISMATCH · -OPTIMADE-LIC · -OPTIMADE-DISORDER · -CANTERA-UNSUPPORTED (§19) · -VIEW-UNBOUND (a workbench view without a sealed snapshot digest, or one altering a value; owned by `fchem-cli`; §28A, INV-IO-40; R3X review, A07) · -ANALYTICAL-CONVENTION (an analytical-record conversion that needs a missing or mismatched convention; reasons `sign`, `time-base`, `geometry`, `units`, `calibration`; §35.5; R3X review, D09) · -MWD-INVALID (`fchem-polymer`: invalid MWD — Mn ≤ 0, Mw < Mn, Đ < 1 or missing basis, §13.4, CG0-12; beads R1) · -GRAPH-SIZE-CAP (`fchem-molgraph`: molecule exceeding the canonicalization heavy-atom size cap, default 200 heavy atoms, §13.3, §46.4; beads R1) · -FORMAT-SUBSET-UNSUPPORTED (a non-flagship CIF 2.0 or CTfile V3000 feature outside the supported subset under KILL-PORT-03; name format and feature and request a supported representation or authorized scoped extension; §51.1, App. I.3; beads D1, refusal no. 951) |
```

```diff
-| DATA | `fchem-packs`; `fchem-formulation` (-MARGINAL-COMPOSITION, -COMPOSITION-ENCLOSURE); `fchem-vv` (-SPLIT-CUTS-GROUP, -SPREAD-AS-UNCERTAINTY, -CIRCULAR-TARGET) | §36.6 (G-DATA-13); §31.8, §32.7, §32.11, §33.5, §33.7, §34.7 (R3X review, D01–D04, D11, D13, D14; R6X review, ED-01, ED-07) | FCHEM-DATA-AXES-MISSING · -MARGINAL-COMPOSITION (a marginal-only composition where a joint `RealizedComposition` is required, §31.8) · -COMPOSITION-ENCLOSURE (a vertex/LP bound claimed without an `AffineOverPositiveAffine` certificate, or a non-positive denominator lower bound over the joint domain, §31.8; R6X review, ED-01) · -SPLIT-CUTS-GROUP (a split that separates members of one `DependenceGroupId`, §30.9, §33.5) · -EXTENSION-MISSING (a mandatory semantic extension absent or with a mismatched digest, for every use it supports, §32.11) · -RIGHTS-PURPOSE (a use whose purpose no `RightsRecord` grant covers, §33.7) · -ROLE-DESTINATION (a record whose provenance roles or root bar the destination, §32.7 item 4, §36.8) · -SPREAD-AS-UNCERTAINTY (a between-source spread used where a measurement uncertainty is required, §34.7) · -CIRCULAR-TARGET (a validation target whose assumed derivation relationship (`Tautology`) or consumed target (`TrainTestLeakage`) is shared with the evaluated provider; distinct from permitted shared exogenous inputs with single-counted §6.7 covariance, §34.7; R6X review, ED-07) |
+| DATA | `fchem-packs`; `fchem-cli` (-LAB-PROVENANCE-INCOMPLETE); `fchem-formulation` (-MARGINAL-COMPOSITION, -COMPOSITION-ENCLOSURE); `fchem-vv` (-SPLIT-CUTS-GROUP, -SPREAD-AS-UNCERTAINTY, -CIRCULAR-TARGET) | §36.6 (G-DATA-13); §31.8, §32.7, §32.11, §33.5, §33.7, §34.7, §35.2 (R3X review, D01–D04, D11, D13, D14; R6X review, ED-01, ED-07) | FCHEM-DATA-AXES-MISSING · -MARGINAL-COMPOSITION (a marginal-only composition where a joint `RealizedComposition` is required, §31.8) · -COMPOSITION-ENCLOSURE (a vertex/LP bound claimed without an `AffineOverPositiveAffine` certificate, or a non-positive denominator lower bound over the joint domain, §31.8; R6X review, ED-01) · -SPLIT-CUTS-GROUP (a split that separates members of one `DependenceGroupId`, §30.9, §33.5) · -EXTENSION-MISSING (a mandatory semantic extension absent or with a mismatched digest, for every use it supports, §32.11) · -RIGHTS-PURPOSE (a use whose purpose no `RightsRecord` grant covers, §33.7) · -ROLE-DESTINATION (a record whose provenance roles or root bar the destination, §32.7 item 4, §36.8) · -SPREAD-AS-UNCERTAINTY (a between-source spread used where a measurement uncertainty is required, §34.7) · -CIRCULAR-TARGET (a validation target whose assumed derivation relationship (`Tautology`) or consumed target (`TrainTestLeakage`) is shared with the evaluated provider; distinct from permitted shared exogenous inputs with single-counted §6.7 covariance, §34.7; R6X review, ED-07) · -LAB-PROVENANCE-INCOMPLETE (lab ingest missing a seal-bound SpecimenRef, ProtocolId or calibration reference; name and supply the missing field before ingest; INV-DATA-11, §35.2; beads D1, refusal no. 952) |
```

```diff
-| KILL-PORT-03† | KILL-B7-3 | `fchem-io` exceeds 25% of L1 LOC because of non-flagship CIF 2.0 or CTfile V3000 corner cases | LOC census | Each phase review | Freeze non-flagship extensions behind `FCHEM-IO-*-UNSUPPORTED` refusals |
+| KILL-PORT-03† | KILL-B7-3 | `fchem-io` exceeds 25% of L1 LOC because of non-flagship CIF 2.0 or CTfile V3000 corner cases | LOC census | Each phase review | Freeze non-flagship extensions behind `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED` (beads D1) refusals |
```

```diff
-| FCHEM-DATA-ROLE-DESTINATION | Provenance roles or root bar the requested destination | §29.6 (also §32.7) |
+| FCHEM-DATA-ROLE-DESTINATION | Provenance roles or root bar the requested destination | §29.6 (also §32.7) |
+| FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE | Lab ingest lacks seal-bound SpecimenRef, ProtocolId or calibration reference (D1 refusal no. 952) | §29.6 (also §35.2; BD-151) |
```

```diff
-| FCHEM-GYM-UNQUALIFIED-CITE | Lane violation: qualified citation without its receipt; alias FCHEM-REF-845 | §29.6 |
+| FCHEM-GYM-UNQUALIFIED-CITE | Lane violation: qualified citation without its receipt; alias FCHEM-REF-845 | §29.6 |
+| FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL | Scoped sensitivity receipt offered for statistical promotion (D1 refusal no. 950) | §29.6 (also §27.2; BD-104) |
```

```diff
-| FCHEM-IO-CIF-CELL-INVALID | CIF with an invalid cell | §29.6 (also App. I.3) |
+| FCHEM-IO-CIF-CELL-INVALID | CIF with an invalid cell | §29.6 (also App. I.3) |
+| FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED | Non-flagship CIF 2.0 or CTfile V3000 feature outside the supported subset under KILL-PORT-03 (D1 refusal no. 951) | §29.6 (also §51.1, App. I.3; BD-149) |
```

```diff
-| FCHEM-CLM-AMBIGUITY-UNDECLARED | Robustness label emitted without its declared `AmbiguitySet` | §29.6 (also §11.3, G-CLM-74; BD-460; beads R1, Phase C) |
+| FCHEM-CLM-AMBIGUITY-UNDECLARED | Robustness label emitted without its declared `AmbiguitySet` | §29.6 (also §11.3, G-CLM-74; BD-460; beads R1, Phase C) |
+| FCHEM-CLM-ANOMALY-OPEN | Promotion attempted while the claim family has an open AN (D1 refusal no. 953) | §29.6 (also §11.4; BD-159) |
```


### 19. Medium · cc_e2 Q#35 (L591) · The statistical-promotion refusal leaves its stable typed code unspecified

Registered refusal 950 for statistical promotion of a scoped sensitivity receipt and wired it at the promotion boundary.

#### BD-104.04 (`fc-bd-104-sy7.4`)

```diff
--- description (old)
+++ description (new)
@@ -25,7 +25,8 @@
    evidence record]. Because BD-505 is unrelated to BD-104 in the plan graph (D1P-029), BD-104 closes on its
    declared fixture effect size without waiting on BD-505; CGR-80 reconciliation happens at BD-136/BD-142.
-4. A deterministic sealed grid, or a battery with no justified sampling law, gets a scoped sensitivity receipt and no
-   statistical promotion (§27.2 conditional validity); a request to promote one is refused (code not named in the
-   plan [U]; default: the request fails with the receipt kind named).
+4. A deterministic sealed grid, or a battery with no justified sampling law, gets a scoped sensitivity receipt and
+   no statistical promotion (§27.2 conditional validity). The promotion endpoint refuses with
+   `FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL` (§29.6), naming the receipt kind and the missing sampling justification.
+   The first repair is to register a sampling design and obtain evidence under it.
 
 ## Files
@@ -35,5 +36,7 @@
 ### Unit
 - Power: an always-refuse model on a battery with a planted positive fails; an honest detector passes.
-- A deterministic sensitivity receipt asked for a statistical promotion is refused.
+- For a deterministic grid and for a battery without a justified sampling law, assert the exact refusal code,
+  receipt kind, cause and sampling-design repair at the promotion endpoint and in its JSON-lines event. The
+  scoped sensitivity receipt itself remains usable in its declared scope.
 - The gate run counts shared-batch variants and the one-world grid as one cluster each (BD-104.03's counts).
 ### Property and metamorphic
@@ -58,5 +61,5 @@
 |---|---|
 | Always-refuse arm passing a false-acceptance-only test | Defect: G-GYM-10 power arm fails |
-| A deterministic sensitivity receipt promoted statistically | Refused; no promotion |
+| A scoped sensitivity receipt offered for statistical promotion | `FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL`; no promotion |
 
 ## Done when
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
-- [ ] The G-GYM-10 M1 fixture fails an always-refuse model on its planted positive and passes an honest model, charges shared-batch variants and a one-world grid as one cluster each, and refuses statistical promotion of a deterministic sensitivity receipt; property passes; tests pass through rch
+- [ ] The G-GYM-10 M1 fixture fails an always-refuse model on its planted positive and passes an honest model, charges shared-batch variants and a one-world grid as one cluster each, and refuses statistical promotion of a scoped sensitivity receipt with FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL, receipt kind, cause and registered sampling-design repair at the endpoint and in JSON-lines; property passes; tests pass through rch
 - [ ] G-GYM-10 power and sensitivity arms live in both directions (CGR-06); effect size and source logged
 - [ ] Close reason specific to this child (CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1,2 +1,3 @@
 R3 cc_p3: e2e field set
 R5 agy_p2: replaced stale 'when BD-505 closes' wait with non-blocking fixture-declared effect size per D1P-029.
+beads D1 fixes: cod_f2 finding 19
```


### 29. Medium · cc_e2 Q#89 (L746) · Nearest-format fallback can return a code whose cause is false

Registered refusal 951 for well-formed unsupported CIF 2.0 or CTfile V3000 features in the scope of the KILL-PORT-03 freeze.

#### BD-149.10 (`fc-bd-149-jn56.10`)

```diff
--- description (old)
+++ description (new)
@@ -11,9 +11,7 @@
 non-flagship CIF 2.0 or CTfile V3000 corner cases (§51.1). KILL-PORT-03 LOC check (§51.1): `xtask loc` computes
 `LOC(fchem-io) / Σ LOC(L1 crates)` at phase review; exceeding 25 % because of non-flagship CIF 2.0 or CTfile V3000
-corner cases freezes non-flagship extensions behind `FCHEM-IO-*-UNSUPPORTED` refusals (note: `FCHEM-IO-*-UNSUPPORTED`
-for CIF/CTfile is a pattern in §51.1, not individually minted in §29.6 yet [U]). OPEN item: the kill row names the
-pattern only; §29.6 mints no per-format `-UNSUPPORTED` code for CIF 2.0 or CTfile V3000 [U]. Default: until one is
-minted, out-of-subset constructs refuse with the nearest registered format code above, and a KILL-PORT-03 freeze is
-recorded at the phase review. Budget, verbatim: "LOC: 6–12k non-test lines TARGET (`registries/loc_budget.toml`,
+corner cases freezes non-flagship extensions behind `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED` (§29.6, §51.1). The
+refusal names the CIF 2.0 or CTfile V3000 format and the unsupported feature and requests a supported representation
+or a scoped extension authorization. Existing specific format codes apply only when their registered causes hold. Budget, verbatim: "LOC: 6–12k non-test lines TARGET (`registries/loc_budget.toml`,
 ceiling 1.15×; §44.2 row 4) AND strictly `≤ 25 %` of L1 non-test LOC (`KILL-PORT-03`)."
 
@@ -25,5 +23,6 @@
 1. Add the `fchem-io` / L1 share to `xtask loc`'s phase-review output.
 2. At `> 25 %` from non-flagship CIF 2.0 or CTfile V3000 corner cases, record the KILL-PORT-03 freeze and refuse the
-   non-flagship constructs with the nearest registered format code.
+   valid out-of-subset constructs with `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED`, carrying the exact format and feature.
+   Do not use a malformed-input code unless its own predicate holds.
 3. Run the planted and honest arms.
 
@@ -34,4 +33,7 @@
 ### Unit
 - **KILL-PORT-03 check:** `xtask loc` reports `fchem-io`'s share of L1 non-test LOC `≤ 25 %`.
+- With the freeze active, valid out-of-subset CIF 2.0 and CTfile V3000 fixtures each assert the stable code,
+  exact `format` and `feature` and supported-representation repair; separately, malformed format fixtures still
+  assert their own typed causes; supported feature controls still pass.
 ### Property and metamorphic
 - Adding non-test lines to `fchem-io` raises its reported share monotonically; test lines do not change it.
@@ -58,5 +60,6 @@
 ## Done when
 `xtask loc` reports the share; the honest tree is `≤ 25 %` and the planted bloat fails; the freeze path refuses with
-the nearest registered code and records the freeze; tests pass through rch under RULE 1.1.
+`FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED` on valid out-of-subset features with exact format and feature and records the
+freeze; tests pass through rch under RULE 1.1.
 
 ## Evidence required to close
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,2 +1,2 @@
-- [ ] xtask loc reports the share; the honest tree ≤ 25 % and the planted bloat fails; the freeze path refuses with the nearest registered code and records the freeze; tests pass through rch
+- [ ] xtask loc reports the share; the honest tree ≤ 25 % and the planted bloat fails; the freeze path refuses valid out-of-subset CIF 2.0 and CTfile V3000 features with FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED, exact format and feature and supported-representation repair, and records the freeze; independent malformed controls retain their specific codes; tests pass through rch
 - [ ] KILL-PORT-03 arm live both ways (CGR-06); close reason specific to this child (CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p3: failing-run line; e2e field set, failing-run line
+beads D1 fixes: cod_f2 finding 29
```

| Old Done-when clause | Survival in edited text |
|---|---|
| `xtask loc` reports the share | Unchanged. |
| Honest tree `≤ 25 %` | Unchanged. |
| Planted bloat fails | Unchanged. |
| Freeze path refuses with the nearest registered code | Freeze path still refuses. The new catalogue code binds the exact valid out-of-subset predicate; malformed inputs retain specific codes. |
| Record the freeze | Unchanged. |
| Tests pass through rch under RULE 1.1 | Unchanged. |


### 31. Medium · cc_e2 Q#97 (L775) · INV-DATA-11 ingest errors have field detail but no canonical code

Registered refusal 952 and made the three missing-provenance cases explicit, while preserving A7 and role precedence.

#### BD-151.05 (`fc-bd-151-s309.5`)

```diff
--- description (old)
+++ description (new)
@@ -21,7 +21,7 @@
 1. At `ingest.observation`, a lab observation must carry a raw-payload hash, a seal-bound `SpecimenRef`, a
    `ProtocolId` and a calibration reference before anything is persisted.
-2. A missing raw-payload hash refuses `FCHEM-CLM-NO-RAW` (the A7 arm). The plan names no code for a missing
-   `SpecimenRef`, `ProtocolId` or calibration reference [U]. Default: the ingest refuses, names INV-DATA-11 and the
-   missing field, and persists nothing.
+2. A missing raw-payload hash refuses `FCHEM-CLM-NO-RAW` (the A7 arm). A missing seal-bound `SpecimenRef`,
+   `ProtocolId` or calibration reference refuses `FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE` (§29.6), naming the exact
+   missing field and asking for it under INV-DATA-11. Nothing is persisted.
 3. A literature or reference value enters only with a `ReportedEvent` or `EvaluatedReference` root; one with neither
    stays `SecondaryCompilation` and refuses `FCHEM-DATA-ROLE-DESTINATION` (§36.8).
@@ -32,6 +32,7 @@
 ## Tests
 ### Unit
-- Planted lab observations: missing raw-payload hash (refuses `FCHEM-CLM-NO-RAW`); missing seal-bound `SpecimenRef`;
-  missing `ProtocolId`; missing calibration reference. Each refuses and persists nothing.
+- At `ingest.observation`, a missing raw-payload hash refuses `FCHEM-CLM-NO-RAW`. Plant each of missing seal-bound
+  `SpecimenRef`, missing `ProtocolId` and missing calibration reference separately; assert `FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE`,
+  the exact field, the field-supply repair and zero persisted records, including the refusal code in the log.
 - Planted literature value with no `ReportedEvent` or `EvaluatedReference` root refuses `FCHEM-DATA-ROLE-DESTINATION`.
 - Honest controls: a lab observation with all four fields, and a literature value with a `ReportedEvent` root, are
@@ -53,5 +54,5 @@
 |---|---|
 | Lab observation without a raw-payload hash | `FCHEM-CLM-NO-RAW` (A7) |
-| Lab observation without a seal-bound `SpecimenRef`, `ProtocolId` or calibration reference | Refused naming INV-DATA-11 [U: code] |
+| Lab observation without a seal-bound `SpecimenRef`, `ProtocolId` or calibration reference | `FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE` naming the missing field and INV-DATA-11 |
 | Literature or reference value with no `ReportedEvent` or `EvaluatedReference` root | `FCHEM-DATA-ROLE-DESTINATION` (§36.8) |
 
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
-- [ ] ingest.observation refuses a lab observation that lacks a raw-payload hash, a seal-bound SpecimenRef, a ProtocolId or a calibration reference, and a literature or reference value without a ReportedEvent or EvaluatedReference root, persisting nothing; the planted and honest tests pass through rch under RULE 1.1
+- [ ] ingest.observation refuses a lab observation that lacks a raw-payload hash, a seal-bound SpecimenRef, a ProtocolId or a calibration reference, and a literature or reference value without a ReportedEvent or EvaluatedReference root, persisting nothing; assert NO-RAW for missing raw hash, FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE with exact field and repair for each of the other three, and ROLE-DESTINATION for the literature/reference root arm; the planted and honest tests pass through rch under RULE 1.1
 - [ ] Property seed logged; JSON-lines recorded
 - [ ] Close reason specific to this child (CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p3: failing-run line; e2e field set, failing-run line
+beads D1 fixes: cod_f2 finding 31
```


### 32. Medium · cc_e3 Q#6 (L151) · Open-anomaly promotion refusal has no stable outward code

Registered refusal 953 and kept the human-only anomaly resolution and rearm rules.

#### BD-159.03 (`fc-bd-159-xeae.3`)

```diff
--- description (old)
+++ description (new)
@@ -28,7 +28,7 @@
 1. Add the `AnRecord` type and its lifecycle to `fchem-ledger`, numbered `AN-###`.
 2. Route every `DemoteAndOpenAn` and every BD-147 mechanism-switch detection to a persisted record.
-3. Expose an open-AN query per family; a promotion request for a family with an open AN is refused.
-   [U: the plan names no refusal code for a promotion during an open AN; default: the request is refused fail-closed,
-   the log names the open AN id, and no new code is minted here.]
+3. Expose an open-AN query per family. Refuse promotion while an AN is open with
+   `FCHEM-CLM-ANOMALY-OPEN` (§29.6), naming the family and open AN id in the response and log. Require human
+   resolution of the anomaly as the first repair; keep the family frozen until then.
 4. Close transitions require a human actor; agents may only open records and add probes.
 5. Record OPEN-CLM-06's `closed_by` (the §0.3 prefix row) in the evidence.
@@ -42,6 +42,7 @@
   in `fchem-ledger`.
 - An alarm that produces no AN record fails (no silent retrain).
-- A promotion during an open AN is refused; after the AN closes as `HypothesisAdded` or `Recalibrated` the freeze
-  lifts.
+- A promotion during an open AN asserts `FCHEM-CLM-ANOMALY-OPEN`, the family, AN id and human-resolution repair in
+  the endpoint response and log. After a valid human `HypothesisAdded` or `Recalibrated` closure the freeze lifts;
+  the rearmed segment still spends its own `α_r`.
 - Each lifecycle transition, including `FalseAlarmLogged → Armed` keeping the record, and an agent attempting to close
   a record is refused.
@@ -59,5 +60,5 @@
 |---|---|---|
 | Alarm with no AN record (silent retrain) | INV-CLM-16 test fails | Route the alarm through `DemoteAndOpenAn` |
-| Promotion during an open AN | Refused | Close the AN first |
+| Promotion during an open AN | `FCHEM-CLM-ANOMALY-OPEN` with family and AN id | Human resolution of the AN |
 
 ## Done when
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
 - [ ] Every monitor alarm opens an anomaly record `AN-###` in `fchem-ledger` holding the trigger, its evidence, competing explanations (each becomes a mechanism card or a named hypothesis), probes ordered by the gap ladder, an owner and a resolution; a planted mechanism switch from BD-147's detector emits a persisted `AnRecord` the same way; the lifecycle is `Armed → AN-open → HypothesisAdded | Recalibrated | DataDefect | FalseAlarmLogged → Armed`, the rearmed segment spending its own `α_r`; agents may open AN records and propose probes, humans close them
-- [ ] INV-CLM-16: no silent retrain, and an open AN freezes promotion in its family; tests: an alarm that produces no AN record fails, and a promotion during an open AN is refused
+- [ ] INV-CLM-16: no silent retrain, and an open AN freezes promotion in its family; tests: an alarm that produces no AN record fails, and a promotion during an open AN refuses FCHEM-CLM-ANOMALY-OPEN with family, AN id and human-resolution repair in the endpoint and log; honest human closure and rearm still work
 - [ ] The OPEN-CLM-06 default is used (`AN-###` locally) and the row's `closed_by` is recorded as the §0.3 prefix row; unit tests for each lifecycle transition; JSON-lines lines (`bead` = `"BD-159.03"`); close reason specific to BD-159.03
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p1: e2e log line now enumerates every §56.0 field with crate
+beads D1 fixes: cod_f2 finding 32
```


### 38. Medium · cc_f3 Q#4 (L225) · The synthetic workbench can record a miss without a criterion

Made registration an executable prerequisite while preserving the catch-all fallback and scored versus unmeasured distinctions.

#### FW-33.06 (`fc-fw-33-0vkd.6`)

```diff
--- description (old)
+++ description (new)
@@ -26,7 +26,9 @@
 
 ## Design and steps
-1. Seal the pre-analysis plan before any outcome release: the margin, the fraction of omitted-mechanism worlds, the
-   false-discovery bound and the prospective-improvement statistic. [U: their values; default: frozen in the plan;
-   unset = miss.]
+1. Seal the pre-analysis plan before any outcome release: the margin, the fraction of omitted-mechanism worlds,
+   the false-discovery bound and the prospective-improvement statistic. If any required value has not been
+   registered, block release and scoring. Record `Pending` before the applicable cut and an unmeasured
+   `OperationallyBlocked` disposition at the cut, with the missing field and owner. Keep the catch-all response
+   under the existing fallback; the missing criterion is neither `CriterionNotMet` nor a defeating plant.
 2. Omitted-mechanism worlds: the amended model's held-out predictive score against the catch-all; pass if it beats it
    by the sealed margin in at least the sealed fraction.
@@ -44,4 +46,6 @@
 ### Unit
 - False-discovery arithmetic over in-bank worlds against the sealed bound.
+- With any required field unset, hold release/scoring, check the pre-cut and at-cut dispositions and preserve
+  the catch-all. Distinguish an adequately measured miss of a sealed margin and a rejected planted proposal.
 ### Property and metamorphic
 - Planted non-conserving and dimensionally inconsistent proposals (PD-630) rejected; an intervention sealed after
@@ -65,4 +69,5 @@
 | No margin over the catch-all, false discoveries above the bound, or no prospective improvement | Arm fails; KILL-GYM-494 input |
 | No custodian-held worlds | Arm unscored with its date; KILL-GYM-494 input |
+| Required pre-analysis criterion unset | No release or score; `Pending` before the cut, unmeasured `OperationallyBlocked` at the cut |
 
 ## Done when
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,4 +1,4 @@
 - [ ] G-GYM-494 M4 synthetic record under a plan sealed before release: omitted-mechanism worlds vs the catch-all at the sealed margin and fraction; in-bank false discoveries within the sealed bound; proposals compiler-checked with interventions sealed before outcome; prospective arm scored; rule-7 fields; or unscored or non-entry recorded; runs through rch under RULE 1.1
-- [ ] False-discovery arithmetic and late-seal rejection tests pass
+- [ ] False-discovery arithmetic and late-seal rejection tests pass; missing required criterion blocks release and scoring and records Pending before the cut or unmeasured OperationallyBlocked at the cut; measured misses and failing plants are separately tested; keep the catch-all fallback
 - [ ] Record under `docs/delivery/`; JSON-lines log with bead = FW-33.06; close reason specific to FW-33.06
 - [ ] Arm-liveness fixtures: planted always-accept workbench fails the false-discovery bound, accept-nothing control stays within it, catch-all restatement does not beat the sealed margin
```

```diff
--- notes (old)
+++ notes (new)
@@ -1,2 +1,3 @@
 R3 cc_p4: property adds [U] arm-liveness fixtures for the margin and false-discovery arms (CGR-06); failing-run line names world kind, margin and bound; one acceptance item appended
 R4 cc_p7: the compiler-obligation plants cite PD-630 (D1P-061); the arm-liveness [U] now says PD-630 covers only the selector and amendment plants, so the margin and false-discovery fixtures stay proposed (P-L5-1); one acceptance item appended
+beads D1 fixes: cod_f2 finding 38
```


### 39. Medium · cc_f3 Q#11 (L246) · An unset free-energy tolerance is treated as a miss

Made free-energy and committor registrations mandatory before dispatch and kept an unset criterion unmeasured.

#### FW-37.06 (`fc-fw-37-rwtk.6`)

```diff
--- description (old)
+++ description (new)
@@ -19,6 +19,7 @@
 
 ## Design and steps
-1. Declare the tolerance before the run. [U: the free-energy tolerance; default: frozen in the fixture record before
-   the first run; an unset tolerance is a miss.]
+1. Freeze the free-energy tolerance in the fixture record before dispatch or scoring. Without it, do not run or
+   score: mark `Pending` before the applicable cut and unmeasured `OperationallyBlocked` at the cut, naming the
+   missing registration. A measured miss requires a comparison against the registered tolerance.
 2. 1-D double well: the method's barrier matches the exact barrier within the tolerance.
 3. Müller–Brown surface: the barrier matches the exact value within the tolerance.
@@ -37,4 +38,6 @@
 - Double-well barrier from umbrella + WHAM, umbrella + MBAR and metadynamics, each within tolerance.
 - Müller–Brown barrier within tolerance (on the SRM-QM path method too where its host is admitted).
+- Missing tolerance blocks dispatch and scoring and yields the pre-cut/at-cut unmeasured statuses. A measured
+  out-of-tolerance result under the registered value fails independently.
 ### Property and metamorphic
 - The planted non-overlapping window set refuses for every gap size above the declared overlap criterion.
@@ -49,5 +52,6 @@
 | Condition | Outcome |
 |---|---|
-| Barrier outside tolerance | Arm fails; module stays designed (KILL-RUNG-151 input) |
+| Barrier outside registered tolerance | Arm fails; module stays designed (KILL-RUNG-151 input) |
+| Tolerance unset | No dispatch or score; `Pending` before the cut, unmeasured `OperationallyBlocked` at the cut |
 | Rate asked of a free-energy method | `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED` |
 | Non-overlapping windows reweighted | Gate defect: the arm fails |
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
 - [ ] G-RUNG-66 free-energy record per admitted host: double-well and Müller–Brown barriers within the declared tolerance; rate requests refused; planted non-overlapping windows refused; overlap and reaction-coordinate tests kept; runs through rch under RULE 1.1; or no host was admitted, and the arm is recorded not run with that reason
-- [ ] Tolerance declared before the first run
+- [ ] Tolerance declared before dispatch and scoring; missing tolerance is Pending before the cut or unmeasured OperationallyBlocked at the cut, never a measured miss; test this separately from a barrier failing its registered tolerance
 - [ ] Record under `docs/delivery/`; JSON-lines log with bead = FW-37.06; close reason specific to FW-37.06
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p4: crate:fchem-rung-md, crate:fchem-rung-qm (from its own crate log field and Files paths; §44.2)
+beads D1 fixes: cod_f2 finding 39
```

#### FW-37.08 (`fc-fw-37-rwtk.8`)

```diff
--- description (old)
+++ description (new)
@@ -16,7 +16,8 @@
 
 ## Design and steps
-1. For the declared reaction coordinate, draw configurations on its putative transition surface and shoot
-   trajectories to estimate the committor distribution. [U: the pass criterion (for example, a committor histogram
-   peaked at 1/2 within a declared width); default: frozen before the run.]
+1. Freeze the committor pass criterion before dispatch or scoring (for example, a histogram peaked at 1/2 within
+   a declared width). If it is unset, do not run or score; record `Pending` before the applicable cut and unmeasured
+   `OperationallyBlocked` at the cut. With it registered, draw configurations on the declared reaction coordinate's
+   putative transition surface and shoot trajectories to estimate the committor distribution.
 2. The declared coordinate passes; a planted orthogonal coordinate fails.
 3. A passing record makes the coordinate "validated" for FW-37.05's reduced dynamics; a failing one leaves it
@@ -30,4 +31,6 @@
 ### Unit
 - On the 2-D Müller–Brown surface, the coordinate along the minimum-energy path passes; one orthogonal to it fails.
+- An unset committor criterion blocks dispatch and scoring and records the pre-cut/at-cut unmeasured statuses,
+  separately from a registered test in which the declared coordinate measures a miss.
 ### Property and metamorphic
 - Rotating the planted coordinate toward the true one moves the committor histogram monotonically toward the
@@ -44,5 +47,6 @@
 |---|---|
 | Planted orthogonal coordinate passes | Gate defect: the arm fails |
-| Declared coordinate fails | Reduced dynamics on it refuse (FW-37.05) |
+| Declared coordinate fails its registered test | Reduced dynamics on it refuse (FW-37.05) |
+| Committor criterion unset | No dispatch or score; `Pending` before the cut, unmeasured `OperationallyBlocked` at the cut |
 
 ## Done when
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
 - [ ] G-RUNG-66 committor record per admitted host: declared reaction coordinate passes under a criterion frozen before the run; planted orthogonal coordinate fails; runs through rch under RULE 1.1; or no host was admitted, and the arm is recorded not run with that reason
-- [ ] Monotone-rotation property test
+- [ ] Monotone-rotation property test; missing committor criterion blocks dispatch and scoring, Pending before the cut or unmeasured OperationallyBlocked at the cut, with a distinct registered measured-miss control
 - [ ] Record under `docs/delivery/`; JSON-lines log with bead = FW-37.08; close reason specific to FW-37.08
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p4: crate:fchem-rung-md (from its own crate log field and Files paths; §44.2)
+beads D1 fixes: cod_f2 finding 39
```


### 41. High · cc_f3 Q#27 (L295) · The measured flagship opening check omits the measured G-DUR-50 arm records

Made FW-18's measured G-DUR-50 receipts a checked precondition of FW-45.06. This reads evidence from FW-18 without editing it or adding an edge.

#### FW-45.06 (`fc-fw-45-goc5.6`)

```diff
--- description (old)
+++ description (new)
@@ -16,8 +16,10 @@
 - **Opening precondition (check first):** FW-45.01's record shows G-GYM-530's entry set `CriterionMet`, and
   FW-45.05's synthetic record exists.
-- **Precondition (check first):** J-B extraction, residue and extract records exist with their protocol event
-  receipts [U: the source of J-B's measured extraction chains; the plan names none for this arm; default: the
-  measured mass, extract and surface records FW-18.02 registers, where they exist]. With none, the arm is
-  `AwaitingAcquisition` with its owner and date, never `PASS` (§54.0 rule 2).
+- **Measured preconditions (check first):** Require the current passing G-DUR-50 measured arm (a) and (b) gate
+  receipts from FW-18.04/.05. Verify their candidate/applicability digests against the registered protocol and
+  cohort scope of the proposed J-B extraction and record the evidence. BD-354's synthetic entry proof does
+  not satisfy this measured precondition. Also require the J-B extraction, residue and extract records with
+  their protocol event receipts (the FW-18.02 register where available). Missing, stale, mismatched or failing
+  gate evidence blocks this arm even if the extraction data exist.
 - **FW-45.05**: the sealed suite, statistic and fresh-only baseline, reused unchanged.
 
@@ -30,6 +32,7 @@
 3. Every value read from a record is measured; every planner output is `Estimated`; nothing computed enters the
    measured corpus (NL-01, NL-05). No claim here is `Validated(regime)`: no admission is sought.
-4. If the J-B chains are absent at the M4 exit, record the arm `AwaitingAcquisition` (or `Unavailable`) with its owner
-   and acquisition, scientific conclusion `Inconclusive`, and hand that to FW-45.11.
+4. If either measured precondition is unmet at the M4 exit, record the arm `AwaitingAcquisition` (or `Unavailable`)
+   with its owner, date, missing evidence and acquisition, scientific conclusion `Inconclusive`, and hand that
+   to FW-45.11. Never count it as `PASS`.
 5. Run through rch under RULE 1.1 and write the flagship record under `docs/delivery/` [U: name; default
    `docs/delivery/FW-45/g-gym-530-flagship.md`] with §54.0 rule 7's three fields.
@@ -40,5 +43,7 @@
 ## Tests
 ### Unit
-None of its own: it reuses FW-45.05's suite on other inputs.
+Reuse FW-45.05's suite on the J-B inputs. Also plant otherwise eligible extraction data with each measured
+G-DUR-50 receipt absent, stale, out of scope or failing; no flagship scoring starts and there is no `PASS`.
+Both scopes matched and both measured arms passing open the eligible-chain control.
 ### Property and metamorphic
 - The honest planner passes on the J-B chains and PD-448 still fails on them; both directions live (CGR-06).
@@ -55,5 +60,5 @@
 | Condition | Outcome |
 |---|---|
-| No J-B chains by the M4 exit | `AwaitingAcquisition` or `Unavailable`; never `PASS`; KILL-GYM-530 decided in FW-45.11 |
+| No eligible J-B chains or no current applicable passing measured G-DUR-50 (a)/(b) at the M4 exit | `AwaitingAcquisition` or `Unavailable`; never `PASS`; KILL-GYM-530 decided in FW-45.11 |
 | Closure, refusal or inheritance fails on a measured chain | `CriterionNotMet` |
 | Descendants counted as independent replicates | `FCHEM-GYM-PSEUDOREPLICATION` |
```

```diff
--- acceptance_criteria (old)
+++ acceptance_criteria (new)
@@ -1,3 +1,3 @@
 - [ ] G-GYM-530's M4 flagship record exists with every arm dispositioned on the J-B chains under the sealed plan, or the arm recorded AwaitingAcquisition or Unavailable with owner and date, never PASS; runs through rch under RULE 1.1
-- [ ] The J-B chain precondition is checked first and its source recorded
+- [ ] Check J-B chain evidence and current passing FW-18.04/.05 measured G-DUR-50 (a)/(b) receipts against the registered protocol and cohort before scoring; retain BD-354 for synthetic entry; existing chains with absent, stale, mismatched or failing measured proof do not open the flagship arm; record receipt digests and unmeasured disposition where applicable
 - [ ] JSON-lines log with the §56.0 fields and bead = FW-45.06; close reason specific to FW-45.06 (CGR-08)
```

```diff
--- notes (old)
+++ notes (new)
@@ -1 +1,2 @@
 R3 cc_p4: crate:fchem-gym added (its harness sits beside the sibling suite in fchem-gym's gate tests)
+beads D1 fixes: cod_f2 finding 41
```


## Final scope check

Applied 16 findings across 20 children and handed 26 to cc_f5. All ten plan replacements are present. No §56 Done-when cell changed, so no container Done-when or acceptance item 1 changed. The child Done-when update for BD-149.10 has its survival table with that edit. FW-33, FW-37 and FW-45 were edited after their family entries appeared in the round-4 log. The 20 edited live `br` records match tracked JSONL. The ID checker reported the same 21 existing source-reference diagnostics as the pre-edit check, with zero duplicate Appendix K rows.

## Final checker outputs

```text
$ RUST_LOG=error python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 693 edges; br: 3052 issues, 693 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
```

```text
$ RUST_LOG=error python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --decomposed
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)
```

```text
$ RUST_LOG=error python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
beads 258 edges 693 badcols []
duplicate ids [] | duplicate deps in a row [] | unknown or not-earlier deps []
kahn visited 258 of 258 (cycle-free)
sources ['BD-001', 'BD-013'] | sinks ['BD-180']
per section {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74}
ids > BD-180: 78
beads not reaching their own phase exit: []
beads not reaching BD-180: []
M2 beads upstream of an M0/M1 exit: []
chain BD-016 7: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016
   predecessors of BD-016 at depth 6: ['BD-006', 'BD-010']
chain BD-075 27: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 033 -> 035 -> 037 -> 040 -> 042 -> 044 -> 046 -> 049 -> 057 -> 058 -> 059 -> 064 -> 065 -> 068 -> 069 -> 075
   predecessors of BD-075 at depth 26: ['BD-069']
chain BD-142 42: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 033 -> 035 -> 037 -> 040 -> 042 -> 044 -> 046 -> 049 -> 057 -> 058 -> 059 -> 064 -> 065 -> 068 -> 069 -> 075 -> 076 -> 085 -> 086 -> 087 -> 091 -> 093 -> 095 -> 098 -> 502 -> 100 -> 108 -> 109 -> 112 -> 141 -> 142
   predecessors of BD-142 at depth 41: ['BD-141', 'BD-300']
chain BD-180 52: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 033 -> 035 -> 037 -> 040 -> 042 -> 044 -> 046 -> 049 -> 057 -> 058 -> 059 -> 064 -> 065 -> 068 -> 069 -> 075 -> 076 -> 085 -> 086 -> 087 -> 091 -> 093 -> 095 -> 098 -> 502 -> 100 -> 108 -> 109 -> 112 -> 141 -> 142 -> 143 -> 150 -> 156 -> 158 -> 306 -> 302 -> 303 -> 305 -> 307 -> 180
   predecessors of BD-180 at depth 51: ['BD-307']

D3 seeds (text) ['BD-144', 'BD-145', 'BD-146', 'BD-147', 'BD-148', 'BD-153']
D3 released (text) 17 [('BD-176', 'BD-170'), ('BD-176', 'BD-171'), ('BD-177', 'BD-169'), ('BD-177', 'BD-170'), ('BD-177', 'BD-171'), ('BD-177', 'BD-172'), ('BD-178', 'BD-144'), ('BD-178', 'BD-145'), ('BD-178', 'BD-147'), ('BD-178', 'BD-148'), ('BD-178', 'BD-153'), ('BD-180', 'BD-155'), ('BD-180', 'BD-159'), ('BD-180', 'BD-163'), ('BD-180', 'BD-167'), ('BD-180', 'BD-307'), ('BD-180', 'BD-400')]
D3 added (text) [('BD-180', 'BD-154'), ('BD-180', 'BD-158'), ('BD-180', 'BD-162'), ('BD-180', 'BD-191'), ('BD-180', 'BD-500')]
D3 computed downstream closure 23 ['BD-155', 'BD-159', 'BD-163', 'BD-165', 'BD-167', 'BD-169', 'BD-170', 'BD-171', 'BD-172', 'BD-190', 'BD-302', 'BD-303', 'BD-304', 'BD-305', 'BD-307', 'BD-352', 'BD-353', 'BD-354', 'BD-400', 'BD-403', 'BD-404', 'BD-504', 'BD-506']
   listed in text but not computed [] | computed but not listed []
worker manifest sentences found in §56.5: True
WK0 closure beyond the listed gated set: []
WK1 closure beyond the listed gated set: []

R2 and R3 negative controls:
  D3 without its added edges: {'not-reaching-BD-180': ['BD-162', 'BD-191', 'BD-500', 'BD-503']} -> refused
  D3+WK0 without BD-178 → BD-143: {'M2-ready-in-M1': ['BD-178'], 'recorder-not-ancestor-projected': [('BD-178', 'BD-143')], 'phase-record-lost': [('BD-178', 'BD-142'), ('BD-178', 'BD-143')]} -> refused
  D3+WK1 without BD-178 → BD-143: {'M2-ready-in-M1': ['BD-178'], 'recorder-not-ancestor-projected': [('BD-178', 'BD-143')], 'phase-record-lost': [('BD-178', 'BD-142'), ('BD-178', 'BD-143')]} -> refused
  D3 without BD-180 → BD-500: {'not-reaching-BD-180': ['BD-500']} -> refused
  WK0 without the live routes to BD-400: {'not-reaching-BD-180': ['BD-400']} -> refused
  WK1 without the live routes to BD-400: {'not-reaching-BD-180': ['BD-400']} -> refused
  normal without BD-558 → BD-143: {'M2-ready-in-M1': ['BD-558']} -> refused
  normal without BD-562 → BD-143: {'M2-ready-in-M1': ['BD-562']} -> refused
D3s seeds (text) ['BD-153'] | released 4 [('BD-176', 'BD-171'), ('BD-177', 'BD-171'), ('BD-178', 'BD-153'), ('BD-180', 'BD-155')] | added []
D3s computed downstream closure ['BD-155', 'BD-171'] | listed ['BD-155', 'BD-171']
ADR-063 module beads on an exit path (§56.7 item 5): ['BD-400', 'BD-403', 'BD-404']
  BD-400: record edges from ['BD-180']; science edges from ['BD-169', 'BD-303']; without a shelved-input form: []
  BD-403: record edges from []; science edges from ['BD-172']; without a shelved-input form: []
  BD-404: record edges from []; science edges from ['BD-172']; without a shelved-input form: []

Branch projections:
normal   live=258 gated=0 released=0 added=0 forms=0 kahn=258/258 -> OK
WK0      live=253 gated=5 released=4 added=0 forms=17 kahn=253/253 -> OK
WK1      live=255 gated=3 released=3 added=0 forms=10 kahn=255/255 -> OK
NR       live=255 gated=3 released=3 added=0 forms=21 kahn=255/255 -> OK
NRh+WK0  live=253 gated=5 released=4 added=0 forms=21 kahn=253/253 -> OK
D3       live=229 gated=29 released=17 added=5 forms=5 kahn=229/229 -> OK
D3+WK0   live=226 gated=32 released=19 added=5 forms=19 kahn=226/226 -> OK
D3+WK1   live=228 gated=30 released=18 added=5 forms=12 kahn=228/228 -> OK
D3+NR    live=228 gated=30 released=18 added=5 forms=23 kahn=228/228 -> OK
D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=23 kahn=226/226 -> OK
D3s      live=255 gated=3 released=4 added=0 forms=4 kahn=255/255 -> OK
D3s+WK0  live=250 gated=8 released=8 added=0 forms=19 kahn=250/250 -> OK
D3s+WK1  live=252 gated=6 released=7 added=0 forms=12 kahn=252/252 -> OK
D3s+NR   live=252 gated=6 released=7 added=0 forms=23 kahn=252/252 -> OK
D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=23 kahn=250/250 -> OK
S400     live=258 gated=0 released=0 added=0 forms=3 kahn=258/258 -> OK
S400+WK0 live=253 gated=5 released=4 added=0 forms=20 kahn=253/253 -> OK
S400+WK1 live=255 gated=3 released=3 added=0 forms=13 kahn=255/255 -> OK
S400+NR  live=255 gated=3 released=3 added=0 forms=24 kahn=255/255 -> OK
S400+NRh+WK0 live=253 gated=5 released=4 added=0 forms=24 kahn=253/253 -> OK
S400+D3  live=229 gated=29 released=17 added=5 forms=8 kahn=229/229 -> OK
S400+D3+WK0 live=226 gated=32 released=19 added=5 forms=22 kahn=226/226 -> OK
S400+D3+WK1 live=228 gated=30 released=18 added=5 forms=15 kahn=228/228 -> OK
S400+D3+NR live=228 gated=30 released=18 added=5 forms=26 kahn=228/228 -> OK
S400+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=26 kahn=226/226 -> OK
S400+D3s live=255 gated=3 released=4 added=0 forms=7 kahn=255/255 -> OK
S400+D3s+WK0 live=250 gated=8 released=8 added=0 forms=22 kahn=250/250 -> OK
S400+D3s+WK1 live=252 gated=6 released=7 added=0 forms=15 kahn=252/252 -> OK
S400+D3s+NR live=252 gated=6 released=7 added=0 forms=26 kahn=252/252 -> OK
S400+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=26 kahn=250/250 -> OK
S403     live=258 gated=0 released=0 added=0 forms=2 kahn=258/258 -> OK
S403+WK0 live=253 gated=5 released=4 added=0 forms=19 kahn=253/253 -> OK
S403+WK1 live=255 gated=3 released=3 added=0 forms=12 kahn=255/255 -> OK
S403+NR  live=255 gated=3 released=3 added=0 forms=23 kahn=255/255 -> OK
S403+NRh+WK0 live=253 gated=5 released=4 added=0 forms=23 kahn=253/253 -> OK
S403+D3  live=229 gated=29 released=17 added=5 forms=7 kahn=229/229 -> OK
S403+D3+WK0 live=226 gated=32 released=19 added=5 forms=21 kahn=226/226 -> OK
S403+D3+WK1 live=228 gated=30 released=18 added=5 forms=14 kahn=228/228 -> OK
S403+D3+NR live=228 gated=30 released=18 added=5 forms=25 kahn=228/228 -> OK
S403+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=25 kahn=226/226 -> OK
S403+D3s live=255 gated=3 released=4 added=0 forms=6 kahn=255/255 -> OK
S403+D3s+WK0 live=250 gated=8 released=8 added=0 forms=21 kahn=250/250 -> OK
S403+D3s+WK1 live=252 gated=6 released=7 added=0 forms=14 kahn=252/252 -> OK
S403+D3s+NR live=252 gated=6 released=7 added=0 forms=25 kahn=252/252 -> OK
S403+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=25 kahn=250/250 -> OK
S404     live=258 gated=0 released=0 added=0 forms=2 kahn=258/258 -> OK
S404+WK0 live=253 gated=5 released=4 added=0 forms=19 kahn=253/253 -> OK
S404+WK1 live=255 gated=3 released=3 added=0 forms=12 kahn=255/255 -> OK
S404+NR  live=255 gated=3 released=3 added=0 forms=23 kahn=255/255 -> OK
S404+NRh+WK0 live=253 gated=5 released=4 added=0 forms=23 kahn=253/253 -> OK
S404+D3  live=229 gated=29 released=17 added=5 forms=7 kahn=229/229 -> OK
S404+D3+WK0 live=226 gated=32 released=19 added=5 forms=21 kahn=226/226 -> OK
S404+D3+WK1 live=228 gated=30 released=18 added=5 forms=14 kahn=228/228 -> OK
S404+D3+NR live=228 gated=30 released=18 added=5 forms=25 kahn=228/228 -> OK
S404+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=25 kahn=226/226 -> OK
S404+D3s live=255 gated=3 released=4 added=0 forms=6 kahn=255/255 -> OK
S404+D3s+WK0 live=250 gated=8 released=8 added=0 forms=21 kahn=250/250 -> OK
S404+D3s+WK1 live=252 gated=6 released=7 added=0 forms=14 kahn=252/252 -> OK
S404+D3s+NR live=252 gated=6 released=7 added=0 forms=25 kahn=252/252 -> OK
S404+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=25 kahn=250/250 -> OK
Sall     live=258 gated=0 released=0 added=0 forms=6 kahn=258/258 -> OK
Sall+WK0 live=253 gated=5 released=4 added=0 forms=23 kahn=253/253 -> OK
Sall+WK1 live=255 gated=3 released=3 added=0 forms=16 kahn=255/255 -> OK
Sall+NR  live=255 gated=3 released=3 added=0 forms=27 kahn=255/255 -> OK
Sall+NRh+WK0 live=253 gated=5 released=4 added=0 forms=27 kahn=253/253 -> OK
Sall+D3  live=229 gated=29 released=17 added=5 forms=11 kahn=229/229 -> OK
Sall+D3+WK0 live=226 gated=32 released=19 added=5 forms=25 kahn=226/226 -> OK
Sall+D3+WK1 live=228 gated=30 released=18 added=5 forms=18 kahn=228/228 -> OK
Sall+D3+NR live=228 gated=30 released=18 added=5 forms=29 kahn=228/228 -> OK
Sall+D3+NRh+WK0 live=226 gated=32 released=19 added=5 forms=29 kahn=226/226 -> OK
Sall+D3s live=255 gated=3 released=4 added=0 forms=10 kahn=255/255 -> OK
Sall+D3s+WK0 live=250 gated=8 released=8 added=0 forms=25 kahn=250/250 -> OK
Sall+D3s+WK1 live=252 gated=6 released=7 added=0 forms=18 kahn=252/252 -> OK
Sall+D3s+NR live=252 gated=6 released=7 added=0 forms=29 kahn=252/252 -> OK
Sall+D3s+NRh+WK0 live=250 gated=8 released=8 added=0 forms=29 kahn=250/250 -> OK
Projections: 75 of 75 OK

R4 negative controls:
  D3s without BD-155 in its listed closure: ['BD-155'] -> refused
  D3s without releasing BD-180 → BD-155: {'exits-gated': ['BD-180']} -> refused
  BD-400 shelved with its ID removed from BD-169's input form: {'exits-gated': ['BD-180']} -> refused
  BD-400 shelved with its ID removed from BD-303's input form: {'exits-gated': ['BD-180']} -> refused
  S400 with record edges read as science edges: {'exits-gated': ['BD-180']} -> refused
  S400+WK0 with record edges read as science edges: {'exits-gated': ['BD-180']} -> refused
  S400+WK1 with record edges read as science edges: {'exits-gated': ['BD-180']} -> refused
  BD-403 shelved with its ID removed from BD-172's input form: {'exits-gated': ['BD-180']} -> refused
  BD-404 shelved with its ID removed from BD-172's input form: {'exits-gated': ['BD-180']} -> refused

R5 negative controls:
  WK1 releases a non-edge: {'released-not-edge': [('BD-162', 'BD-161')]} -> refused
  WK1 releases a live-to-live edge: {'released-not-live-to-gated': [('BD-162', 'BD-143')]} -> refused
  WK1 leaves BD-177 dependent on gated BD-169: {'live->gated': [('BD-177', 'BD-169')]} -> refused
  D3 adds an edge to gated BD-155: {'added-touching-gated': [('BD-180', 'BD-155')]} -> refused
  D3 adds an edge to an unknown bead: {'unknown-bead': ['BD-99999']} -> refused
  D3 adds a cyclic edge: {'cycle': 128} -> refused
  D3 names gated BD-169 as a fallback producer: {'fallback-no-live-producer': [('BD-177', ['BD-169'])]} -> refused
  D3 omits every producer for a fallback: {'fallback-no-live-producer': [('BD-177', [])]} -> refused
  no-runner host forms use the later BD-082 recorder: {'recorder-not-ancestor-ordinary': [('BD-081', 'BD-082'), ('BD-088', 'BD-082'), ('BD-089', 'BD-082'), ('BD-097', 'BD-082'), ('BD-110', 'BD-082'), ('BD-120', 'BD-082'), ('BD-183', 'BD-082'), ('BD-189', 'BD-082'), ('BD-606', 'BD-082'), ('BD-607', 'BD-082')], 'recorder-not-ancestor-projected': [('BD-081', 'BD-082'), ('BD-088', 'BD-082'), ('BD-089', 'BD-082'), ('BD-097', 'BD-082'), ('BD-110', 'BD-082'), ('BD-120', 'BD-082'), ('BD-183', 'BD-082'), ('BD-189', 'BD-082'), ('BD-606', 'BD-082'), ('BD-607', 'BD-082')]} -> refused
  no-runner host forms omit their recorder: {'missing-recorder': ['BD-081', 'BD-082', 'BD-088', 'BD-089', 'BD-097', 'BD-110', 'BD-120', 'BD-130', 'BD-132', 'BD-136', 'BD-183', 'BD-186', 'BD-187', 'BD-189', 'BD-300', 'BD-606', 'BD-607']} -> refused
  BD-110 reaches BD-180 but cannot reach its own exit: {'not-reaching-own-exit': ['BD-110']} -> refused
  BD-400 removed from BD-180's shelving-record clause -> refused

R7 negative controls:
  BD-003 build-path disposition clause removed: ['BD-003'] -> refused
  BD-016 build-path disposition clause removed: ['BD-016'] -> refused
  a Depends-on cell emptied (a new source, one edge fewer): ['sources/sinks', 'totals'] -> refused
  a dropped edge: ['totals'] -> refused

§55.1 WPs 41 | draws-on mismatches (wp, listed-only, derived-only):
WPs without beads [] | bead WPs unknown []
BD ids cited in Part IX but missing []
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']

ALL OK
```

```text
$ RUST_LOG=error python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
defined=1872 referenced=1806 undefined=21 dup_in_K=0
  UNDEF AN-001             x1   lines [112]
  UNDEF BET-1              x2   lines [126, 3144]
  UNDEF BET-2              x1   lines [10340]
  UNDEF BET-7              x1   lines [12480]
  UNDEF G-FC-4             x2   lines [8433, 8435]
  UNDEF GF-1               x1   lines [107]
  UNDEF NL-1               x1   lines [90]
  UNDEF NL-4               x1   lines [1238]
  UNDEF NL-8               x1   lines [2078]
  UNDEF OPEN-GYM-1         x1   lines [4771]
  UNDEF OPEN-OWN-LAB       x4   lines [123, 7686, 12627, 12785]
  UNDEF OPEN-OWN-RIDER     x3   lines [124, 12627, 12792]
  UNDEF UA-1               x3   lines [15065, 15079, 15086]
  UNDEF UA-2               x3   lines [15066, 15069, 15077]
  UNDEF UA-3               x3   lines [15070, 15075, 15084]
  UNDEF UA-4               x2   lines [15073, 15077]
  UNDEF UA-5               x1   lines [15085]
  UNDEF UA-6               x1   lines [15074]
  UNDEF UA-7               x1   lines [15076]
  UNDEF UA-8               x1   lines [15078]
  UNDEF UA-9               x1   lines [15081]
beads=258 edges=693 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
```

PASS D1P FIX cod_f2 DONE
