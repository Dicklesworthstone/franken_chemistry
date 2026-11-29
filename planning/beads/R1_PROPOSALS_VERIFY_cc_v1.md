# Round-1 proposals, Phase C verification: cc_v1 (R1P-001 … R1P-052)

- **Verifier:** cc_v1 (Claude), checking Gemini's register (Phase A, `0c76fa8`) and integration (Phase B, `e995d35`,
  log `R1_PROPOSALS_INTEGRATION_agy_i1.md`).
- **Range:** R1P-001 … R1P-052. All 52 are `claude`-family proposals, cross-verified by Gemini in Phase A. Their
  dispositions are 46 `Accept` and 6 `Accept with correction` (017, 025, 028, 034, 040, 048). None of the 17
  `gemini-only` entries and none of the three rejections (094, 106, 128) falls in this range.
- **Read-only.** Nothing in the plan or `br` was edited. No `br` write was run, and no file was deleted.

## Verdict

**Three Highs:** H1 (R1P-040), H2 (R1P-033) and H3 (R1P-023). All three must be fixed before polishing round 2. The
register and integration are otherwise sound. Eight Mediums and twelve Lows follow, with exact text.

- **H1 (R1P-040).** Before Phase B, BD-601's Done-when required "runner slots match allocator grants". The fix weakens
  that to a schema reconciliation and defers the live check to BD-075. BD-075's Done-when does not carry it. The
  §54.16 and §46.8 requirement to reconcile runner slots with the actual allocator now has no Done-when.
- **H2 (R1P-033).** BD-450's body keeps the old e2e bullet ("writes the plateau bracket's `GrantSet`", logged as
  `journey` = `J-B-01`, `stage` = `network`). That contradicts the new Done-when. Phase B also dropped the body's
  fail-closed guard ("logs it as a fixture, never as a journey receipt"). The new plan pointer is wrong as well:
  "BD-116/BD-117 rerun on the live M1 plateau bracket" fails because neither bead is an ancestor of the other.
- **H3 (R1P-023).** The "signed `EquivalenceMapping`" now reads as an authenticated attestation. The record is
  content-addressed metadata, and §47.7 rule 4 says a hash gives integrity, not identity. "No in-process signing key"
  narrows §47.3, which bars signing keys outright. BD-552 lost two pre-Phase-B guards: "a mapping without them is
  refused" and "nothing is accepted as a cryptographic signature". The existing OPEN-OWN-100 governs; the text must
  defer to it.

Severity scale used here:
- **High:** loosens an epistemic rule or guard, or leaves a test or arm that a Done-when carried before Phase B in no
  Done-when.
- **Medium:** an incomplete or misdirected fix, such as a check promised to a bead whose Done-when does not carry it,
  a named bead that cannot reach its input, or a required body change that was missed.
- **Low:** wording, residue or style.

## Checks run (all read-only)

| Check | Result |
|---|---|
| `check_plan_ids.py` | `defined=1853 referenced=1789 undefined=21 dup_in_K=0`; the 21 are the known provenance false positives |
| `check_beads_dag.py` | `ALL OK`; §55.1 draws-on mismatches: none; largest WP SCC 35, outside WP-04/15/16/21/39/41 |
| Plan edges vs `.beads/issues.jsonl` `blocks` edges | 684 = 684, sets equal, every title starts with its BD id (read-only equivalent of `import_beads.py verify`; `verify` itself runs `br sync --flush-only`, so it was not run) |
| `br dep cycles --json`, `br sync --status` | `count 0`; `In sync` |
| Strict Done-when check, all 258 beads (python3) | the body's `## Done when (plan text, verbatim)` section equals the post-Phase-B plan cell exactly: 258/258. Acceptance item 1 equals the cell: 258/258. Items 2…n are identical to pre-Phase B: 258/258 |
| Register `Current`/`Replacement` strings vs pre/post plan (python3) | every `Replacement` in range is present in the post plan, or applied with an equivalent placement of the "(beads R1)" tag (002, 009, 022, 026, 028, 048 checked by hand) |
| New IDs in range | `FCHEM-SUB-RUNTIME-PROFILE`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-MWD-INVALID`, `FCHEM-WK-FRAME-MALFORMED`, `FCHEM-WK-VERSION-MISMATCH`, `FCHEM-PROT-STATE-EFFECT`, PD-540, PD-541, PD-542: each has its owning register row (§29.6 area row, or §48 gate row) and an Appendix K row |
| Recounts (python3) | §29.6 register: 149 → 163 (+14, all 14 minted codes, no others), 80 + 163 = 243. App. K FCHEM 281 = 243 + 6 + 32. PD 194 → 205. OPEN 133 → 134. Grand total 1,529 → 1,556: +27, equal to the 27 App. K rows added (14 FCHEM, 11 PD, OPEN-DATA-750, `WEDGE-1A`). Every App. K heading matches its rows |
| R1P-032 recompute | last three local orders 2.71, 2.00, 2.00: spread 0.71 > 0.2. Last two: 0.00 |
| R1P-035 recompute | Binomial(500, 0.01): P[K > 11] = 0.0052080443, P[K > 5] = 0.3840378682. At 0.03: P[K > 11] = 0.8193, P[K > 12] = 0.7362. Binomial(1000, ·), K ≤ 18: 0.0069 and 0.9881. All match §48.13 |
| Ancestry claims (python3 over the post graph) | listed per entry below |

Two read-only subagents diffed the bead bodies pre → post for entries 001–028 and 025–052. Every
`beads R1 proposals: R1P-NNN` notes line is present on every bead its entry names. I re-verified each body finding
used below against the jsonl, except the minor Low wordings marked "(checker)".

## Entry table

| Entry | Verdict | Evidence |
|---|---|---|
| R1P-001 | PASS | §56.2 BD-003 and §56.7 item 1 as registered; BD-003 Design/Evidence updated |
| R1P-002 | PASS, L1, L2 | UA-26…28 promoted into Appendix F with all seven cells; UA-26 "Needed" is wrong; a promotion note and "provisional" residue remain |
| R1P-003 | PASS | §37.2 INV-WEDGE-04 enforcer cell; BD-111's Done-when "Reports … stale receipts" supports naming `fchem doctor` |
| R1P-004 | PASS, L12 | `xtask/oracle-*` removed, which tightens the rule; grep finds no other occurrence. One BD-026 body sentence overstates |
| R1P-005 | PASS | BD-600 e2e renders the exit-record form with `Pending` |
| R1P-006 | PASS | edge BD-600 → BD-018 in plan and `br`; WP-27 already draws on WP-31; 684 edges |
| R1P-007 | PASS | §29.6 SUB row, App. K L17163, §42.2, BD-029; BD-029/BD-606 bodies cite the code |
| R1P-008 | **M3** | "BD-065 reruns the real stage" holds for BD-029 but not for BD-602 or BD-030: BD-065 has neither as an ancestor |
| R1P-009 | PASS (meaning, §M) | §46.8 now agrees with §50.1 and §56.6 |
| R1P-010 | PASS, L12 | CG3-04 owners; BD-032 and BD-052 Done-when; BD-063's CG3-04 producer updated |
| R1P-011 | PASS, L9 | §29.6 ID row, App. K L17164; the definition does not cover the nuclide-mass table that R1P-027 sends to it |
| R1P-012 | **M5** | plan correct; BD-034's failure table dropped "unknown symbol" |
| R1P-013 | **M8** | PD-540 (App. K L16857), CG3-01 owners; BD-033/034 cite PD-540; BD-063 and BD-040 tables stale |
| R1P-014 | PASS (meaning, §M) | `-GRAPH-SIZE-CAP` in §29.6 IO, App. K, §46.4 and BD-036; cap fixed at 200 |
| R1P-015 | **M8**, L12 | PD-541 (App. K L16858), CG3-11 and CGX-04 owners; BD-063 CG3-11 row and BD-036 Out-of-scope owners stale |
| R1P-016 | PASS, L12 | §13.3 staging note; an edge BD-036 → BD-552 would cycle, since BD-552 descends from BD-036 |
| R1P-017 | PASS | §39.11 stage tags `identity`, `stoichiometry` |
| R1P-018 | PASS, **M8** | CG0-01 owners; `-MWD-INVALID` in §29.6 IO and App. K L17031; BD-063 CG0-01 owner cell stale |
| R1P-019 | PASS | BD-039 PubChem subset defined; §33.2 depositor rule respected |
| R1P-020 | PASS | `data/journeys/recipes/` in §31.5, §31.6 and §37.2; grep finds no `journeys/J-` |
| R1P-021 | **M8**, L6 | PD-542 (App. K L16859); the honest control "positive rational simplex" conflicts with CG3-07's zero-fraction control |
| R1P-022 | PASS, L4 | §56.0 rule 3 fixture clause; BD-043 J0-network/identity matches §44.2 row 7 |
| R1P-023 | **H3** (meaning, §M) | redefines "signed" as metadata attribution; must defer to OPEN-OWN-100 and §47.7 rule 4 |
| R1P-024 | **M1** | the PMEI arm is sent to BD-142, whose Done-when lacks it; the re-check beads BD-050 and BD-065 are not descendants of BD-552 |
| R1P-025 | PASS | CGX-06 stays M1, so the §48.14 counts are unchanged; BD-048 has PD-49 arm 1 and BD-450 arm 2; BD-136 has BD-048 and BD-450 as ancestors |
| R1P-026 | PASS, L5 | G-GYM-09 staged in §27.3 and §50.2 (BD-104 and BD-157 descend from BD-050); the L2–L7 codes all exist (App. K L16904–16925, L17007); §50.2 G-CLM-04 residue |
| R1P-027 | **M7**, L9 | plan correct (BD-100 has BD-551 as an ancestor); BD-551's honest-control row wrong; stale `[U]` |
| R1P-028 | PASS, L7 | §33.2 M0 staging matches INV-DATA-08; CG0-09 sub-claim rightly rejected (BD-053 owns PD-18); §34.5 field types |
| R1P-029 | PASS | BD-550 OPEN-OWN-13 (f) clause; §54.13 assigns (f) to BD-550 |
| R1P-030 | PASS | §8.5 and §30.6 tables agree; row 5 gains `*_known` and qualifier axes (stricter) |
| R1P-031 | PASS, L12 | BD-055 e2e; BD-067 (J0-touch identity) descends from BD-055 |
| R1P-032 | PASS (meaning, §M) | rule now matches PD-04's own honest arm |
| R1P-033 | **H2** | see H2 |
| R1P-034 | **M2**, L12 | the live K-VER re-check is sent to BD-075, whose Done-when lacks it (closed by H1's clause) |
| R1P-035 | PASS | binomials recomputed and exact |
| R1P-036 | PASS | CGO-03 owners |
| R1P-037 | PASS | NS-02 dated M0 |
| R1P-038 | **M6** | plan correct (`EvidenceActionPlan::Actions` exists at L1466; G-CLM-06 is M1, BD-502); BD-066's gate table still runs PD-187 at M0 |
| R1P-039 | PASS (meaning, §M) | OPEN-RUNG-17 default clarified; BD-120 density runs still withheld |
| R1P-040 | **H1** | see H1 |
| R1P-041 | PASS | G-WEDGE-00 rows 4 ("target miss recorded") and 5 (KILL-WEDGE-01) are its only rows whose fallback is not "none" |
| R1P-042 | **M4**, L4 | the M1 list of "all" journeys omits three §37.4 M1 rows; "must" was softened |
| R1P-043 | PASS | WK row owners and two codes (App. K L17167–8); §43.6 rule 6; BD-077 |
| R1P-044 | PASS | `-OUT-OF-BAND` and `-TTS-INVALID` exist in the §29.6 first table (L6379–80) |
| R1P-045 | PASS, L12 | BD-108 has BD-183 as an ancestor; BD-108 Design not updated |
| R1P-046 | PASS, L10 | PD-36 moved to BD-607 (which has BD-081 and BD-084 as ancestors); "(including PD-36)" residue in BD-081 |
| R1P-047 | PASS | SUB row owner cell |
| R1P-048 | PASS, L3 | BD-109 has BD-675 as an ancestor; the "(beads R1)" tag splits the verb pair in §29.7 |
| R1P-049 | PASS | CG3-05 owners staged M1/M1/M2 |
| R1P-050 | PASS | §29.6 PROT row, App. K L17169, §24.3 L5036, BD-086 |
| R1P-051 | PASS, L8 | the e2e tag `J0-touch`/protocol cards names no §38.8 stage |
| R1P-052 | PASS, L8, L12 | provider traits consistent with §44.2 row 18 (no `fchem-fsim-client` dependency); `FCHEM-PROT-NO-PHYSICS` exists |

**Out-of-range observation for the verifier of BD-117's entry (R1P-08x).** BD-117's Done-when says "BD-129 reruns with
`fchem-rung-network`, BD-116", but BD-117 is not an ancestor of BD-129. BD-129's family-scoped `RankGrant` therefore
cannot cite BD-117's G-RUNG-06 record. The first bead with BD-116, BD-117 and BD-450 as ancestors is BD-136.
R1P-106's rejection ("at most one" admits zero `RankGrant`s) holds for BD-129's own cell. It is also why H2 sends
BD-450's one-`RankGrant` rerun to BD-136 rather than to BD-129.

## Findings

For every `br` change below:
- When a Done-when changes, the body's `## Done when (plan text, verbatim)` section and acceptance item 1 become the
  new plan cell exactly. The other acceptance items stay as they are, in order.
- Append `beads R1 Phase C (cc_v1): <finding id>` to the bead's notes.

### H1. R1P-040: live allocator reconciliation has no Done-when (also closes M2 and M3)

**Plan, §56.3 BD-075 Done-when.**
- Current:
  ```text
  G-ID-92 (BD-551), G-DATA-93 and -95 (BD-550, BD-561) and G-DATA-94 (BD-553); the phase review lists the defaults in force
  ```
- Replacement:
  ```text
  G-ID-92 (BD-551), G-DATA-93 and -95 (BD-550, BD-561) and G-DATA-94 (BD-553); the live checks the M0 rows defer here pass: BD-601's runner slots reconcile with BD-602's live allocator grants (§46.8, §54.16), BD-450's IR-2/GR-7 results hold over live `fchem-admit`-issued K-VER handles (BD-050), and the fresh `J0-network` receipt logs BD-602's `ResourceContract` and currency charges and BD-030's lineage charges (beads R1); the phase review lists the defaults in force
  ```
- BD-075 has BD-030, BD-050, BD-065, BD-450, BD-601 and BD-602 as ancestors, and it already requires every §37.5 row to
  hold with fresh receipts. BD-601's own clause "(reconciled against BD-602's live allocator at BD-075)" then holds as
  written.

**`br`, BD-075 (`fc-bd-075-p0b`).** The Done-when and acceptance item 1 take the new cell. `## Evidence required to
close` already names the first two checks. Add under `### Gate arms, planted defects and honest controls`:
```text
- Live interop checks (§56.3 BD-075, BD-030, BD-450, BD-601, BD-602; beads R1): BD-601's runner slots reconciled against BD-602's live allocator grants; IR-2/GR-7 over live `fchem-admit`-issued K-VER handles (BD-050) agree with BD-450's fixture results; the fresh `J0-network` receipt logs BD-602's `ResourceContract` and currency charges and BD-030's lineage charges. Any one failing blocks the exit record.
```
Add a failure-modes row: `| A live interop check fails or is missing | Exit blocked (§56.3 BD-075; beads R1) |`.

### H2. R1P-033: BD-450 body contradicts the plan and lost its fixture guard; wrong rerun pointer

**Plan, §56.3 BD-450 Done-when.**
- Current:
  ```text
  (BD-116/BD-117 rerun on the live M1 plateau bracket; beads R1)
  ```
- Replacement:
  ```text
  (rerun on the live M1 plateau bracket at BD-136, the first bead with BD-116, BD-117 and BD-450 as ancestors; beads R1)
  ```
- BD-116 and BD-117 are not ancestors of each other. BD-129 has BD-116 and BD-450 but not BD-117, so it cannot cite
  BD-117's live G-RUNG-06 rank-agreement record, and the one-`RankGrant` check cannot run there.

**Plan, §56.4 BD-136 Done-when.**
- Current:
  ```text
  the G-RUNG-02 bundle record (M1) written from its component gates.
  ```
- Replacement:
  ```text
  the G-RUNG-02 bundle record (M1) written from its component gates; BD-450's `GrantSet` check rerun on the live M1 plateau bracket with BD-117's G-RUNG-06 rank-agreement record (one `RankGrant`, no contrast or threshold grant; §56.3 BD-450; beads R1).
  ```

**`br`, BD-136 (`fc-bd-136-cez7`).** The Done-when and acceptance item 1 take the new cell. Add the rerun under
`### Gate arms, planted defects and honest controls`.

**`br`, BD-450 (`fc-bd-450-bes`).** The Done-when and acceptance item 1 take the new cell. In
`### End-to-end journey check`, replace the two e2e bullets.
- Current:
  ```text
  - `e2e: J0-network/network`: writes the plateau bracket's `GrantSet` (one `RankGrant`, no contrast or threshold
    grant) and the policy fingerprint in JSON-lines with the §56.0 fields (names fixed by BD-018): `bead` = `BD-450`,
    `journey` = `J-B-01`, `stage` = `network`, `crate` = `fchem-claim`, `grants` = the `GrantSet` (kind and basis per
    entry), `policy` = the permission-policy fingerprint, `colour` = `Estimated`, `outcome`, `refusal`, `budget`,
    `elapsed_ms`.
  - Per §56.3 BD-450 (beads R1), the integration test drives `grant()` over a fixture `J0-network`/network `SlotClaim` with a test-only policy fingerprint and fixture rank-agreement record, writing its `GrantSet` (one `RankGrant`, no contrast or threshold grant) and policy fingerprint in JSON-lines; BD-116 and BD-117 rerun on the live M1 plateau bracket.
  ```
- Replacement:
  ```text
  - e2e (§56.3 BD-450; beads R1): an integration test drives `grant()` over a fixture `J0-network`/network `SlotClaim`
    with a test-only policy fingerprint and a fixture rank-agreement record, and writes its `GrantSet` (one `RankGrant`,
    no contrast or threshold grant) and the policy fingerprint in JSON-lines with the §56.0 fields (names fixed by
    BD-018): `bead` = `BD-450`, `journey` = null, `stage` = the fixture name (§56.0 log rule), `crate` = `fchem-claim`,
    `grants` = the `GrantSet` (kind and basis per entry), `policy` = the permission-policy fingerprint, `colour` =
    `Estimated`, `outcome`, `refusal`, `budget`, `elapsed_ms`. No plateau bracket exists at M0, so the event is logged as
    a fixture, never as a journey receipt. BD-136 reruns the check on the live M1 plateau bracket with BD-117's
    G-RUNG-06 record.
  ```

**`br`, BD-116 (`fc-bd-116-g1o`).**
- Current:
  ```text
  and the live M1 plateau-bracket rerun of BD-450's `GrantSet` check (beads R1).
  ```
- Replacement:
  ```text
  ; BD-136, which has BD-116, BD-117 and BD-450 as ancestors, reruns BD-450's `GrantSet` check on this bracket (beads R1).
  ```

**`br`, BD-117 (`fc-bd-117-r78`).**
- Current:
  ```text
  BD-129 reruns with `fchem-rung-network` (BD-116), alongside the live M1 plateau-bracket rerun of BD-450's `GrantSet` check (R1P-033).
  ```
- Replacement:
  ```text
  BD-129 reruns with `fchem-rung-network` (BD-116); BD-136 reruns BD-450's `GrantSet` check on the live bracket with this bead's G-RUNG-06 record (§56.3 BD-450; beads R1).
  ```

### H3. R1P-023: "signed `EquivalenceMapping`" changed meaning and lost two guards; it must defer to OPEN-OWN-100

The new parenthetical reads as an authenticated attestation, but it describes metadata in a content-addressed record.
§47.7 rule 4 says "Hashes give integrity, not identity", so that record authenticates no principal. "In-process" also
narrows §47.3, which bars signing keys outright. BD-552's body dropped "a mapping without them is refused" and
"nothing is accepted as a cryptographic signature"; both were in the pre-Phase-B body.

An OPEN item **is** warranted, and it already exists. OPEN-OWN-100 asks whether the run principal can mint owner
authority, and names "DSR signing, or another external holder" as custodians. Its default is cooperative agents,
`custody: cooperative`, no custody claim against the run principal. No new OPEN item is needed; the text must say the
attestation is a recorded attribution under that default.

**Plan, §30.8 (L6779).**
- Current:
  ```text
  (attributed and review-attested: an immutable content-addressed `equivmap` record carrying author, reviewer and rationale metadata; no in-process cryptographic signing key, §47.3; beads R1)
  ```
- Replacement:
  ```text
  (attributed and review-attested: an immutable content-addressed `equivmap` record carrying author, reviewer and rationale, and a mapping without them is refused; the system holds no signing keys (§47.3) and a content address gives integrity, not identity (§47.7 rule 4), so under OPEN-OWN-100's cooperative default the attestation is a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian; beads R1)
  ```

**`br`, BD-552 (`fc-bd-552-dak`), Design.**
- Current:
  ```text
  - **"Signed" (§30.8, §47.3; beads R1).** Attributed and review-attested: an immutable content-addressed `equivmap` record binding old and new ids, both normalizations and versions, the variant, and author, reviewer and rationale metadata; no in-process cryptographic signing key (§47.3).
  ```
- Replacement:
  ```text
  - **"Signed" (§30.8, §47.3, §47.7; beads R1).** Attributed and review-attested: an immutable content-addressed `equivmap` record binding old and new ids, both normalizations and versions, the variant, and author, reviewer and rationale; a mapping without them is refused. The system holds no signing keys (§47.3) and nothing is accepted as a cryptographic signature; the content address gives integrity, not identity (§47.7 rule 4). Under OPEN-OWN-100's cooperative default the attestation is a recorded attribution, never an authenticated signature.
  ```
- This restores two pre-Phase-B clauses that were dropped: "a mapping without them is refused" and "nothing is
  accepted as a cryptographic signature".

**`br`, BD-552, OPEN items.**
- Current:
  ```text
  - **"signed" (`EquivalenceMapping`, §30.8; beads R1):** attributed and review-attested immutable `equivmap` record (no in-process signing key, §47.3).
  ```
- Replacement:
  ```text
  - **"signed" (`EquivalenceMapping`, §30.8; beads R1):** attributed and review-attested immutable `equivmap` record; no signing keys (§47.3); integrity, not identity (§47.7 rule 4). OPEN-OWN-100 (default: cooperative agents, `custody: cooperative`, no custody claim against the run principal) governs any authenticated reading.
  ```

### M1. R1P-024: G-ID-90 (b) arms sent to beads that cannot or do not run them

`PhysicalMeasurementEventId` across migrations is "checked at BD-142", but BD-142's Done-when does not carry it. The
`Split` authority re-check names BD-050 and BD-065, and neither has BD-552 as an ancestor. That re-check is a new
promise; the pre-Phase-B plan had no live re-check, so deleting it drops nothing.

**Plan, §30.7 G-ID-90 (L6744).**
- Current:
  ```text
  (tested with opaque authority handles in BD-552 and re-checked with `fchem-claim`/`fchem-admit` admissions in BD-050/BD-065; beads R1)
  ```
- Replacement:
  ```text
  (tested with opaque authority handles in BD-552; beads R1)
  ```

**Plan, §56.4 BD-142 Done-when.**
- Current:
  ```text
  G-DATA-92 (BD-556) and the worked trace (BD-300; G-GYM-15, §54.15); the phase review lists the defaults in force (R2 review)
  ```
- Replacement:
  ```text
  G-DATA-92 (BD-556), the worked trace (BD-300; G-GYM-15, §54.15) and G-ID-90 (b)'s `PhysicalMeasurementEventId` arm, run here over BD-552's `EquivalenceMapping` migrations and BD-555's events with physical event counts unchanged across `Split` and `Merge` (§30.7; beads R1); the phase review lists the defaults in force (R2 review)
  ```

**`br`, BD-142 (`fc-bd-142-vjyv`).** The Done-when and acceptance item 1 take the new cell. Add the arm under
`### Gate arms, planted defects and honest controls`.

**`br`, BD-552.**
- Delete "and re-checked with `fchem-claim`/`fchem-admit` admissions in BD-050/BD-065" in Design.
- Delete " (re-checked with `fchem-claim`/`fchem-admit` admissions in BD-050/BD-065)" in OPEN items.
- Replace "; see P31-15." with "; neither is an ancestor, so authority is tested with opaque handles (§30.7 G-ID-90)."
- Replace "BD-065 composes `J0-network` (not a descendant; P31-11)." with "BD-065 composes `J0-network` but is not a
  descendant of BD-552, so this e2e is a bead-owned fixture in that directory's schema (§56.0 rule 3)."

### M2. R1P-034: live K-VER handle check not carried by BD-075

This is closed by H1's BD-075 clause. No other change is needed.

### M3. R1P-008: BD-065 cannot rerun BD-602's or BD-030's check

BD-065 has neither BD-602 nor BD-030 as an ancestor. BD-075 is the first bead with BD-065, BD-602 and BD-030 as
ancestors, and it requires every §37.5 row to hold with fresh receipts; H1's BD-075 clause carries the check.
BD-029's parenthetical is right, since BD-065 has BD-029 as an ancestor.

**Plan, §56.3 BD-602.**
- Current: ``(BD-065 reruns the real stage; G-SUB-101; G-SUB-102's pre-ruling arm; beads R1)``
- Replacement: ``(BD-075's fresh `J0-network` receipt reruns the real stage; G-SUB-101; G-SUB-102's pre-ruling arm; beads R1)``

**Plan, §56.3 BD-030.**
- Current: ``charged to its lineage with grants logged (BD-065 reruns the real stage; beads R1).``
- Replacement: ``charged to its lineage with grants logged (BD-075's fresh `J0-network` receipt reruns the real stage; beads R1).``

**`br`:**
- BD-602 (`fc-bd-602-zfo`) and BD-030 (`fc-bd-030-fve`): the Done-when and acceptance item 1 take the new cells.
- In BD-602's and BD-030's `### End-to-end journey check`, replace "BD-065 reruns the real stage" with "BD-075's fresh
  `J0-network` receipt reruns the real stage".

### M4. R1P-042: the M1 list of "all" journeys omits §37.4 M1 rows

§37.4 runs J-A-04's physical stage, J-B-03's protocol stage and WEDGE-1A at M1. The list therefore narrows
`fchem-cli`'s G-SUB-06 obligation.

**Plan, §44.2 (L10424).**
- Current:
  ```text
  (at M1: `J0-touch`, `J0-network`, `j-b-02-coating-refusal`; beads R1)
  ```
- Replacement:
  ```text
  (at M1, every §37.4 row whose earliest run is M1 or earlier: J-A-01 `J0-touch`, J-B-01 `J0-network`, J-B-02, J-A-04's physical stage, J-B-03's protocol stage and WEDGE-1A; beads R1)
  ```

**`br`, BD-107 (`fc-bd-107-pzd`).** Replace the same parenthetical
"(at M1: `J0-touch`, `J0-network`, `j-b-02-coating-refusal`)" with the replacement above, without "; beads R1".

### M5. R1P-012: BD-034's failure table lost "unknown symbol"

The Tests and Epistemic sections still require refusing an unknown symbol; the failure table no longer has a row for it.

**`br`, BD-034 (`fc-bd-034-00x`).** After the row
`| Decimal or zero count; unbalanced brackets; invalid formula grammar | `FCHEM-ID-FORMULA-SYNTAX` (§29.6 ID row; beads R1) |`,
insert:
```text
| Unknown element symbol | `FCHEM-ID-UNKNOWN-ELEMENT` (§29.6 ID row; §13 table; beads R1) |
```

### M6. R1P-038: BD-066's gate table still runs PD-187 at M0

**`br`, BD-066 (`fc-bd-066-0dn`).**
- Current:
  ```text
  | Fix truthfulness | A fix promising one deciding measurement (PD-187 shape) | `Actions` with contingencies and residual |
  ```
- Replacement:
  ```text
  | Fix resolvable (§56.3 BD-066; full G-CLM-06 and PD-187 from M1 in BD-502; beads R1) | A `fix` citing an unregistered `PROT-*` id, or not a well-formed `EvidenceActionPlan::Actions` | A well-formed `EvidenceActionPlan::Actions` citing registered `PROT-*` ids, with contingencies and residual |
  ```

### M7. R1P-027: BD-551's honest control names the wrong table

G-ID-92's provenance names the atomic-weight table version and predicate. The nuclide-mass table applies only to
isotope-labelled formulas.

**`br`, BD-551 (`fc-bd-551-h69`), "No batch value" row.**
- Current:
  ```text
  The index rendered as conditional on its inputs, pinned sourced nuclide-mass table (§13.1, unlisted isotope refusing `FCHEM-ID-UNKNOWN-ELEMENT`) and predicate
  ```
- Replacement:
  ```text
  The index rendered as conditional on its inputs, the atomic-weight table version and its applicability predicate (G-ID-92)
  ```

### M8. R1P-013, 015, 018, 021: gate tables in BD-063 and BD-040 are stale against the post-Phase-B §48 rows

**`br`, BD-063 (`fc-bd-063-msb`).** Replace these four rows.

- CG0-01. Current:
  ```text
  | CG0-01 element and charge balance | `fchem-formula` (+ stoichiometric-matrix builders) | PD-13 urethane step missing one H; PD-14 Mn as integer | BD-034, BD-038 |
  ```
  Replacement:
  ```text
  | CG0-01 element and charge balance | `fchem-formula` (+ stoichiometric-matrix builders); `fchem-polymer` (PD-14; beads R1) | PD-13 urethane step missing one H; PD-14 Mn as integer | BD-034, BD-038 |
  ```
- CG0-03. Current:
  ```text
  | CG0-03 positivity | `fchem-formulation` (+ kinetic crates) | PD-02 (BDF rtol 1e-3, min −3.5e-7) | BD-041 |
  ```
  Replacement:
  ```text
  | CG0-03 positivity | `fchem-formulation` (+ kinetic crates) | PD-02 (BDF rtol 1e-3, min −3.5e-7); PD-542 negative or silently clipped ingredient amount (beads R1) | BD-041 |
  ```
- CG3-01. Current:
  ```text
  | CG3-01 permutation invariance | (§48.6) | PD-27 interaction (BD-036) | BD-034, BD-036 |
  ```
  Replacement:
  ```text
  | CG3-01 permutation invariance | (§48.6; `fchem-formula` added, beads R1) | PD-27 interaction (BD-036); PD-540 order-dependent `ElementalMatrix` or `SpeciesId` (BD-034; beads R1) | BD-034, BD-036 |
  ```
- CG3-11. Current:
  ```text
  | CG3-11 representation-path independence | `fchem-formulation`, `fchem-polymer` | PD-33 dropped end groups | BD-036 (and formulation/polymer) |
  ```
  Replacement:
  ```text
  | CG3-11 representation-path independence | `fchem-molgraph`, `fchem-formulation`, `fchem-polymer` | PD-33 dropped end groups; PD-541 aromatic vs Kekulé path giving distinct `MoleculeId` (beads R1) | BD-036 (and formulation/polymer) |
  ```

**`br`, BD-040 (`fc-bd-040-dwm`).**
- Current:
  ```text
  | G-VV-CG3-01 permutation | `fchem-molgraph`, `fchem-formulation`, `fchem-rung-gc`, `fchem-rung-md` | PD-09 / PD-11 | — | M0 |
  ```
- Replacement:
  ```text
  | G-VV-CG3-01 permutation | `fchem-formula`, `fchem-molgraph`, `fchem-formulation`, `fchem-rung-gc`, `fchem-rung-md` | PD-09 / PD-11; PD-540 (BD-034; beads R1) | — | M0 |
  ```

### Lows

**L1. R1P-002: UA-26 "Needed".** Appendix F defines "Needed" as "the earliest phase at which the local fallback starts
to bind". `licence-map.toml` binds from week 1 (BD-013) and M0 (BD-052; §44.2 row 11's M0 slice).
- Plan, App. F UA-26 row. Current: `` | §32.6 | P2 | M1 | `licence-map.toml` (§33.3); mandatory `RightsRecord` extension (§33.7) | ``
- Replacement: `` | §32.6 | P2 | M0 | `licence-map.toml` (§33.3); mandatory `RightsRecord` extension (§33.7) | ``

**L2. R1P-002: promotion note and "provisional" residue.** The note is review-process chatter (AGENTS.md).
- Plan, App. F. Delete the line
  `(UA-26, UA-27 and UA-28 promoted from provisional prose into the Appendix F table above; beads R1.)`.
- Plan, §54.1 row 9. Current: `plus UA-16 and the provisional UA-26, UA-27 and UA-28 (BD-012)`
  Replacement: `plus UA-16 and UA-26, UA-27 and UA-28 (BD-012)`
- `br`, BD-012 (`fc-bd-012-k8t`). Current: `and the three provisional §32 rows UA-26, UA-27 and UA-28.`
  Replacement: `and the three §32 rows UA-26, UA-27 and UA-28 (Appendix F table rows; beads R1).`

**L3. R1P-048: the tag splits the verb pair in §29.7.**
- Current:
  ```text
  `fchem-ledger`, and BD-109 exposes them as `fchem store checkpoint` and (beads R1)
  `fchem store restore --verify` in M1 using the §42.8 qualified store and writer.
  ```
- Replacement:
  ```text
  `fchem-ledger`, and BD-109 exposes them as `fchem store checkpoint` and
  `fchem store restore --verify` in M1 using the §42.8 qualified store and writer (beads R1).
  ```

**L4. R1P-022/042: §56.0 rule 3 lost its "must".**
- Plan. Current: `` inside the journey so the crate appears in `crates_exercised` within 14 days of crate creation (§44.2; G-SUB-06; beads R1). ``
  Replacement: `` inside the journey, and the crate must appear in `crates_exercised` within 14 days of crate creation (§44.2; G-SUB-06; beads R1). ``
- `br`, BD-076 (`fc-bd-076-o20`). Current: `` The composing journey bead reruns the stage check so the crate appears in `crates_exercised` within 14 days of crate creation (G-SUB-06; KILL-WEDGE-10). ``
  Replacement: `` The composing journey bead reruns the stage check, and the crate must appear in `crates_exercised` within 14 days of crate creation (G-SUB-06; KILL-WEDGE-10). ``

**L5. R1P-026: §50.2 G-CLM-04 residue; BD-050's L7 applicability lost.**
- Plan, §50.2 G-CLM-04†. Current: `Forgeries L2–L7 each refused with the right code;`
  Replacement: `Forgeries L2–L7 each refused with its canonical §29.6 code (listed in §7.7; beads R1);`
- `br`, BD-050 (`fc-bd-050-96l`). Current: `` L7 `FCHEM-CLM-SYNTHETIC-PROVENANCE` or `FCHEM-CLM-NO-ADMISSION`. ``
  Replacement: `` L7 `FCHEM-CLM-SYNTHETIC-PROVENANCE` (A8) for synthetic traces, `FCHEM-CLM-NO-ADMISSION` for deserialized authority (§7.2). ``

**L6. R1P-021: CG0-03's honest control vs CG3-07 ("a zero-fraction component changes nothing").**
- Plan, §48.3 CG0-03. Current: `BDF rtol 1e-8; positive rational simplex`
  Replacement: `BDF rtol 1e-8; non-negative exact rational simplex (a declared zero fraction passes, CG3-07)`
- `br`, BD-040. The CG0-03 row's `BDF rtol 1e-8; positive rational simplex` takes the same replacement.
- `br`, BD-041 (`fc-bd-041-dxy`). Current: `| Non-negative exact simplex |`
  Replacement: `| Non-negative exact rational simplex (a declared zero fraction passes, CG3-07) |`

**L7. R1P-028: §34.5 manifest fields should name their plan types.**
- Plan (L7710) and `br` BD-052 (`fc-bd-052-68v`) Design. Current: `` `typed_root` (INV-DATA-160), `uncertainty_status`, `event_id` (from M1, BD-555) ``
  Replacement: `` `typed_root` (its `ChainRoot`, INV-DATA-160), `uncertainty_status`, `event_id` (its `PhysicalMeasurementEventId`, from M1, BD-555) ``

**L8. R1P-051/052: e2e tags must name §38.8 stages.** The stage is "Initial touch", owner `fchem-protocol`. No stage
is called "protocol cards", and other tags write "initial touch".
- Plan, BD-086. Current: `` e2e: `J0-touch`/protocol cards (`protocol.check` over `data/journeys/j-a-01-touch/protocols.toml`), JSON-lines log (beads R1) ``
  Replacement: `` e2e: `J0-touch`/initial touch (`protocol.check` over the PROT-TOUCH-01/-02 cards in `data/journeys/j-a-01-touch/protocols.toml`), JSON-lines log (beads R1) ``
- Plan, BD-087. Current: `` e2e: `J0-touch`/initial-touch kernel fixture over an injected provider ``
  Replacement: `` e2e: `J0-touch`/initial touch kernel fixture over an injected provider ``
- `br`, BD-086 (`fc-bd-086-vkw`) and BD-087 (`fc-bd-087-s99`): the Done-when and acceptance item 1 take the new cells,
  and the e2e sections use the same stage name.

**L9. R1P-011/027: `-UNKNOWN-ELEMENT` must cover the nuclide-mass table that §13.1 now routes to it.**
- Plan, §29.6 ID row. Current: `· -UNKNOWN-ELEMENT (an element symbol or isotope absent from the pinned atomic-weight pack, §13.1; beads R1)`
  Replacement: `· -UNKNOWN-ELEMENT (an element symbol absent from the pinned atomic-weight pack, or an isotope absent from the pinned nuclide-mass table, §13.1; beads R1)`
- Plan, App. K. Current: `| FCHEM-ID-UNKNOWN-ELEMENT | Element symbol or isotope absent from the pinned atomic-weight pack |`
  Replacement: `| FCHEM-ID-UNKNOWN-ELEMENT | Element symbol absent from the pinned atomic-weight pack, or isotope absent from the pinned nuclide-mass table |`
- `br`, BD-551, stale `[U]`. Current: `is not named in §13.1 [U]; default: a sourced table`
  Replacement: `is the pinned sourced nuclide-mass table §13.1 names (e.g. AME2020 / CIAAW isotopic masses; tier under OPEN-DATA-13): a sourced table`

**L10. R1P-046: PD-36 residue in BD-081; honest-control wording.**
- Plan, §56.4 BD-081 No-runner form. Current: `Record G-WK-05's live-worker tests (including PD-36), G-WK-100's process transport`
  Replacement: `Record G-WK-05's live-worker tests, G-WK-100's process transport`
  (PD-36 now runs in BD-607, which has its own No-runner form.)
- `br`, BD-081 (`fc-bd-081-xgi`). The Done-when and acceptance item 1 take the new cell. In the CG4-03 row:
  - Current: `completed atomic items keep durable results under salvage rules`
  - Replacement (§48.7 wording): `` an atomic item that reached `Succeeded` before the cancellation keeps its durable result, and the cancelled enclosing run uses it only under a registered salvage rule ``

**L11. Wrapping (AGENTS.md: prose at about 118 characters).** Phase B left 26 prose lines over 125 characters. Ten
are in this range: L2815 (027), L2850 (016), L5036 (050), L6779 (023), L7474 (028), L9806 (007), L10424 (042),
L11051 (009), L13518 (022/042) and L14168 (001). Rewrap them with no word changes.

**L12. Body residue (each re-checked in the jsonl unless marked "(checker)").**
- BD-026 (checker). Current: `` §50.1 G-SUB-11 now matches BD-026 verbatim: only `tests/oracles/` is exempted (`xtask/oracle-*` removed; beads R1). ``
  Replacement: `` §50.1 G-SUB-11 now exempts only `tests/oracles/`, as BD-026's Done-when does (`xtask/oracle-*` removed; beads R1). ``
- BD-036 (`fc-bd-036-om8`). Current: `` BD-036's M0 slice carries canonical graph identity only (`CanonicalGraphIdentity`), and BD-552 attaches ``
  Replacement: `` BD-036's M0 slice carries canonical graph identity only (labelled `CanonicalGraphIdentity` once BD-552's `EquivalencePurpose` lands), and BD-552 attaches ``
- BD-036. Current: ``CGX-04's insert-time isomorphism check sits with its owners `fchem-registry` and `fchem-gym` (§48.9)``
  Replacement: ``CGX-04's insert-time isomorphism check sits with its co-owners `fchem-registry` and `fchem-gym` (§48.9 owners: `fchem-molgraph`, `fchem-registry`, `fchem-gym`; beads R1)``
- BD-032 (`fc-bd-032-2k9`). Current: `so the e2e logs molar masses over element-count vectors (BD-034 parses formulas;`
  Replacement: `so the e2e logs molar masses over element-count vectors [U: the input format is BD-018's] (BD-034 parses formulas;`
- BD-055 (`fc-bd-055-74o`), J0-touch/identity bullet. Current: `` `crate` = `fchem-packs`, `inputs`, `outcome`, ``
  Replacement: `` `crate` = `fchem-packs`, `inputs` (BLAKE3 of each pack file), `outcome`, ``
- BD-087, Failure modes. After `| Virtual run with no admitted binding | `FCHEM-PROT-NO-PHYSICS` |`, insert
  `` | Kernel invoked with no injected provider | `FCHEM-PROT-NO-PHYSICS` (§56.4 BD-087; beads R1) | ``.
- BD-108 (`fc-bd-108-lhk`), Design. Insert as the first bullet:
  `` - **Internal child-exec mode (§46.6 rule 5; §56.4 BD-108, BD-183; beads R1).** `fchem`'s internal child-exec entry point is the child BD-183's `fchem-runtime` launcher spawns for kernels not bounded by construction, replacing the fixture child binaries BD-183 tests with. ``
- BD-450, OPEN items. Current: `K-OBS and K-PROMO stay deny-all at M0;`
  Replacement: `K-OBS and K-PROMO stay deny-all at M0, so GR-4 grants nothing at M0;`

## §M. Changes of meaning in this range, and whether each needs an OPEN item

| Entry | Change of meaning | OPEN item? |
|---|---|---|
| R1P-023 | "signed" goes from cryptographic signature (unimplementable under §47.3) to attribution plus review attestation | **Yes, and it exists: OPEN-OWN-100.** The text must defer to it (H3); no new OPEN item |
| R1P-040 | BD-601's "runner slots match allocator grants" weakened to a schema reconciliation; the live check deferred | No: move the clause into BD-075's Done-when (H1) |
| R1P-024 | G-ID-90 (b)'s PMEI arm split by phase (`ObservationRef` at M0, PMEI at M1) | No: give the M1-phase arm a Done-when home (finding M1) |
| R1P-014 | the unfixed "size cap" becomes 200 heavy atoms, taken from §46.4's benchmarked scope; refusal above the benchmarked range is fail-closed | No |
| R1P-032 | asymptotic range goes from three agreeing local orders to the two from the last three levels; as written, the old rule rejects PD-04's own honest ladder | No: it corrects a wrong rule |
| R1P-039 | OPEN-RUNG-17's default now lets BD-119/BD-402 engine code and unit/liveness tests land in the probe; production density runs and W7 descriptors stay withheld | No: OPEN-RUNG-17 still governs; this is §56.0 rule 6's reading |
| R1P-009 | G-SUB-102's scaled-down campaign arm goes from "live from M1" to "after OPEN-OWN-02 admits campaigns", matching §50.1 and §56.6; it may never run if OPEN-OWN-02 stays closed | No: that is OPEN-OWN-02's declared default |
| R1P-041 | "Rows 1–9 PASS" becomes "hold", per §37.5's own fallback rule; a fallback is never written as PASS | No |
| R1P-004, 026, 030 | tightenings: the `xtask/oracle-*` exemption is removed, an M0 arm is added to G-GYM-09, and row 5 gets extra `*_known` and qualifier axes | No |
| R1P-025, 044, 046, 048 | arms or homes moved between beads; no rule changed | No |

PASS R1P VERIFY cc_v1 DONE

## Re-check after the fix pass

- **Re-checker:** cc_v1 (Claude). **Fix pass:** agy_f1 (Gemini), commit `3edf48a`, log `R1_PROPOSALS_FIX_agy_f1.md`.
- **Diff checked:** plan `0a13bad` → `3edf48a`, and `.beads/issues.jsonl` at the same two commits. At `0a13bad` the plan
  and `br` equal `e995d35`, and the working tree equals `3edf48a`.
- **Read-only.** Nothing in the plan or `br` was edited, and no file was deleted. Only this section was appended.

### Verdict

**No High.** All 23 cc_v1 findings (H1–H3, M1–M8, L1–L12) are fixed in the plan and in `br`. Each is either my
replacement verbatim or a fix with equal effect; the usual difference is that the `(beads R1, Phase C)` tag sits
inside the parenthesis. The out-of-range BD-117 note is resolved by cc_v2 M3.

The fix-pass hunks that touch my range add no defect. None loosens a rule or drops a test, and every new pointer
names a bead with the right ancestors.

One new Low, **R1**, is Phase B residue in BD-551 that my Phase C check missed. The fix pass did not introduce it.

### Checks run (all read-only, python3)

| Check | Result |
|---|---|
| Strict 258-bead check at `3edf48a` | 41 Done-when cells changed. Body `## Done when (plan text, verbatim)` equals the plan cell: 258/258. Acceptance item 1 equals the cell: 258/258. Items 2…n identical to `0a13bad`: 258/258 |
| Bodies and notes | 65 descriptions changed, each with a notes line. All 28 beads my findings name carry `beads R1 Phase C (cc_v1): <finding>` |
| Edges | plan 685 = `br` 685, sets equal, every title starts with its BD id. The only change is BD-108 → BD-103 (cc_v2 M2). BD-103 (WP-22) sits above BD-108 (WP-29), topological violations 0, and §55.1's WP-29 row now draws on WP-22 |
| BD-108 (R1P-045, L12) | has BD-101, BD-103 and BD-183 as ancestors, so `task.audit`, `eval.detect` and the child-exec bullet all reach their inputs |
| Chains recomputed | longest chain to BD-075 27, to BD-142 42, to BD-180 52 (the maximum). These match §56.1 ("7, 27, 42 and 52") and §54.16 ("42 and 52"); §56.1's 685 edges match |
| `check_plan_ids.py` | `defined=1853 referenced=1789 undefined=21 dup_in_K=0`, `beads=258 edges=685`, `cycles=0`, `topo_order_violations=0` |
| `check_beads_dag.py`; `br dep cycles --json`; `br sync --status` | `ALL OK`, largest WP SCC 35; `count 0`; `In sync` |
| App. K | unchanged: FCHEM 281, PD 205, OPEN 134, 1,536 ID rows, no duplicates, Total 1,556. No ID was minted |
| Plan hunks | 90 hunks: 19 are pure rewraps with an identical word sequence; 71 change content. No prose line over 122 characters outside code blocks and tables differs from `0c76fa8` |

### Finding table

| Finding | Status | Evidence |
|---|---|---|
| H1 (R1P-040) | Fixed, verbatim | §56.3 BD-075 cell (L13861) is my replacement. BD-075 has BD-030, BD-050, BD-065, BD-450, BD-601 and BD-602 as ancestors. `br`: Done-when and acceptance item 1 equal the cell, and the Gate-arms bullet, failure row and Evidence line were added |
| H2 (R1P-033) | Fixed | BD-450 cell (L13837) verbatim. The BD-136 cell (L13989) carries my clause, with cc_v2 M3's G-RUNG-06 rerun after it; BD-136 has BD-116, BD-117 and BD-450 as ancestors. BD-450's e2e bullet is verbatim (`journey` = null, the fixture guard restored), and the stale "BD-116 and BD-117 rerun" bullet is gone. BD-116 verbatim. BD-117's body has the same effect ("the live `fchem-rung-network` (BD-116) rerun is recorded by BD-136, alongside BD-450's `GrantSet` check"). BD-136's Gate arms, Inputs and Evidence were updated |
| H3 (R1P-023) | Fixed, verbatim | §30.8 (L6794–6798) is rewrapped with the same words as my replacement. BD-552's Design and OPEN bullets are verbatim, and both guards are back |
| M1 (R1P-024) | Fixed, verbatim | G-ID-90 (L6759). The BD-142 cell carries the `PhysicalMeasurementEventId` arm, merged coherently with cc_v2 M1/M5 and cc_v3 M1; BD-142 has BD-552 and BD-555 as ancestors. The BD-142 gate row was added. BD-552's four edits are done: no "re-checked" clause, no P31-15 or P31-11 |
| M2 (R1P-034) | Fixed | closed by H1's BD-075 clause |
| M3 (R1P-008) | Fixed, verbatim | BD-602 and BD-030 cells (L13782–13783), and both e2e `Stage` lines |
| M4 (R1P-042) | Fixed, verbatim | §44.2 (L10450–10453) and BD-107's "All journeys" bullet |
| M5 (R1P-012) | Fixed | BD-034's `Unknown element symbol` row (tag form) |
| M6 (R1P-038) | Fixed, verbatim | BD-066's `Fix resolvable` row, which matches the cell's "the fix is resolvable" |
| M7 (R1P-027) | Fixed, verbatim | BD-551's `No batch value` honest control |
| M8 (R1P-013, 015, 018, 021) | Fixed, verbatim | BD-063's CG0-01, CG0-03, CG3-01 and CG3-11 rows; BD-040's CG3-01 row |
| L1 (R1P-002) | Fixed | App. F UA-26 "Needed" is M0 |
| L2 (R1P-002) | Fixed | the App. F promotion line is gone (no "promoted from provisional prose" remains), and §54.1 row 9 and BD-012 no longer say "provisional" |
| L3 (R1P-048) | Fixed | §29.7 (L6507–6510): the tag follows "writer" |
| L4 (R1P-022/042) | Fixed, verbatim | §56.0 rule 3 (L13556–13557) and BD-076 both say "must appear" |
| L5 (R1P-026) | Fixed | §50.2 G-CLM-04 (L12217) verbatim; BD-050's L7 split restored (tag form) |
| L6 (R1P-021) | Fixed | §48.3 CG0-03 (L11510), BD-040 and BD-041 all read "non-negative exact rational simplex (a declared zero fraction passes, CG3-07; beads R1, Phase C)" |
| L7 (R1P-028) | Fixed, verbatim | §34.5 (L7729–7731) and BD-052 name `ChainRoot` and `PhysicalMeasurementEventId` |
| L8 (R1P-051/052) | Fixed, verbatim | BD-086 and BD-087 cells (L13887–13888) and their e2e `Stage` lines say "initial touch" |
| L9 (R1P-011/027) | Fixed | §29.6 ID row (L6413) and App. K (L17204) verbatim. BD-551's Design `[U]` is replaced (tag form); remaining residue is R1 below |
| L10 (R1P-046) | Fixed, verbatim | BD-081 cell (L13876) and its CG4-03 honest control |
| L11 (wrapping) | Fixed | 19 pure-rewrap hunks; no prose line over 122 characters remains from Phase B or C |
| L12 (body residue) | Fixed, verbatim | BD-026; BD-036 (both); BD-032; BD-055; BD-087's failure row; BD-108's child-exec Design bullet; BD-450's GR-4 clause |
| Out-of-range note (BD-117 → BD-129) | Resolved by cc_v2 M3 | BD-117 cell (L13941) now reads "rerun on BD-116's `fchem-rung-network` Rank-slot provider when BD-136 records the M1 gates", and BD-136 carries that rerun |

Fix-pass hunks checked in my range for new defects: §29.6 ID row, §29.7, §30.7 G-ID-90, §30.8, §34.5, §44.2, §48.3,
§50.2, §54.1, §56.0 rule 3, App. F, App. K, and the cells of BD-030, BD-075, BD-081, BD-086, BD-087, BD-108, BD-117,
BD-136, BD-142, BD-450 and BD-602.
- Every word removed is one of my Current texts, or a change by another verifier merged into a shared cell. For
  example, BD-108's "wired when BD-103 closes" became "over BD-103's hostile set" once BD-103 became an ancestor.
- Apart from the BD-551 Design `[U]` that my L9 resolved, no `[U]`, fallback or refusal was dropped.
- Every rerun pointer names a bead that has both sides as ancestors.

### R1. BD-551 still marks the isotope refusal code and source as unknown (Low)

§13.1 reads "any unlisted isotope refuses `FCHEM-ID-UNKNOWN-ELEMENT`". The §29.6 ID row and App. K now cover "an
isotope absent from the pinned nuclide-mass table", and BD-551's Design (L9) names that table. Two BD-551 lines still
say the code and the source are unknown. They were already present at `0a13bad`, so this is Phase B residue that my
Phase C check missed.

There is no plan change, and BD-551's Done-when is unchanged, so its acceptance items stay as they are.

**`br`, BD-551 (`fc-bd-551-h69`), `## Failure modes and refusals`.**
- Current:
  ```text
  | Isotope without a provenance row | Typed refusal (OPEN-DATA-13 default; code [U], P31-6) |
  ```
- Replacement:
  ```text
  | Isotope without a provenance row | `FCHEM-ID-UNKNOWN-ELEMENT` (§13.1; §29.6 ID row; OPEN-DATA-13 default; beads R1, Phase C) |
  ```

**`br`, BD-551, `## OPEN items and defaults in force`.**
- Current:
  ```text
  - **[U]** isotope-mass source: default above.
  ```
- Replacement:
  ```text
  - **Isotope-mass source (resolved, §13.1; beads R1, Phase C):** the pinned sourced nuclide-mass table named in Design; its tier stays under OPEN-DATA-13.
  ```

Append `beads R1 Phase C re-check (cc_v1): R1` to BD-551's notes.

PASS R1P RECHECK cc_v1 DONE
