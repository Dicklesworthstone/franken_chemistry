# Drafter notes stripped at integration

Verbatim from each part, in plan order.

## P0_I.md

```text
DRAFTER NOTES (D1: header, PART 0, PART I). The lead strips this block at integration.

Contradictions between sources
1. BET numbering: R1 §3.3 maps B2 β1–5, B3 BET-G1–5, B5 BET-B5-1–5 onto BET-01..15; the spine binds BET-01..13 = meta
   §5, BET-14/15 new, BET-16..19 = β-B6-1..4. Followed the spine; R1's mapping is marked superseded (§0.3).
2. BET-04 (meta BET-4, citing β-B6-1) overlaps BET-16; kept both, BET-16 as BET-04's registry-level measure
   (G-VV-CGR-08). Integration may tombstone one.
3. R1's OPEN-OWN-LAB / OPEN-OWN-RIDER recorded as aliases of the spine's OPEN-OWN-06 / part of OPEN-OWN-13.
4. Area IO (used by R1's own example and B7) is absent from R1's area list; added. FCHEM-PACK-COMPUTED-AS-OBSERVATION
   (area PACK) in sources should become FCHEM-DATA-* (D4/D5).
5. Five Explicits: FSIM plan line 582 = units, seeds, budgets, versions, capabilities; R1's glossary = operation
   identity, idempotency, dry-run, budget, fields. FSIM is the FACT; §29 and the glossary must reconcile.
6. seed-v1 count: E013 874 vs B5 873; used 874. C041: E002's wording was not auditable; the quote follows the spine.
7. Meta BET-9/BET-11 fail clauses ("research lane at most", "no QM lane") reworded under ADR-015 (gated, not dropped).
8. B3's RL-annex kill is KILL-RLPROC (local); NONGOAL-08 cites it until §51 assigns a canonical KILL-GYM id.

Departures and assumptions
- New prefix NS- (§0.3). §5 refusal names are provisional DESIGN (B3 aliases where they exist); wholly new names:
  FCHEM-OWN-THRESHOLD-UNSET, -GYM-SPEC-LOOPHOLE, -GYM-FOIL-AS-CANDIDATE, -CLM-NO-TIME-WITNESS, -PROT-TTS-INVALID,
  -WK-NOT-ADMITTED. D4 owns the §29 catalogue. GOAL numbering (GOAL-01..17) is this part's own.
- NS-05's 10,000-candidate TARGET is mine (B2 gives ~1 µs per candidate); NS-09's damping mount is illustrative;
  §1.6 adds the external time witness to the M3–M4 row (C145; meta §7).
- Cross-references follow spine §4. §44 (D7) must list the CONTRACT.md sections named in §0.2 item 2; D3 must carry
  the D-001 table reproduced in §1.5; D4 must carry the kernels, foils, top-k = 8 detectors and Passport used in §5.
```

## P2.md

```
DRAFTER NOTES (D2, Part II §6–§11)
Contradictions between sources
1. CGR-03: B6 exempts "fchem-claim (the admission adapter)"; ADR-004/meta §3 say fchem-admit; I used it (D8).
2. ADR-004 (deny-all until a ReceiptStore) vs D-005 (Verified at M0): split into K-VER (live), K-OBS, K-PROMO.
3. B3's numeric FCHEM-REF-301/-304/-405/-850 vs R1's FCHEM-<AREA>-<CODE>: I used FCHEM-CLM/ID/DUR-*; D4 to map.
4. C131's audit: CoverageClaim/fcr_flag are demotion-direction. Followed; Bonferroni default (OPEN-CLM-02) is mine.
5. EvidenceRung has 4 values; a definitional Verified fits none: Option<EvidenceRung>, None. Typed axes: OPEN-CLM-04.
6. C042: FrankenSim rules do not forbid sub-lowest-T extrapolation outright; INV-DUR-02 is labelled policy.
Departures / additions
- New IDs: INV-CLM-01…16; INV-ID-01…06; INV-DUR-01…07; INV-DATA-01…03; G-CLM-03…07; G-ID-02…04;
  G-DUR-02…04; G-DATA-03…04; KILL-CLM-01…02; KILL-ID-01; KILL-DUR-01…02; KILL-DATA-01; OPEN-CLM-01…06;
  OPEN-ID-01…05; OPEN-DUR-01…05; OPEN-DATA-03…04. New prefix AN-### (anomaly record) for D1's §0.3.
- GR-0…7, K-VER/K-OBS/K-PROMO, A1–A11, L1–L11 are local labels; KILL-DUR-02's 0.8 and KILL-CLM-02's month 18 are mine.
- §6.8 atomic weights are [U] (fs-qty has no table); §8.5 keys read from the seed-v1 TSVs; E1640 convention [U].
- n = 14 → power 0.488 and n = 37 → ≥ 34 successes computed here (exact binomial); other counts are C130/C132.
Cross-references assumed
- D4 §25–§29 (R∅, nulls, seals, foil audit, G-GYM-06/-08/-09/-10, passport); D5 §30–§34 (keys, re-key receipt,
  UA-03, MVC-2); D7 §44 (claim/admit M0, durability M2, receipts-only ledger M1); D8 §48–§50 (G-VV-CGR-*, BET-12);
  D6 §38–§40 (§6.8 examples, §9 output objects).
```

## P3.md

```text
DRAFTER NOTES (D3, PART III)

Contradictions between sources (resolution followed in the text)
1. BET numbering: R1 §3.3 maps B2 β1–β5 → BET-01–05, B3 BET-G1–5 → BET-06–10 and B5 BET-B5-1–5 → BET-11–15; the
   spine binds BET-01–13 to meta BET-1–13 (BET-16–19 = β-B6-1–4). Followed the spine: BET-01, -02, -05, -07, -09,
   -10, -11, -14, -18 as meta/spine define them. B2 β3 survives as KILL-RUNG-02. R1 §3.3 needs a correction row.
2. Crate schedule vs journeys: R1 creates rung-network at M2 and rung-md at M3, but J0-network and the BET-09 W7 pilot
   run in M1 (meta §4, BET-9 months 2–6). Recorded ADR-016 moves: minimal rung-network at M1, pilot-scope rung-md at
   M1, minimal fchem-polymer at M0 (dependency closure). D7 must carry them into §44 and KILL-PORT-02 accounting.
3. B7 §2.6 integrates Kamal–Sourour cure and hydrolysis cards with fsci-integrate; B6 CG0-07 makes fchem-rung-meso
   the interim Flory–Huggins-with-N owner. Both conflict with ADR-010/INV-SUB-02. Followed ADR-010 (§19); FH became
   OPEN-RUNG-07 with a no-local-FH default, mirroring D-007.
4. B7's fs-thermochem NRTL/UNIQUAC claim is not in CONTRACT.md by grep; the models exist in
   src/solution/{nrtl,uniquac}.rs (checked). Cited src.
5. R1 row 15 makes film migration fully local, yet fs-thermal has a species diffusion operator with a source term
   (C073). Kept R1's default; OPEN-RUNG-09 moves transport to the worker if a partition jump is expressible.
6. B7 rejects native DFT; the brief asks for DFT single points. Designed them as a gated phase-two SRM-QM capability
   on TB geometries, PySCF-fixture-checked; TS/HF/CCSD(T) programs stay rejected.
7. Meta BET-7 says "cap GC at Rank" on failure although GC's default is SeedPrior; KILL-RUNG-03 states both.
8. BigSMILES: R1 row 4 (fchem-io, M2) vs meta §3 ("-polymer (+BigSMILES)"). Followed R1.

New fact: fs-flux has an experimental multicomponent phase-field owner (CONTRACT.md:11552-11580). SRM-PF consumes it;
fs-flux has no FD row in R1 §1.3, so D7 needs one if SRM-PF opens.

IDs allocated (RUNG area; R1 had only KILL-RUNG-01/02): INV-RUNG-01…17; G-RUNG-01…12 (01–05 restate B2 G-R0–G-R3);
KILL-RUNG-03…08; OPEN-RUNG-01…13. Refusal codes FCHEM-RUNG-{STATE-REQUIRED, OUT-OF-DOMAIN, BUDGET, UNKNOWN-GROUP,
PLATEAU-PREMISE, ENDPOINT, SUPERCOOLING-UNMODELLED, NON-FICKIAN, LICENCE, TG-SWEEP} for D4's catalogue (§29).

Cross-references assumed: §6–§7, §9 (D2 claims, mechanism discrimination); §22–§27 (D4 protocol runs, verdicts,
discovery lane); §33–§34 (D5 licence tiers, MVC); §41, §43–§46 (D7 FD rows, worker, schedule, determinism,
envelopes); §48–§51, §53 (D8 gates, kills, OPEN-OWN-02/04/05/06/10/13/14).
DERIVATION numbers are mine: W-slot run counts, C100 ns conversion, KILL-RUNG-02's 0.10 ns/run threshold, the W1
small-molecule exception and the SRM-CG step estimate. B7 licence statements were not re-verified here ([U]).
```

## P4.md

```text
DRAFTER NOTES — D4, Part IV (§22–§29)
1. BET collision: R1 maps B3 BET-G1..G5 to BET-06..10, but the spine fixes BET-01..13 = meta BET-1..13. Used BET-20
   (G1 realistic instrument), BET-22 (G4 blind confirmation), BET-23 (G5 seal throughput); BET-21 is reserved for G2
   (contrast skill, carried by G-CLM-01/KILL-GYM-03, not cited); G3 is BET-13. R1 and the bet register need this map.
2. ADR-016 dependency closure: G-GYM-04 (month 6) needs null arms and the J0 journeys need receipts and a study body at
   M1, so a minimal fchem-arena, a receipts-only fchem-ledger and a minimal fchem-ir must exist at M1 (R1 phases them
   M2/M2/M3). This raises the M1 crate count; §44 (D7) must reconcile.
3. Validated is deny-all for the plan horizon unless UA-16 lands (C145): physical confirmation yields only "Estimated,
   sealed-scored (unwitnessed)". Probe tack has no virtual provider (DR-X4-7), so J-B acceptance is measured-only.
4. INV-GYM-11 kept from B3 although R1 lists INV-GYM-01..10; new invariants start at INV-GYM-12.
5. Five Explicits follow FrankenSim plan §11.5 (units, seeds, budgets, versions, capabilities); R1's glossary differs.
6. Refusals renamed from B3 FCHEM-REF-### to FCHEM-PROT-*/FCHEM-GYM-* (R1 §3.1), legacy numbers in brackets;
   [203], [301], [302] attributed to FCHEM-ID/FCHEM-RUNG, owners to confirm.
7. Gate months converted from B3 local milestones; G-GYM-02 amended in place (DR-X4-8); KILL-GYM-01's trigger moved
   from VOI's cheapest action to the gap ladder, since VOI is gated (G-GYM-08).
8. Keys marked † (absorbed_heat_dwell, gel time, mass-loss onset, swelling ratio, ...) need adoption in §30 (D5).
9. Ratchets: 7 kernels, 8 opcodes (TARGET), ≤ 12 worker request kinds, all under INV-SUB-06; one table belongs in §44.
10. [U]: standard editions, GF-08 effusivities, DOE family names, DSC scan rate, tolerance values, 85/85 conditions.
11. Cross-refs assumed: §6–§7, §9, §14–§16, §18, §30, §35, §37, §42–§46.
```

## P5.md

```text
DRAFTER NOTES
1. PolyMetriX pin conflict: R1/DR-X2-13 pin Zenodo 15210035 (2025-04-14, md5 833ca701…b91c57); C138 cites 15783761
   v6 (2025-07-01) and a newer version. Followed R1; raised OPEN-DATA-05. Re-verify before the MVC-0 freeze.
2. Counts: seed-v1 has 873 manifest dirs at FrankenSim fc82b4ab2e (B4: 874 at 6383b27aa3). Foam 49 and coating 8
   reproduce; elastomer 11, adhesive 27, thermoplastic 60 do not (a name regex gives 7 and 10) and are cited as the
   lead's census. Zero PCM or paraffin packs by name.
3. New IDs may collide with other drafters: INV-ID-01…08, INV-DATA-01…12, G-ID-02…04, G-DATA-03…14, NL-09…11,
   OPEN-DATA-03…10, KILL-DATA-01…03, UA-26…28. Renumber centrally.
4. v2+ manifests compile glass_transition_temperature as glass-transition-temperature (hyphen), against R1 rule 1.
   Added rule 6 (map to self; the registry keeps both spellings).
5. Superseded or infeasible upstream text: B7 lists PolyMetriX as T-QUARANTINE (DR-X2-13 wins); B5's "≥150 PU slice"
   cannot be met (944 × 0.15 ≈ 142); R1's BET-B5 → BET-11…15 map clashes with the spine (BETs unused here).
6. [U]: ASTM E1640 Tg convention; ISO 1856 basis; TTS tolerance metric; T-FACTS cap's legal basis; B5's MVC-0 anchor
   values and $5K–$15K lab cost; PU-CONV-1 constants; xtask closure and out-of-root manifests (OPEN-DATA-10); rider.
7. Cross-references assumed: §8, §15, §28, Part IV, Part VII. FrankenSim head moved to fc82b4ab2e from R1's f3656d0ebd.
```

## P6.md

```
DRAFTER NOTES

Contradictions between sources, and how they were resolved:
1. E087 upper Tg: the MOR_CASE row says 37 °C; audited C066 gives 57 °C (text and Figure 9). Used 57 °C.
2. Tack threshold: B2 §2.6 and β4 compare E′ with 0.1 MPa (a 14–42× strand loss). C069/C108: 0.1 MPa is a shear
   G′, about 0.3 MPa in E. Used C108's 6–29× affine / 2–10× phantom ("2–30×"). B3's tack atom (G′ ≥ 0.3 MPa as
   acceptance) is overridden by DR-X4-7/D-006: G′ is a covariate or a Rank screen only.
3. The brief says the film "starts near the tack threshold by design". C068 is PARTIALLY_SUPPORTED: the margin is
   unquantified, and the auditor's large as-cured margin is still open. Written as HYPOTHESIS.
4. BET numbering: R1 §3.3 maps B2 β1–β5 → BET-01…05 and the B5 bets → BET-11…15, but the spine binds BET-01…13 to
   meta §5. Followed the spine. B2 β5 (continuum-bounded foam cooling) is cited by its B2 name.
5. R1 maps B3 GF-1…7 → GF-01…07, but B3 has GF-2a and GF-2b. Wrote GF-02a and GF-02b.
6. B3's FCHEM-REF-301/402 are mapped into R1's FCHEM-<AREA>-<CODE> form, with the aliases noted. §29 reconciles.
7. E095, E096 and E099 are EXTERNAL-UNVERIFIED in MOR_CASE but are used by audited claims (C064, C066, C083), so
   they are cited through those claims. US10428236B2 has no E-row and is cited [U] with C063/C065.
8. Meta §6 item 10 defaults to separate ester and ether families; the brief adds polycarbonate. Used three families,
   which is no less fail-closed.
9. FrankenSim moved from 6383b27a (MOR cutoff) to fc82b4ab2e. The cited module docs were re-checked. seed-v1 has 923
   packs and still no PCM pack and no soft-touch PU pack.
10. C090 asks for a foam moisture shift, but R1's `fchem-laws` scope does not list one. Held as OPEN-WEDGE-07 (refuse).

Departures from the spine, and why:
- KILL-WEDGE-10 names the 14-day freeze, which had no ID. §44/§51 may re-home it (for example as KILL-PORT-03).
- INV-WEDGE-03 (outcome ratchet) is new. Without it, "typed outcomes count as green" lets regressions hide.
- M0 uses a bootstrap `xtask journey` runner because fchem-gym and fchem-cli arrive at M1. §44 must confirm this.
- Claim classes and data needs are folded into the chain and property tables (§38.2, §38.4, §39.4) to fit the length.

New IDs: J-A-01…05; J-B-01…06; TASK-J-A-01-01, -01-02, -02-01, -03-01, -03-02, -04-01, -05-01; TASK-J-B-01-01,
-02-01, -03-01, -04-01, -05-01, -06-01; PROT-DSC-01…03, PROT-CONTACT-01…02, PROT-DMA-01…02, PROT-CSET-01…02,
PROT-TACK-01, PROT-AGE-01…03, PROT-EXTRACT-01, PROT-SORP-01; INV-WEDGE-01…06; KILL-WEDGE-09…14; OPEN-WEDGE-01…07;
18 FCHEM-* refusal codes (§38.7, §39.10). J-C-01 is illustrative and unregistered.

Cross-references assumed: §6/§7 claims and admission; §8 keys; §9 DUR rungs; §10 forecast scoring; §15/§16 SR1b and
SR2; §20/§43 worker laws and FCHEMWK; §23 protocol cards (adopt or renumber the PROT-* and TASK-* here); §25
requirements and NULL arms; §27 gap ladder; §28 foil audit; §29 refusal catalogue; §44 creation schedule (ADR-016:
minimal fchem-arena and receipts-only fchem-ledger at M1, fchem-gym→fchem-ir feature-gated, OPEN-WEDGE-01); §49
claims registry; §50/§51 gate and kill registers; §53 owner packet.
```

## P7.md

```
DRAFTER NOTES (D7, Part VII)

ADR-016 schedule moves (all in §44.3):
- .1  fchem-polymer M1 -> M0 (formulation, registry depend on it; BigSMILES with polymer per D-009).
- .2  fchem-specimen M1 -> M0 (claim depends on it; SlotClaim.subject carries StateCheckpointRef).
- .3  fchem-rung-network M2 -> M1, closed forms only (J0-network public journey; K1 at month 9).
- .4  fchem-arena M2 -> M1, minimal (gym depends on it).
- .5  fchem-ledger M2 -> M1, receipts-only append log; fsqlite index stays M2 (FD-17 timing kept).
- .6  fchem-ir M3 -> M1, minimal (gym depends on it; StudyId; G-WK-03/A-6 at G-WEDGE-01).
- .7  M0 journey harness in an fchem-vv test target until fchem-gym exists (no new crate).
- .8  Off-graph expiring probes: probes/r002-tierb (G-WK-00), probes/w7-md-pilot (BET-09 had no host
      crate before M3 in R1). Max 2 live; nothing depends on a probe.
- .9  KILL-PORT-02 restated: R1's ">10 at G-WEDGE-00" is unmeetable (closed minimum is 12).
- .10 Rows keyed to gates; J0-touch starts at the later of G-WEDGE-00 and G-WK-00 (narrows D-002).
- .11 FD-closure: features using A* crates (vv, gym, durability) off until X-R1-8 passes.
- .12 D-003 freeze slips thermo-bridge, rung-meso, durability, fchem-laws, rung-md; gated, not dropped.
Closed counts (main, +xtask): 12 | 22 (+1 worker) | 26, or 25 without io (+2 worker, +1 mcp) | 27.
R1: 10/18/25/27, open at the first three rows; its month-12 row also lacks fchem-ir (gym -> ir, ir at
M3), which meta §8 did not report. With X-R1-6 merges: 11/18/22/23.
Contradictions between sources:
1. Determinism names. Exact/BitwisePortable/DeterministicPerIsa/ThreadVariant are not FrankenSim's
   vocabulary (Deterministic/DeterministicPerIsa/Fast; fs-ir: BitStableCrossIsa/DeterministicWithinIsa/
   Measured/Structural). Used as fchem's enum with a crosswalk; B3 C3/C4 kept as Statistical/Uncontrolled.
2. BigSMILES: R1's io row (M2) vs D-009/meta §3 (with fchem-polymer). Followed D-009; R1 row needs edit.
3. meta §6 item 9 prefers merges; spine ADR-016: no X-R1-6 merges by default. Followed the spine.
   B1's -07-06 toolchain default is superseded by ADR-013 / DR-X5-3 (-08-31).
4. X-R1-4 lists 4 crates for dual-toolchain CI; the wire closure is 9 fchem crates + franken_networkx.
5. B6 CGR-03 names fchem-claim as colour adapter; R1 ADR-004 and meta name fchem-admit. Used fchem-admit.
6. R1 maps B3 BET-G1..5 to BET-06..10; the spine maps BET-01..13 to meta BET-1..13. Used the spine.
7. B3's p90 estimate refusal vs DR-X4-11 hard caps: estimate admits, cap enforces (§46.3).
Departures / new decisions (flag to lead):
- M1 receipt log canonical, fsqlite a rebuildable index from M2 (else FD-17 moves to M1).
- RULE 1.1 reading: cores and memory on the concurrent sum of a job's processes; wall per lineage.
- Hard memory cap via child process + RSS watchdog (std only); macOS ps sampling reliability [U].
- fchem-mcp reads the verb registry from fchemd catalog.query; links no Cx-naming fchem crate.
- FD-18 fs-rand and FD-15 facts read at frankensim 3e579e7e03 (HEAD moved from fc82b4ab2e while
  drafting). Numbers in §43/§46.4 without a basis are new, uncalibrated TARGETs.
Cross-references assumed:
- D3: W7 pilot in probes/ until M3; worker law set per §43.1. D4: minimal ir and arena at M1; verbs
  study.*, catalog.query, fchem replay; admin verbs never over MCP. D6: J0-network stoichiometry stage
  at M0 (Verified + refusals, no R∅ scoring), network stage at M1; J0-touch after G-WEDGE-00 and
  G-WK-00; a wedge-1A Tg coupon carries rung-gc. D8: gate register absorbs G-SUB-04..10, G-WK-04..07;
  CG5 owns cross-ISA goldens. D9a: week-1 beads G-SUB-01, G-WK-00, A-10, X-R1-8, check-schedule.
  D5: number B1 K-B1-4 (KILL-DATA-*); franken_ocr as offline acquisition under the licence firewall.
```

## P8.md

```text
DRAFTER NOTES (D8, Part VIII)

Contradictions between sources, and how this draft resolved them
1. CGX. The brief calls CGX "cross-scale handoff"; B6 and R1 define G-VV-CGX-01..05 as anti-exploitation. R1 ids are
   not renumbered, so CGX-06..08 (slot handoff, worker round trip, rate cards) are new: 67 G-VV gates, not 64.
   D-013's "29 of 64" stands because the additions go live at M1.
2. BET numbering. R1 §3.3 maps B2 β1..5, BET-G1..5 and BET-B5-1..5 onto BET-01..15; the spine gives BET-01..13 to
   meta §5. Followed the spine. BET-16..19 (β-B6-1..4) agree in both schemes.
3. OPEN-OWN-09 default: ADR-018 points to meta §6 ("merges preferred"); ADR-016 says no merges. Used ADR-016.
4. KILL-PORT-02. R1's "> 10 crates at G-WEDGE-00" arm would fire on the 12-crate dependency-closed month-2 list
   (D-002). Used "ahead of its row" plus the 14-day rule.
5. D-013's 29 is my reconstruction (cc_3 published no rule): it holds if CG0-09 counts via the fchem-packs card lint
   and CG5-04 waits for a same-ISA crate. List in §48.14.
6. B6 dates vs R1's schedule. CG0-05/06/07, CG3-06 and CG3-08 ("by month 9" in B6) go live at month 12 unless §44
   moves rung-meso, rung-network, thermo-bridge or durability earlier. B6 names durability and rung-meso as owners
   of condensed-phase kinetics gates; read here through thermo-bridge per ADR-010 (X-R1-1).
7. RULE 1.1 vs B6's cost target (64 core-hours nightly; CG5-04 up to 32 workers). Each CI job fits one envelope
   (counts above 8 run as threads on <= 8 cores); OPEN-VV-12 depends on OPEN-OWN-02.
8. CGR-03 exemption. B6 names fchem-claim; ADR-004 makes fchem-admit the only verifier. Used fchem-admit.
9. RECONV. B1 has "churn < 50/30d OR contract >= 1"; D-011 settles on the union. Used D-011 (fail-closed).
10. KILL-RUNG-01. B2's "freeze R3 planning" read under ADR-015 as "no new SR3 budget; the lane stays on the roadmap".
11. KILL-VV-05 (B6: drop the registry layer) vs BET-4 (meta: freeze new crates). Both apply; the stricter governs.
12. OPEN-OWN-LAB deadline. B5 says month 6; ADJ_cc3, D-003 and meta §4 say month 3; R1 X-R1-10 says "by M1". Used 3.
13. R1's mapping text says "GATE-QUAL-01"; B3's chemistry gate is GATE-QUAL-CHEM-01 (GATE-QUAL-01 is the robotics
    gate it copies). Mapped GATE-QUAL-CHEM-01 -> G-GYM-07.
14. B6's root-or-event-time floor lists CG0-11 (gel identities), which cannot apply to a contact-temperature row.
    §48.12 scopes it to gel-point roots (DESIGN). Also renamed: B6 image prefixes r0/r1b/r2/r3 -> sr0/sr1b/sr2/sr3
    (ADR-014); use_class_ceiling -> permission_ceiling (R1 §4.3); CG2-02's owner "fchem-wedge" -> the gym journeys
    harness.
15. E036's literal "unmeasured kill criteria count as killed" is MOR_CASE's reading of moonshot-portfolio.json plus
    the extension plan's D12; the JSON itself carries status_quo_cap 5 and the cap rule. Cited E036.

IDs assigned here (not in R1 §3.3; the lead should confirm or renumber them at integration)
- Gates: G-SUB-04, G-DATA-03..05, G-ID-02/03, G-RUNG-01..06, G-VV-CGX-06..08. B7's G-THERMO/-MD/-DOE are absorbed
  into G-VV-CG2-07, CG2-03/04 + CGO-02, and CG0-04 + G-GYM-08; B2's G-R0..G-R3 are absorbed into G-VV gates.
- Planted defects PD-13..PD-63 († = derived from the gate's criterion, not named by B6 or B3).
- Kills: KILL-SUB-02, KILL-WK-01/02, KILL-DATA-01, KILL-RUNG-03, KILL-PORT-03, KILL-VV-04..06. KILL-WEDGE-03 is
  retired with superseded_by and kept.
- RISK-07..23 and every technical OPEN marked †. B1 OPEN-L -> OPEN-DATA-03; OPEN-C -> OPEN-SUB-04; OPEN-B folded
  into G-SUB-01 / OPEN-VV-05.

Cross-references assumed: §2 bets; §6-§7 claim model; §12 slots/handoffs (CGX-06); §17-§18 SR3/SRM lanes; §22-§28
protocols, GF fixtures, detectors, FCHEM-REF codes; §33-§34 licence tiers, MVC-0/1/2; §44 creation schedule (§48.14
depends on it, incl. minimal arena and receipts ledger at M1); §45 determinism; §54-§56 milestones, reviews, beads.

Not verified here: no Rust was compiled. The asupersync lab usage, the harness dev-dependency admission and every
tolerance value are as B6 reports them (B6 §7). The cargo-mutants-class tool is [U]. No spine departures intended.
```

## P9.md

```text
DRAFTER NOTES (placeholder)
```

## P10_APPX.md

```
DRAFTER NOTES
Contradictions resolved (source A vs source B -> used)
1. Five Explicits. R1 §5 defines them as FrankenScript's operation identity, idempotency, dry-run, budget and fields;
   the FrankenSim plan (line 82, P10) says units, seeds, budgets, versions and capabilities. Used FrankenSim (App. A).
2. PolyMetriX. B7 has the Tg dataset as [U] / T-QUARANTINE; DR-X2-13 verified CC-BY-4.0 (Zenodo 15210035).
   Used DR-X2-13.
3. TraPPE. B7: (c) Regents of UMN, MCCCS-MN GPL, commercial check needed; meta §8 / D-012: the home page states no
   parameter licence. Both shown in App. I.1 (force fields); the posture is D-012's (dev-only fixtures, nothing
   shipped).
4. ADR-004 (R1: deny-all until ReceiptStore) vs D-005 / meta §8 item 3 (Verified from enclosures at once). Kept as
   the amendment row the brief specifies.
5. Pass tables vs beads. App. B's final state and confidence are the bead lines (e.g. H-B5-E high -> medium, DR-X2-18;
   H-B3-F SURVIVE -> downgraded; H-B3-E "SURVIVE (amended, downgraded at start)" with state downgraded).
6. Wedge months. B5 writes Wedge 1A/1B as M0-M6 / M6-M12 (months, pre-ADR-014); the glossary says months 0-6 / 6-12.

Departures and judgment (DESIGN, mine)
7. App. D: three IW scores changed after adjudication (IW-12 C 4->2, DR-X2-04; IW-15 I 3->4, D-001; IW-11 C 4->5,
   DR-X2-08); every non-IW row is scored here for the first time. Judgment only (DR-X2-09); sensitivity from
   tools/ev.py.
8. App. F: priorities P0/P1/P2/low and "needed" phases are my assignments; R1 gives none. UA-26..28 (from §32) are
   provisional and need central numbering. FD-15's closure is [U] in R1; reconcile with §41.4 if it resolved it.
9. App. G is generated (tools/gen_evidence_index.py): MOR_CASE has seven kinds, not five (adds OWNER_FACT 2 and
   ARTIFACT + DERIVATION 1); rows are numbered-sorted within each kind; text clipped to the first clause, <= 12 words.
10. App. A: 130 terms; R1's 62 kept in meaning but compacted; 5 corrected or extended (Five Explicits, Dahlquist,
   Effusivity, NULL-0/1/2/R, SR0-SR3/SRM); 68 added. Generated by tools/gen_glossary.py.
11. App. E: textbook relations carry [U] with a canonical reference not re-read here. Every worked number was
   recomputed (GF-05, C106, C108, C130, C141 inputs, C144, contact flux, Kendall SD, HS = Maxwell-Eucken, IW-05,
   latent capacity, Gibson-Ashby endpoint). C100's GROMACS-class band is the auditor's corrected 1.1-4.0e10.
12. App. H: MOR outcome counts computed from MOR_CLAIMS.jsonl (91/50/9/1/1 of 152); canonical claims per R from the
   report's R blocks.

Cross-references assumed
- §54 (milestones) is outside the parts I could read; every other § reference was checked against P0_I-P8 headings.
- B6 and B7 were never cross-examined; their B.2 rows carry pass verdicts only. Phases 7-10 have no session record.
- Licences in App. I are B7's web readings plus adjudicated corrections; none re-fetched here.
```

## P9.md

```text
DRAFTER NOTES (strip at integration) — D9a, Part IX §54–§56

1. DAG check (tools/check_beads_dag.py, run with python3 -I over this file): PASS.
   180 beads (week 1 16, M0 59, M1 67, M2 outline 38), 401 edges; every dependency resolves and has a smaller id;
   Kahn visits all 180 (acyclic); sources BD-001, BD-013; single sink BD-180; no orphans; every bead reaches BD-180;
   all 39 WPs own >= 1 bead; every cited BD id exists; §55.1 "Depends on" equals the derived direct-predecessor sets
   (0 mismatches). Critical chains: 7 / 26 / 38 / 45 beads to BD-016 / -075 / -142 / -180.
   The package graph is NOT acyclic: one SCC of 33 WPs (outside: WP-04, -07, -15, -16, -21, -39). §55.0 rule 3 says
   so; the beads carry the order. If the lead wants an acyclic WP column, the cheapest cut is to split WP-37 (packet
   vs records) and WP-31 (harness vs census), but the bead DAG does not need it.

2. Lead's canonical decisions applied: FCHEM-DUR-SERVICE-LIFE [402] (BD-066, BD-146, BD-172), FCHEM-DUR-MECHANISM-
   CHANGE [404] and FCHEM-DUR-BELOW-TESTED-T (BD-147), FCHEM-GYM-PRESEAL-INGEST [850] (BD-104, -156, -157),
   FCHEM-GYM-THRESHOLD-UNSET (§54.3), FCHEM-PROT-THROUGH-TG / -OUT-OF-BOX / -SUPERCOOL-UNMODELLED / -TTS-INVALID /
   -OUT-OF-BAND (BD-088, -089, -130, -165), FCHEM-GYM-TACK-BY-MODULUS (BD-146), FCHEM-RUNG-OUT-OF-DOMAIN [301] (BD-114).
   G-GYM-05 month 12 (BD-163); G-GYM-06 month 9 (BD-156); G-GYM-09 fixture M1 (BD-104), full month 9 (BD-157);
   G-GYM-10 fixture M1 (BD-104), full month 12 (BD-164). UA-26..28 used as final numbers (BD-012, WP-09).
   These five codes are in no part yet; ID_INDEX lacks them (lead applies at assembly).

3. Source contradictions recorded, not fixed:
   a. G-GYM-01/02: month 3 in P8 vs month 4 in P4. Used month 3 (§54.12, BD-088).
   b. A-1: G-WEDGE-00 row 6 wants A-1 at the admit level at M0 (BD-050) while the gym fixture is M1 and the full run
      month 9 (lead). Kept both: admit-level test at M0, gym fixture BD-104, full run BD-157.
   c. NULL-2: ADR-016.4 puts it at M2; P6 J0-touch step 9 scores against NULL-2 at M1. BD-130 scores against
      NULL-0/1 at M1; BD-154 adds NULL-2 at M2. P6 §38.8 step 9 needs the same edit.
   d. KILL-GYM-01: month 12 in P8 vs "by month 18" in P4. Used P8 (BD-177).
   e. G-WEDGE-05: P6 gives rows, P8 says no criterion (OPEN-WEDGE-09). Fail-closed default used (§54.7).
   f. FCHEM-IO-* refusals are required at M0 (G-WEDGE-00 row 4) but fchem-io is an M2 row. BD-039 issues them from
      polymer/molgraph under the FCHEM-IO family; BD-149 moves them unchanged. P7 §44 should say this.
   g. UA-01, -09, -10 (and -13, -18, -25) are in Appendix F but absent from ID_INDEX's UA section.
   h. G-RUNG-09 (slot-registry lint) is an M0 gate though rungs arrive at M1: slot types placed in fchem-claim
      (BD-048) so the lint has something to check. Confirm with P3/P7 owners.
   i. Heading style differs (P5/P6 "## §37" vs P8 "## 48."). Followed P8.
   j. ADR-016.12 freeze branch vs "no bead closes over an open blocker": BD-143 records the one sanctioned edge
      change (BD-180 exits rows 1–3 on tooling only). Lead may prefer a different mechanism.

4. Placement choices to confirm: BD-039 (PolyMetriX parse) is in WP-02 because PSMILES need fchem-polymer; K-OBS goes
   live at M2 (BD-151) after the ledger index; G-WK-02 RECONV is one recurring bead (BD-173) from month 6; CG1-04 is
   on fchem-laws (BD-148), following the OPEN-OWN-14 default "time integration at L3 in the worker"; CG5-04 sits on
   the kinetic-MC bead (BD-153). The KILL-WEDGE-01 drag check is measured at week 2 (BD-016) and at M0 exit (BD-069).

5. Cross-references assumed: §37.5 exit rows, §38.8, §41.5–§41.6 (pin-bump window TARGET), §43.1–§43.4, §44.2–§44.4,
   §47.5, §48.14 staged counts (29/47/61/67), §50–§53 registers, Appendix F UA rows, meta_synthesis §6 packet order.

6. New IDs: WP-01…WP-39, BD-001…BD-180 only. Names introduced as DESIGN (not IDs): `xtask journey --check-schema`,
   the e2e log-line field set (§56.0), the `docs/delivery/` import script (§56.7). Exact `br` flags left [U].

7. Files written: this file and tools/check_beads_dag.py. One stray intermediate output, scratchpad/derived_wp.txt
   (the script's stdout, used to fill the §55.1 column), was written one level above plan_parts/. It is left in
   place per the no-delete rule; it is safe to ignore or remove.

8. Prose wrapped at ~118 (five lines at 119–120); tables are unwrapped as in the other parts.
```
