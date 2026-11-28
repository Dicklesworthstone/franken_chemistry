# R2_agy_1 + R2_cc_2 integration log (integrator I6)

Target: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, edited in place with the Edit tool only, as targeted
exact-string replacements. No script, Write, sed or redirection touched the plan, and no file was deleted. Every
repository was read only (`git -C <repo> show <rev>:<path>`, manifests, `constellation.lock`).

- Base: SHA-256 `c5aab091…e146f9`, 10,170 lines, the output of `R2_cod_1_INTEGRATION.md`.
- Result: SHA-256 `c3a40944…8edef1c`, 10,456 lines. Against the base, `diff` shows 553 lines added or changed and
  267 removed.
- Inputs:
  - `R2_agy_1.md` (9 findings, against the live plan).
  - `R2_cc_2.md` (13 findings, against `snapshots/PLAN_R1.md`). Every quote was re-located in the live plan first.
  - The lead's ruling on the unadmitted worker.
  - `R2_cod_1_INTEGRATION.md`. Its executable fallback branches were kept and re-verified (§7 below).
- Scratch scripts are in `$TMPDIR/i6r2/`: `dagcheck.py`, `branch3.py`, `rowcheck.py`, `phasecheck.py`,
  `refusals2.py`, `catalog2.py`, `ksecs.py`, `kgen.py`, `abbrscan.py` and `callaudit.py`. They read the plan and never
  write to it.

## 1. Verdict summary

| Finding | Severity | Verdict |
|---|---|---|
| R2-agy_1-01 `.deps/` sibling revisions; OPEN-DATA-10 fallback for G-ID-02 | critical | Somewhat agree (adapted) |
| R2-agy_1-02 Row-bead and journey-bead DAG edges (BD-057, -064, -067, -094) | critical | Wholeheartedly agree |
| R2-agy_1-03 BD-088 → BD-081; visco in BD-079; M1 KILL-WK-03 forms | high | Wholeheartedly agree (adapted to the ruling) |
| R2-agy_1-04 Pin and compile-admit FD-05, FD-15, FD-20 in week 1 | high | Wholeheartedly agree |
| R2-agy_1-05 Worker asupersync path vs git; `patch_git`; OPEN-SUB-01 | high | Somewhat agree (one claim rejected) |
| R2-agy_1-06 fs-voi (FD-06) in `fchem-gym`, not the worker | high | Wholeheartedly agree (extended) |
| R2-agy_1-07 ADR-016.13 thin-slice leaks (BD-052, -126, -127, WP-01) | high | Wholeheartedly agree |
| R2-agy_1-08 `RAYON_NUM_THREADS` re-exec out of `enter`; fnx-algorithms [U] | medium | Wholeheartedly agree (adapted) |
| R2-agy_1-09 BD-010, BD-070, BD-116 paper cuts | medium | Wholeheartedly agree |
| R2-cc_2-01 K omits UA-01, -09, -10, -13, -18, -25, ADR-002, ADR-013 | medium | Wholeheartedly agree |
| R2-cc_2-02 `FCHEM-REF-301` has two meanings in K | medium | Wholeheartedly agree |
| R2-cc_2-03 §29.6 is not the complete catalogue | medium | Somewhat agree (diagnosis adopted; K re-scoping rejected) |
| R2-cc_2-04 §51.2 omits most bet→kill links | medium | Wholeheartedly agree (one link added) |
| R2-cc_2-05 PD-14/PD-15 on the wrong gates; M0 cites an M2 defect | medium | Wholeheartedly agree |
| R2-cc_2-06 Areas outside §0.3; two refusals with two codes each | medium | Wholeheartedly agree (aliases kept; a third and fourth pair resolved) |
| R2-cc_2-07 §54.2 drops OPEN-OWN-13 (d) | low | Wholeheartedly agree |
| R2-cc_2-08 Garbled K meaning cells | low | Wholeheartedly agree (extended to 43 more rows) |
| R2-cc_2-09 KILL-RUNG-04's local label claims K2 | low | Wholeheartedly agree |
| R2-cc_2-10 R1 not recorded in the Version row or §0.6.1 | low | Wholeheartedly agree (R2 recorded too) |
| R2-cc_2-11 App. B.2 pointer UA-20 (§32) | low | Wholeheartedly agree |
| R2-cc_2-12 A-1…A-10 undefined; collide with A1–A11 | low | Wholeheartedly agree (the optional MCP relabel not applied) |
| R2-cc_2-13 §54.12 omits BD-106; no bead plants KILL-WEDGE-14 | low | Wholeheartedly agree |

Counts:
- agy_1: 7 wholeheartedly agree, 2 somewhat agree, 0 disagree.
- cc_2: 12 wholeheartedly agree, 1 somewhat agree, 0 disagree.

Two proposals were rejected outright:
- **agy_1-05's exact-URL claim.** Cargo canonicalises `[patch."<url>"]` keys: it strips a trailing `.git` and
  lowercases GitHub URLs. A `.git` suffix therefore does not defeat the patch, and the plan was not changed to assert
  an exact-string rule.
- **cc_2-03's K re-scoping.** cc_2 proposed that K index only the codes defined outside §29.6. The lead asked for
  §29.6 to be complete, and K's contract is "every ID defined in the plan". So §29.6 became complete, and K's FCHEM
  group became a complete index generated from it, with §29.6 governing.

## 2. The lead's ruling: where it was applied

The ruling: while the worker is unadmitted, any continuum-backed claim or verdict is refused with
`FCHEM-WK-NOT-ADMITTED`. Offline batch runs may still execute, but only as labelled diagnostics that mint no claim and
feed no gate or score.

"Unadmitted" was defined once, in §43.4. It covers the time before G-WK-01 and the whole time KILL-WK-03 holds, which
means a G-WK-00 failure or a measured G-WK-01 miss. A KILL-WK-01 measured at admission is also a G-WK-01 miss.
`FCHEM-WK-UNAVAILABLE` became an alias of `FCHEM-WK-NOT-ADMITTED`, so the plan has one code for one state.

Application sites:

| Site | Change |
|---|---|
| §2 BET-02 "If it fails" | KILL-WK-03 fail-closed, with the full rule |
| §5 NS-01 | NOT-ADMITTED until G-WK-01 and while KILL-WK-03 holds; any batch run is a labelled diagnostic |
| §29.6 | WK register row; alias row `FCHEM-WK-UNAVAILABLE` → `FCHEM-WK-NOT-ADMITTED` |
| §37.4 J-A-01 | Refusal "for as long as KILL-WK-03 holds" |
| §37.5 G-WEDGE-01 rows 1 and 6; G-WEDGE-02 row 2 | Fallbacks fail-closed; continuum-backed scores refuse NOT-ADMITTED; no batch diagnostic scores them; UNAVAILABLE → NOT-ADMITTED |
| §38.7 refusal table | NOT-ADMITTED (alias UNAVAILABLE) covers any continuum-backed claim, verdict or score while unadmitted |
| §38.8 stage 5 | NOT-ADMITTED before G-WK-01 and under KILL-WK-03; a diagnostic never reaches stages 7–11 |
| §43.4 G-WK-01 "On fail"; KILL-WK-01/-02/-03 paragraph | Fail-closed; KILL-WK-01 at admission is a G-WK-01 miss |
| §43.4 new block "DESIGN, the unadmitted worker" | Items 1–4, below |
| §43.5 BET-02 | "If it fails: KILL-WK-03 fail-closed …" |
| §50.1 G-WK-00, G-WK-01, G-WK-03 | Fallback text fail-closed; overhead > 20 % is also KILL-WK-01 |
| §51.1 KILL-WK-01, KILL-WK-03 | Fallbacks fail-closed |
| §51.2 | BET-02 → KILL-WK-01 (budget arm) and KILL-WK-03 (probe arm, fail-closed) |
| §54.1 row 5; §54.3 Acceptance and kill cell; §54.10 KILL-WK-03 row | Fail-closed; G-WK-01-miss receipts are never PASS |
| §54.3 "Crates created" | On both worker branches continuum-backed claims refuse NOT-ADMITTED, and batch runs are labelled diagnostics |
| §56.5 paragraph; §56.7 item 5 | Worker-branch manifests record the rule; no batch diagnostic is a receipt producer |
| Beads BD-016, -081, -082, -088, -097, -130, -132, -136, -177, -186 | KILL-WK-03 forms refuse NOT-ADMITTED |
| Bead BD-082 | Plants a `gate_evidence` row and a claim row that cite a diagnostic; both are refused |
| App. K | `FCHEM-WK-NOT-ADMITTED` and the `FCHEM-WK-UNAVAILABLE` alias row regenerated |

The four items of the §43.4 DESIGN block:
1. Every continuum-backed claim, verdict, score or gate PASS refuses NOT-ADMITTED and names its blocker.
2. Offline batch runs are labelled diagnostics:
   - Each output carries `diagnostic = "unadmitted-worker"` and is written under `ledger/diagnostics/`.
   - None is ever a `RunReceipt` verdict.
   - None feeds a claim, colour, gate record, score, calibration, forecast, holdout or journey PASS.
   - `check-chem-claims` and the `gate_evidence` writer refuse any row that cites one (planted in BD-082).
3. Qualification runs are not batch runs: G-WK-01 and G-WK-03…-07, G-GYM-01's solver arms, G-PROT-01, G-DATA-07,
   CG1-01, CG1-03 and CG2-02.
   - They count only together with the G-WK-01 PASS record.
   - Under KILL-WK-03 they are deferred or kept as receipts, never PASS.
4. Synthetic-oracle fixtures and the client and golden-frame arms are tooling evidence.

Item 3 settles a question the ruling leaves open. Admission needs worker runs before admission, and those runs are not
the "offline batch runs" the ruling demotes. Without item 3, G-WK-01 could never pass.

Final grep:
- `UNAVAILABLE` appears only as an alias (§29.6, §38.7, §43.4 item 1, App. K).
- No "batch-only" fallback statement remains. Every remaining "batch" is either FCHEMWK framing or a lab or specimen
  batch.

## 3. R2_agy_1: evidence and changes

### agy_1-01: somewhat agree, adapted

Verified (read-only):
- `frankensim/constellation.lock` is identical at `93cb0d8678`, `40fe38f418` and `819d36bd96`.
- `Cargo.lock` at `40fe38f418` records fsqlite 0.5.0, fnx 0.4.0, fnp 0.5.0, ft-core 0.1.1 and fsci 0.4.0.
- frankensqlite's asupersync requirement, by revision:

  | Revision | asupersync requirement |
  |---|---|
  | `d5c68ea3ab` (the lock head) | `>=0.4.3,<0.5`; the default `native` feature is on, so this conflicts with FD-16 0.7.0 |
  | `1f65f6898` | `0.6.2` |
  | `2fd94f0f7` | `0.7.0` |
  | `9433883bb3` (HEAD) | `0.7.0` |

- **Where the reviewer goes too far:** networkx, numpy and torch link no asupersync in the crates FrankenSim
  activates. The lock includes optional deps only for workspace members; for path dependencies it includes only
  activated deps. These three can therefore stay at their `constellation.lock` heads.
- frankenscipy at `44c93c16bd` is 0.4.0. Only `fsci-conformance`, which FrankenSim does not reference, links
  asupersync. This confirms the reviewer.
- `data/matdb` holds 1,989 `.tsv` files and no binaries, and no TSV parser exists outside `xtask/src/matdb_pack.rs`.
  This confirms the reviewer.

Changes:
- **§32.5:** a new FACT paragraph with the revisions above. The DESIGN paragraph was rewritten as a bullet list:
  - frankensqlite at `2fd94f0f7` or later;
  - frankenscipy at 0.4.0;
  - the other three at their lock heads unless a later revision is needed;
  - BD-181 records each revision and its reason.
- **§32.10 and §53.1 OPEN-DATA-10:** new default.
  - `fchem-pack` reads the four seed-v1 Tg packs: the declared `properties.tsv` subset, manifests v1 and v3.
  - It loads them into `NormalizedPack::new`, flagged parity-unverified.
  - G-DATA-05 stays red, and nothing is staged upstream.
- **BD-181:** the revisions; a planted frankensqlite at `d5c68ea3ab` that fails resolution; the default recorded
  for BD-055.
- **BD-004:** the sibling revisions as in §32.5.

### agy_1-02: wholeheartedly agree

Changes:
- **BD-057:** + BD-049 and BD-028.
- **BD-064:** cites §44.2 row 26.
- **BD-067:** + BD-050 and BD-056. Cards are resolved under the seal, and Verified is minted by K-VER.
- **BD-094:** + BD-113 and BD-115.
- **BD-113 and BD-115:** moved above BD-094 into the Bench table, not renumbered.
- **rowcheck:** "fchem-gym BD-094 missing" and "fchem-vv BD-057 missing" before; none after.

### agy_1-03: wholeheartedly agree, adapted to the ruling

The reviewer's `-UNAVAILABLE` became `-NOT-ADMITTED`.

BD-079 gains the fs-material visco tests:
- `GeneralizedMaxwell` (visco.rs:391), `LoweredModel` and `modulus_checked` (:805, :826).
- `ViscoError::OutOfBand` (:80), mapped to `FCHEM-PROT-OUT-OF-BAND`.
- `PronyReferenceCoupon::advance_strain` (visco/source.rs:375, :430).
- `StressControlledMaxwell` (visco/stress_control.rs:67). The reviewer's name "StressControl" does not exist.

BD-088 gains the edge to BD-081:
- Its law-evaluating arms run in the worker through BD-081. Until G-WK-01 they are qualification receipts.
- Its KILL-WK-03 form on the G-WK-00 branch keeps `protocol.check`, G-GYM-02 extraction parity, and closed-form
  known answers on C1 against analytic fixtures.
- The worker arms are deferred with BD-079 and never recorded as PASS.

Branch forms:
- BD-081, -097, -130, -177 and -186 refuse NOT-ADMITTED.
- BD-130 also records KILL-WEDGE-11 `UNMEASURED-KILLED` (E036).
- BD-132 behaves the same on every branch, so it is not listed in the forms.
- BD-136: G-WK-01-miss receipts count as receipts, never PASS.

### agy_1-04: wholeheartedly agree

- **BD-004:** pins FD-01…05, -08, -09, -15, -16 and -20.
  - Pinning is not admission. FD-04 stays confined to `fchem-thermo-bridge` from M2.
  - FD-08 and FD-09 wait for BD-007.
- **BD-005:** compiles FD-01…05, FD-15 (dev) and FD-20 (fnx-algorithms with fnx-runtime default), confirmed by
  BD-006. An FD-20 failure alone takes its §41.3 fallback.

### agy_1-05: somewhat agree

Accepted:
- **The path-vs-git split is real.** fs-exec and fs-fft name `../../../asupersync` by path at `40fe38f418`, and
  `[patch.crates-io]` does not rewrite a git dependency.
- **The OPEN-SUB-01 fixture gap is real.**

Rejected: the exact-URL claim (see §1).

Changes:
- **§41.5 FD-16:** `worker_source = "path:.deps/asupersync"`, with the paragraph after the toml.
- **§42.7 Worker bullet** and **§43.1 salt-and-patch bullet:**
  - Worker crates name asupersync by path only.
  - The canonicalisation is stated.
  - Under the OPEN-SUB-01 fallback the second patch has nothing to redirect.
- **BD-008:** root patches and path.
- **BD-020:** a planted git-sourced asupersync in the worker fails.
- **BD-078:** two planted manifests:
  - no git-URL patch, with its own planted git fs-evidence edge;
  - an asupersync named by git URL.

### agy_1-06: wholeheartedly agree, extended

- **Retitles:**
  - BD-161 is "fs-bo through the worker (FD-12)".
  - BD-162 is "fs-voi (FD-06) in `fchem-gym`; VOI against the heuristic: G-GYM-08". It cites fs-voi
    `lib.rs:517` (`recommend_unknown_resolutions`) and `:390` (`ActionKind`).
- **The extension:** BD-162's edge to BD-161 was swapped for BD-143.
  - BD-162 has no worker dependency, so it no longer waits on the worker, and the worker manifests no longer
    release E(162,161).
  - BD-162 has no KILL-WK-03 form, and its D-003 projected edge is kept.
  - `branch3.py`'s negative control 2 shows that the old manifests are now refused, because they release a non-edge.

### agy_1-07: wholeheartedly agree

- **BD-052:** becomes the M0 slice:
  - licence-map;
  - import-upstream (the BD-181 binary, or the OPEN-DATA-10 default);
  - the material-tsv-v1 emit and round trip.
- **BD-126 and BD-127:** + BD-075.
- **WP-01:** scope adds the M1 slice (BD-182), and its phases are M0–M1 (parity at M3).
- **phasecheck:** BD-126, BD-127 and BD-140 are no longer flagged (19 → 16).

### agy_1-08: wholeheartedly agree, adapted

- **§46.3 Threads row and BD-030:**
  - `ensure_thread_env(max_cores)` in `main()` uses the safe `std::os::unix::process::CommandExt::exec`. It replaces
    the process, so there is no second PID.
  - `enter` only verifies and refuses; it never re-executes.
  - `.cargo/config.toml` `[env]` sets the variable for test binaries, and `Command::env` sets it for every child.
  - BD-030 adds a subprocess fixture (exactly one exec, same PID) and an in-process test of `enter`.
- **§44.2 row 27:** mains call `ensure_thread_env`, then `enter`.
- **§41.3 FD-20:** the [U] was replaced by a FACT.
  - The callee audit (`callaudit.py`) started from `minimum_cycle_basis` (:22727) and `is_isomorphic` (:34111) and
    reached 103 functions, with 0 pool or rayon sites.
  - fnx-classes, -cgse and -runtime link no rayon.
  - The cap stays as defence in depth and is rerun at each FD-20 bump.

### agy_1-09: wholeheartedly agree

- **BD-010:** `rustdoc -Z unstable-options --output-format json`.
- **BD-070:** + BD-003.
- **BD-116:** the G-RUNG-03 closed-forms clause; the kinetic-MC clause is BD-153.

## 4. R2_cc_2: evidence and changes

### cc_2-01: wholeheartedly agree

- **Verified:** App. F rows UA-01, -09/-10, -13, -18 and -25, and App. J rows ADR-002 and ADR-013.
- **Rows added to K:**
  - UA-01, -09, -10, -13, -18 and -25, placed in ID order;
  - ADR-002 and ADR-013.
- **K cells rewritten:**
  - Every "R1 §4.7 (referenced, not restated)" now reads "App. F (R1 §4.7)".
  - Every "R1 §0 (referenced, not restated)" now reads "App. J (R1 §0)".
  - UA-07 and UA-08 gain "also App. F".
  - ADR-011 and ADR-015…019 gain "also App. J".
- **Counts:** UA 22 → 28, ADR 30 → 32.

### cc_2-02: wholeheartedly agree

- **The body was already right.** §38.7 reads "`FCHEM-PROT-THROUGH-TG` (no numeric alias; B3's [301] is
  `FCHEM-RUNG-OUT-OF-DOMAIN`)". B3_gym.md:565 agrees: REF-301 is "Rung outside its applicability domain".
- **K regenerated.** Three rows changed:
  - THROUGH-TG: "DMA temperature sweep through Tg … no numeric alias", defined in §20.3.
  - REF-301: the alias of RUNG-OUT-OF-DOMAIN, defined in §5.
  - RUNG-OUT-OF-DOMAIN: defined in §5.

### cc_2-03: somewhat agree

The diagnosis was adopted and verified. On the base, `refusals2.py` found 158 distinct code tokens. Only 50 appeared in
the §29.6 region, and 98 non-numeric codes did not. Its "owned by other areas" paragraph named neither the area owners
nor [203] or [302].

§29.6 is now complete:
1. **Main table:** three new rows.
   - The §36 workflow codes, all PROT. TTS-INVALID keeps its reason `first-order-in-window`.
   - The §38.7 physics codes, all PROT.
   - The durability codes, DUR. FCHEM-CLM-PROXY-TRANSFER sits in the same row.
2. **"The complete register":** every other code, once, with its area, owning crates and defining section.
   - The areas are CLM authority, CLM use, ID, DUR, RUNG, IO, WK, NUM and DATA.
   - SUB, VV, WEDGE, PORT and OWN mint no refusal code, and the register says so.
3. **Alias table:** the B3 numeric namespace, plus six retired names (cc_2-06).
4. **The rule:** a code is minted by adding it to these tables.
   - `robot-docs` and the CLI refusal catalogue are generated from them (BD-141, BD-179).
   - BD-141 plants an emitter that writes an uncatalogued code, and one that writes an alias. Both fail.

New names fixed for B3 numbers that had none:
- [203] FCHEM-ID-COMPOSITION-UNCLOSED, from B3's "Composition does not close, or element balance fails".
  `-UNKNOWN-COMPOSITION` is a different refusal: B4's `UnknownIngredientComposition`.
- [302] FCHEM-RUNG-COVERAGE-GAP, from B3's "Force-field coverage gap in a confirmation run" (the §28.2
  `coverage-gap` detector).
- [841] -UNCOMMITTED-REQUEST, [842] -ALPHA-EXHAUSTED, [843] -SEALED-LINEAGE and [844] -CLUSTER-REUSE, from B3's lane
  descriptions. The §29.6 row says they were fixed in this review.

§36 now spells every prefix in full:
- **PROT:** TWO-TG, WLF-POLE, PRONY-NEGATIVE, KK-FAIL, BASELINE-UNSTATED, OVERLAP, MASS-MISSING, NOT-EQUILIBRATED,
  FH-NO-BRIDGE.
- **ID:** `-METHOD-POOL` is now `FCHEM-ID-POOLED-METHOD`, the INV-ID-04 refusal, with `FCHEM-PROT-METHOD-POOL` kept as
  its alias. cc_2 called this pair [U]; §36.4's "pooling across keys" text and INV-ID-04 describe one refusal.
- **DATA:** `-AXES-MISSING` is now `FCHEM-DATA-AXES-MISSING`. Its owner is `fchem-packs lint` (G-DATA-13), so the code
  belongs in DATA, not PROT.
- **DUR:** `-TOO-FEW-T` and `-EXTRAPOLATION`, which resolves cc_2's [U]. They sit in §36.7 mechanism discrimination,
  durability work. Below the measured range, `FCHEM-DUR-BELOW-TESTED-T` governs, so `-EXTRAPOLATION` covers only the
  range above.
- **Out of the §36 row:** cc_2 put `-OUT-OF-BAND` in the §36 row. It is the §38.7 code that wraps
  `FS-MAT-VISCO-OUT-OF-BAND`, so it went into the §38.7 row.

Rejected: the K re-scoping (§1). K's FCHEM group is now a declared, generated index of §29.6:
- 150 canonical codes, 6 named aliases and 32 numeric aliases, 188 rows in all.
- The rule is stated at the group head, and the K preamble says §29.6 governs.
- Generated by `kgen.py` from `catalog2.py`'s parse of §29.6. Every meaning is 12 words or fewer.
- `catalog2.py` on the result finds:
  - 150 canonical codes, no duplicates;
  - every alias resolving to a canonical code;
  - every full `FCHEM-*` token in the plan, outside App. K, catalogued ("used but not catalogued: []").

### cc_2-04: wholeheartedly agree, with one addition

- **Verified:** `betkill` cross-tab, §2 rows and §51.1 triggers.
- **§51.2:** cc_2's text, plus BET-02 → KILL-WK-03.
  - BET-02's falsifier has two arms: the budget arm (KILL-WK-01) and the R002 probe arm (G-WK-00, KILL-WK-03).
  - §2 now names KILL-WK-03 as BET-02's consequence.

### cc_2-05: wholeheartedly agree

- **Verified:** CG0-01 holds PD-13 and PD-14, CG0-02 holds PD-15, and CG0-12 holds PD-21.
- **BD-034:** drops PD-15, with a note that BD-153 plants it at M2.
- **BD-038:** CG0-01 fails PD-14, and CG0-12 fails PD-21.
- **§54.2 Acceptance:** drops PD-15, with the note.

### cc_2-06: wholeheartedly agree

No code was deleted; each retired name is an alias.
- **§0.3** adds NUM, says no other area is used, and says `FCHEM-REF-nnn` is an alias namespace, not an area.
- **Resolved pairs.** The canonical code comes first, the alias second:

  | Canonical code | Alias | Where |
  |---|---|---|
  | `FCHEM-GYM-ACHIEVED-STATE-EDIT` | `FCHEM-FORM-ACHIEVED-STATE-AS-ACTION` | §31.3 |
  | `FCHEM-ID-STATE-REQUIRED` | `FCHEM-RUNG-STATE-REQUIRED` | INV-RUNG-02; its K row |
  | `FCHEM-ID-POOLED-METHOD` | `FCHEM-PROT-METHOD-POOL` | §36 |
  | `FCHEM-RUNG-MLIP-OOD` | `FCHEM-MLIP-OOD` | §18.3 |
  | `FCHEM-IO-CANTERA-UNSUPPORTED` | `FCHEM-THERMO-UNSUPPORTED` | §19 |
  | `FCHEM-WK-NOT-ADMITTED` | `FCHEM-WK-UNAVAILABLE` | the ruling |

- **Behaviour:** an alias parses to its canonical code, and receipts carry only the canonical code.

### cc_2-07 to cc_2-13

| Finding | Verdict | Evidence and change |
|---|---|---|
| cc_2-07 | Wholeheartedly agree | BD-071 gives the (d) default. §54.2 now reads "(c), (d) and (e) … PI1070 for ρ, c_p and k only" |
| cc_2-08 | Wholeheartedly agree, extended | The 11 FCHEM rows were regenerated. PD-09, -11, -23, -25, FD-07, -13, -14 and OPEN-SUB-04 were fixed from their source rows. An audit then found 43 more K rows truncated inside an unclosed "(". Each was closed at the cut. OPEN-OWN-14 and PD-44 were rewritten from their source rows. K now has 0 unbalanced cells without an ellipsis |
| cc_2-09 | Wholeheartedly agree | KILL-RUNG-04's Local cell reads "— (§17.7; BET-09 W7 pilot; B2's K2 is KILL-RUNG-02)" |
| cc_2-10 | Wholeheartedly agree, extended | The Version row reads "0.3 (R1 and R2 integrated)". §0.6.1 has a rounds table for R1 and R2, with dates from the review files' mtimes (2026-11-27). No R2 snapshot exists yet |
| cc_2-11 | Wholeheartedly agree | UA-20 occurs at §20.2 and §44.5, never in §32. B.2 was corrected |
| cc_2-12 | Wholeheartedly agree | A-1…A-10 are defined in the §0.3 crosswalk with their gates, verified by grep. They are distinguished from clauses A1–A11 and from the §44.2 row label A1. The optional "A1" → "MCP-1" relabel was not applied: it is a row label, now disambiguated, and renaming it would ripple through cross-references |
| cc_2-13 | Wholeheartedly agree | §54.12 Month 6 now cites BD-106 for KILL-WEDGE-08. BD-068 plants a formulation claim citing only proxy gates: it refuses `FCHEM-CLM-PROXY-TRANSFER` and fires KILL-WEDGE-14, and its honest twin, with one formulation-level measured pair, passes. From M1 the G-GYM-15 passport audit (BD-100), which §51.1 names as KILL-WEDGE-14's instrument, runs the same pair |

## 5. IDs changed

- **No new BD, G, KILL, OPEN, INV or WP ids.** BD-194 onward is unused, and nothing was renumbered.
- **Beads moved, not renumbered:** BD-113 and BD-115 now sit in the Bench table above BD-094, and were removed from
  the Ladder table.
- **Bead titles:** BD-052, BD-161 and BD-162.
- **Edges: 443 → 453.**

  | Bead | Change |
  |---|---|
  | BD-057 | + BD-028, BD-049 |
  | BD-067 | + BD-050, BD-056 |
  | BD-070 | + BD-003 |
  | BD-088 | + BD-081 |
  | BD-094 | + BD-113, BD-115 |
  | BD-126 | + BD-075 |
  | BD-127 | + BD-075 |
  | BD-162 | + BD-143, − BD-161 |

- **§55.1 "Draws on":** WP-18 + WP-26; WP-20 + WP-11, WP-12; WP-32 + WP-06, WP-08; WP-37 + WP-23.
- **§56.1 facts updated:**
  - 453 edges;
  - the non-monotone list;
  - the branch facts: WK0 gates 5 beads and releases 4 edges, WK1 gates 3 and releases 3;
  - the chain table: BD-075 27, BD-142 39, BD-180 47.
- **Refusal codes:**
  - Names fixed: [203] FCHEM-ID-COMPOSITION-UNCLOSED, [302] FCHEM-RUNG-COVERAGE-GAP, [841] -UNCOMMITTED-REQUEST,
    [842] -ALPHA-EXHAUSTED, [843] -SEALED-LINEAGE, [844] -CLUSTER-REUSE.
  - Renamed into areas: FCHEM-RUNG-MLIP-OOD, FCHEM-IO-CANTERA-UNSUPPORTED, FCHEM-DATA-AXES-MISSING.
  - Full prefixes spelled for the §36 suffix codes.
  - The six aliases of cc_2-06.
- **Config key:** FD-16 `worker_source`.
- **Appendix K:**

  | Group | Before | After |
  |---|---|---|
  | UA | 22 | 28 |
  | ADR | 30 | 32 |
  | FCHEM | 43 | 188 |
  | Total | 838 | 991 |

  The total of 991 is the 989 rows the group headers count, plus the gate aliases G-FC-0 and G-FC-1.
  A script check found every group header equal to its row count (G is 162 plus its 2 aliases), and no duplicate
  IDs.
- **Registers:**
  - §50 still holds 95 gates, §51 56 kills, and §53 110 OPEN items. No gate, kill or OPEN item was added or removed.
  - K's G, KILL and OPEN groups are unchanged in count.

## 6. DAG check (`dagcheck.py`, on the result)

```
beads 193 edges 453
duplicates []
bad deps []
kahn visited 193 of 193
sources ['BD-001', 'BD-013'] sinks ['BD-180']
not reaching BD-180 []
per section: 56.2 Week 1 17, 56.3 M0 60, 56.4 M1 72, 56.5 M2 44
BD-016 7 001 -> 002 -> 003 -> 004 -> 007 -> 010 -> 016
BD-075 27 … -> 051 -> 052 -> 053 -> 055 -> 056 -> 067 -> 068 -> 069 -> 075
BD-142 39 … -> 075 -> 076 -> 077 -> 078 -> 079 -> 081 -> 088 -> 089 -> 101 -> 105 -> 136 -> 137 -> 142
BD-180 47 … -> 142 -> 143 -> 150 -> 156 -> 157 -> 191 -> 172 -> 177 -> 180
WPs 39 draws-on mismatches []
WPs without beads [] bead WPs unknown []
cited but missing []
largest WP SCC 33 outside ['WP-04', 'WP-07', 'WP-15', 'WP-16', 'WP-21', 'WP-39']
```

So: every dependency exists and is earlier in the table; the order is topological; there are no cycles, no orphans
and one sink, BD-180. The DAG is otherwise unchanged by the cc_2 edits, which touched only bead text (BD-034, -038,
-068 and -141).

- **`rowcheck.py`:** both baseline row-bead gaps (BD-094 and BD-057) are closed. `fchem-io` and `fchem-rung-md` have
  no row bead, as before: they are M2-at-consumer and M3 rows.
- **`phasecheck.py`:** 19 flags at baseline, 16 now. BD-126, -127 and -140 are fixed. Those remaining are owner
  rulings (BD-070…073), the W7 and data-acquisition lane (BD-119…125, BD-188, -189, -174), BD-139 and BD-173. All are
  flagged only. They are deliberately ungated starts, as before.

## 7. Fallback branches made executable by R2_cod_1, re-verified (`branch3.py`)

```
normal  live=193 gated=0  released=0  added=0 kahn=193/193 … -> OK
WK0     live=188 gated=5  released=4  added=0 kahn=188/188 … -> OK
WK1     live=190 gated=3  released=3  added=0 kahn=190/190 … -> OK
D3      live=177 gated=16 released=15 added=4 kahn=177/177 … -> OK
D3+WK0  live=174 gated=19 released=17 added=4 kahn=174/174 … -> OK
D3+WK1  live=176 gated=17 released=16 added=4 kahn=176/176 … -> OK
negative control 1 (D3 without added edges) live-orphans: ['BD-154', 'BD-158', 'BD-162', 'BD-191']
neg2 old WK0 … released-not-edge=[('BD-162', 'BD-161')] -> FAIL
neg2 old WK1 … released-not-edge=[('BD-162', 'BD-161')] -> FAIL
negative control 2 (old worker manifests rejected): True
BD-016 ancestor of BD-088: True ; BD-082 ancestor of BD-088: False
ALL OK
```

The manifests:

| Branch | Recorder | Gated | Released edges | Forms |
|---|---|---|---|---|
| WK0 | BD-016 | BD-078, -079, -148, -161, -169 | 081→079, 177→169, 178→148, 178→161 | BD-081, -082, -088, -097, -130, -136, -173, -177, -178, -186 |
| WK1 | BD-082 | BD-148, -161, -169 | 177→169, 178→148, 178→161 | BD-130, -136, -173, -177, -178, -186 |
| D3 | BD-143 | unchanged from R2_cod_1 | unchanged from R2_cod_1 | unchanged from R2_cod_1 |

Notes:
- **BD-162 left both worker manifests.** Its worker edge is gone: fs-voi is Tier A, in `fchem-gym`.
- **BD-088's KILL-WK-03 form exists on the G-WK-00 failure branch.** BD-016 is an ancestor of BD-088, so its recorder
  precedes it. After a G-WK-01 miss the form is not needed: BD-082 is not an ancestor, because the arms stay
  receipts.
- **D3 and the D3 compositions are unchanged and still pass.** Each surviving obligation keeps its producer.

## 8. Notes for the next round

- K rows whose meaning ends in "…" are intentional truncations inside the twelve-word limit. They were left as they
  are.
- §0.6.1 says no R2 snapshot exists. Taking one is the next round's first step; this integrator writes only the plan
  and this log.
- The disk was near full at the start of the session, and some `$TMPDIR` writes failed with ENOSPC. Nothing was
  deleted; the work used Read and Edit until Bash recovered. About 31 GiB is free now.
