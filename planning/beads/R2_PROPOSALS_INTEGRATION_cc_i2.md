# Round-2 Bead Proposals Integration Log (`cc_i2`)

- **Phase:** B. Integration of the accepted entries of `planning/beads/R2_PROPOSALS.md` (22 entries; 21 Accept or
  Accept with correction, 1 Reject) into `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` and `br`.
- **Integrator:** `cc_i2` (Claude). No subagents were used.
- **Binding rules:** `AGENTS.md`, `R2_PROPOSALS_BRIEF.md` (the clause-by-clause rule for every changed Done-when),
  `R1_PROPOSALS_BRIEF.md` (Phase B and the rules for every phase), `BEADS_BRIEF.md`, `DECOMPOSE_BRIEF.md` (plan beads
  are features under work-package epics; `verify` checks the hierarchy).
- **Plan baseline:** the plan at `ac59eab` equals the register's `e46bff4` plan (no commit since touched it); every
  register "Current" string was re-counted on the live plan before editing and occurs exactly once (the two R2P-021
  short strings are substrings of its longer edits and become unique once those are applied, in register order).
- **Bead ids** resolved through `docs/delivery/bead_map.tsv`; every register id matched.
- **Not touched:** BD-035, BD-036, BD-039, BD-020, BD-130, BD-002 and BD-004 (being decomposed by other agents).
- **Mechanics:** plan edits with targeted `Edit` calls only; `br` writes with `RUST_LOG=error` and
  `--lock-timeout 60000`, bodies through `--description-file`, acceptance lists whole through
  `--acceptance-criteria` (never `--force`), notes through `--append-notes`.
- **Baseline checkers (before any edit):** `check_beads_dag.py` `ALL OK` (258 beads, 685 edges);
  `check_plan_ids.py` `cycles=0`, `topo_order_violations=0`, 21 known provenance findings; `verify` `VERIFY OK`
  (345 issues: 258 plan, 41 wp, 46 fw; 685 edges); `lint` 258 pass, 0 with problems.

## Entries

Each row gives the plan hunks, the `br` changes and, for every changed Done-when or rewritten acceptance item, the
clause-by-clause survival check required by `R2_PROPOSALS_BRIEF.md`.

### R2P-001 (Accept with correction): OPEN-OWN-13 (f) deadline
- **Plan.** §53.2 OPEN-OWN-13 Deadline cell: `(c), (d), (e) month 1 (...; (d) added, R1 review)` →
  `(c), (d), (e), (f) month 1 (...; (d) added, R1 review; (f) per OPEN-DATA-90, beads R2)`. §54.2 M0 "Owner rulings
  due": `OPEN-OWN-13 (c), (d) and (e) (month 1; default: ...; (d) restored, R2 review)` → `` (c), (d), (e) and (f)
  (month 1; default: ...; (f) every purpose without a release-specific recorded basis or an explicit expiring
  `ProvisionalGrant` denied (OPEN-DATA-90); (d) restored, R2 review; (f) added, beads R2) ``. The (f) default text is
  the §53.2 Default cell's (f) clause, restated; nothing narrower.
- **`br`.** None (register: BD-001 already reads "13 (c)(d)(e)(f) month 1"; BD-550 already says "by month 1"; BD-071
  rightly covers (c)–(e)). No body edited, so no note.
- **Done-when.** None changed. No new ID, no count change.

### R2P-003 (Accept with correction): one plan-wide reading of "signed" in §47.3
- **Plan.** §47.3 first paragraph: after "The system holds no long-lived secrets: no credentials, signing keys or
  passwords." the register's sentence is inserted verbatim ("Wherever this plan calls a record signed (a signed
  mapping, revocation, supersession, expiry, `RightsRecord` or check), it means attributed and review-attested: ...
  until OPEN-OWN-100's ruling names an external custodian (§30.8; beads R2)."). Reflowed at 118 characters: only the
  paragraph's first source line was rewrapped (it became six lines ending at "Session capabilities (§29.3) are"), and
  a python3 check confirmed the word sequence equals the original line with the sentence inserted. §47.7's
  strong-separation row (the one real-signature site) is untouched. No new ID, no count.
- **`br`.** Sweep of every plan-bead body and acceptance list for a signing scheme marked `[U]`, a held key or a
  cryptographic-signature scheme (python3 regex over `.beads/issues.jsonl`: `signing (scheme|key)`, `[U]`…`sign`,
  `ed25519|hmac|cryptographic sign|digital signature|keypair|public key|minisign|sigstore|cosign`):
  - BD-068 (`fc-bd-068-lyv`): "The signing scheme is not given [U]; per §47.3 (the system holds no signing keys) and
    §47.7 rule 4" → "Per §47.3, which gives every signed record in the plan this reading (beads R2; the system holds
    no signing keys), and §47.7 rule 4". The rest of the sentence (attributed, review-attested content-addressed event
    record; free-text "evidence changed" rejected) is unchanged. Acceptance item 6 unchanged, as the register says.
  - BD-157 (`fc-bd-157-zgfm`, the G-GYM-09 gate bead): its design invented "a deterministic fixture signing key /
    mock witness verifier"; now "a deterministic mock witness verifier over content-addressed fixture witness records
    ... no signing key is held, and a fixture witness record is an attribution, not an authenticated signature:
    §47.3, §47.7 rule 4; beads R2". "witness signatures are deterministic" → "fixture witness records are
    deterministic". The test-only policy fingerprint, the fixture witness (§27.3, §50.2 text) and production deny-all
    are unchanged.
  - Checked, no change needed: BD-550 (its `signed_by` curators, "counsel-signed" and "signed expiry date" quote plan
    text and claim no key; the new §47.3 sentence gives them the attribution reading), BD-552 (already carries the
    §30.8/§47.3 reading), and the other §50 gate beads (no hit).
  - Notes: `beads R2 proposals: R2P-003` on BD-068 and BD-157.
- **Done-when.** None changed. No edge.

### R2P-019 (Accept with correction): G-GYM-09's DUR4 refusal code
- **Plan.** §50.2 G-GYM-09 Pass cell: "and retrospective cohorts lacking §9.6 design refuse DUR4." → "... refuse
  DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element: no unit outside a §9.6 enrollment roster
  counts; beads R2)." App. K `FCHEM-DUR-INSUFFICIENT-UNITS` location `§7.6 (also §29.6)` → `§7.6 (also §27.3, §29.6,
  §50.2)`.
- **Residue fix (beyond the register's exact edit, same entry).** The register's verification quotes §27.3 (G-GYM-09's
  section) as naming no code either; left alone it would disagree with §50.2. §27.3: "and retrospective cohorts
  lacking §9.6 enrollment/ascertainment design refuse DUR4." → "... refuse DUR4 (`FCHEM-DUR-INSUFFICIENT-UNITS`; beads
  R2)." Same existing code, no scope change; App. K's location list includes §27.3 accordingly.
- **`br`.** BD-157 (`fc-bd-157-zgfm`): the four `[U]`/default sites now cite the plan: the refusal-arm list
  ("refused `FCHEM-DUR-INSUFFICIENT-UNITS`, naming the missing §9.6 element (§50.2 G-GYM-09; beads R2)"), the Design
  bullet ("The refusal is `FCHEM-DUR-INSUFFICIENT-UNITS` (§50.2 G-GYM-09 and §27.3; §7.6, §29.6; beads R2)"), the OPEN
  line (now "resolved, beads R2 ... no default is in force") and the e2e expectation ("refuses DUR4
  (`FCHEM-DUR-INSUFFICIENT-UNITS`)"). Note `beads R2 proposals: R2P-003 ..., R2P-019 ...`.
- **Done-when.** None changed. No new ID.

### R2P-005 (Accept with correction): canonical refusal names at CGX-08 and OPEN-GYM-01
- **Plan.** §48.9 CGX-08: "else it refuses (FCHEM-REF-303) |" → "else it refuses (FCHEM-PROT-RATE-EXTRAPOLATION, alias
  FCHEM-REF-303) |". §53.1 OPEN-GYM-01: "nothing says "conformant" (FCHEM-REF-104) |" → "(...
  (FCHEM-PROT-CONFORMANCE-UNPINNED, alias FCHEM-REF-104) |". App. K locations: FCHEM-PROT-RATE-EXTRAPOLATION `§5 (also
  §23.3, §29.6, §56.4)` → `§5 (also §23.3, §29.6, §48.9, §56.4)`; FCHEM-PROT-CONFORMANCE-UNPINNED `§23.3 (also §29.6,
  §50.2)` → `§23.3 (also §29.6, §50.2, §53.1)`. The alias rows (FCHEM-REF-303 at §48.9, FCHEM-REF-104 at §53.1) stay
  true. Residue grep `FCHEM-REF-\d{3}\)` over the plan: every remaining alias stands beside its canonical code
  (§45 L10719, §50.2 G-GYM-06, and the two rows edited here). No new ID.
- **`br`.** Grep of every bead body and acceptance list for `FCHEM-REF-104|303`: only BD-085, BD-089 and BD-090, each
  already canonical with the alias; the OPEN-GYM-01 refusal owners (BD-085, BD-086, BD-152) all name
  `FCHEM-PROT-CONFORMANCE-UNPINNED`. No bead edited, so no note.
- **Done-when.** None changed.

### R2P-006 (Accept with correction): G-GYM-13's planted campaigns before OPEN-OWN-02
- **Plan.** §50.2 G-GYM-13 Pass cell: the register's clause is appended verbatim after "... matches the ledger":
  "; until OPEN-OWN-02 admits §46.8 campaigns, the planted campaigns are batteries of `study.run` jobs charged to one
  lineage (INV-GYM-18), never an executed `Campaign`, so the chunked one is refused `FCHEM-GYM-CHUNKING`, not
  `FCHEM-SUB-CAMPAIGN-UNAPPROVED` (as BD-106; beads R2)". The Evidence cell ("Planted campaigns") and On-fail cell are
  unchanged; §28.4 keeps its summary sentence. `study.run`, INV-GYM-18 and both codes were grepped as existing plan
  terms. No new ID.
- **Clause check (Pass cell, not a Done-when).** Old clauses: (1) planted chunked campaign refused; (2) planted retry
  storm charged in full; (3) scorecard envelope-exceeded count matches the ledger. All three stay verbatim; one
  staging clause is added, which makes clause (1) live (it names the expected code), so nothing narrows.
- **`br`.** BD-102 (`fc-bd-102-x36`): the OPEN bullet "[U] "planted campaigns" before OPEN-OWN-02 ... charged to one
  campaign account and lineage ... (round log, Q-2)" becomes "(resolved by §50.2 G-GYM-13; beads R2)" and quotes the
  new Pass-cell text ("one lineage", not "campaign account"); its fail-closed rule that a fixture executing a
  `Campaign` is refused `FCHEM-SUB-CAMPAIGN-UNAPPROVED` and is not G-GYM-13 evidence is kept. The chunking planted arm
  now reads "... run as a battery of `study.run` jobs on one lineage (§50.2); it refuses `FCHEM-GYM-CHUNKING`, not
  `FCHEM-SUB-CAMPAIGN-UNAPPROVED`". The chunking-detector `[U]` (line 79) is a different open point and stays.
  Acceptance items unchanged (item 3 already names `FCHEM-GYM-CHUNKING`). Note `beads R2 proposals: R2P-006`.
- **Done-when.** None changed. No edge.

### R2P-011 (Accept with correction): a validity record sealed after outcome access (BD-117)
- **Plan.** §12.5 item 2: "sealed before outcome access: cohort" → "sealed before outcome access (a record sealed
  after it refuses `FCHEM-CLM-SEAL-AFTER-ACQUISITION` and the slot stays `Prior`; beads R2): cohort". Reflowed: the
  item's first three source lines became four, the fourth ending at the original third line's last word ("effect,");
  python3 confirmed the word sequence. App. K `FCHEM-CLM-SEAL-AFTER-ACQUISITION` location `§7.2 (also §7.6, §29.6)` →
  `§7.2 (also §7.6, §12.5, §29.6)`. Existing code (fix preference 2); no new ID.
- **`br`.** BD-117 (`fc-bd-117-r78`): OPEN bullet "No OPEN item names the validity record's type or the refusal code
  for a record sealed after outcome access [U]; default: such a record admits nothing and the slot stays `Prior`" →
  "No OPEN item names the validity record's type [U]. A record sealed after outcome access refuses
  `FCHEM-CLM-SEAL-AFTER-ACQUISITION` and the slot stays `Prior` (§12.5 item 2; beads R2)"; the unit test "Seal ... its
  refusal code is unstated [U]" now names the code; the failure table gains the row "Validity record sealed after
  outcome access | `FCHEM-CLM-SEAL-AFTER-ACQUISITION`; the slot stays `Prior`". The register's acceptance item is
  appended as item 16 ("A validity record sealed after outcome access refuses `FCHEM-CLM-SEAL-AFTER-ACQUISITION` and
  the slot stays Prior (§12.5)"); items 1–15 unchanged. Note `beads R2 proposals: R2P-011`.
- **Done-when.** None changed.

### R2P-012 (Accept with correction): BD-560's M1 latent-target refusal code; G-DATA-99 staged
- **Plan.**
  - §50.1 G-DATA-99 Pass cell: "... scoring follows §10.2 `ScoringTarget` |" → "... `ScoringTarget` from M2 (BD-456);
    at M1 such targets are refused as observations (`FCHEM-GYM-SCORING-TARGET`; BD-560; beads R2) |".
  - §56.4 BD-560 Done-when: "targets are refused as observations at M1 until BD-456's ..." → "targets are refused as
    observations at M1 (`FCHEM-GYM-SCORING-TARGET`; beads R2) until BD-456's ...".
  - §29.6 GYM owner cell: "`fchem-vv` with `fchem-gym` (-COUPLING-UNDECLARED, -SALVAGE-UNREGISTERED, -EXTENSION-GAP,
    -REPLAY-INCOMPLETE)" → "(..., -REPLAY-INCOMPLETE, -SCORING-TARGET; beads R2)".
  - App. K `FCHEM-GYM-SCORING-TARGET` location `§10.2 (also §10.6, §29.6)` → `§10.2 (also §10.6, §29.6, §50.1,
    §56.4)`. **Correction to the register:** it said "adds §34.7 and §50.1", but the code does not occur in §34.7;
    it occurs in §50.1 (G-DATA-99) and §56.4 (the BD-560 row), so those two are listed (python3 section scan).
- **Done-when clause check (BD-560).** Word diff old → new: one insertion, "(`FCHEM-GYM-SCORING-TARGET`; beads R2)",
  after "refused as observations at M1"; no word of the old text is missing. Old clauses, each verbatim in the new
  text: (1) `TargetAudit` graph, four shared-node kinds, four target classes in `fchem-vv`; (2) `Tautology` /
  `TrainTestLeakage` refused via `FCHEM-DATA-CIRCULAR-TARGET`; (3) valid models with shared measured exogenous inputs
  permitted with single-counted §6.7 covariance (0.20000 / 0.24993 MPa); (4) `FittedParameter` /
  `LatentStateInference` refused as observations at M1 until BD-456's `ScoringTarget` (now with its code); (5) one
  `DependenceGroupId`; (6) unit tests per class and graph case; (7) property: class never upgrades without a new
  independent event; (8) G-DATA-99 both ways with PD-441 failing; (9) e2e `J0-network` validation-target census,
  JSON-lines log. No bead is newly named.
- **`br`.** BD-560 (`fc-bd-560-821`): Done-when section and acceptance item 1 set to the new plan text (both
  checked equal to the HEAD plan text before the write; stored values re-read equal). The six `[U]`/uncoded sites
  name `FCHEM-GYM-SCORING-TARGET`: the scope bullet, the Design "Latent targets" paragraph (with the §29.6
  co-ownership), the resolved OPEN bullet, the "No OPEN item" bullet, the unit test and the failure-table row. Items
  2–N unchanged. Note `beads R2 proposals: R2P-012`.

### R2P-017 (Accept with correction): §56.5's open check on BD-165 → BD-145, closed (edge kept)
- **Plan.** §56.5 D-003 paragraph, one exact-string replacement across the line break: "The polishing round checks
  whether BD-165 needs BD-145 and, if not, / drops that edge so WLF/TTS (NS-03) survives the widest freeze too." →
  "BD-165 keeps its edge to BD-145 for CG3-05's `fchem-rung-meso` arm (§48.6), so under the widest / freeze WLF/TTS
  (NS-03) waits with `fchem-rung-meso` (checked, beads R2)." Residue grep for "BD-165 needs BD-145" and "polishing
  round checks": none left. No edge change, so the D-003 closure and the 75 branch projections are untouched.
- **`br`.** BD-165 (`fc-bd-165-gulq`): the BD-145 Inputs entry now states the single reason ("CG3-05's
  `fchem-rung-meso` arm is the single reason this bead depends on BD-145 (§56.5, checked, beads R2)") instead of
  "§56.5 asks the polishing round whether BD-165 needs BD-145 at all"; the D-003 OPEN bullet quotes the new §56.5
  sentence and drops "records the edge question as a proposal; the edge stays until the lead rules"; its
  gated-not-dropped rule under the widest manifest is kept; the plan-reference line reads "the BD-165 → BD-145 edge
  kept for CG3-05's meso arm". Note `beads R2 proposals: R2P-017`.
- **Done-when.** None changed. No edge.

### R2P-021 (Accept with correction): OPEN-OWN-10's polyol-family default, one three-family text
- **Plan** (in register order, so the two short strings were unique when edited):
  - §53.2 OPEN-OWN-10 Default: "Ester and ether as separate families; all PCM chains carried" → "Ester, ether and
    polycarbonate as separate families (no cross-family pooling, §28A A09; beads R2); all PCM chains carried";
  - §54.3 "-10 (ester and ether as separate families; all PCM chains carried)" → "-10 (ester, ether and polycarbonate
    as separate families; all PCM chains carried)";
  - §54.13 "Ester and ether as separate families; all PCM chains" → "Ester, ether and polycarbonate as separate
    families; all PCM chains";
  - §11.2 "ester and ether as separate families" → "ester, ether and polycarbonate as separate families".
  - App. K's OPEN-OWN-10 row unchanged. Residue: every "separate families" site now names three families (§11.2, §26.5
    "ester, ether, carbonate", §39.3, §39.13, §53.2, §54.3, §54.13; python3 section scan). This widens the set of
    unpooled families, so it tightens, not loosens, the A09 default.
- **`br`.** BD-139 (`fc-bd-139-8gsk`, the OPEN-OWN-10 recorder): its OPEN-table row quoted the two-family §53.2
  default; it now quotes the new §53.2 text. BD-166 (`fc-bd-166-0gvm`): its OPEN bullet, which recorded the three-way
  mismatch as a round-2 question, now quotes the single §53.2 default and lists the sections that agree; its "keeps
  all three unpooled" rule is unchanged. BD-139's acceptance items do not state the family default (grep), so none
  changed. Notes `beads R2 proposals: R2P-021` on both.
- **Done-when.** None changed.

**Checkers after batch 1** (R2P-001, -003, -005, -006, -011, -012, -017, -019, -021): `check_plan_ids.py` `cycles=0`,
`topo_order_violations=0`, the same 21 known provenance findings; `check_beads_dag.py` `ALL OK` (258 beads, 685
edges); `verify` `VERIFY OK` (685 edges); `lint` 258 pass, 0 with problems (hierarchy: another agent's decomposition
in progress, 0 problems).

### R2P-008 (Accept with correction): BD-120's closing form when OPEN-RUNG-17 stays unconfirmed
- **Plan.**
  - §56.4 BD-120 Done-when: after "if no pilot sampler passed BD-402," the arm ", or if BD-072 recorded the
    OPEN-RUNG-17 default (production runs withheld) and no confirmation exists by G-RUNG-07's month-6 end," is
    inserted; "(§56.7 item 5; R4 review)." → "(§56.7 item 5; R4 review; beads R2).".
  - §53.1 OPEN-RUNG-17 Default cell: "... withheld until confirmation (beads R1) |" → "... withheld until confirmation
    (beads R1); an item still unconfirmed at G-RUNG-07's month-6 end records KILL-RUNG-04 `UNMEASURED-KILLED`, status
    `OperationallyBlocked` (BD-120; beads R2) |". Deadline cell (Month 2) unchanged.
- **Done-when clause check (BD-120).** Word diff: one insertion (the new arm) and "review)." → "review; beads R2)."
  (provenance only). Old clauses, each verbatim in the new text: 1. "The NPT density is taken only from samplers that
  passed BD-402" — kept; 2. "one RULE 1.1 run on a host qualified by BD-606, retries charged" — kept; 3. "density
  inside the band declared before the run" — kept; 4. "timing receipt" — kept; 5. "KILL-RUNG-04 status recorded" —
  kept; 6. "as `UNMEASURED-KILLED` with status `OperationallyBlocked` if no pilot sampler passed BD-402" — kept, with
  the new arm appended as a second condition of the same disposition (an extra closing form; nothing narrowed); 7.
  "never as BET-09's measured miss" — kept, and it governs the new arm too; 8. "**No-runner form**: if no eligible
  host can run the pilot, close on the G-RUNG-07 `Unavailable` record and the dated KILL-RUNG-04 `UNMEASURED-KILLED`
  disposition (§46.1; R6 review)" — kept verbatim.
  - Beads named by the new arm: BD-072 ("uses" its record) is an ancestor of BD-120 (via BD-119; `anc.py` over the
    live plan and over `beads_graph.json`: both True). G-RUNG-07 is BD-120's own gate (§50.2, months 2–6).
  - Not loosened: `OperationallyBlocked` is one of §54.0 rule 7's unmeasured dispositions, and KILL-RUNG-04's
    consequence ("SR3 stays a gated campaign lane with no slot admitted") is the fail-closed outcome.
- **`br`.** BD-120 (`fc-bd-120-h2g`): Done-when section and acceptance item 1 set to the new plan text (old values
  checked equal to the HEAD plan first; stored values re-read equal). Design step (0) drops "see OPEN items and P-A-1
  in the round-2 log" and states the new closing form; the OPEN-RUNG-17 bullet replaces "The Done-when names no
  closing form ... the lead is asked for the form (proposal P-A-1)" with the plan's form. Acceptance items 2–10
  unchanged, item 10 ("No production run while BD-072 records OPEN-RUNG-17 unconfirmed ...") included. Note `beads R2
  proposals: R2P-008`.

### R2P-010 (Accept with correction): BD-142's M1 gates of its own blockers
- **Plan.**
  - §56.4 BD-142 Done-when: after "G-DATA-92 (BD-556)," the register's text is inserted verbatim: "G-GYM-100 (BD-607),
    G-GYM-101 (BD-609), G-CLM-100 (BD-608; its OS arm deferred until OPEN-OWN-100 chooses strong separation),
    G-SUB-104's M1 arms (BD-084; restore on BD-675, extended by BD-607 and BD-608, or BD-675's recorded deferral;
    beads R2),", before "the worked trace (BD-300; ...)".
  - §54.3 Acceptance cell: after "G-SUB-100 per host class (BD-606, PD-250)." the sentence "Runs, coupling, authority
    and durability: G-GYM-100 (BD-607), G-GYM-101 (BD-609), G-CLM-100 (BD-608; OS arm after OPEN-OWN-100), G-SUB-104's
    M1 arms (BD-084, BD-675, BD-607, BD-608; beads R2)." is inserted, before "BD-675 records store recovery or its
    deferred disposition (§29.7), outside wedge acceptance." (kept).
  - Each gate's staging matches its §50 row: G-GYM-100 "Every CI run from M1 (BD-607)", G-GYM-101 "Every CI run from
    M1 (BD-609)", G-CLM-100 "M1 (BD-608); the OS arm only after OPEN-OWN-100 chooses strong separation", G-SUB-104
    "M1: write/recovery qualification (BD-084) ...; restore qualification on that path (BD-675, extended by BD-607 and
    BD-608; R7 review)". No new ID, no edge.
- **Done-when clause check (BD-142).** Word diff: one insertion (the four gate records); no old word missing. Every
  old clause stays verbatim and in place: rows 1–9 PASS or named fallbacks with fresh receipts; 22 crates plus the
  worker or the KILL-WK-03 record (BD-016/BD-082 projection, BD-183 under no-runner) with rows 1, 2, 6, 8 on
  fallbacks, the "tooling proven" label, worker built/admitted counts, BD-078/BD-079 gated; the manifest's expected,
  executed and deferred gate IDs; the §54.3 kill checks by name (KILL-WEDGE-02, KILL-GYM-04, KILL-DATA-04,
  KILL-RUNG-01); the OPEN-SUB-100/170 confirmations (KILL-WK-03, BD-081's arms, KILL-SUB-03 for `macos-dev`,
  `linux-cgroup2` deferred); the out-of-wedge M1 gates G-CLM-71 (with the BD-100 passport and the BD-129 rerun),
  G-CLM-73, G-ID-04, G-ID-70 (with the estimand digests), G-DATA-90, G-DATA-92, the worked trace, G-ID-90 (b); the
  phase review's defaults. "Recorded from their owning beads" now also covers the four added gates; every owner named
  is an ancestor of BD-142 (`anc.py`, live plan and `beads_graph.json`: BD-607, BD-608, BD-609, BD-084, BD-675 all
  True).
- **`br`.** BD-142 (`fc-bd-142-vjyv`): Done-when section and acceptance item 1 set to the new plan text (old values
  checked equal to HEAD first; stored values re-read equal). The blocker-table rows for BD-607, BD-608 and BD-609 and
  the evidence bullet said "cited from its close evidence (P-C-2)"; they now say "recorded here per the Done-when
  (beads R2)", and the evidence bullet lists all four gates with G-SUB-104's owners and BD-675's deferral (the
  register's "not required by the Done-when" note did not exist verbatim; the P-C-2 pointers were its form). The
  register's appended acceptance item is item 15 (the four gate records); items 2–14 unchanged. Note
  `beads R2 proposals: R2P-010`.

### R2P-014 (Accept with correction): BD-501's e2e is a bead-owned chamber-aging fixture
- **Plan.** §56.5 BD-501 Done-when, last clause: "e2e: a J-A-03 aging comparison sealed and replayed with JSON-lines
  allocation and deviation-strategy logs |" → "e2e: a bead-owned chamber-aging allocation fixture (foam-body coupons
  under a chamber factor; §56.0 rule 3) sealed and replayed with JSON-lines allocation and deviation-strategy logs,
  its sealed `ExperimentalUnitHierarchy` consumed by BD-164's G-GYM-10 battery (beads R2) |" (register text
  verbatim). No edge, no new stage.
- **Done-when clause check (BD-501, this entry's hunk).** Old e2e clause split: (a) "sealed" — kept; (b) "replayed" —
  kept; (c) "JSON-lines allocation and deviation-strategy logs" — kept; (d) the stage "a J-A-03 aging comparison" —
  replaced, as the register directs, by a bead-owned fixture, because §37.4 J-A-03 has no aging stage and its composer
  BD-170 is not a descendant (register verification). Added: the sealed hierarchy is "consumed by BD-164": BD-164 is a
  **descendant** of BD-501 (`anc.py`: BD-501 is an ancestor of BD-164, plan and graph True), which is the right
  direction for a consumer; BD-501 claims nothing BD-164 produces.
- **`br`.** See R2P-015 for the combined BD-501 write. Body: the purpose line, the scope e2e bullet, the e2e "Stage"
  and "Fixture form" lines (the J-A-03 caveat "(see the round-2 proposal on this bead)" dropped; the fixture "claims
  no J-A-03 journey stage"), the integration test ("for the chamber-aging allocation fixture"; log field `journey =
  null`, `stage` the fixture name, as §56.0 requires of non-journey checks), the evidence line and the green-test line
  all say "chamber-aging allocation fixture" instead of "J-A-03 aging comparison". Acceptance item 8 ("J-A-03 aging
  comparison e2e check seals and replays allocation and deviation-strategy JSON-lines logs with G-GYM-80 ledger
  receipt") was made stale by this Done-when change; rewritten in place, clause by clause: seals — kept; replays —
  kept; allocation and deviation-strategy JSON-lines logs — kept; G-GYM-80 ledger receipt — kept; stage → the
  bead-owned fixture; BD-164 consumption added. Note covers R2P-014 and R2P-015.

### R2P-015 (Accept with correction): Shadow Lab replays owned by BD-180
- **Plan.**
  - §56.5 BD-501: "replayed on Shadow Lab once BD-167 lands)" → "replayed on BD-167's Shadow Lab at BD-180; beads
    R2)"; "wired through `ingest.observation` on Shadow Lab once BD-151 and BD-167 land;" → "wired through
    `ingest.observation` on Shadow Lab at BD-180 (BD-151, BD-167; beads R2);".
  - §56.5 BD-167: after "and G-DATA-11 in fixture mode" the register's parenthetical "(seal and score ends on BD-104's
    fixture-local `PredictionSeal` records; rerun on BD-156's live seal chain at BD-180; beads R2)".
  - §56.5 BD-180: before "the M3 bead round minted from §56.6" the register's clause "BD-167's Shadow round trip rerun
    on BD-156's live seal chain, with BD-501's planted-world arms (run-order drift, chamber design, swapped run)
    replayed through it" **plus a freeze form the register omitted**: ", recorded deferred only where the selected
    D-003 manifest gates BD-167 (beads R2);". Reason: §56.5's D-003 paragraph puts BD-167 in the widest freeze's gated
    closure ("BD-167 (the Shadow Lab moves with BD-165)") and releases "BD-180 → ... BD-167" under it, so without this
    form BD-180 could never close under the widest manifest. The wording copies BD-180's existing form for G-RUNG-40
    and G-RUNG-61 ("recorded deferred only where the selected D-003 manifest slips their rows"). Under the scoped
    default the replay is required; nothing narrows. `check_beads_dag.py` stays `ALL OK` with it (75 of 75
    projections).
- **Done-when clause check.**
  - **BD-501** (word diff: the two replay phrases plus the R2P-014 e2e change; "BD-151", "BD-167", "once", "land(s)"
    appear only as tokenization changes inside "BD-167's", "(BD-151, BD-167;"). Old clauses, each kept: the eight
    types in `fchem-gym` sealed with the analysis model; PD-183a and PD-183b (`FCHEM-GYM-PSEUDOREPLICATION`); the
    split-plot fixture (4 chambers × 6 coupons × 3 scans; df = 2 whole-plot, df = 18 subplot); ED-22 power
    (0.926 → 0.355; 0.3230 → 0.9184) and the nested-optimum property; the planted-world arms (FPR 0.456/0.050,
    0.252/0.048, CGR-80) — still "simulated `fchem-vv` fixtures", their **replay** moved to BD-180, quoted there;
    G-GYM-80 (e): `lab.sheet` run order and `FCHEM-GYM-NO-ALLOCATION-PLAN`, PD-484, `AsAssignedPolicy` (RMSE 1.0),
    `RealizedMaterialPrediction` (RMSE 0.0), unmeasured swap unresolved (`FCHEM-GYM-DEVIATION-STRATEGY`) — still
    "wired through `ingest.observation` on Shadow Lab", now "at BD-180 (BD-151, BD-167)", i.e. BD-180's "swapped run"
    replay; the e2e (R2P-014).
  - **BD-167** (word diff: one insertion, no word lost): G-DATA-10 (every artefact `SHADOW`, ER-V refused), G-DATA-11
    in fixture mode with synthetic origin preserved, the production-ingest refusal and the e2e all kept. The new
    parenthetical names BD-104 ("uses": an **ancestor**, `anc.py` True) and BD-156/BD-180 for the rerun, which BD-167
    does not claim; BD-180 owns it.
  - **BD-180** (word diff: one insertion, no word lost): every old clause verbatim (rows 1–8 and freeze forms, the
    M2 records outside the wedge rows, the scorecards, the crate counts, the §54.4 kill checks, the M3 round). The
    added "reruns" clause names BD-167, BD-156, BD-501 and (through BD-501's text) BD-151: all **ancestors** of BD-180
    (`anc.py`, plan and `beads_graph.json`: True for each).
- **`br`.**
  - BD-501 (`fc-bd-501-s1p3`): Done-when section and acceptance item 1 set to the new plan text (R2P-014 and R2P-015
    together; old values checked equal to HEAD). Body: the planted-world bullet "(replayed on `BD-167`'s Shadow Lab at
    `BD-180`; beads R2)"; the out-of-scope line now says BD-180 replays the wiring interface through BD-167's Shadow
    Lab on BD-156's live chain; the OPEN bullet "Shadow Lab wiring order [U]" became "(resolved, beads R2)" and quotes
    the new Done-when and BD-180's clause. Acceptance item 6 ("..., replayed on Shadow Lab once BD-167 lands") was
    made stale by this change; rewritten in place: arms, CGR-80, FPR figures kept; "replayed on BD-167's Shadow Lab at
    BD-180 (beads R2)". Note `beads R2 proposals: R2P-014 ..., R2P-015 ...`.
  - BD-167 (`fc-bd-167-w62m`): Done-when section and acceptance item 1 set to the new plan text. Body: the "Graph
    limit" paragraph drops "(see the round-2 log's proposal)" and says BD-180 reruns the round trip; the
    `AllocationPlan` arm "waits for an edge to BD-501 (proposal)" → "no sealed `AllocationPlan` arm runs here; BD-180
    replays BD-501's arms through this kit"; the OPEN bullet quotes the new BD-501 text. Acceptance item 6
    ("End-to-end J-A and J-B Shadow Lab round trips (including BD-501 swapped-run replay) pass ...") claimed a replay
    this bead cannot run (BD-501 is not an ancestor; item 7 already says no claim rests on BD-501); rewritten in
    place: J-A and J-B round trips, JSON-lines logs and G-DATA-10/-11 receipts kept; the swapped-run replay **moved**
    to BD-180, whose new Done-when clause names "swapped run". Note `beads R2 proposals: R2P-015`.
  - BD-180 (`fc-bd-180-i327`): Done-when section and acceptance item 1 set to the new plan text. Body: a new e2e
    bullet for the rerun and replay (expected figures from BD-501's Done-when; G-DATA-10; `journey` null; deferral
    under a manifest that gates BD-167); evidence item 8 added. The register's appended acceptance item is item 12.
    Note `beads R2 proposals: R2P-015`.

### R2P-018 (Accept with correction): BD-188's drift control and BD-189's frozen timestep
- **Plan.** §56.5 BD-188: "the energy-drift control passes at the frozen timestep without bond constraints (or with
  declared constraints if added to `g-rung-15.toml`; beads R1)" → "the energy-drift control passes at the timestep
  declared in the probe configuration without bond constraints (or with declared constraints; beads R1), the values
  BD-189's `g-rung-15.toml` freezes (beads R2)". §56.5 BD-189: "freezes the §17.7 workload: a named ~30,000-atom
  all-atom system, timestep, bonded and long-range terms," → "..., timestep (with any constraint set; equal to those
  BD-188's energy-drift control passed at, else that control reruns at the frozen values before any timed run; beads
  R2), bonded and long-range terms,". Register text verbatim; no edge.
- **Done-when clause check.**
  - **BD-188** (word diff: "frozen" → "declared in the probe configuration"; "constraints if added to
    `g-rung-15.toml`;" → "constraints;"; ", the values BD-189's `g-rung-15.toml` freezes (beads R2)" added). Old
    clauses: (1) PD-28 (planted Newton's-third-law violation) fails — kept; (2) the energy-drift control passes —
    kept; (3) "at the frozen timestep" — now "at the timestep declared in the probe configuration": the bead can only
    test a value it declares, and the binding of the frozen value to that tested value **moved to BD-189's Done-when**
    ("equal to those BD-188's energy-drift control passed at, else that control reruns at the frozen values before any
    timed run"), so every timed run is still gated by a passed drift control at the frozen values; (4) "without bond
    constraints" — kept; (5) the declared-constraint option — kept ("or with declared constraints"), its "if added to
    `g-rung-15.toml`" location now covered by "the values BD-189's `g-rung-15.toml` freezes" and BD-189's "with any
    constraint set". Every other clause (bonded terms, electrostatics or cutoff, dev-only force field,
    finite-difference unit tests, C1 and C2 modes, metamorphic rigid motion, JSON-lines log, `check-schedule`) is
    verbatim. BD-189 is named only as the bead that freezes the values (a descendant; BD-188 uses nothing from it).
  - **BD-189** (word diff: "timestep," → "timestep (...; beads R2),"; no word lost). Every old clause verbatim (the
    frozen workload list, BLAKE3 in the receipt, the capped run, C1/C2 with own receipts, the cap-stopped and
    post-freeze-edit rejections with PD-550, the No-runner form, the month-12 `UNMEASURED-KILLED` close). The added
    clause "uses" BD-188's control: BD-188 is an **ancestor** of BD-189 (`anc.py`, plan and graph True).
- **`br`.** BD-188 (`fc-bd-188-4gc3`) and BD-189 (`fc-bd-189-ryba`): Done-when sections and acceptance items 1 set to
  the new plan text (old values checked equal to HEAD first). BD-188's OPEN bullet ""The frozen timestep" before the
  freeze [U] ... Raised to the lead as a proposal" became "(resolved, §56.5 BD-188 and BD-189; beads R2)" quoting both
  Done-whens, and its gate-table honest-control cell quotes the new text. BD-189's Design bullet "Fail-closed default
  [U] (round-2 proposal ...)" now quotes its Done-when, and the runner-refusal test cites "(Done-when; beads R2)"
  instead of "(default above [U])". BD-188's acceptance item 14 already states the same rule; no other item changed.
  Notes `beads R2 proposals: R2P-018` on both.

**Checkers after batch 2** (R2P-008, -010, -014, -015, -018): `check_plan_ids.py` `cycles=0`,
`topo_order_violations=0`, 21 known findings; `check_beads_dag.py` `ALL OK`, 75 of 75 projections, no draws-on
mismatch; `verify` `VERIFY OK` (685 edges; 356 issues, of which 11 are other agents' new children); `lint` 258 pass,
0 with problems.

### Batch 3: the four edges and §56.1
**§56.1 (combined, per the register's "Combined projection", which supersedes R2P-002's single-edge count):**
- "M2 outline: 74) and 685 dependency edges. The" → "M2 outline: 74) and 689 dependency edges. The";
- "and Phase C added BD-108 → BD-103 (beads R1, Phase C). At R3 it" → "... (beads R1, Phase C); beads R2 added four
  edges (BD-132 → BD-128, BD-172 → BD-506, BD-185 → BD-089, BD-553 → BD-018; beads R2). At R3 it";
- FACT header: "rerun at R3, after the R3X review, after the R6X review, after R7, 2026-11-28, and / after beads R1
  proposals, 2026-11-29)" → "..., after R7, 2026-11-28, / after beads R1 proposals, 2026-11-29, and after beads R2
  proposals, 2026-11-29)".
- The chain sentence and the SCC sentence are unchanged: `check_beads_dag.py` after the edges reports chains BD-016 7,
  BD-075 27, BD-142 42, BD-180 52 and "largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39',
  'WP-41']", as before; `beads 258 edges 689`; 75 of 75 projections; no draws-on mismatch; `ALL OK`.
- **`br` edges** (ids from `bead_map.tsv`), each `✓ Added dependency ... (blocks)`, rc 0:
  `br dep add fc-bd-553-bmg fc-bd-018-wo7`; `br dep add fc-bd-185-kj94 fc-bd-089-ysp`;
  `br dep add fc-bd-132-v9pc fc-bd-128-22d`; `br dep add fc-bd-172-ecl2 fc-bd-506-g88i`. `verify` then:
  "plan: 258 beads, 689 edges; br: 356 issues, 689 blocks edges between BD issues / VERIFY OK"; `br dep cycles`
  count 0. None of the four dependents has children, so the DECOMPOSE_BRIEF reachability rule is unaffected.

### R2P-002 (Accept with correction): BD-553 → BD-018 (BD-605, BD-192: no edge)
- **Plan.** §56.3 BD-553 Depends-on `BD-003, BD-017` → `BD-003, BD-017, BD-018`; §56.1 as above. WP-39 already draws
  on WP-31 (BD-018's WP), so §55.1 is unchanged. BD-018's row is above BD-553's (table order kept).
- **`br`.** Edge added. BD-553 (`fc-bd-553-bmg`): Inputs gain "**BD-018** (added in beads R2): the `data/journeys/`
  layout and the §56.0 JSON-lines log schema; its field names fix this bead's per-case log lines, and its schema
  check (`xtask journey --check-schema`; "the §56.0 log schema validates a sample line") validates them"; the e2e
  paragraph drops "note BD-018 is a table sibling under BD-017, not an ancestor — see R2 proposal ... so this bead
  emits the §56.0 fields directly" and validates each case's log line against BD-018's schema. The four G-DATA-94
  cases, the clean-clone job, `"journey": null` and RULE 1.1 are unchanged. BD-605 and BD-192 unchanged (register:
  no defect; their §56.0 field-list default stands). Note `beads R2 proposals: R2P-002` on BD-553.
- **Done-when.** None changed.

### R2P-009 (Accept): BD-185 → BD-089
- **Plan.** §56.4 BD-185 Depends-on `BD-088, BD-125` → `BD-088, BD-125, BD-089`; §56.1 as above. Both WP-18; BD-089's
  row above BD-185's.
- **`br`.** Edge added. BD-185 (`fc-bd-185-kj94`): the "Not an ancestor: BD-089 ... a zero count read while BD-089
  is open is recorded as unmeasured" Inputs entry became "**BD-089** (added in beads R2)": its CGX-08
  `FCHEM-PROT-RATE-EXTRAPOLATION` [303] refusal and PD-51, the producer of the counted refusals, with the count read
  only after BD-089 closes; the OPEN bullet "Missing edge (P-C-1)" became "Edge BD-185 → BD-089 (beads R2)"; the
  out-of-scope line says BD-089 is a dependency. Acceptance item 11 carried the dropped default ("a zero rate-refusal
  count read while BD-089 is open is recorded as unmeasured (missing edge, round-2 proposal)"); rewritten in place:
  the full §56.0 field list kept verbatim; the default replaced, as the register directs, by "the rate-refusal count
  is read only after BD-089 (its producer, now a dependency) closes, so no zero count from an absent producer is ever
  read as the measured "no rate refusal fires"". The guard's intent (never a measured miss from an absent producer)
  survives in a stronger form. Note `beads R2 proposals: R2P-009`.
- **Done-when.** None changed.

### R2P-013 (Accept with correction): BD-132 → BD-128, with §55.1 WP-33 drawing on WP-36
- **Plan.** §56.4 BD-132 Depends-on `BD-089, BD-096, BD-082` → `BD-089, BD-096, BD-082, BD-128`; §55.1 WP-33
  Draws-on `| WP-02, ..., WP-31, WP-35 |` → `| WP-02, ..., WP-31, WP-35, WP-36 |`; §56.1 as above. BD-128's row is
  above BD-132's. With the WP-36 draw, `check_beads_dag.py` reports no draws-on mismatch and an unchanged SCC
  sentence.
- **`br`.** Edge added. BD-132 (`fc-bd-132-v9pc`): BD-128 joins Inputs (its G-DATA-12 two-Tg data check, §36; §29.6
  lists `-TWO-TG` among the §36 analysis-workflow failures); the out-of-scope line no longer says "not an ancestor;
  this bead uses no BD-128 output"; the Design paragraph's "the plan does not say which component detects two Tg
  events here [U] (Q-B-7); default: the card's declared Tg events are counted" became "the curve is run through
  BD-128's two-Tg data check ... so a curve is refused whether or not its card declares the second Tg"; the two-Tg
  unit test, gate-arm row and failure row now plant both a declared and an undeclared two-Tg curve. This removes the
  declared-only narrowing the register called a High. Note `beads R2 proposals: R2P-013`. (BD-132's stale acceptance
  item 2 is R2P-007, batch 4.)
- **Done-when.** None changed.

### R2P-016 (Accept): BD-172 → BD-506, and BD-172 reruns the discrimination step
- **Plan.** §56.5 BD-172 Depends-on `| BD-147, ..., BD-403, BD-404 |` → `| BD-147, ..., BD-403, BD-404, BD-506 |`;
  BD-172 Done-when "PROT-AGE-60 plan rerunning their J-B-05 e2e checks inside the stage (§56.0 rule 3)" → "... (§56.0
  rule 3), and BD-506's J-B-05 discrimination step rerun inside it (beads R2)"; §56.1 as above. WP-33 already draws
  on WP-20; BD-506's row is above BD-172's.
- **Done-when clause check (BD-172).** Word diff: one insertion, no word lost. Every old clause kept verbatim: ordered
  histories with light and cleaner-wipe segments; BD-190's migration flag, BD-352's swelling, BD-354's ledger, the
  surface slot; BD-403's and BD-404's reruns inside the stage; the shelved-input forms (§54.9 records, measured-only
  slots) and every other clause. The added "rerun" names BD-506, now an **ancestor** of BD-172 through the new edge
  (`anc.py` after the edit: plan and graph True) — the rule-3 direction (the composing journey reruns its
  ancestor's e2e).
- **`br`.** Edge added. BD-172 (`fc-bd-172-ecl2`): Done-when section and acceptance item 1 set to the new plan text
  (old values checked equal to HEAD); the "Not an ancestor: BD-506 ... (round-2 proposal A-P1)" line became a BD-506
  Inputs entry; the e2e paragraph adds the rerun of BD-506's discrimination step with its JSON-lines fields. BD-506
  (`fc-bd-506-g88i`): the purpose line and the plan-reference "Graph note" now say BD-172 depends on it and reruns
  its e2e, instead of "not a descendant ... (recorded as a proposal)". Notes `beads R2 proposals: R2P-016` on both.

**Checkers after batch 3** (R2P-002, -009, -013, -016): `check_plan_ids.py` `cycles=0`, `topo_order_violations=0`,
`beads=258 edges=689`, 21 known findings; `check_beads_dag.py` `ALL OK` (`beads 258 edges 689`, 75 of 75
projections, no draws-on mismatch, chains and SCC unchanged); `verify` `VERIFY OK` (689 edges); `br dep cycles` 0;
`lint` 258 pass, 0 with problems.

### Batch 4: stale acceptance items (whole-list `--acceptance-criteria` writes)
Mechanics for every bead below: the list was read with `br show --json`; each rewritten or dropped item was first
matched against an expected substring (a guard against an off-by-one like R2P-004's); item 1 and every other item
were kept byte-identical and in order; the stored list was re-read and compared equal; `br` accepted every write
without `--force` (no list shrank by more than one item). Before and after lists are in the scratchpad
(`beads/<BD>.acc.before.md`, `.acc.after.md`).

### R2P-004 (Accept with correction; High for BD-450 and BD-601): agy_p1's partition
- **Plan.** None.
- **BD-016** (`fc-bd-016-i6s`): item 5 rewritten in place, item 9 dropped (9 → 8 items). Clauses of old item 5:
  branch manifest under `docs/delivery/` — kept; ordinary graph on G-WK-00 PASS — kept; unbuilt branch on the
  KILL-WK-03 record — kept; cause preserved — kept; BD-078, -079, -148, -161, -169 gated — kept; 4 edges released with
  KILL-WK-03 forms — kept; "15 beads run KILL-WK-03 forms" — replaced by item 9's "manifest covers all 17 ... beads"
  with item 9's list (BD-081, -082, -088, -089, -097, -110, -130, -132, -135, -136, -173, -177, -178, -186, -187,
  -300, -607), checked equal to the 17 beads the Done-when lists; §43.4 fail-closed rule — kept. Item 9's clauses
  (unbuilt branch, all 17, the list) all now in item 5.
- **BD-043** (`fc-bd-043-nzq`): item 7 rewritten, item 9 dropped (9 → 8). Old item 7: e2e — kept; J0-touch/identity
  ingredient refs — kept ("and J0-touch/identity"); `data/journeys/j-a-01-touch` — kept as a fixture schema; "resolved
  to StructureRefs or typed refusals" — **kept** (item 9 lacked it); §56.0 JSON-lines — kept. Item 9's clauses:
  J0-network/identity — added; bead-owned fixtures in the `j-b-01-network/` and `j-a-01-touch/` schemas (§56.0 rule 3)
  — added; R1P-022 cited. Matches the Done-when "e2e: `J0-network`/identity (and `J0-touch`/identity) ingredient
  refs".
- **BD-055** (`fc-bd-055-74o`): items 4 and 9 rewritten, item 11 dropped (11 → 10). Old item 4: every added axis §30.6
  or §8.5 names for its row — kept; "(fail-closed default pending P61-2)" — retired, because R1P-030 resolved P61-2;
  item 11's per-row canonical spellings (row 1 `test_method_known`; row 2 `dma_convention_known`; rows 3–4
  `heating_rate_known`, `dsc_convention_known` + source-label; row 5 the same + `value_qualifier_approximate` [1,1]
  caveat `source_rounded` + source-label) — added. Old item 9: integration test — kept; four `seed-v1` packs via
  `NormalizedPack::new` (OPEN-DATA-10 default) — kept; §56.0 JSON-lines per row — kept; item 11's e2e on
  J0-touch/identity (bead-owned fixture, `j-a-01-touch/` schema, rule 3) with `journey=J-A-01`, `stage=identity` —
  added, with the Done-when's "resolves the five re-keyed `seed-v1` rows under the corpus seal".
- **BD-450** (`fc-bd-450-bes`; **High**): item 13 rewritten with item 15's text, its "Superseding pre-R1 item 12 (...)
  and adding R1P-025/R1P-034 scope:" lead-in removed; item 15 dropped (15 → 14). **Item 12 (check-chem-claims rule 8:
  ordered `permitted_uses` and an `AbsoluteThreshold` X-Est row without an endpoint receipt refused) is unchanged**,
  so the off-by-one no longer points a closer at a live test. Old item 13: e2e J0-network/network JSON-lines log —
  kept (fixture SlotClaim, logged as a fixture); "the plateau bracket GrantSet (one RankGrant, no contrast or
  threshold grant)" — **kept** (item 15 lacked it); "the policy fingerprint" — kept (test-only fingerprint);
  "(provider availability per P61-5)" — retired: P61-5 was resolved by R1P-033 and Phase C H2 with the fixture
  provider, and the live plateau bracket reruns at BD-136. Item 15's clauses: fixture SlotClaim with test-only
  fingerprint and fixture rank-agreement record, `journey=null`, BD-136 rerun, CGX-06 PD-49 arm 2, IR-2/GR-7
  crate-internal fixture checked against live BD-050 K-VER handles at BD-075 — all in new item 13. BD-136 and BD-075
  are descendants of BD-450 (`anc.py` True), and BD-075's Done-when reads "BD-450's IR-2/GR-7 results hold over live
  `fchem-admit`-issued K-VER handles (BD-050)".
- **BD-066** (`fc-bd-066-0dn`): item 6 rewritten, item 9 dropped (9 → 8). Old item 6: resolvable-fix fixture — kept;
  an unregistered PROT id fails — kept; "or promising one deciding measurement fails" — **moved** to G-CLM-06 at M1 in
  BD-502 (R1P-038, Phase C M6; item 9's text), and BD-502's Done-when reads "G-CLM-06 arms: ... PD-187 fails" (BD-502
  is a descendant of BD-066, `anc.py` True); "no G-CLM-06 gate_evidence is written before M1" — **kept** (item 9
  lacked it). Item 9's clauses: malformed `EvidenceActionPlan::Actions` rejected — added; ObservabilityReport
  discrimination checks and PD-187 at BD-502 — added.
- **BD-601** (`fc-bd-601-bsd`; **High**): items 7 and 8 rewritten, item 11 dropped (11 → 10). **Item 6 (the
  review-queue and ruling/wait controls) is unchanged**, so item 11's "Superseding pre-R1 items 6 and 7" no longer
  retires it. Old item 7: runner slots reconcile with `HostCapacity` — kept, with the `ResourceContract` schema; "and
  BD-602 allocator grants" — **moved** to BD-075, whose Done-when reads "BD-601's runner slots reconcile with BD-602's
  live allocator grants (§46.8, §54.16)" (BD-075 descends from both BD-601 and BD-602, `anc.py` True); "recorded
  PENDING, and the bead not closed on it, until BD-602 closes" — retired by R1P-040/Phase C H1, which made BD-601 not
  block on non-ancestor BD-602 (the obligation is BD-075's). Old item 8: lead times compared with M0 actuals at the
  G-WEDGE-00 review — kept ("available M0 actuals"); calibration from M1 (§54.16 item 1) — added, as the Done-when
  says.
- **BD-024, BD-025:** no change (register).
- Notes `beads R2 proposals: R2P-004 ...` on the six beads. No Done-when change, no edge.

### R2P-007 (Accept): stale items in cc_p1 and cc_p2's partitions
- **Plan.** None. Each stale item was replaced in place with its appended item's operative text (the "Supersedes /
  Clarifies item N" lead-in removed), and the appended item dropped. BD-137 is the exception, per the register.
- **BD-093** (`fc-bd-093-jlb`; 14 → 13): item 6 ← item 12. Kept: the op missing units, seeds, budgets, versions or
  capabilities refuses before execution. Replaced: "`FCHEM-GYM-CAPABILITY` for capabilities; the other codes per the
  round-log proposal" became "every missing Explicit, capabilities included, refuses `FCHEM-GYM-EXPLICIT-MISSING`
  naming the missing one", the Done-when's text. Also kept: `FCHEM-GYM-CAPABILITY` stays §29.5's session-capability
  refusal.
- **BD-086** (`fc-bd-086-vkw`; 16 → 15): item 9 ← item 16. All of item 9 kept (full `StateEffect`, default
  `Perturbing`, the two refusals); only "(code: round-log proposal)" became `FCHEM-PROT-STATE-EFFECT` (§29.6, §24.3),
  as the Done-when has it.
- **BD-115** (`fc-bd-115-n70`; 10 → 9): item 8 ← item 10. Kept: the dependencies on `fchem-polymer`,
  `fchem-formulation`, `fchem-claim`, FD-01 and FD-02, and `check-layers` accepting L2 → L1. "FD-18 per the round-log
  question" became §44.2 row 14's rule: FD-18 not linked at M1, joining from M2 with BD-153 (a descendant, `anc.py`
  True), with `check-layers` refusing an FD-18 edge at M1.
- **BD-101** (`fc-bd-101-250`; 12 → 11): item 7 ← item 12. "Every in-scope refusal code" became "every refusal code
  whose owning crate exists at M1"; "deferred with owner and date (P1)" became "deferred with owner and phase, never
  `PASS`", the Done-when's text (CGX-01).
- **BD-118** (`fc-bd-118-bam`; 8 → 7): item 4 ← item 7. The one-receipt publication became the plan's four receipts:
  G-WK-07 (BD-082), G-WK-05/100 (BD-081) and G-WK-06 (BD-110). Old item 4's "cites it" is kept as "the published cost
  cites them". From item 7: BD-110 is not an ancestor (`anc.py` False), so the arm defers to BD-142, which descends
  from both BD-110 and BD-118, and is never PASS here. This agrees with the body's Post-receipt gate row. Old item 4's
  KILL-WK-03 and no-runner deferral (owner, date, acquisition, never PASS) is **kept**; item 7 lacked it. This
  removes the loosening the register flagged.
- **BD-554** (`fc-bd-554-afx`; 14 → 13): item 11 ← item 13. Kept: e2e, the §31.6 recipe (as
  `data/journeys/recipes/illustrative-visco-pcm-b.toml`), the JSON-lines log, and G-DATA-90. "J-A-03/foam-body
  composition" moved to BD-170 at M2, per the Done-when's "(composed into J-A-03 at M2 by BD-170 ...)". BD-170 is a
  descendant (`anc.py` True). Added from item 13: `RealizedComposition`, `EnclosureReceipt`s, `journey` null, and a
  stage naming the fixture.
- **BD-123** (`fc-bd-123-9lu`; 9 → 8): item 5 keeps "Slipped rows stay open (gated, not dropped, ADR-015) for
  re-dating by owner ruling", as the register directs. "K1 recorded UNMEASURED-KILLED, never MEASURED-MISS, under no
  series and no lab" is kept as the ADR's statement of §34.2's consequence only. Item 9's text is added: the K1
  record itself (KILL-RUNG-01 UNMEASURED-KILLED, KILL-DATA-04 only when its trigger holds) is BD-193's at month 6.
  BD-193 is a descendant (`anc.py` True).
- **BD-126** (`fc-bd-126-7ww`; 9 → 8): item 4 ← item 8. Kept: the G-ID-04 lint arm; ER-V refused; the component list
  (repeatability, calibration, specimen, systematic; between-lab for cross-lab), the §8.4 component kinds (L1611,
  L1622–L1624); and the σ_R clause, recast as "a single undecomposed σ_R field does not supply the component fields".
  Replaced: "MeasurementModel budget" became the card's "§8.4 declared uncertainty-component fields, never a
  MeasurementModel type (BD-453's, a dependent)". Added: `FCHEM-DATA-AXES-MISSING` at `fchem-packs lint` and
  `FCHEM-CLM-UNSTATED-UNCERTAINTY` on ER-V use (A6). All of these follow the Done-when.
- **BD-125** (`fc-bd-125-6fz`; 9 → 8): item 7 ← item 9. The fixture list (Stefan slab GF-11, two-phase GF-54 ledgers,
  contact step, generalized-Maxwell + WLF, `PcmComposite` closure) and PD-154 and PD-222 are kept. "Oracles pass ...
  cited only once its record exists" became "fixtures curated and sealed with their closed-form references;
  G-VV-CG2-02 executes on them when BD-136 records the M1 gates at HEAD, and this close reason never cites a CG2-02
  pass". That is the Done-when's text (R1P-100). BD-136 is a descendant (`anc.py` True).
- **BD-454** (`fc-bd-454-fmvl`; 10 → 9): item 2 ← item 9. The field lists of `Estimand` and `ProtocolTransfer` and
  `fchem-registry` are kept. "Hashed into keys and ProtocolCards" became "hashed into `fchem-registry` keys and
  exported for ProtocolCards to carry; this bead does not modify ProtocolCard (BD-086, not an ancestor), and the
  digest on cards is verified at BD-142". `anc.py`: BD-086 is not an ancestor of BD-454; BD-142 descends from both.
  This is the Done-when's text.
- **BD-132** (`fc-bd-132-v9pc`; 13 → 12): item 2 ← item 12. Kept: PROT-DMA-01 near 1 Hz at 32–37 °C, the worker's
  visco, `TemperatureShift::shift_lowered`, `LoweredModel::modulus_checked` (BD-079). "A measured master curve"
  became "at M1, a committed single-Tg seed/synthetic master-curve card fixture under
  `data/journeys/j-b-03-coating-dma/`", with "MVC-1 measured coating master curves enter in M2 (§37.4)" and the
  outputs staying `Estimated`. This is the Done-when's text.
- **BD-186** (`fc-bd-186-o145`; 13 → 12): item 6 ← item 12. Kept: a typed code naming the coupon test, and
  `FCHEM-PROT-NO-ADMITTED-RUNG` at M1. The "P1 conflict ... logged" clause is retired, because §37.4's J-A-04 row
  now agrees (R1P-113). `FCHEM-DUR-CHEMICAL-SET` is BD-187's from M2. BD-187 is a descendant (`anc.py` True), and its
  Done-when carries it.
- **BD-137** (`fc-bd-137-stzf`; 11 → 11): item 2's "equivalence reasons recorded" became "for each excluded mutant,
  the independent auditor's written equivalence proof recorded" (§51.1 KILL-VV-04). The tool, the scope, and an agent
  other than the gate authors are kept. Item 10 is kept unchanged: it holds the planted unproved exclusion and the
  ≤ 1-hour RULE 1.1 jobs.
- Notes `beads R2 proposals: R2P-007 ...` on all 13 beads. No Done-when change, no edge.

### R2P-022 (Accept): stale items in cc_p3's partition
- **Plan.** None.
- **BD-149** (`fc-bd-149-jn56`; 9 → 8): item 6 ← item 9. Kept: the code list (SMILES syntax, valence and stereo
  ambiguity; SMARTS unsupported; BigSMILES descriptor), "unchanged", and the regression suite green. "Migrate from
  molgraph and polymer" became "stay defined in `fchem-molgraph` and `fchem-polymer` ... and are re-exported by
  `fchem-io` (one definition each; §44.2 row 4 acyclic)". This is the Done-when's text, and it no longer contradicts
  item 1.
- **BD-151** (`fc-bd-151-s309`; 7 → 6): item 3's other forgeries are kept, as the register directs: missing raw
  digest, vvreg cap, missing uncertainty, policy mismatch, A3–A8 or A10, and exact `FCHEM-CLM-*` codes. Only its A8
  element ("synthetic/Shadow/RunReceipt/LatentStateInference chain") took item 7's exact rule, per §7.2 A8 (L1378) and
  App. K `FCHEM-CLM-SYNTHETIC-PROVENANCE`: a chain rooted in a RunReceipt, virtual specimen or Shadow world, or
  carrying a ConstitutiveFit, LatentStateInference or ForwardPrediction step. Item 7's honest control, an
  authenticated-root chain with an extraction receipt not refused on A8, moved into item 3, and item 7 was dropped.
- **BD-175** (`fc-bd-175-zoev`; 10 → 9): item 4 ← item 9. The register's correction holds: item 9, not 11, is the
  superseding item. Kept: ≤ 2 active SRM lanes (OPEN-RUNG-13 default), the ≤ 3 research lanes while G-WEDGE-02 is red
  (OPEN-PORT-01), the re-open trigger, and "never dropped (ADR-015)". "Every unentered lane recorded CAP-QUEUED"
  became the two forms of the Done-when: CAP-QUEUED only when eligible and held back strictly by the cap, and
  `design (unfunded/gated)` with re-entry criteria (G-PORT-101). Item 9's planted mislabels in either direction are
  added.
- **BD-310** (`fc-bd-310-v5sh`; 9 → 8): item 5 ← item 9. Kept: the re-open trigger, and "never closed as dropped,
  deleted or renamed (ADR-015; KILL-PORT-40)". "Every capped lane not entered recorded CAP-QUEUED" became the
  Done-when's split: an eligible lane held back by the ≤ 3 cap is CAP-QUEUED; an entry-gate-blocked or unfunded lane
  is `design (unfunded/gated)` with G-PORT-101 re-entry criteria, never active.
- Notes `beads R2 proposals: R2P-022 ...` on all four. No Done-when change, no edge.

### R2P-020 (Reject): NULL-R registered cost
- **Plan.** None. §25.5 (L5226) already states the no-cost form: "a powered decision-loss comparison with NULL-R uses
  the registered cost, and without one NULL-R's deferrals are reported descriptively".
- **`br`.** The register says "BD-154 and BD-155 keep their default, which is the plan's text, and drop any `[U]` on
  it". Both carried one, so both are rewritten in their OPEN sections.
  - BD-154 (`fc-bd-154-wqel`): "names no owner or default value for it [U]. Default in force: ..." became "not an
    open item. §25.5 states the no-cost form itself (...)". The default and the e2e fixture's own registered cost are
    kept.
  - BD-155 (`fc-bd-155-f3cp`): "Registered `NULL-R` costs [U]: unset by default → ..." became "not an open item;
    §25.5 (G-GYM-12) states the no-cost form ...".
  - Both bodies were stored and re-read equal. Notes `beads R2 proposals: R2P-020 (Reject ...)`. No acceptance,
    Done-when or edge change.

**Checkers after batch 4** (R2P-004, -007, -022, -020): `lint` 258 pass, 0 with problems; `verify` `VERIFY OK`
(689 edges). No plan change in batch 4.

## Summary
- **All 22 entries dispositioned.** The 21 Accept and Accept-with-correction entries were applied: R2P-001…019,
  -021 and -022. R2P-020 was a Reject: no plan change, and per its `br` line the `[U]` on the NULL-R no-cost default
  was dropped from BD-154 and BD-155.
- **Plan.** Every register "Current" string was confirmed unique before its edit, and all 31 Current → Replacement
  pairs were re-checked against the live plan at the end. Every Replacement is present. No Current survives outside
  its Replacement, with three expected exceptions:
  - R2P-002's single-edge text, which the register's Combined projection supersedes (689 edges, four-edge sentence);
  - R2P-015's BD-180 clause, which carries the D-003 freeze form, my logged correction.
  - The App. K location changes and the other non-pair edits are listed per entry above.
- **Corrections beyond the register text, each logged in its row:**
  - App. K `FCHEM-GYM-SCORING-TARGET` locations: §50.1 and §56.4, not §34.7, where the code does not occur;
  - §27.3's DUR4 residue: `FCHEM-DUR-INSUFFICIENT-UNITS` named there too;
  - BD-180's replay clause: "recorded deferred only where the selected D-003 manifest gates BD-167", so BD-180 can
    still close under the widest freeze;
  - stale acceptance items exposed by the Done-when changes, rewritten in place: BD-501 items 6 and 8, BD-167 item 6,
    BD-185 item 11.
- **Edges.**
  - Four added, in the plan and in `br`: BD-132 → BD-128, BD-172 → BD-506, BD-185 → BD-089, BD-553 → BD-018.
  - §56.1 now reads 689 edges, with the edge-list sentence and the FACT header updated.
  - §55.1 WP-33 now draws on WP-36. The chain and SCC sentences are unchanged.
- **`br`.** Every changed Done-when was synced into the body section and acceptance item 1, after its old value was
  checked against HEAD. Every touched bead carries a `beads R2 proposals: R2P-NNN ...` note. No `--force` was used.
  Every write ran with `RUST_LOG=error` and `--lock-timeout 60000`.
- **Not touched:** BD-035, BD-036, BD-039, BD-020, BD-130, BD-002 and BD-004. lint's five decomposed beads are BD-002,
  BD-004, BD-020, BD-035 and BD-036; the 46 children belong to the last four. None of them is among the beads edited
  here. No IDs were minted. No file was deleted.
- **Final audit.**
  - Over `.beads/issues.jsonl`, all 258 plan beads have a `## Done when (plan text, verbatim)` section and an
    acceptance item 1 that equal the live plan's Done-when, exactly as well as normalized: 0 problems.
  - A residue sweep over every issue found 0 hits for the retired wordings: BD-128 or BD-506 "not an ancestor or
    descendant", "while BD-089 is open", "BD-018 is a table sibling", a NULL-R cost `[U]`, any acceptance item
    beginning "Supersed" or "Clarif", "round-log proposal/question", and "card's declared Tg events are counted".

## Final checker outputs
`python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (rc 0):
```
defined=1853 referenced=1790 undefined=21 dup_in_K=0
beads=258 edges=689 unknown_deps=[]
cycles=0 []
topo_order_violations=0 []
```
The 21 undefined IDs are the known provenance findings, unchanged from the baseline.

`python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (rc 0):
```
beads 258 edges 689 badcols []
duplicate ids [] | duplicate deps in a row [] | unknown or not-earlier deps []
beads not reaching their own phase exit: []
beads not reaching BD-180: []
M2 beads upstream of an M0/M1 exit: []
chain BD-016 7 | chain BD-075 27 | chain BD-142 42 | chain BD-180 52
Projections: 75 of 75 OK
§55.1 WPs 41 | draws-on mismatches (wp, listed-only, derived-only):
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']
ALL OK
```

`python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
```
issues by kind: child 46, fw 46, plan 258, wp 41
plan: 258 beads, 689 edges; br: 391 issues, 689 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
```

`python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
```
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 5 of 258 plan beads decomposed; 46 children; 0 with problems
```

`br dep cycles --json`:
```
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

PASS R2P INTEGRATION cc_i2 DONE
