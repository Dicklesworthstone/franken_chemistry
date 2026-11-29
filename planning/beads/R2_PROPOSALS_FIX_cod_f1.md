# Round-2 Phase C fixes by `cod_f1`

Source: [R2_PROPOSALS_VERIFY_cod_v1.md](R2_PROPOSALS_VERIFY_cod_v1.md). The records below quote each targeted replacement and each appended criterion. Unchanged text outside those spans was preserved. The plan-bead graph and issue IDs are unchanged.

The first changes were the plan edits for the released families and the families BD-068, BD-120, BD-142, BD-157 and BD-501, as directed. BD-125's completed family entry was already present in `ROUND_3_cc_p3.md` at line 92. Work on BD-172, BD-180, BD-188 and BD-189 is gated on their own family entries in `ROUND_3_cc_p1.md`. The installed `br list` rejects `--parent`. I used the parent-child dependents returned by `br show --json` and verified each child's parent before changing it. Every write used `RUST_LOG=error`, `--lock-timeout 60000` and the last read's `--if-unchanged` timestamp. Body files were passed through `--description-file`. Checklists were appended through `--add-acceptance`, with the previous items checked against read-back.

## H1 · Applied · R2P-003

**Plan §47.3.** Exact replacement.

Old

~~~text
The system holds no long-lived secrets: no credentials, signing keys or passwords. Wherever this plan calls a record
signed (a signed mapping, revocation, supersession, expiry, `RightsRecord` or check), it means attributed and
review-attested: an immutable content-addressed record carrying author, reviewer and rationale, refused without them;
a content address gives integrity, not identity (§47.7 rule 4), so under OPEN-OWN-100's cooperative default it is a
recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian
(§30.8; beads R2). Session capabilities (§29.3) are
~~~

New

~~~text
The system holds no long-lived secrets: no credentials, signing keys or passwords. Under OPEN-OWN-100's cooperative
default, when FrankenChemistry produces a signed record, the attestation is an immutable content-addressed record
carrying author, reviewer and rationale, refused without them (§30.8). A content address gives integrity without
authenticating an identity (§47.7 rule 4). Each record type retains its specified signer and reviewer requirements.
Independently authenticated external evidence and archive provenance follow §7.2 A3 and §27.3. Owner-channel
signatures follow the qualified strong-separation path in §47.7 (beads R2, Phase C). Session capabilities (§29.3) are
~~~

**BD-068.07** (`fc-bd-068-lyv.7`).

Old

~~~text
allowed or derived from a registered event. Per §47.3, which gives every signed record in the plan this reading (beads
R2; the system holds no signing keys), and §47.7 rule 4 (content addresses give integrity, not identity), under
OPEN-OWN-100's cooperative default nothing is accepted as an authenticated cryptographic signature. Out of scope: the
~~~

New

~~~text
allowed or derived from a registered event. §47.3 governs this suite-authored invalidation record under the cooperative
default. The system holds no signing keys, and the record's content address gives integrity without authenticating an
identity (§47.7 rule 4). The independent external provenance rules of §7.2 A3 and §27.3 still apply. Out of scope: the
~~~

Appended item 4

~~~text
- [ ] Supersedes only the signing scope in item 1: the suite-authored invalidation record under OPEN-OWN-100's cooperative default carries author, reviewer and rationale and is refused without them. Its content address gives integrity without authenticating an identity (§47.7 rule 4). The system holds no signing keys. Independently authenticated external evidence and archive provenance follow §7.2 A3 and §27.3.
~~~

BD-157.01 retains its test-only witness and production deny-all check. BD-157.03 already distinguishes the independent external archive holder. Neither needed a signing change.

## H2 · BD-501 hand-off · R2P-015

**Plan §56.5 BD-501.** Exact replacement.

Old

~~~text
run-order drift FPR 0.456 confounded vs 0.050 blocked, chamber design 0.252 vs 0.048, under CGR-80 envelopes
~~~

New

~~~text
run-order drift FPR 0.456 confounded vs 0.050 blocked, chamber design 0.252 vs 0.048, and the honest randomized complete-block design at nominal level over independent seeds, under CGR-80 envelopes
~~~

**BD-501** (`fc-bd-501-s1p3`).

Its verbatim Done-when received the same exact replacement as its §56 row.

Old

~~~text
its children run the planted worlds on simulated `fchem-vv` fixtures and expose the typed hook (BD-501.08), and the
close-out records the hand-off to BD-180.
~~~

New

~~~text
its children run the planted worlds on simulated `fchem-vv` fixtures and expose the typed hook (BD-501.08). The
close-out records the hand-off to BD-180, including the honest randomized complete-block nominal-level control
under CGR-80 over independent seeds.
~~~

Old

~~~text
   drift FPR 0.456 confounded vs 0.050 blocked, chamber design 0.252 vs 0.048, under CGR-80 envelopes": BD-501.05 (the
   BD-180 replay is a hand-off recorded in BD-501.10).
~~~

New

~~~text
   drift FPR 0.456 confounded vs 0.050 blocked, chamber design 0.252 vs 0.048, and the honest randomized complete-block
   design at nominal level over independent seeds, under CGR-80 envelopes": BD-501.05 (the BD-180 replay is a hand-off
   recorded in BD-501.10).
~~~

Appended item 4

~~~text
- [ ] Supersedes item 1's Shadow Lab replay scope: the Done-when now includes the honest randomized complete-block nominal-level control over independent seeds under CGR-80, in addition to the existing run-order drift and chamber-design fixtures. BD-501 closes on its own simulated evidence and records the BD-180 replay hand-off. Every other clause of item 1 remains required.
~~~

**BD-501.05** (`fc-bd-501-s1p3.5`).

Old

~~~text
beads R2): run-order drift FPR 0.456 confounded vs 0.050 blocked, chamber design 0.252 vs 0.048, under CGR-80
envelopes", the parent's planted-world OC property, and G-GYM-80 arms (a) and (d). The BD-180 replay is a hand-off
~~~

New

~~~text
beads R2): run-order drift FPR 0.456 confounded vs 0.050 blocked, chamber design 0.252 vs 0.048, and the honest
randomized complete-block design at nominal level over independent seeds, under CGR-80 envelopes", the parent's
planted-world OC property, and G-GYM-80 arms (a) and (d). The BD-180 replay is a hand-off
~~~

Old

~~~text
`fchem-vv` fixtures; BD-180 replays them through BD-167's Shadow Lab on BD-156's live seal chain (§56.5 BD-180; beads
R2). CGR-05 (§48.13): changing any statistical acceptance or power threshold requires OC requalification.
~~~

New

~~~text
`fchem-vv` fixtures. BD-180 replays both planted worlds and the honest randomized complete-block nominal-level
control over independent seeds through BD-167's Shadow Lab on BD-156's live seal chain (§56.5 BD-180; CGR-80;
beads R2). CGR-05 (§48.13): changing any statistical acceptance or power threshold requires OC requalification.
~~~

Its acceptance checklist was unchanged.

**BD-501.10** (`fc-bd-501-s1p3.10`).

Old

~~~text
3. Record the hand-off: "Shadow Lab replay of the G-GYM-80 planted worlds and the `ingest.observation` wiring: BD-180
   (BD-151, BD-167; beads R2)".
~~~

New

~~~text
3. Record the hand-off: "Shadow Lab replay of run-order drift, chamber design, the honest randomized complete-block
   nominal-level control over independent seeds under CGR-80, and the swapped-run `ingest.observation` wiring: BD-180
   (BD-151, BD-167; beads R2)".
~~~

Appended item 4

~~~text
- [ ] Supersedes the hand-off wording in item 1: at the closing revision the parent's verbatim Done-when holds on simulated `fchem-vv` fixtures. Cite the hand-off of run-order drift, chamber design, the honest randomized complete-block nominal-level control over independent seeds under CGR-80, and the swapped-run `ingest.observation` wiring to BD-180 (BD-151, BD-167), with closure on BD-501's own evidence.
~~~

### BD-501 Done-when survival

| Old clause | Result |
|---|---|
| Allocation, blocking, seeded run order, blinding, hierarchy, per-contrast deviation strategy and immutable deviations sealed with analysis | Verbatim, owned by .01–.02 |
| PD-183a sealing refusal and PD-183b pseudoreplication refusal | Verbatim, .03, .05 and .06 |
| Split-plot dimensions and T × F, chamber df and variance floor, refusal below chamber level, subplot df | Verbatim, .03 and .06 |
| Both ED-22 power examples, per-contrast df and nested feasible-set property | Verbatim, .03, .04 and .06 |
| Run-order drift and chamber design FPRs with CGR-80 and Shadow Lab replay | Both figures and replay survive. The distinct nominal-level control is explicit in .05 and in the .10 hand-off |
| Sealed lab sheet, coded assignments and refusal without the plan | Verbatim, .07 |
| Two strategies, PD-484, immutable deviations, RMSE 1.0 and 0.0, full enrollment and the unmeasured swap refusal | Verbatim, .08 |
| Shadow ingestion and replay at BD-180 using BD-151 and BD-167 | Verbatim in the plan, .08 and .10 identify the owner without making BD-501 wait |
| Chamber-aging e2e seal and replay, JSON-lines records and BD-164 consuming the hierarchy | Verbatim, .09 |

## M1 · Applied · R2P-008

The §56.4 row and container's verbatim Done-when already named both close forms. This fix is to branch evidence and the live successor of archived item 6.

**BD-120** (`fc-bd-120-h2g`).

Old

~~~text
KILL-RUNG-04 `UNMEASURED-KILLED` with status `OperationallyBlocked` if no pilot sampler passed BD-402 (§56.7 rule 5);
~~~

New

~~~text
KILL-RUNG-04 `UNMEASURED-KILLED` with status `OperationallyBlocked` if no pilot sampler passed BD-402 or if BD-072
recorded the OPEN-RUNG-17 default and the operator has not confirmed by G-RUNG-07's month-6 end (§56.7 rule 5);
~~~

Old

~~~text
  `OperationallyBlocked` KILL-RUNG-04 record citing BD-402's verdicts, or the no-runner `Unavailable` record with the
  dated KILL-RUNG-04 disposition and BD-183's host-availability record.
~~~

New

~~~text
  `OperationallyBlocked` KILL-RUNG-04 record citing either BD-402's no-passing-sampler verdict or BD-072's recorded
  OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's month-6 end, or the no-runner `Unavailable`
  record with the dated KILL-RUNG-04 disposition and BD-183's host-availability record.
~~~

Appended item 4

~~~text
- [ ] Clarifies item 3 for the OperationallyBlocked form: BD-120.11 cites the `OperationallyBlocked` KILL-RUNG-04 record citing either BD-402's no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's month-6 end in the close reason. The run-receipt and distinct no-runner forms still apply on their own branches.
~~~

**BD-120.07** (`fc-bd-120-h2g.7`).

Old

~~~text
the no-runner record shape, the parent's outcome states, and acceptance item 6 ("KILL-RUNG-04 status recorded:
MEASURED-MISS only on a measured BET-09 miss; UNMEASURED-KILLED with OperationallyBlocked if no pilot sampler passed
BD-402, never BET-09's measured miss").
~~~

New

~~~text
the no-runner record shape, the parent's outcome states, and the superseding criterion for archived parent item 6:
`MEASURED-MISS` only on a measured BET-09 miss. `UNMEASURED-KILLED` with `OperationallyBlocked` cites either BD-402's
no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's
month-6 end.
~~~

Old

~~~text
   citing BD-402's verdicts or BD-072's record.
~~~

New

~~~text
   citing either BD-402's no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of
   confirmation at G-RUNG-07's month-6 end.
~~~

Old

~~~text
| No pilot sampler passed BD-402 | KILL-RUNG-04 `UNMEASURED-KILLED`, `OperationallyBlocked` |
~~~

New

~~~text
| No pilot sampler passed BD-402 | KILL-RUNG-04 `UNMEASURED-KILLED`, `OperationallyBlocked`, citing BD-402's no-passing-sampler verdict |
| BD-072 recorded the OPEN-RUNG-17 default and no confirmation exists at G-RUNG-07's month-6 end, even with a passing sampler | KILL-RUNG-04 `UNMEASURED-KILLED`, `OperationallyBlocked`, citing the recorded default and absence of confirmation |
~~~

Old

~~~text
- Test names and passing log with digest; the combination property output.
~~~

New

~~~text
- Test names and passing log with digest; the combination property output.
- The `OperationallyBlocked` KILL-RUNG-04 record cites either BD-402's no-passing-sampler verdict or BD-072's recorded
  OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's month-6 end.
~~~

Appended item 4

~~~text
- [ ] Supersedes the OperationallyBlocked evidence wording in item 1 and archived parent item 6: record the `OperationallyBlocked` KILL-RUNG-04 record citing either BD-402's no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's month-6 end. A passing sampler does not override absent confirmation. MEASURED-MISS requires a measured BET-09 miss, and the dated no-runner Unavailable form remains distinct.
~~~

**BD-120.10** (`fc-bd-120-h2g.10`).

Old

~~~text
citing BD-402's verdicts, or the no-runner `Unavailable` record with the dated KILL-RUNG-04 disposition and BD-183's
host-availability record"
~~~

New

~~~text
citing either BD-402's no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of
confirmation at G-RUNG-07's month-6 end, or the no-runner `Unavailable` record with the dated KILL-RUNG-04 disposition
and BD-183's host-availability record"
~~~

Old

~~~text
- The record and the KILL-RUNG-04 entry with their digests.
~~~

New

~~~text
- The record and the KILL-RUNG-04 entry with their digests. For `OperationallyBlocked`, the branch evidence cites
  either BD-402's no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of confirmation
  at G-RUNG-07's month-6 end.
~~~

Appended item 4

~~~text
- [ ] Clarifies the branch record cited by item 1: it can be the `OperationallyBlocked` KILL-RUNG-04 record citing either BD-402's no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's month-6 end.
~~~

**BD-120.11** (`fc-bd-120-h2g.11`).

Old

~~~text
  `OperationallyBlocked` KILL-RUNG-04 record citing BD-402's verdicts, or the no-runner `Unavailable` record with the
  dated KILL-RUNG-04 disposition and BD-183's host-availability record.
~~~

New

~~~text
  `OperationallyBlocked` KILL-RUNG-04 record citing either BD-402's no-passing-sampler verdict or BD-072's recorded
  OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's month-6 end, or the no-runner `Unavailable`
  record with the dated KILL-RUNG-04 disposition and BD-183's host-availability record.
~~~

Appended item 4

~~~text
- [ ] Clarifies the branch evidence in item 1: the close reason cites the `OperationallyBlocked` KILL-RUNG-04 record citing either BD-402's no-passing-sampler verdict or BD-072's recorded OPEN-RUNG-17 default and the absence of confirmation at G-RUNG-07's month-6 end when that branch applies. The independent run and no-runner evidence requirements still govern their branches.
~~~

## M2 · Applied · R2P-007

Released by `ROUND_3_cc_p3.md:92`. The plan row and parent evidence already assigned the execution record to BD-136. The archived item 8 is superseded in the live close-out child.

**BD-125.12** (`fc-bd-125-6fz.12`).

Old

~~~text
evidence. Delivers acceptance items 1 and 8 ("Close reason names the G-DATA-09 record, the seal hash, the
attempt-policy record and the CG2-02 record (CGR-08)"; see the Corrections paragraph in the parent's Decomposition).
~~~

New

~~~text
evidence. Delivers acceptance item 1 and supersedes archived parent item 8: "Close reason names the G-DATA-09
record, the seal hash, the attempt-policy record and the sealed item 4 oracle-fixture hashes (CGR-08). BD-136 cites
the later CG2-02 execution record."
~~~

Old

~~~text
5. In place of a CG2-02 record, name the sealed item 4 fixture set and its hashes (BD-125.04) and state that the
   G-VV-CG2-02 record is BD-136's; never cite a CG2-02 pass (§56.0 rule 1; the Corrections paragraph).
~~~

New

~~~text
5. Name the sealed item 4 oracle-fixture hashes (BD-125.04). BD-136 cites the later CG2-02 execution record.
   This close reason cites the fixture hashes under §56.0 rule 1.
~~~

Old

~~~text
Every sibling's failure modes apply; the close-out adds one: a close reason citing a CG2-02 pass keeps the parent
open.
~~~

New

~~~text
Every sibling's failure modes apply. A close reason that cites the downstream CG2-02 execution record or omits the
sealed item 4 oracle-fixture hashes keeps the parent open.
~~~

Old

~~~text
attempt-policy record and the sealed item 4 fixture set, and cites no CG2-02 pass.
~~~

New

~~~text
attempt-policy record and the sealed item 4 oracle-fixture hashes (CGR-08). BD-136 cites the later CG2-02 execution
record.
~~~

Appended item 4

~~~text
- [ ] Supersedes the close-reason clause in item 1 and archived parent item 8: close reason names the G-DATA-09 record (ledger entry when BD-084 closes), the seal hash, the attempt-policy record and the sealed item 4 oracle-fixture hashes (CGR-08). BD-136 cites the later CG2-02 execution record.
~~~

### BD-125.12 Done-when survival

| Old clause | Result |
|---|---|
| All sibling checks at one closing revision through rch under RULE 1.1 | Verbatim |
| Each parent Done-when clause matched to evidence | Verbatim |
| G-DATA-09 and the ledger timing, seal hash, attempt policy | Verbatim |
| Sealed item 4 fixture set | Names its sealed oracle-fixture hashes explicitly |
| Close reason cites no CG2-02 pass | Precludes citing the execution record at all. BD-136 cites it later |

## M3 · Applied · R2P-010

**Plan §54.3 Acceptance.** Exact replacement.

Old

~~~text
G-CLM-100 (BD-608; OS arm after OPEN-OWN-100), G-SUB-104's M1 arms (BD-084, BD-675, BD-607, BD-608; beads R2).
~~~

New

~~~text
G-CLM-100 (BD-608, with the OS arm only after OPEN-OWN-100 chooses strong separation), G-SUB-104's M1 write/recovery arm (BD-084) and restore arm (BD-675, extended by BD-607 and BD-608, or BD-675's recorded restore deferral under §29.7; beads R2).
~~~

BD-142's §56.4 row and container quote already carried the strong-separation and restore conditions.

**BD-142.07** (`fc-bd-142-vjyv.7`).

Old

~~~text
2. G-CLM-100: record the cooperative arm, with the OS arm deferred (owner BD-608, condition: OPEN-OWN-100 chooses
   strong separation), never PASS.
~~~

New

~~~text
2. G-CLM-100: cite BD-608's applicable arm. Under the cooperative default, record the cooperative arm and record the
   OS arm deferred. After OPEN-OWN-100 chooses strong separation, cite BD-608's OS-arm result. A deferred arm never
   reads PASS.
~~~

Appended item 4

~~~text
- [ ] Supersedes only the OS-arm wording in items 1 and 2: defer the OS arm under the cooperative default and record BD-608's actual OS-arm result only after OPEN-OWN-100 chooses strong separation. Deferred is never PASS. These records stay outside the wedge rows.
~~~

**BD-142.11** (`fc-bd-142-vjyv.11`).

Old

~~~text
1. Cite G-SUB-104's M1 arms from their owners by hash:
   - BD-084's write/recovery arm;
~~~

New

~~~text
1. Cite G-SUB-104's M1 arms from their owners by hash:
   - BD-084's write/recovery arm, including when the restore arm is deferred;
~~~

Old

~~~text
3. **Any arm absent, or BD-675 in its deferred form:** record the fence as still in force. List each missing arm, or
~~~

New

~~~text
3. **Any arm absent, or BD-675 in its deferred form:** record the fence as still in force. Cite BD-675's recorded
   §29.7 restore deferral when it applies. List each missing arm, or
~~~

Appended item 4

~~~text
- [ ] Clarifies the deferral in item 1: cite BD-084's M1 write/recovery receipt on either restore disposition. Cite the BD-675 restore record and its BD-607/608 extensions, or BD-675's recorded §29.7 restore deferral with the fence still in force. These are M1 gate records outside the wedge rows.
~~~

## L1 · Applied · R2P-015

The stale archived Scope line was “wired through `ingest.observation` on Shadow Lab once `BD-151` and `BD-167` land.” The live child already identified the common descendant. Its exact new ownership sentence and the related H2 cross-reference are below. The plan's wiring clause already named BD-180.

**BD-501.08** (`fc-bd-501-s1p3.8`).

Old

~~~text
**Shadow Lab wiring order (resolved, beads R2):** BD-501 precedes BD-151 and BD-167 in table order (neither is an
ancestor). The replay sits at their common descendant BD-180, whose Done-when reruns BD-167's Shadow round trip on
BD-156's live seal chain with these planted-world arms replayed through it. BD-501 tests the full contract on
~~~

New

~~~text
**Shadow Lab wiring order (beads R2, Phase C):** The swapped-runs fixture is wired through `ingest.observation` on
BD-167's Shadow Lab at BD-180 (uses BD-151 and BD-167; beads R2). BD-180 reruns it on BD-156's live seal chain with
the run-order drift and chamber-design cases and the honest randomized complete-block nominal-level control over
independent seeds under CGR-80. BD-501 tests the full contract on
~~~

Its acceptance checklist was unchanged.

## L2 · Applied · R2P-019

**Plan §27.3 G-GYM-09.** Exact replacement.

Old

~~~text
refuse DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`; beads R2)
~~~

New

~~~text
refuse DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element; beads R2)
~~~

§50.2's full gate row and the refusal code are unchanged.

**BD-157.04** (`fc-bd-157-zgfm.4`).

Old

~~~text
DUR4 refusal code (resolved, beads R2; R2P-019): §50.2 G-GYM-09 names `FCHEM-DUR-INSUFFICIENT-UNITS`, since without a
§9.6 enrollment roster and ascertainment design no unit counts toward DUR4 (§7.6, §29.6); no default is in force.
~~~

New

~~~text
DUR4 refusal (beads R2; R2P-019): §27.3 and §50.2 G-GYM-09 require `FCHEM-DUR-INSUFFICIENT-UNITS` naming the missing
§9.6 element. Without a §9.6 enrollment roster and ascertainment design no unit counts toward DUR4 (§7.6, §29.6);
no default is in force.
~~~

Old

~~~text
retrospective cohort without §9.6 enrollment and ascertainment design refuses DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`).
~~~

New

~~~text
retrospective cohort without §9.6 enrollment and ascertainment design refuses DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`,
  naming the missing §9.6 element).
~~~

Its acceptance checklist was unchanged.

**BD-157.06** (`fc-bd-157-zgfm.6`).

Old

~~~text
| Exposure and DUR4 | Exposed public benchmark promoted as blind novelty; retrospective cohort without §9.6 design admitted to DUR4 | Both refused with their codes |
~~~

New

~~~text
| Exposure and DUR4 | Exposed public benchmark promoted as blind novelty; retrospective cohort without §9.6 design admitted to DUR4 | Both refused with their codes. The DUR4 refusal is `FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element. |
~~~

Appended item 5

~~~text
- [ ] Supersedes only the DUR4 arm wording in item 1: a retrospective cohort lacking §9.6 enrollment and ascertainment design offered for DUR4 refuses `FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element (§27.3 and §50.2 G-GYM-09). The other planted cases and their refusal checks remain required.
~~~

## Initial batch checker results

Checked after the first five families and before BD-125. `check_plan_ids.py` reported the existing 21 provenance references, no duplicate Appendix K rows, cycles or topological violations. `check_beads_dag.py` returned `ALL OK` with 75/75 projections. `verify` returned `VERIFY OK` for 3,052 issues and 689 plan-bead edges. `lint` passed 258/258 plan beads with zero hierarchy problems.

### Initial batch follow-up checks

**BD-120.07** (`fc-bd-120-h2g.7`).

Old

~~~text
  `OperationallyBlocked` (no sampler), `OperationallyBlocked` (OPEN-RUNG-17 at month 6), `Unavailable` (no host).
~~~

New

~~~text
  `OperationallyBlocked` (no sampler), `OperationallyBlocked` (OPEN-RUNG-17 still unconfirmed at month 6 even with
  a BD-402-passed sampler), `Unavailable` (no host).
~~~

Its acceptance checklist was unchanged.

**BD-142.07** (`fc-bd-142-vjyv.7`).

Old

~~~text
- **Not wedge rows:** none is counted among rows 1–9.
~~~

New

~~~text
- **Not wedge rows:** none is counted among rows 1–9.
- **OS arm:** under the cooperative default the OS arm is deferred. On a recorded strong-separation choice, the
  record cites BD-608's OS-arm result.
~~~

Old

~~~text
Each listed M1 gate outside the wedge rows is recorded from its owner's record, in its own section, with none counted
as a wedge row and G-CLM-100's OS arm deferred. The checks pass.
~~~

New

~~~text
Each listed M1 gate outside the wedge rows is recorded from its owner's record, in its own section, with none counted
as a wedge row. G-CLM-100's OS arm is deferred under the cooperative default, and BD-608's OS-arm result is cited only
when OPEN-OWN-100 chooses strong separation. The checks pass.
~~~

Its acceptance checklist was unchanged.

#### BD-142.07 Done-when survival

| Old clause | Result |
|---|---|
| Record every listed M1 gate from its owner | Verbatim |
| Keep the section separate and count no gate as a wedge row | Verbatim |
| G-CLM-100 OS-arm deferral | Explicit under cooperative custody. After a strong-separation choice, cite the OS-arm result instead |
| Check passes | Verbatim, with both OS-arm dispositions covered in the e2e check |

## H4 · BD-188 hand-off · R2P-018

Released by `ROUND_3_cc_p1.md:420`.

**Plan §56.5 BD-188.** Exact replacement.

Old

~~~text
(or with declared constraints; beads R1), the values BD-189's `g-rung-15.toml` freezes (beads R2);
~~~

New

~~~text
(or with declared constraints; beads R1); BD-189 qualifies the frozen values before timing (beads R2);
~~~

**BD-188** (`fc-bd-188-4gc3`).

Its verbatim Done-when received the same exact replacement as its §56 row.

Old

~~~text
  energy-drift control passing at the declared timestep (the one BD-189 freezes), the C1 and C2 mode tests, all green
  through rch at the closing revision.
~~~

New

~~~text
  energy-drift control passing at the locally declared timestep and constraint set, and the C1 and C2 mode tests, all
  green through rch at the closing revision. BD-189 qualifies the frozen values before timing.
~~~

Old

~~~text
   (or with declared constraints; beads R1), the values BD-189's `g-rung-15.toml` freezes (beads R2)": BD-188.07.
~~~

New

~~~text
   (or with declared constraints; beads R1)": BD-188.07. BD-189 qualifies the frozen values before timing (beads R2).
~~~

Appended item 4

~~~text
- [ ] Supersedes item 1's drift-control hand-off: PD-28 fails and the energy-drift control passes at the locally declared timestep without bond constraints or with declared constraints. BD-189 qualifies the frozen values before timing. All other clauses of item 1 remain required.
~~~

**BD-188.07** (`fc-bd-188-4gc3.7`).

Old

~~~text
declared in the probe configuration without bond constraints (or with declared constraints; beads R1), the values
BD-189's `g-rung-15.toml` freezes (beads R2)", the drift-control seam, and the failure-mode rows "Pair force violating
~~~

New

~~~text
declared in the probe configuration without bond constraints (or with declared constraints; beads R1)". BD-189
qualifies the frozen values before timing (beads R2). This child owns the failure-mode rows "Pair force violating
~~~

Old

~~~text
there; BD-189's freeze is bound to those values ("equal to those BD-188's energy-drift control passed at, else that
control reruns at the frozen values before any timed run"). The energy-drift bound has no OPEN item [U]; default:
~~~

New

~~~text
there. BD-189 qualifies the frozen values before timing using a passing control on the frozen timestep and constraint
set, with a passing rerun when those values differ. The energy-drift bound has no OPEN item [U]; default:
~~~

Appended item 5

~~~text
- [ ] Supersedes item 2's final-value assumption: the NVE energy-drift control passes the previously declared drift bound at this child's declared timestep and constraint set, unconstrained or with declared constraints. This child closes on its local evidence. BD-189 qualifies the frozen values with a prior pass covering those values or a passing frozen-value rerun before timing.
~~~

**BD-188.10** (`fc-bd-188-4gc3.10`).

Old

~~~text
> configuration without bond constraints (or with declared constraints; beads R1), the values BD-189's
> `g-rung-15.toml` freezes (beads R2); metamorphic: a rigid translation and rotation leave energies and relative
> forces unchanged; JSON-lines log; `check-schedule` still shows ≤ 2 probes and no crate dependent (R1 review)
~~~

New

~~~text
> configuration without bond constraints (or with declared constraints; beads R1); BD-189 qualifies the frozen values
> before timing (beads R2); metamorphic: a rigid translation and rotation leave energies and relative forces unchanged;
> JSON-lines log; `check-schedule` still shows ≤ 2 probes and no crate dependent (R1 review)
~~~

Old

~~~text
  energy-drift control passing at the declared timestep (the one BD-189 freezes), the C1 and C2 mode tests, all green
  through rch at the closing revision.
~~~

New

~~~text
  energy-drift control passing at the locally declared timestep and constraint set, and the C1 and C2 mode tests, all
  green through rch at the closing revision. BD-189 qualifies the frozen values before timing.
~~~

Its acceptance checklist was unchanged.

### BD-188 Done-when survival

| Old clause | Result |
|---|---|
| Off-graph ADR-016.8 and no added probe | Verbatim |
| Bonds, angles, torsions, electrostatics with reciprocal part or declared cutoff, and dev-only force field | Verbatim |
| Finite-difference unit tests per force term | Verbatim |
| Fixed-partition C2 and independent-decomposition C1 for BET-18 | Verbatim |
| PD-28 fails and energy drift passes at the declared local timestep and constraint set | Verbatim, with unconstrained and declared-constraint options intact |
| BD-189 owns the frozen values | Reporting the downstream freeze becomes an explicit downstream qualification hand-off |
| Rigid translations/rotations, JSON-lines and the ≤ 2-probe/no crate dependent check | Verbatim |

## H4 · BD-189 timing guard · Applied · R2P-018

Released by `ROUND_3_cc_p1.md:428`. Both directions are now explicit. In the negative fixture the original tuple has a passing record, the frozen tuple differs and its rerun fails or is missing. The test checks no launch and no eligible receipt.

**Plan §56.5 BD-189.** Exact replacement.

Old

~~~text
timestep (with any constraint set; equal to those BD-188's energy-drift control passed at, else that control reruns at the frozen values before any timed run; beads R2)
~~~

New

~~~text
timestep (with any constraint set, covered by BD-188's passing energy-drift control, or by a passing rerun of that control at the frozen values before any timed run; beads R2)
~~~

**BD-189** (`fc-bd-189-ryba`).

Its verbatim Done-when received the same exact replacement as its §56 row.

Old

~~~text
   all-atom system, timestep (with any constraint set; equal to those BD-188's energy-drift control passed at, else
   that control reruns at the frozen values before any timed run; beads R2), bonded and long-range terms, setup and
~~~

New

~~~text
   all-atom system, timestep (with any constraint set, covered by BD-188's passing energy-drift control, or by a
   passing rerun of that control at the frozen values before any timed run; beads R2), bonded and long-range terms,
   setup and
~~~

Appended item 4

~~~text
- [ ] Supersedes item 1's timestep and constraint condition: before timing, the frozen values must be covered by BD-188's passing energy-drift control or by a passing rerun at those frozen values. Failed or missing required rerun keeps timing disabled. All other clauses of item 1 remain required.
~~~

**BD-189.01** (`fc-bd-189-ryba.1`).

Old

~~~text
   before any timed run (the Done-when's "else that control reruns" branch; BD-189.02 enforces it).
~~~

New

~~~text
   before any timed run. A missing or failed rerun leaves timing disabled (BD-189.02 enforces this guard).
~~~

Appended item 4

~~~text
- [ ] Supersedes the timestep and constraint wording in item 1: the frozen values must be covered by BD-188's passing energy-drift control or a passing rerun at the frozen values before timing. Item 3's consistency checks and all other freeze elements remain required.
~~~

**BD-189.02** (`fc-bd-189-ryba.2`).

Old

~~~text
Delivers "its BLAKE3 is in the receipt", the timestep clause "equal to those BD-188's energy-drift control passed at,
else that control reruns at the frozen values before any timed run; beads R2", the post-freeze half of "a
~~~

New

~~~text
Delivers "its BLAKE3 is in the receipt", the timestep clause "with any constraint set, covered by BD-188's passing
energy-drift control, or by a passing rerun of that control at the frozen values before any timed run; beads R2", the
post-freeze half of "a
~~~

Old

~~~text
2. Compare with the frozen hash and with BD-188's last-passed drift values.
~~~

New

~~~text
2. Compare with the frozen hash and BD-188's passing drift-control values. If the passing record does not cover the
   frozen timestep and constraint set, require a passing rerun on those exact frozen values before starting any
   timed run. A failed or missing required rerun denies timing and produces no eligible timing receipt.
~~~

Old

~~~text
- Drift-control timestep: the runner refuses a timed run whose frozen timestep or constraint set differs from the one
  BD-188's drift control last passed at, until that control reruns on the frozen case (beads R2).
- Honest direction of that guard: after a recorded drift-control rerun passing at the frozen values, the runner
  admits the timed run; a failed rerun keeps it refused.
~~~

New

~~~text
- Drift-control guard: give the runner a passing BD-188.07 result for the original tuple and a distinct frozen tuple.
  With the required rerun missing, or present with a failing result at the frozen values, the runner refuses to
  launch and produces no eligible timing receipt. Cover a changed timestep and a changed constraint set.
- Honest direction: reuse a passing control that covers the exact frozen values, or supply a recorded passing rerun
  at the distinct frozen values. The timing guard admits the case when the existing hash and host checks also hold.
~~~

Old

~~~text
- A failing run prints the expected and actual hash.
~~~

New

~~~text
- A failing run prints the expected and actual hash, the frozen timestep and constraint set, and the control result
  or its absence.
~~~

Old

~~~text
| Case changed after the freeze | Earlier receipts do not count for the changed case |
~~~

New

~~~text
| Case changed after the freeze | Earlier receipts do not count for the changed case |
| Frozen values differ from the previous passing tuple and the required rerun is missing or fails | Refuse timing. No eligible timing receipt |
~~~

Old

~~~text
Both guards refuse as stated.
~~~

New

~~~text
Both guards refuse as stated. Timing requires a passing drift control on the exact frozen timestep and constraint set.
A failed or missing required rerun produces no launch or eligible timing receipt.
~~~

Appended item 5

~~~text
- [ ] Supersedes item 2's rerun condition: the runner requires a passing control on the exact frozen timestep and constraint set, from BD-188 or a passing frozen-value rerun. The original tuple passing while a distinct frozen tuple fails, or has no rerun, denies launch and yields no eligible timing receipt. Item 1's file/hash checks and item 4's honest direction remain required.
~~~

**BD-189.10** (`fc-bd-189-ryba.10`).

Old

~~~text
> system, timestep (with any constraint set; equal to those BD-188's energy-drift control passed at, else that control
> reruns at the frozen values before any timed run; beads R2), bonded and long-range terms, setup and equilibration
~~~

New

~~~text
> system, timestep (with any constraint set, covered by BD-188's passing energy-drift control, or by a passing rerun
> of that control at the frozen values before any timed run; beads R2), bonded and long-range terms, setup and equilibration
~~~

Old

~~~text
- The committed `probes/w7-md-pilot/g-rung-15.toml` and its BLAKE3.
~~~

New

~~~text
- The committed `probes/w7-md-pilot/g-rung-15.toml` and its BLAKE3. For live timing, the passing energy-drift control
  on the exact frozen timestep and constraint set, with a passing rerun cited when required.
~~~

Appended item 4

~~~text
- [ ] Clarifies the live receipt in item 1: cite BD-188's passing control on the exact frozen timestep and constraint set or the passing frozen-value rerun before timing. The No-runner record and all other receipt checks remain required under their applicable forms.
~~~

### BD-189 Done-when survival

| Old clause | Result |
|---|---|
| Freeze before timing in `g-rung-15.toml`, named ~30,000-atom case | Verbatim |
| Timestep and any constraint set pinned to prior drift evidence or a frozen-value rerun | Prior pass still applies when it covers the frozen values. A required rerun must pass |
| Bonded and long-range terms, untimed setup/equilibration, compiled config, BD-606 host and BLAKE3 | Verbatim |
| One capped production run, production ns and scope/resource receipts | Verbatim |
| Separate C2/C1 receipts, BET-18 and conditional reuse of the production run | Verbatim |
| Cap-stop yields no eligible receipt and PD-550 rejects changed freeze or substitute receipts | Verbatim |
| No-runner Unavailable, month-12 close on no eligible receipt, BD-174 UNMEASURED-KILLED | Verbatim |

### BD-189.02 Done-when survival

| Old clause | Result |
|---|---|
| File/commit/hash guard refuses as stated | Verbatim, including changed-case ineligibility |
| Drift-control guard refuses as stated | The qualifying prior pass or rerun must match the frozen timestep and constraint set. A failed or missing required rerun neither launches timing nor yields an eligible receipt |

## H3 · Applied · R2P-016

Released by `ROUND_3_cc_p1.md:436`. The BD-506 rerun is a separate condition after the slot fallback. The integration test fails if the discrimination step is missing from any form.

**Plan §56.5 BD-172.** Exact replacement.

Old

~~~text
inside the stage (§56.0 rule 3), and BD-506's J-B-05 discrimination step rerun inside it (beads R2), or, as its **shelved-input form** (BD-403 or BD-404 shelved; §56.7 item 5; R4 review), that slot measured-only with its refusals (KILL-DUR-61's or KILL-DUR-60's fallback);
~~~

New

~~~text
inside the stage (§56.0 rule 3), or, as its **shelved-input form** (BD-403 or BD-404 shelved; §56.7 item 5; R4 review), that slot measured-only with its refusals (KILL-DUR-61's or KILL-DUR-60's fallback); BD-506's J-B-05 discrimination step rerun inside the journey in both ordinary and shelved-input forms (beads R2);
~~~

**BD-172** (`fc-bd-172-ecl2`).

Its verbatim Done-when received the same exact replacement as its §56 row.

Old

~~~text
| "and BD-506's J-B-05 discrimination step rerun inside it (beads R2)" | BD-172.03, BD-506 |
~~~

New

~~~text
| "BD-506's J-B-05 discrimination step rerun inside the journey in both ordinary and shelved-input forms (beads R2)" | BD-172.03, BD-506 |
~~~

Old

~~~text
5. "and BD-506's J-B-05 discrimination step rerun inside it (beads R2)": BD-172.06.
6. "or, as its **shelved-input form** (BD-403 or BD-404 shelved; §56.7 item 5; R4 review), that slot measured-only
   with its refusals (KILL-DUR-61's or KILL-DUR-60's fallback)": BD-172.04, BD-172.05.
~~~

New

~~~text
5. "or, as its **shelved-input form** (BD-403 or BD-404 shelved; §56.7 item 5; R4 review), that slot measured-only
   with its refusals (KILL-DUR-61's or KILL-DUR-60's fallback)": BD-172.04, BD-172.05.
6. "BD-506's J-B-05 discrimination step rerun inside the journey in both ordinary and shelved-input forms (beads R2)":
   BD-172.06 and BD-172.11.
~~~

Appended item 4

~~~text
- [ ] Supersedes the position and scope of item 1's BD-506 rerun clause: BD-506's J-B-05 discrimination step rerun inside the journey in both ordinary and shelved-input forms (beads R2). Shelving BD-403 or BD-404 changes only its measured-only slot and associated refusals. All other clauses of item 1 remain required.
~~~

**BD-172.06** (`fc-bd-172-ecl2.6`).

Old

~~~text
Delivers "and BD-506's J-B-05 discrimination step rerun inside it (beads R2)".
~~~

New

~~~text
Delivers "BD-506's J-B-05 discrimination step rerun inside the journey in both ordinary and shelved-input forms
(beads R2)".
~~~

Old

~~~text
1. Call BD-506's step on the stage state.
~~~

New

~~~text
1. Call BD-506's step on the stage state in every ordinary or shelved-input J-B-05 run. The measured-only fallback
   for either BD-403 or BD-404 changes that slot and leaves this step active.
~~~

Old

~~~text
The step reruns and logs inside the journey.
~~~

New

~~~text
The step reruns and logs inside the ordinary journey and each of the three shelved-input forms.
~~~

Appended item 4

~~~text
- [ ] Supersedes item 1's form wording: rerun BD-506's J-B-05 discrimination step inside the ordinary journey and all three shelved-input forms, checking its structural classes, confusion graph, incremental information and best next action (G-GYM-82, §56.0 rule 3).
~~~

**BD-172.11** (`fc-bd-172-ecl2.11`).

Old

~~~text
1. Run the journey in each of the four modes.
~~~

New

~~~text
1. Run the journey in each of the four modes. Require the BD-506 step's outputs and stage log from BD-172.06 in
   each mode, including cases with either or both slots shelved.
~~~

Old

~~~text
| A mode fails or a digest changes outside its slot | E2E fails |
~~~

New

~~~text
| A mode fails or a digest changes outside its slot | E2E fails |
| A shelved-input run skips BD-506's discrimination step | E2E fails |
~~~

Old

~~~text
All four modes run with complete logs and the metamorphic checks hold.
~~~

New

~~~text
All four modes run with complete logs and BD-506's discrimination step present in each. The metamorphic checks hold.
~~~

Appended item 5

~~~text
- [ ] Clarifies item 1: check BD-506's discrimination outputs and stage log in every ordinary or shelved-input run, including when both slots are shelved. Missing the step fails the e2e. All other journey checks in item 1 remain required.
~~~

**BD-172.13** (`fc-bd-172-ecl2.13`).

Old

~~~text
> stage (§56.0 rule 3), and BD-506's J-B-05 discrimination step rerun inside it (beads R2), or, as its **shelved-input
> form** (BD-403 or BD-404 shelved; §56.7 item 5; R4 review), that slot measured-only with its refusals (KILL-DUR-61's
> or KILL-DUR-60's fallback); `FCHEM-DUR-MECHANISM-UNRANKED` before marker data; 100 % of planted "N-year" queries
~~~

New

~~~text
> stage (§56.0 rule 3), or, as its **shelved-input form** (BD-403 or BD-404 shelved; §56.7 item 5; R4 review), that slot
> measured-only with its refusals (KILL-DUR-61's or KILL-DUR-60's fallback); BD-506's J-B-05 discrimination step rerun
> inside the journey in both ordinary and shelved-input forms (beads R2); `FCHEM-DUR-MECHANISM-UNRANKED` before marker
> data; 100 % of planted "N-year" queries
~~~

Old

~~~text
  active and shelved-input (`BD-403`/`BD-404`) paths, `FCHEM-DUR-MECHANISM-UNRANKED`, 100% MR47 `[402]` battery, and
~~~

New

~~~text
  active and shelved-input (`BD-403`/`BD-404`) paths with BD-506's discrimination step logged in each,
  `FCHEM-DUR-MECHANISM-UNRANKED`, 100% MR47 `[402]` battery, and
~~~

Appended item 5

~~~text
- [ ] Clarifies the parent Done-when rerun in item 1: the closing evidence cites BD-506's discrimination step in the ordinary and all three shelved-input journey logs, while preserving the slot-specific measured-only fallback records.
~~~

### BD-172 Done-when survival

| Old clause | Result |
|---|---|
| Ordered histories including light and cleaner-wipe segments | Verbatim |
| BD-190 migration, BD-352 swelling, BD-354 transition ledger and the surface slot | Verbatim |
| Active BD-403 and BD-404 results, PROT-AGE-60 and in-stage reruns | Verbatim |
| Shelved-input slot measured-only and its two KILL-DUR fallback/refusal routes | Verbatim |
| BD-506 rerun | Moved after the slot alternatives. Required in ordinary and shelved-input J-B-05 |
| `FCHEM-DUR-MECHANISM-UNRANKED` before marker data | Verbatim |
| 100 % of planted "N-year" qualification requests refuse [402] | Verbatim |
| BD-504 ConditionalPrognosis and L1 forecast binding to BD-156's live §10.1 seal | Verbatim |

### BD-172.06 and BD-172.11 Done-when survival

| Child | Old clause | Result |
|---|---|---|
| BD-172.06 | Rerun and log inside the journey | Rerun and log in the ordinary and all three shelved-input forms |
| BD-172.11 | All four modes run with complete logs | Verbatim, with the discrimination step required in each log |
| BD-172.11 | Metamorphic checks hold | Verbatim |

## H2 · BD-180 live replay · Applied · R2P-015

Released by `ROUND_3_cc_p1.md:693`. The replay uses BD-501.05's registered seeds and OC entries and BD-501.08's swapped-run checks. BD-151, BD-156, BD-167 and BD-501 are ancestors of BD-180. The widest D-003 projection retains the recorded deferral when it gates BD-167.

**Plan §56.5 BD-180.** Exact replacement.

Old

~~~text
BD-501's planted-world arms (run-order drift, chamber design, swapped run) replayed through it
~~~

New

~~~text
BD-501's run-order drift, chamber design, honest randomized complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms replayed through it
~~~

**BD-180** (`fc-bd-180-i327`).

Its verbatim Done-when received the same exact replacement as its §56 row.

Old

~~~text
  8. The Shadow Lab rerun on BD-156's live seal chain with BD-501's planted-world arms replayed through it (log digest
     and G-DATA-10 record), or its deferral where the selected D-003 manifest gates BD-167 (beads R2).
~~~

New

~~~text
  8. The Shadow Lab rerun on BD-156's live seal chain with BD-501's run-order drift, chamber design, honest randomized
     complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms replayed through
     it (log digest and G-DATA-10 record), or its deferral where the selected D-003 manifest gates BD-167 (beads R2).
~~~

Old

~~~text
"BD-167's Shadow round trip rerun on BD-156's live seal chain, with BD-501's planted-world arms … replayed through it, recorded deferred only where the selected D-003 manifest gates BD-167"
~~~

New

~~~text
"BD-167's Shadow round trip rerun on BD-156's live seal chain … run-order drift, chamber design, honest randomized complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms … or recorded deferred only where the selected D-003 manifest gates BD-167"
~~~

Old

~~~text
8. "BD-167's Shadow round trip rerun on BD-156's live seal chain, with BD-501's planted-world arms (run-order drift,
   chamber design, swapped run) replayed through it, recorded deferred only where the selected D-003 manifest gates
   BD-167 (beads R2)": BD-180.05.
~~~

New

~~~text
8. "BD-167's Shadow round trip rerun on BD-156's live seal chain, with BD-501's run-order drift, chamber design,
   honest randomized complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms
   replayed through it, recorded deferred only where the selected D-003 manifest gates BD-167 (beads R2)": BD-180.05.
~~~

Appended item 4

~~~text
- [ ] Supersedes item 1's Shadow Lab replay scope and archived item 12: rerun BD-167 on BD-156's live seal chain and replay BD-501's run-order drift, chamber design, honest randomized complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms with the same assertions as BD-501. Retain SHADOW tags and ER-V refusal, JSON-lines evidence and D-003 deferral only when the manifest gates BD-167. All other clauses of item 1 remain required.
~~~

**BD-180.05** (`fc-bd-180-i327.5`).

Old

~~~text
Delivers the clause "BD-167's Shadow round trip rerun on BD-156's live seal chain, with BD-501's planted-world arms
(run-order drift, chamber design, swapped run) replayed through it, recorded deferred only where the selected D-003
manifest gates BD-167 (beads R2)" and the parent's Shadow Lab rerun and BD-501 replay check.
~~~

New

~~~text
Delivers the clause "BD-167's Shadow round trip rerun on BD-156's live seal chain, with BD-501's run-order drift,
chamber design, honest randomized complete-block nominal-level control over independent seeds under CGR-80, and
swapped-run arms replayed through it, recorded deferred only where the selected D-003 manifest gates BD-167 (beads
R2)" and the parent's Shadow Lab rerun and BD-501 replay check.
~~~

Old

~~~text
- **BD-501.05** (child of an ancestor): the registered seeds, the 20,000-run sizing and the two CGR-80 OC entries.
~~~

New

~~~text
- **BD-501.05** (child of an ancestor): the registered seeds, the 20,000-run sizing, the independent-seed nominal-level
  control and the two CGR-80 OC entries.
- **BD-501.08** (child of an ancestor): the swapped-run fixture, the sealed strategies, and the PD-484 refusal.
~~~

Old

~~~text
2. Otherwise run the round trip on the live chain, then replay each BD-501 arm through it.
~~~

New

~~~text
2. Otherwise run the round trip on the live chain, then replay each BD-501 arm through it. Replay BD-501's run-order drift (FPR 0.456 confounded vs 0.050 blocked), chamber design (0.252 coupon-level vs
   0.048 chamber-level), and the honest randomized complete-block design at nominal 0.05 over independent seeds, all
   under the registered CGR-80 envelopes. Drive the swapped-run fixture through `ingest.observation`: a sealed plan
   has two `ContrastAnalysis` entries with their own strategies. `AsAssignedPolicy` records two immutable
   `ProtocolDeviation`s and yields RMSE 1.0. `RealizedMaterialPrediction` on independently measured realized inputs
   yields RMSE 0.0 with both deviations and full enrollment intact. An unmeasured swap stays unresolved. Post-hoc
   reassignment and scoring either contrast under the other's strategy (PD-484) refuse `FCHEM-GYM-DEVIATION-STRATEGY`.
~~~

Old

~~~text
- The replayed FPRs match BD-501's recorded values (0.456 / 0.050; 0.252 / 0.048) within their CGR-80 envelopes.
~~~

New

~~~text
- The replayed FPRs match BD-501's recorded values (0.456 / 0.050; 0.252 / 0.048) within their CGR-80 envelopes. The
  distinct honest randomized complete-block control at nominal `0.05` also meets its registered OC envelope over
  independent seeds.
~~~

Old

~~~text
  event with the §56.0 fields, `bead` = `"BD-180.05"`, the seal digests and the `SHADOW` tag.
~~~

New

~~~text
  event with the §56.0 fields, `bead` = `"BD-180.05"`, the seal digests and the `SHADOW` tag. Assert the four replay
  cases and all of step 2's checks, including both swapped-run RMSEs, both deviations, full enrollment, unresolved
  unmeasured swap, and both wrong-strategy and post-hoc refusal directions.
~~~

Old

~~~text
  digests, the world parameters and the seed-list digest, `outcome` = each arm's FPR against its envelope, the
  `SHADOW` tag and the ER-V verdict, `refusal` = the typed refusal BD-167's verifier returns for ER-V, as BD-167
  records it, `colour` = null and `grants` = [] (the rerun mints neither), `policy` = null (no admission policy
~~~

New

~~~text
  digests, the world parameters and the seed-list digest, `outcome` = each stochastic arm's FPR against its envelope,
  the swapped-run strategy outcomes and enrollment, the `SHADOW` tag and the ER-V verdict, `refusal` = the typed
  refusal for the exercised case (BD-167's ER-V refusal or the swapped-run `FCHEM-GYM-DEVIATION-STRATEGY` refusal),
  `colour` = null and `grants` = [] (the rerun mints neither), `policy` = null (no admission policy
~~~

Old

~~~text
| Any artefact not tagged `SHADOW`, or ER-V not refused | G-DATA-10 fails; the exit record cannot cite the rerun |
~~~

New

~~~text
| Any artefact not tagged `SHADOW`, or ER-V not refused | G-DATA-10 fails; the exit record cannot cite the rerun |
| Live replay skips the honest nominal-level control or misses a BD-501 assertion | The live replay fails |
~~~

Old

~~~text
The rerun and the replay complete on the live chain with every artefact `SHADOW` and ER-V refused, or the deferral is
recorded where the manifest gates BD-167.
~~~

New

~~~text
If the selected D-003 manifest gates BD-167, record the deferral with BD-167's gated form. Otherwise, complete the
rerun and all four replay cases on the live chain with BD-501's assertions checked, including the honest independent-seed
nominal-level control under CGR-80 and the swapped-run strategy results, refusals and enrollment. Every replay artefact
is `SHADOW` and ER-V is refused.
~~~

Appended item 5

~~~text
- [ ] Supersedes item 2 and the replay scope of archived parent item 12: replay BD-501's run-order drift, chamber design, honest randomized complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms. Check BD-501.05's FPRs against CGR-80 and the separate nominal 0.05 control. The sealed swapped-run plan has two strategies: AsAssignedPolicy RMSE 1.0 with two immutable deviations; RealizedMaterialPrediction RMSE 0.0 with independently measured realized inputs, both deviations and full enrollment. An unmeasured swap stays unresolved; post-hoc reassignment and cross-strategy scoring refuse FCHEM-GYM-DEVIATION-STRATEGY (PD-484). Keep SHADOW tags, ER-V refusal and the existing JSON-lines and permitted deferral checks.
~~~

**BD-180.11** (`fc-bd-180-i327.11`).

Old

~~~text
> BD-167's Shadow round trip rerun on BD-156's live seal chain, with BD-501's planted-world arms (run-order drift,
> chamber design, swapped run) replayed through it, recorded deferred only where the selected D-003 manifest gates
> BD-167 (beads R2); the M3 bead round minted from §56.6
~~~

New

~~~text
> BD-167's Shadow round trip rerun on BD-156's live seal chain, with BD-501's run-order drift, chamber design, honest
> randomized complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms replayed
> through it, recorded deferred only where the selected D-003 manifest gates BD-167 (beads R2); the M3 bead round
> minted from §56.6
~~~

Old

~~~text
8. The Shadow Lab rerun on BD-156's live seal chain with BD-501's planted-world arms replayed through it (log digest
   and G-DATA-10 record), or its deferral where the selected D-003 manifest gates BD-167 (beads R2).
~~~

New

~~~text
8. The Shadow Lab rerun on BD-156's live seal chain with BD-501's run-order drift, chamber design, honest randomized
   complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms replayed through it
   (BD-180.05 log digest and G-DATA-10 record), or its deferral where the selected D-003 manifest gates BD-167 (beads R2).
~~~

Appended item 5

~~~text
- [ ] Clarifies the active replay in item 1: cite BD-180.05's evidence for BD-501's run-order drift, chamber design, honest randomized complete-block nominal-level control over independent seeds under CGR-80, and swapped-run arms, or the recorded D-003 deferral only if that manifest gates BD-167.
~~~

### BD-180 Done-when survival

| Old clause | Result |
|---|---|
| Rows 1–8 PASS, named fallbacks or BD-143 freeze forms, with producer evidence | Verbatim, including widest projected edges and the scoped form |
| Outside-wedge records and owning beads, scoped G-RUNG-40/61 deferral, recorded shelving and widest-only G-DUR-60/61 deferral | Verbatim |
| Three scorecards over the complete closed receipt set, G-PORT-100 / KILL-PORT-100 | Verbatim |
| Main-workspace, worker and MCP caps, built/admitted split | Verbatim |
| §54.4 kill checks | Verbatim |
| BD-167 round trip on BD-156's live seal chain | Verbatim |
| Run-order, chamber and swapped-run replays | All three survive. Explicit independent-seed nominal-level control is added under CGR-80 |
| D-003 deferral only where the manifest gates BD-167 | Verbatim |
| Mint the M3 round from §56.6 | Verbatim |

### BD-180.05 Done-when survival

| Old clause | Result |
|---|---|
| Rerun and replay on the live seal chain | Same live chain and existing replay cases. Adds the independent-seed nominal-level control and requires all source assertions |
| Every artefact remains SHADOW and ER-V is refused | Both required for the live replay |
| Deferral where D-003 gates BD-167 | Explicit exclusive branch, recorded with BD-167's gated form |

## Final checks

The original acceptance items remain in order. For each changed container, the superseding criterion names item 1 and the dedicated Done-when section matches the §56 row. Child checklists retain every pre-existing item. No issue was closed or deleted and this fix pass did not commit.

`python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` exited 0.

~~~text
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 689 edges; br: 3052 issues, 689 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
~~~

`python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` exited 0.

~~~text
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems
~~~

`python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` exited 0.

~~~text
beads 258 edges 689 badcols []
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
chain BD-075 27: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 032 -> 034 -> 036 -> 038 -> 041 -> 043 -> 045 -> 047 -> 052 -> 053 -> 055 -> 056 -> 067 -> 068 -> 069 -> 075
   predecessors of BD-075 at depth 26: ['BD-069']
chain BD-142 42: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 032 -> 034 -> 036 -> 038 -> 041 -> 043 -> 045 -> 047 -> 052 -> 053 -> 055 -> 056 -> 067 -> 068 -> 069 -> 075 -> 076 -> 085 -> 086 -> 087 -> 091 -> 093 -> 095 -> 098 -> 502 -> 100 -> 108 -> 109 -> 112 -> 141 -> 142
   predecessors of BD-142 at depth 41: ['BD-141', 'BD-300']
chain BD-180 52: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016 -> 017 -> 018 -> 022 -> 031 -> 032 -> 034 -> 036 -> 038 -> 041 -> 043 -> 045 -> 047 -> 052 -> 053 -> 055 -> 056 -> 067 -> 068 -> 069 -> 075 -> 076 -> 085 -> 086 -> 087 -> 091 -> 093 -> 095 -> 098 -> 502 -> 100 -> 108 -> 109 -> 112 -> 141 -> 142 -> 143 -> 150 -> 156 -> 158 -> 306 -> 302 -> 303 -> 305 -> 307 -> 180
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
~~~

`python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` exited 0.

~~~text
defined=1853 referenced=1790 undefined=21 dup_in_K=0
  UNDEF AN-001             x1   lines [112]
  UNDEF BET-1              x2   lines [126, 3144]
  UNDEF BET-2              x1   lines [10312]
  UNDEF BET-7              x1   lines [12448]
  UNDEF G-FC-4             x2   lines [8421, 8423]
  UNDEF GF-1               x1   lines [107]
  UNDEF NL-1               x1   lines [90]
  UNDEF NL-4               x1   lines [1238]
  UNDEF NL-8               x1   lines [2078]
  UNDEF OPEN-GYM-1         x1   lines [4768]
  UNDEF OPEN-OWN-LAB       x4   lines [123, 7681, 12595, 12753]
  UNDEF OPEN-OWN-RIDER     x3   lines [124, 12595, 12760]
  UNDEF UA-1               x3   lines [15032, 15046, 15053]
  UNDEF UA-2               x3   lines [15033, 15036, 15044]
  UNDEF UA-3               x3   lines [15037, 15042, 15051]
  UNDEF UA-4               x2   lines [15040, 15044]
  UNDEF UA-5               x1   lines [15052]
  UNDEF UA-6               x1   lines [15041]
  UNDEF UA-7               x1   lines [15043]
  UNDEF UA-8               x1   lines [15045]
  UNDEF UA-9               x1   lines [15048]
beads=258 edges=689 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
~~~

`python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` exited 0.

~~~text
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []
~~~

`git diff --check -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` exited 0.

PASS R2P FIX cod_f1 DONE
