# R1 review: cc_1

- **Reviewer:** cc_1 (Claude family), round R1, fresh reviewer.
- **Marching order:** `planning/brenner/intake/MO-07-plan-review-R1.md`.
- **Scope:** Part 0, Part I (§1–§5: thesis, bets, North-Star scenarios) and Part IX (§54 milestones, §55 work packages, §56 beads).
- **Lens:** self-containment and executability. Could a fresh agent build from this plan alone, and know when each piece is done?
- **Plan:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, read 2026-11-27 between about 18:00 and 21:30 while three integrators were editing Parts II–VIII.
  - Citations give the § and quote the text.
  - Line numbers ("L7807") are given only as a finding aid at the time of reading; they shift.
- **Scripts:** all under `$TMPDIR/r1_cc_1/` (`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/r1_cc_1/`). See §6 for each script and how to re-run it.
- **Unverifiable claims** are marked **[U]**.

---

## 1. Verdict

**The structure of Part IX is sound.**
- The bead graph is a clean DAG: 180 beads, 401 edges, one sink, no orphans.
- §56.1's chain lengths and the WP "Draws on" column reproduce exactly.
- Every gate, kill, PD and OPEN id cited in Part I and Part IX exists.
- The crate counts per phase match §44.3, and the OPEN-OWN deadlines match §53.2.

**The plan does not yet run as written.** An agent following it literally gets stuck, or quietly drops work, in three places.

1. **SR3 is dropped by the mechanics, not by the wording.**
   - No bead builds or freezes the G-RUNG-15 all-atom timing case that §17.7 requires. BD-119 is "United atom, no Coulomb", and BD-174 depends only on BD-120 and BD-139.
   - So KILL-RUNG-02 fires `UNMEASURED-KILLED` at month 12 by omission.
   - `fchem-rung-md` is keyed to "the month-12 K2 decision opens SR3" (§44.3, §54.5, §54.11, §56.6) rather than to BET-09. So the united-atom crate is never created either, even though §17.7 and KILL-RUNG-02's own fallback keep it.
2. **Several exit records cannot close.**
   - Week-1 BD-009 has no failure arm, no code home and no sanctioned aarch64 host, and every M0 bead waits on it through BD-016.
   - Under the D-003 freeze, 7 of BD-180's 14 dependencies stay open, and four G-WEDGE-02 rows have fallback "none".
   - Under KILL-WK-03, G-WEDGE-01 row 1 has fallback "none", yet §54.10 says the programme continues.
3. **Three month-6 kills fire by omission.** KILL-WEDGE-02, KILL-GYM-04 and KILL-SUB-05 have no bead that measures them, or that files the asks they depend on.

**Single most important change (R1-cc_1-01):**
- Open `fchem-rung-md` on BET-09, at united-atom scope, with all-atom scope gated by G-RUNG-15.
- Add the bead that freezes and runs the G-RUNG-15 all-atom timing case before month 12.

---

## 2. Findings

Counts: **1 critical, 8 high, 9 medium, 10 low.**

| ID | Severity | Section | Problem | Fix |
|---|---|---|---|---|
| R1-cc_1-01 | critical | §54.5, §54.9, §54.11, §56.5 (BD-119, BD-174), §56.6; cross-part §44.3 | SR3 is dropped by mechanics. No bead builds the §17.7 all-atom timing case, so K2 fires `UNMEASURED-KILLED`. `fchem-rung-md` is keyed to K2, not BET-09, so even united-atom MD is never built | Key rung-md to BET-09 (UA scope), with all-atom scope gated by G-RUNG-15. Add child bead BD-174.1 to freeze and run the case. Rewrite BD-174 with the four §17.7 outcome bands |
| R1-cc_1-02 | high | §54.9 "All lanes", §56.5 BD-175; cross-part §37.5 G-WEDGE-04 row 5 | Four SRM lanes sit under a cap of 2 active lanes before month 24, and all must be "graduated or shelved" by month 24 with fallback "none". "Shelved" is undefined, so a lane that never ran can be shelved, which amounts to dropping it | Define "shelved" (harness, kill record and re-open trigger kept; one of three states). Fix the entry order. Re-queue `CAP-QUEUED` lanes at M5. BD-175 records the blocked decision each lane serves |
| R1-cc_1-03 | high | §56.5 freeze paragraph, BD-143, BD-165; §54.4; cross-part §37.5 freeze row | Under D-003, 7 of BD-180's dependencies are downstream of slipped beads, and G-WEDGE-02 rows 4, 5, 6 and 8 (fallback "none") depend on them. M2 cannot exit, yet §56.5 says "the one sanctioned edge change" | List the slipped closure. Make one edge change per slipped direct dependency. Give rows 4–8 freeze forms |
| R1-cc_1-04 | high | §54.10 KILL-WK-03 row, BD-078, BD-142; cross-part §37.5 G-WEDGE-01 row 1 | When KILL-WK-03 fires, row 1 has fallback "none", so M1 never exits, while §54.10 continues to M2. BD-078 builds the worker after a *failed* probe (BD-008 also closes on the KILL-WK-03 record) | BD-078 opens only on the G-WK-00 PASS. Row 1 gets the KILL-WK-03 fallback and the M1 label is withheld |
| R1-cc_1-05 | high | §56.2 BD-009, BD-016; §54.1 row 8; cross-part §21.2 | BD-009 has no code home in week 1. The kernel source is "not in any repo", the spec in §21.2 is incomplete, the only aarch64 attempt was refused (RCH-E327, and local runs are refused by policy), and there is no failure arm. BD-016, and through it all of M0, waits on BD-009 | Re-implement the kernel from a written spec as the timing half of `probes/w7-md-pilot/`. Add the OPEN-RUNG-05 default arm ("labelled projected") so the bead can close |
| R1-cc_1-06 | high | §56.3 BD-062, BD-063, BD-027; cross-part §45.4, §48 CG5-02 | CG5-02 is live at M0 and needs goldens on aarch64 and x86-64, but "which hosts provide which ISA is [U]" and no bead provisions a two-ISA lane. BD-063 then blocks BD-075 | BD-027 records the ISA matrix. Until an aarch64 lane exists, would-be cross-ISA crates declare `DeterministicPerIsa` and the cross-ISA arm is `PENDING` with an owner |
| R1-cc_1-07 | high | §56.2 BD-003, §56.3 BD-027, §56.7 | CI and version control are undefined. The project root has no `.git`. There are 16 uses of "every merge" and 5 of "blocks the merge" or "blocks a merge", yet no CI system, runner, merge target or `git init` is named | BD-003 runs `git init`, adds `.gitignore` (`target/`, `.deps/`), and writes `docs/delivery/CI.md`: CI is `cargo xtask ci` through rch, enforced as a pre-push gate on `main` |
| R1-cc_1-08 | high | §54.1 row 9, §56.2 BD-012, BD-140 | The KILL-SUB-05 clock "started for the pack-family asks", but 5 of its 6 asks (UA-05, -06, -09, -10, -11) are never filed. Altogether 12 asks Appendix F needs by M2 are never filed (those five plus UA-04, -14, -15, -17, -19, -23, -24), and neither are UA-13 (RECONV) and UA-16 (M4) | BD-012 files every ask Appendix F needs by M2, plus RECONV and UA-16 |
| R1-cc_1-09 | high | §56.4 BD-133, BD-142; §54.3 kills | KILL-WEDGE-02 (NULL-0 per family) and KILL-GYM-04 (BET-20: a realistic instrument against independent raw traces) have no measuring bead, so both fire `UNMEASURED-KILLED` at month 6 | Add the NULL-0 arm per family to BD-133. Add child bead BD-142.1 for the BET-20 test. BD-142 names each kill |
| R1-cc_1-10 | medium | §54.10 KILL-RUNG-01 row; cross-part §51 KILL-RUNG-01 | "SR3 gets no new budget until its own G-RUNG-06 passes" is circular, because G-RUNG-06 needs SR3 runs | SR3 keeps the envelope already scheduled for it. Only spend beyond that waits for G-RUNG-06 |
| R1-cc_1-11 | medium | §56.2 BD-006; §54.1 row 6; cross-part §37.5 G-WEDGE-00 row 1 | "Exactly one `asupersync`" fails on the honest week-1 main workspace. The V0/V1 closure has none (verified on FrankenSim `93cb0d8678`), and the first consumer is `fchem-runtime` (BD-029) | "At most one; exactly one from BD-029 on; exactly one in the probe and worker workspaces" |
| R1-cc_1-12 | medium | §56.2 BD-025 | The ratchet "fixes kernels = 7" while M1 has 4 kernels and M2 has 6. The IR opcode count is missing | Store `ceiling` and `current` for each enum. Opcode ceiling 8 (§26.2). `current` changes in the bead that adds a variant, `ceiling` only by ADR |
| R1-cc_1-13 | medium | §56.4 BD-105; cross-part §48 CGX-05 | CGX-05 ("a BO optimum in a surrogate hole") is live at M1, but the M1 graph has no BO and no surrogate. "Hole" and "band" are undefined in Part IX | Define an M1 `SurrogateView` fixture and the hole and band rules. BD-161 maps fs-bo into it at M2 |
| R1-cc_1-14 | medium | §56.3, §56.4 | Gates with no implementing bead: CG1-02 (M0); CG0-02, CG1-01, CG1-03, CGX-08 (M1); CGX-07 is implicit only. CG3-07 (M0) is first implemented at M1. The bundle gates G-RUNG-01 and -02 are never recorded by name | Add each gate to a named bead (table in §4) |
| R1-cc_1-15 | medium | §2 (Part I) BET table | BET-18 (month 12) has no bead and no 30k-atom engine. BET-10 ("When the data exist") has no date, so E036 cannot apply. BET-13 says "After M1", but its test runs in months 9–12 | BET-18 goes into BD-174.1. BET-10 and KILL-RUNG-08 are decided at the M4 exit. BET-13 is "Months 9–12 (M2)" |
| R1-cc_1-16 | medium | §5 (Part I) NS table; §56.4 BD-108; §56.5 | NS-09 is first demonstrable at M2 but has no bead, and `fchem journey lint` is defined nowhere. NS-08's M2 shell needs J-A-04's M2 stage, which has no bead. NS-01 and NS-02 at M2 are conditional on D-003 without saying so | Add `journey lint` to BD-112. Give NS-09 an M2 bead on §37.6's unregistered sketch. Give J-A-04's M2 stage a bead. Mark the D-003 condition in the NS table |
| R1-cc_1-17 | medium | §5 (Part I); cross-part §29.6 and Appendix K | NS refusal codes are missing from the "canonical catalogue": FCHEM-PROT-NO-ADMITTED-RUNG (NS-01, -08, -09), FCHEM-CLM-NO-TIME-WITNESS, FCHEM-GYM-SPEC-LOOPHOLE, FCHEM-WK-UNAVAILABLE and FCHEM-WK-NOT-ADMITTED | Add catalogue rows, or rename to existing codes |
| R1-cc_1-18 | medium | §56.2 BD-003, BD-070; §56.7 item 1; §54.1 | Bootstrap gaps. No bead creates the project `AGENTS.md` (BD-070 copies RULE 1.1 only "once ruled") or a README. The `br` import script needs a repository that a not-yet-imported bead creates. `schedule.toml` is said to be "in the first commit" but is written in BD-017 | BD-003 creates `AGENTS.md` and a README. §56.7 orders import after BD-003's first commit. The §54.1 sentence is aligned with BD-017 |
| R1-cc_1-19 | low | §56.0 | "Every dependency has a smaller id" combined with "ids continue after BD-180" (§56.6) forbids a new bead that an existing bead depends on. §56.7 allows children, but §56.0 does not mention them | Allow child ids such as `BD-174.1` and state that the graph script checks topological order |
| R1-cc_1-20 | low | §56.4 BD-140 | "Local `FCH*` codecs" names nothing that §32.6 defines (its fallbacks are `material-tsv-v1` and `constitutive-v1` cards plus a sidecar) | Name the §32.6 fallbacks |
| R1-cc_1-21 | low | §56.2 BD-010 | "A simulated V0 public-item change opens a bead" does not say how a change is detected or how the bead is opened | Use the rustdoc-JSON public-item digest and the `br` command from §56.7 |
| R1-cc_1-22 | low | §54.13; cross-part §53.2 | OPEN-OWN-13 (d) (PI1070) has no deadline and no recording bead, and (a) has no recording bead | Give (d) a month-2 deadline in BD-071. Record (a) in BD-174 |
| R1-cc_1-23 | low | §0.3; Appendix K | §0.3 has no WP row, and Appendix K has no WP or BD index. Appendix K's "G — Gates (164)" counts the aliases G-FC-0/1, while §50.0 says 162 | Add a WP row and an index. Mark the two aliases |
| R1-cc_1-24 | low | cross-part §53.2 OPEN-OWN-09 | "Reaching 15 by month 6" disagrees with "11 / 18 / 22 / 23" (§44.3, §54.10, §54.11) | Change to 18 |
| R1-cc_1-25 | low | §54.3 and §54.4 Acceptance | G-DATA-05, -07, -12, -13 and -16 are exercised in M1 beads (BD-079, BD-126, BD-127, BD-128) but credited only at M2 | Credit them at M1 |
| R1-cc_1-26 | low | §54.0 M2 kill column; §54.4 | KILL-WEDGE-07 falls due in months 12–14 (the "M3 epic" in §54.12) but is listed among the M2 exit kills | Move it to M3 |
| R1-cc_1-27 | low | §56.3 BD-066 | §39.11's planted defect ("time to tack onset at 25 °C from 85 °C/85% RH" must refuse) is missing | Add it to the done-when |
| R1-cc_1-28 | low | §0.2 item 7 | Item 7 needs `fchem --json` docs, but `fchem-cli` arrives at M1, so every M0 capability is "partial" by construction | Say so, or allow `xtask journey --json` at M0 |

---

## 3. The five most obscure beads (task 1)

Each bead below was judged on three things:
- **Implementable from the plan alone?**
- **"Done when" testable, and does it name the plan's own gates and tests?**
- **What is missing.**

| Bead | Implementable from the plan alone? | "Done when" testable, and names the plan's own gates and tests? | Missing (quoted) | Finding |
|---|---|---|---|---|
| **BD-009** Apple-silicon timing | **No.** The kernel source is "270 lines, scratchpad, not in any repo" (`planning/brenner/analyses/B2_scale_ladder.md:9`; `X3_cc3_on_B2.md:32`: "Source lives in cc_2's session scratchpad"). §21.2 row 3 gives only "LJ + erfc, r_c = 5.88σ, ~886 list entries/atom": no atom count, density, skin, rebuild interval or α. | **Half.** "OPEN-RUNG-05 updated with the measured figure" has only a success arm, while §54.1 row 8 and OPEN-RUNG-05 each have a fallback the bead omits. | No sanctioned aarch64 path ("`rch` refused to return a foreign artifact (`RCH-E327 …`), and a local fallback is refused by policy", B2:9). No week-1 code home: §54.0 says week 1 has "0; one off-graph probe" (r002-tierb), and `probes/w7-md-pilot/` is an M1 row. | 05 |
| **BD-006** G-SUB-02 singleton | **Yes, mechanically.** | **No.** The honest arm fails: "shows exactly one `asupersync` (0.7.0)". The week-1 main workspace holds only the empty skeleton (BD-003) plus V0/V1, and their closures contain no asupersync (verified, §6 command 5). | Which workspace, and from when "exactly one" holds | 11 |
| **BD-025** enumeration ratchet | **Partly.** | **Ambiguous.** "fixes kernels = 7" conflicts with BD-087 (4 kernels) and BD-152 ("Six of seven kernels under the ratchet") if read as equality. "IR opcodes" has no number, although §26.2 gives "TARGET count 8". | Ceiling versus current semantics, and the opcode count | 12 |
| **BD-105** surrogate holes | **No.** At M1, §26.4 says "no fs-bo"; FD-07 fs-surrogate has consumer "none named"; BD-099 says "no fs-bo edge in the M1 graph". There is nothing to produce "a BO optimum". | **No.** "CGX-05 fails PD-48 (an optimum planted in a hole)" does not say what a hole is or what band is used. | Definitions of hole and band; the M1 fixture surrogate | 13 |
| **BD-174** K2 decision | **No.** Its inputs are BD-120 (the united-atom W7 run) and BD-139 (rulings). Nothing produces the all-atom receipt §17.7 needs ("which neither W7 (united atom, no Coulomb) nor a force microbenchmark supplies"). | **No.** "β3 restated … with the C113/C116 rulings; KILL-RUNG-02 recorded" names no band, no workload and no receipt. C113/C116 are not mapped to OPEN-OWN-02/04. | The frozen workload, one capped run, the four outcome bands, BET-18 | 01, 15 |

**Executable as written.** BD-048 (SlotSpec, from §12), BD-064 (the receipt struct in §37.3, including `crates_exercised` "from trace spans", which §37.3 and §44.4 now agree on), BD-086, BD-116 and BD-153 can each be implemented from their cited sections and closed on named gates.

---

## 4. Revisions

Diffs quote the plan as read. Each diff is marked one of two ways:
- **Part IX:** in my scope.
- **cross-part (for the integrator):** in Parts II–VIII. I propose the change but do not own it.

### R1-cc_1-01 (critical): SR3 dropped by mechanics; re-key rung-md and build the K2 timing case

**Analysis.**

*What §17.7 requires:*
- "The decision needs an all-atom measurement, which neither W7 (united atom, no Coulomb) nor a force microbenchmark supplies; rung-md arrives only at M3 (§44.3)."
- "Before the probe, freeze the 30k-atom all-atom system, timestep, bonded and long-range workload, setup and timing window, compiled configuration and sanctioned host; measure production ns in one capped RULE 1.1 run".
- The default row says this case "*may* run before the month-12 cut inside the existing off-graph probe slot (`probes/w7-md-pilot/` …)".

*What the beads provide:*
- The only MD engine bead is BD-119: "United atom, no Coulomb, NVT then NPT".
- BD-174's dependencies are "BD-120, BD-139".
- A search of §56 for `all-atom|bonded|erfc|PME|Coulomb|30k|30,000` matches only BD-119's "no Coulomb" (§6 command 6).
- Result: no bead makes the case exist. By §54.0 rule 3 and KILL-RUNG-02's own wording ("at month 12 no eligible all-atom timing receipt (`UNMEASURED-KILLED`)"), K2 fires because the plan never scheduled the measurement.

*The crate rule then drops the rest of SR3:*
- `fchem-rung-md` opens on "Month-12 K2 decision" (§54.11).
- It is created "if the month-12 K2 decision opens SR3" (§44.3 row M3; §54.5 Artifacts), and §56.6 says "BD-174 opens the row".
- But §17.7 says "M3 builds united-atom scope only if BET-09 passes, and all-atom engineering only if G-RUNG-15 also grants entry".
- KILL-RUNG-02's fallback is "MD frozen to united-atom PCM and alkyl tasks (W7, W1-UA)". That fallback keeps the UA crate.
- KILL-RUNG-04 (BET-09 fails) is the kill that says "no M3 build".

*Consequences:*
- A fresh agent reading §54.11 never creates rung-md once K2 fires. The SR3 lane is then dropped, not gated, against ADR-015 ("gated, never dropped").
- §54.5 "Crates created: `fchem-rung-md` (27)" is unconditional, which contradicts its own Artifacts row.
- With SR3 gone, BET-14 rests on SRM-QM alone.
- This is critical because the plan would record a kill (and freeze all-atom MD) that it never measured, and would leave unbuilt a crate that the plan's own fallbacks keep.

*Size of the missing work:* the extension is real engineering: bonded terms, a long-range scheme and an all-atom force field (dev-only, INV-RUNG-15). The polishing round should split BD-174.1 further (§56.7 item 2).

**Changes.**

§54.5 (Part IX):
```diff
-| **Artifacts** | `fchem-rung-md` if the month-12 K2 decision opens SR3 (the W7 probe is folded into it or frozen). The SR3 verification battery. …
+| **Artifacts** | `fchem-rung-md` at united-atom scope if BET-09 passed (G-RUNG-07; the W7 probe is folded into it), with all-atom engineering only if the month-12 K2 record (G-RUNG-15) grants entry; if KILL-RUNG-04 fired, the probe is frozen and the row stays gated, never dropped (ADR-015). The SR3 verification battery. …
-| **Crates created** | `fchem-rung-md` (27). [M] crates only after their own gate: …
+| **Crates created** | `fchem-rung-md` (27) if BET-09 passed; otherwise 26 and the row stays gated until a passing G-RUNG-07 re-run. [M] crates only after their own gate: …
```

§54.9 (Part IX):
```diff
-| SR3 K2 decision | M2 (month 12) | 30k-atom all-atom throughput measured per one-hour 8-core run | G-RUNG-15 | Timing receipts | KILL-RUNG-02: below 0.10 ns per run, MD is frozen to united-atom PCM and alkyl tasks; 0.10–0.21 ns, the owner decides |
-| SR3 crate | M3 | `fchem-rung-md` created; the probe folded in or frozen | …
+| SR3 K2 decision | M2 (month 12) | The §17.7 all-atom timing case (frozen ~30k-atom system, timestep, bonded and long-range terms, setup, timing window, compiled configuration, sanctioned host) built in `probes/w7-md-pilot/` and measured in one capped RULE 1.1 run (BD-174.1) | G-RUNG-15 | One timing receipt with scope and resource receipts | KILL-RUNG-02: no eligible receipt → `UNMEASURED-KILLED`; < 0.10 ns per run → `MEASURED-MISS`; both freeze MD to united-atom PCM and alkyl tasks, and the UA crate still builds at M3 if BET-09 passed; 0.10 to < 0.21 ns → all-atom entry only with a recorded owner allocation for a named workload; ≥ 0.21 ns with BET-09 passed → eligible for M3 all-atom engineering |
+| SR3 crate | M3, if BET-09 passed | `fchem-rung-md` created at united-atom scope (all-atom only if K2 granted entry); the probe folded in, or frozen if KILL-RUNG-04 fired | …
```

§54.11 (Part IX):
```diff
-| `fchem-rung-md` | Ladder | M3 | Month-12 K2 decision | SR3 lane | 15–30 | — |
+| `fchem-rung-md` | Ladder | M3 | G-WEDGE-02 and BET-09 passed (G-RUNG-07); scope set by the month-12 K2 record | SR3 lane | 15–30 | — |
```

§56.5 (Part IX). BD-174.1 is a child under §56.7 item 2; see R1-cc_1-19 for the id rule.
```diff
+| BD-174.1 | G-RUNG-15 all-atom timing case in `probes/w7-md-pilot/` (child of BD-174) | WP-15 | BD-119, BD-139 | Before any timed run, `probes/w7-md-pilot/g-rung-15.toml` freezes the §17.7 workload: a named ~30,000-atom all-atom system, timestep, bonded terms (bonds, angles, torsions), long-range scheme (erfc-damped real space plus the declared reciprocal part, or a declared cutoff scheme), setup and equilibration excluded from the timing window, compiled configuration and sanctioned host; its BLAKE3 is in the receipt. PD-28 and an energy-drift control pass on the extended engine. One capped RULE 1.1 run (`timeout 3600`, ≤ 8 threads, ≤ 16 GiB) gives production ns per run with scope and resource receipts. The same case at a fixed worker partition (C2) and with a thread-count-independent decomposition (C1) gives BET-18's throughput ratio. Dev-only parameters only (INV-RUNG-15; OPEN-OWN-13 (a)); at most two live probes (§17.7: "it adds none") |
-| BD-174 | K2: G-RUNG-15 (month 12) | WP-15 | BD-120, BD-139 | β3 restated per one-hour 8-core run (D-001) with the C113/C116 rulings; KILL-RUNG-02 recorded; the `fchem-rung-md` row opens at M3 or stays gated; the W7 probe expires |
+| BD-174 | K2: G-RUNG-15 (month 12) | WP-15 | BD-120, BD-139, BD-174.1 | The BD-174.1 receipt classified into exactly one §17.7 band (no eligible receipt → `UNMEASURED-KILLED`; < 0.10 ns per run → `MEASURED-MISS`; 0.10 to < 0.21 → all-atom entry only with a recorded owner allocation for a named workload; ≥ 0.21 with BET-09 passed → all-atom eligible), applying OPEN-OWN-02 (chains; C113) and OPEN-OWN-04 (C116) as ruled or their defaults; KILL-RUNG-02 and BET-18 recorded; the `fchem-rung-md` row opens at M3 at united-atom scope if BET-09 passed (all-atom scope only in the last band) or stays gated if KILL-RUNG-04 fired; the W7 probe is folded into rung-md or frozen |
```

§56.6 (Part IX):
```diff
-| M3 | `fchem-rung-md`, the G-RUNG-05 battery, the MD parts of CG3-09, CG4-02, CG5-05 and CGX-03; the probe folded in or frozen | WP-15, WP-28 | BD-174 opens the row | G-RUNG-05; 67 G-VV gates live |
+| M3 | `fchem-rung-md`, the G-RUNG-05 battery, the MD parts of CG3-09, CG4-02, CG5-05 and CGX-03; the probe folded in or frozen | WP-15, WP-28 | BD-120 (BET-09 passed) opens the row; BD-174 sets its scope | G-RUNG-05; 67 G-VV gates live |
```

§44.3 (cross-part, for the integrator):
```diff
-| **M3** (G-WEDGE-02 → G-WEDGE-03, month 18) | rung-md, if the month-12 K2 decision opens SR3 | **27** + xtask | 2 / 1 | yes |
+| **M3** (G-WEDGE-02 → G-WEDGE-03, month 18) | rung-md, if BET-09 passed (united-atom scope; all-atom only if G-RUNG-15 grants entry, §17.7) | **27** + xtask (26 if KILL-RUNG-04 fired) | 2 / 1 | yes |
```
§17.7 default row (cross-part): change "A distinct, explicitly scoped G-RUNG-15 all-atom timing case **may** run" to "**runs** (BD-174.1)".

### R1-cc_1-02 (high): SRM lanes can be "shelved" without ever running

**Analysis.**
- **The schedule (§54.9):**
  - SRM-QM: "Offline test from month 12; crate in M3 if it passes".
  - SRM-CG: "M3".
  - SRM-MLIP: "M4, after SRM-QM admission".
  - SRM-PF: "M4" (§18's table adds "after SRM-CG per B2 order").
- **The cap:** OPEN-RUNG-13's default is "≤ 2 active SRM lanes before month 24".
- **The deadline:** G-WEDGE-04 row 5 (§37.5) requires "Every [M] lane has graduated through its own gate or been shelved with its state recorded | none". §54.12 puts the "end of the ≤ 2-lane SRM default" at month 24.
- **The conflict:**
  - Once QM and CG are active, the cap is full. MLIP and PF can enter only by displacement (§18 "displacement at cap").
  - So at month 24, at least one lane is "shelved" without ever having entered.
- **"Shelved" is undefined.** It occurs only in the phrase "graduated or shelved" (§37.5, §50.2, §54.6, §54.9, §56.6; §6 command 7).
  - An agent can therefore satisfy a "none"-fallback exit row by writing "shelved" against lanes that never ran.
  - That is dropping in effect, which the task brief and ADR-015 forbid.
- **Lanes may never start.** G-RUNG-11 also requires "a named blocked decision" before a lane starts (§50.2). No record says which decision each lane serves, so a lane can also fail to start by omission.

**Changes.**

§54.9 (Part IX):
```diff
-| All lanes | M4 exit | Every lane graduated through its gate or shelved with its state recorded | G-WEDGE-04 row 5; BET-14 | Portfolio cap (OPEN-RUNG-13; OPEN-PORT-01) | BET-14 miss: OPEN-OWN-04 re-asked with measured results |
+| All lanes | M4 exit | Every lane graduated through its gate, or **shelved**: its design, entry-gate harness, planted defects and kill record kept in the tree, in exactly one recorded state (`MEASURED-MISS`; `UNMEASURED-KILLED`, meaning entered but never measured; or `CAP-QUEUED`, meaning never entered because the portfolio was full), with the blocked decision it serves and its re-open trigger. A shelved lane is never deleted or renamed (ADR-015) | G-WEDGE-04 row 5; BET-14 | Portfolio cap (OPEN-RUNG-13; OPEN-PORT-01). Entry order under the cap: SRM-QM, SRM-CG, then by displacement SRM-PF before SRM-MLIP (MLIP needs QM admission) | BET-14 miss: OPEN-OWN-04 re-asked with measured results. `CAP-QUEUED` lanes re-enter G-RUNG-11 at M5, when the ≤ 2 default lapses |
```
§56.5 (Part IX):
```diff
-| BD-175 | SRM portfolio record and lane entries | WP-16 | BD-143, BD-139 | §54.9 records written; no lane crate before G-RUNG-11 at ≥ month 12; ≤ 2 lanes (OPEN-RUNG-13 default) |
+| BD-175 | SRM portfolio record and lane entries | WP-16 | BD-143, BD-139 | §54.9 records written for all four lanes: owner, the named blocked decision each serves (G-RUNG-11), measured kill, envelope, entry order and displacement rule; no lane crate before G-RUNG-11 at ≥ month 12; ≤ 2 active lanes (OPEN-RUNG-13 default); every lane not yet entered recorded `CAP-QUEUED` with its re-open trigger, never closed as dropped (ADR-015) |
```
§37.5 G-WEDGE-04 row 5 (cross-part): append "(states as defined in §54.9)".

### R1-cc_1-03 (high): the D-003 freeze branch deadlocks the M2 exit

**Analysis.**
- **What §56.5 says:** "BD-144…BD-148 and every bead downstream of them stay open as gated … BD-143 then records the one sanctioned edge change: BD-180 exits G-WEDGE-02 rows 1–3 on tooling only".
- **What the graph says.** The downstream closure of BD-144…148, computed from the current §56 tables (§6 command 3), is: BD-155, 159, 163, 165, 167, 169, 170, 171, 172, 176, 177, 178 and **180 itself**.
- **Seven of BD-180's 14 direct dependencies are in it:** BD-155, 159, 163, 167, 176, 177, 178.
- **The blocked rows.** These four G-WEDGE-02 rows have fallback "none" (§37.5), and each depends on a slipped bead:

  | Row | Requirement | Slipped path |
  |---|---|---|
  | 4 | MR47 battery | BD-172 → BD-147 |
  | 5 | Anti-exploitation suite | BD-176 → BD-170 and BD-171 |
  | 6 | Three coating state variables | BD-146 |
  | 8 | Both flagships on one surface | BD-177 → BD-169…172 |

- **Row 7 also depends on a slipped bead.** KILL-RUNG-01 "recorded `UNMEASURED-KILLED` at month 6" is the freeze outcome (§54.10), yet BD-180 depends on BD-155, the month-9 measured test, which needs BD-145.
- **Result:** one edge change cannot release BD-180, and §54.0 rule 1 then blocks M2 indefinitely.
- **Two smaller problems:**
  - BD-165 ("Master curves, WLF/TTS") depends on BD-145 (`fchem-rung-meso`), so NS-03's M2 WLF/TTS slips under the freeze. Whether that edge is needed is **[U]**.
  - ADR-016.3 says "Kinetic MC and Tg(p) wait for D-003", but BD-153 is not in the slipped list.

**Changes.**

§56.5 (Part IX):
```diff
-Outline beads keep the same ids and edges when the M2 polishing round expands them. Under the D-003 freeze branch,
-BD-144…BD-148 and every bead downstream of them stay open as gated, re-dated by owner ruling, never closed as dropped
-(ADR-015). BD-143 then records the one sanctioned edge change: BD-180 exits G-WEDGE-02 rows 1–3 on tooling only
-(§37.5 freeze row), and the slipped beads move to the re-dated phase by the same ADR (ADR-016.12).
+Outline beads keep the same ids and edges when the M2 polishing round expands them. Under the D-003 freeze branch,
+BD-144…BD-148, BD-153 (ADR-016.3: kinetic MC waits for D-003) and their downstream closure (BD-155, BD-159, BD-163,
+BD-165, BD-167, BD-169…BD-172, BD-176…BD-178) stay open as gated, re-dated by owner ruling, never closed as dropped
+(ADR-015). BD-143 then records the sanctioned edge changes, one per slipped direct dependency of BD-180, each with
+the freeze form of its row (§37.5 freeze row): BD-155 (row 7 exits on the month-6 `UNMEASURED-KILLED` record,
+KILL-DATA-04); BD-159 and BD-163 (G-CLM-07 and G-GYM-05 move with `fchem-durability`); BD-167 (the Shadow Lab
+moves with BD-165); BD-176 (row 5 runs on the M1 hostile set and the M2 seal chain, BD-106 and BD-160); BD-177
+(row 8 runs the journeys that exist, `J0-touch`, `J0-network` and J-B-02, through CLI and MCP, BD-168); BD-178
+(activates only the M2 gates whose owner crates exist). Row 4 runs the MR47 battery on J-B-02's M0 refusal path
+(`fchem-claim`, `fchem-admit`; BD-066); row 6 is recorded "deferred with `fchem-durability`". The polishing round
+checks whether BD-165 needs BD-145 and, if not, drops that edge so WLF/TTS (NS-03) survives the freeze. The
+slipped beads move to the re-dated phase by the same ADR (ADR-016.12).
```
§37.5 freeze row (cross-part, for the integrator):
```diff
-| | — | If the D-003 freeze branch was taken at month 3 (no PU series, no lab), rows 1–3 exit on tooling only and no physics crate beyond the month-6 row is created | — | D-003 |
+| | — | If the D-003 freeze branch was taken at month 3 (no PU series, no lab): rows 1–3 exit on tooling only; row 4 runs on J-B-02's M0 refusal path; row 5 on the M1 hostile set and the M2 seal chain; row 6 is recorded "deferred with `fchem-durability`"; row 7 exits on the month-6 `UNMEASURED-KILLED` record; row 8 on the journeys that exist; no physics crate beyond the month-6 row is created | — | D-003 |
```
§54.4 "D-003 freeze branch" row: replace "G-WEDGE-02 rows 1–3 exit on tooling only" with "G-WEDGE-02 exits in its freeze form (§37.5 freeze row; §56.5)".

### R1-cc_1-04 (high): KILL-WK-03 leaves G-WEDGE-01 with no exit, and the worker is built after a failed probe

**Analysis.**
- **The exit row.** G-WEDGE-01 row 1 reads: "`fchem-fsim-worker` evaluates `PcmComposite` on fs-thermal's enthalpy timeline for J-A-01 after worker admission G-WK-01. Same-ISA replay is bit-identical. | none".
- **What §54.10 says happens when KILL-WK-03 fires:** "Continuum protocols refuse `FCHEM-WK-UNAVAILABLE`; `J0-touch` thermal half on synthetic oracles; `fchem-rung-meso` bounds give Rank-only answers from M2; no worker crate".
- **The contradiction.** That row describes life at M2, but by §54.0 rule 1 M1 cannot exit with row 1 red and fallback "none". BD-142 also requires "22 crates plus the worker".
- **The build-order problem.**
  - BD-008 closes on "probe receipt with cost; or the KILL-WK-03 record and its fallback".
  - BD-078 depends only on BD-077 and BD-008.
  - So the worker workspace is built even after G-WK-00 failed, against "no worker crate".
- **The claim problem.** If the M1 exit stands on synthetic oracles, the label "tooling and PCM thermal handoff proven" would certify a handoff that never happened.

**Changes.**

§56.4 (Part IX):
```diff
-| BD-078 | Worker workspace `workers/fsim-worker/` | WP-26 | BD-077, BD-008 | Own `Cargo.lock`, toolchain, salt and root patch; …
+| BD-078 | Worker workspace `workers/fsim-worker/` | WP-26 | BD-077, BD-008 | Opens only on BD-008's G-WK-00 PASS record; if BD-008 closed on the KILL-WK-03 record, this bead and BD-079…BD-082 stay open as gated (ADR-015). Own `Cargo.lock`, toolchain, salt and root patch; …
-| BD-142 | G-WEDGE-01 gate record (M1 exit) | … | Rows 1–9 of §37.5 PASS or exit on their named fallbacks with fresh receipts; 22 crates plus the worker; …
+| BD-142 | G-WEDGE-01 gate record (M1 exit) | … | Rows 1–9 of §37.5 PASS or exit on their named fallbacks with fresh receipts; 22 crates plus the worker, or the KILL-WK-03 record (row 1 on its fallback; the label "PCM thermal handoff proven" withheld); …
```
§54.10 (Part IX):
```diff
-| G-WK-00 or G-WK-01 fails (KILL-WK-03) | Week 1; M1 | Continuum protocols refuse `FCHEM-WK-UNAVAILABLE`; `J0-touch` thermal half on synthetic oracles; `fchem-rung-meso` bounds give Rank-only answers from M2; no worker crate |
+| G-WK-00 or G-WK-01 fails (KILL-WK-03) | Week 1; M1 | Continuum protocols refuse `FCHEM-WK-UNAVAILABLE`; `J0-touch` thermal half on synthetic oracles; `fchem-rung-meso` bounds give Rank-only answers from M2; no worker crate. G-WEDGE-01 exits row 1 on this fallback, with the gate label reduced to "tooling proven"; the M1 count is 22 with worker 0; M2's `fchem-laws` stays gated |
```
§37.5 G-WEDGE-01 row 1 (cross-part): change the fallback "none" to "KILL-WK-03 has fired: the gate record states that continuum protocols refuse `FCHEM-WK-UNAVAILABLE`, that the thermal half rests on synthetic oracles (BET-06), and that the label is 'tooling proven'".

### R1-cc_1-05 (high): BD-009 cannot run or close, and M0 waits on it

**Analysis.**
1. **No code.** The X-B2-1 kernel is "270 lines, scratchpad, not in any repo" (`B2_scale_ladder.md:9`), and "Source lives in cc_2's session scratchpad and ran on a remote rch worker" (`X3_cc3_on_B2.md:32`).
2. **No home in week 1.**
   - §54.0 gives week 1 "0; one off-graph probe", which is `probes/r002-tierb/` (it names G-WK-00).
   - `probes/w7-md-pilot/` is an M1 row that opens on OPEN-RUNG-17 (§54.11).
   - Yet OPEN-RUNG-17's default already says "only the timing half runs (the X-B2-1 kernel receipt)".
3. **No spec.** §21.2 row 3 gives "LJ + erfc, r_c = 5.88σ, ~886 list entries/atom". There is no atom count, density, skin, rebuild interval, α or timing window, so nobody can show that a re-implementation is "the X-B2-1 kernel".
4. **No sanctioned host.**
   - OPEN-RUNG-05 asks for "the owner's Apple-silicon machine".
   - The one attempt failed: "`rch` refused to return a foreign artifact (`RCH-E327: artifact release/mdbench is incompatible with aarch64-apple-darwin`), and a local fallback is refused by policy" (B2:9).
   - §56.0 rule 5 requires "Every test and benchmark runs through rch".
   - Which rch workers are aarch64 is **[U]** (§45.4 says so too).
5. **No failure arm, so M0 cannot start.**
   - BD-009's done-when has only "OPEN-RUNG-05 updated with the measured figure".
   - §54.1 row 8 does have a fallback ("MD planning uses no unmeasured throughput figure"), and OPEN-RUNG-05 has a default ("Plan on the reference figures, labelled projected").
   - BD-016 depends on BD-009, and "The week-1 gate record (BD-016) is the input to every M0 build bead" (§54.1).
   - With "No bead closes over an open blocker" (§56.0 rule 1), M0 cannot start if the timing cannot run.

**Changes.**

§56.2 (Part IX):
```diff
-| BD-009 | Apple-silicon timing receipt, ≤ 8 cores, ≤ 1 h | WP-15 | BD-003 | X-B2-1 kernel timed at 1 and 8 threads under `timeout 3600` with wall, peak RSS and host-topology hash in a receipt; OPEN-RUNG-05 updated with the measured figure |
+| BD-009 | Apple-silicon timing receipt, ≤ 8 cores, ≤ 1 h | WP-15 | BD-003 | The X-B2-1 kernel re-implemented, std only, from the §21.2 specification as the timing half of `probes/w7-md-pilot/` (OPEN-RUNG-17 default; the second live probe, §44.3 ADR-016.8); on x86-64 through rch it reproduces the §21.2 row-3 figure within C099's 10–20 % agreement band; then timed at 1 and 8 threads under `timeout 3600` on an aarch64 host reached through a sanctioned path, with wall, peak RSS and host-topology hash in a receipt, and OPEN-RUNG-05 updated with the measured figure. **Or**, if no sanctioned aarch64 path exists by the end of week 1 (refusal evidence such as RCH-E327 recorded), OPEN-RUNG-05's default recorded: MD planning uses the x86 reference figures labelled projected. Either outcome closes the bead |
```
§54.0 (Part IX), week-1 row: change "0; one off-graph probe" to "0; two off-graph probes (`r002-tierb`; the timing half of `w7-md-pilot`)". §54.11 `probes/w7-md-pilot/` row: change "Row: M1" to "Week 1 (timing half, BD-009); M1 (engine, BD-119)".

§21.2 (cross-part), after row 3:
```diff
+**X-B2-1 kernel specification** (for BD-009; copy the values from the X-B2-1 session record before week 1, **[U]**
+until then): atom count N, reduced density ρ*, LJ and erfc cutoffs, erfc splitting parameter α, neighbour-list skin
+and rebuild interval, half or full list, f64 throughout, std threads, warm-up steps excluded, and the metric (ns per
+atom-step = wall / (N × steps)). The source was never committed (B2 Executions; X3 row 19), so the figure is
+reproduced, not re-run.
```

### R1-cc_1-06 (high): CG5-02 needs two ISAs at M0, and no bead provides them

**Analysis.**
- **The gate.** CG5-02 (§48) is live at M0: "Golden digests reproduce on aarch64 and x86-64, debug and release". It is one of the 29 that BD-063 must record "with both arms at HEAD".
- **The hosts.** §45.4 says "through rch workers of both ISAs (which hosts provide which ISA is [U])", and the only recorded aarch64 attempt was refused (R1-cc_1-05).
- **The beads.** No bead records an ISA matrix: BD-027 covers CI wiring only.
- **The consequence.** BD-063 blocks BD-075 (the M0 exit). A fresh agent is either stuck, or quietly declares every crate `DeterministicPerIsa`. §45.4 lists that downgrade only as the response to "A golden differs across ISAs", not to a missing host.

**Changes.**

§56.3 (Part IX):
```diff
-| BD-062 | Determinism declarations, goldens, libm lints | WP-28 | BD-058 | CG5-01 class per crate; CG5-02 goldens registry; CG5-03 fails PD-41 |
+| BD-062 | Determinism declarations, goldens, libm lints | WP-28 | BD-058, BD-027 | CG5-01 class per crate; CG5-02 goldens registry with PD-40 failing, and golden digests reproducing on x86-64 and aarch64, debug and release, on the ISA matrix BD-027 records; until an aarch64 lane exists, every crate that would claim `cross-isa` is declared `DeterministicPerIsa`, and CG5-02's cross-ISA arm is `PENDING` with an owner and date (§50.0), which BD-063 records as live for the planted arm only; CG5-03 fails PD-41 |
-| BD-027 | CI wiring under RULE 1.1 | … | Every check runs on every PR through rch; …
+| BD-027 | CI wiring under RULE 1.1 | … | The rch worker ISA matrix recorded in `docs/delivery/CI.md` (which hosts provide x86-64 and aarch64; §45.4 [U]); every check runs on every PR through rch; …
```
BD-027 has the smaller id, so the new edge BD-062 → BD-027 respects §56.0's topological rule.

### R1-cc_1-07 (high): CI and version control are never defined

**Analysis.**
- **The plan assumes merge-gated CI throughout.** It uses "every merge" 16 times, "blocks the merge" or "blocks a merge" 5 times, and "every PR" once. Examples: §47.5 is headed "CI gates (xtask; every merge unless marked)", and BD-027 says "a deliberately failing check blocks a merge".
- **None of the infrastructure is named.** Searching the plan for `GitHub Actions`, `self-hosted`, `pre-push`, `git init`, `.gitignore`, `merge queue` and `CI runner` gives 0 hits each (§6 command 8).
- **The repository does not exist yet.** `ls -a ~/projects/franken_chemistry` shows no `.git` (§6 command 9).
- **The build host is not the CI host.** rch offloads builds from the agent's host. Nothing says what triggers CI, where its log lives, or what "merge" means.
- **The consequence.** A fresh agent must invent all of this, and BD-027's planted-failure test ("blocks a merge") has nothing to block.

**Changes.**

§56.2 (Part IX):
```diff
-| BD-003 | Workspace skeleton and lock file | WP-23 | BD-002 | Root `Cargo.toml` with one `[patch.crates-io] asupersync`; `rust-toolchain.toml` = `nightly-2026-08-31`; `.cargo/config.toml` with `jobs = 8`; `registries/` skeleton; `cargo check --locked` through rch green on the empty workspace; `Cargo.lock` committed |
+| BD-003 | Repository, workspace skeleton and lock file | WP-23 | BD-002 | `git init` in `~/projects/franken_chemistry` with default branch `main`; `.gitignore` covering `target/` and `.deps/` (pinned by `franken-stack.lock`, never committed); `docs/delivery/CI.md` defining CI as one command run through rch (the week-1 scripts until BD-017, then `cargo xtask ci`) and a merge as a fast-forward of `main` only after that command is green, enforced by a checked-in pre-push hook, with each run's log hash in the merge log (CI host and remote: owner's host by default, **[U]** pending a new OPEN-SUB item); root `Cargo.toml` with one `[patch.crates-io] asupersync`; `rust-toolchain.toml` = `nightly-2026-08-31`; `.cargo/config.toml` with `jobs = 8`; `registries/` skeleton; `cargo check --locked` through rch green on the empty workspace; `Cargo.lock` committed |
```
§56.3 (Part IX), BD-027: change "a deliberately failing check blocks a merge" to "a deliberately failing check makes the pre-push hook refuse the fast-forward of `main` (BD-003)".

### R1-cc_1-08 (high): pack-family asks never filed, so KILL-SUB-05 fires by omission

**Analysis.**
- **What is filed.** BD-012 files "UA-01, -02, -03, -12, -22, -26, -27, -28" and claims "the KILL-SUB-05 two-quarter clock started for the pack-family asks".
- **What KILL-SUB-05 measures.** Its set is "UA-01, -05, -06, -09, -10, -11" (§51.1), and BD-140 checks exactly those six at month 6.
- **The gap.** Five of the six are never filed, so KILL-SUB-05 fires because the asks were never made, not because FrankenSim declined them.
- **Other unfiled asks.** Appendix F also lists, as needed by M1 or M2, the following asks, none of them filed by any bead (§6 command 10):
  - needed by M1: UA-04, UA-11, UA-15, UA-24;
  - needed by M2: UA-05, UA-06, UA-09, UA-10, UA-14, UA-17, UA-19, UA-23;
  - UA-13 (needed at RECONV);
  - UA-16 (P1, needed at M4).
- **The M2 table depends on them.** §54.4 lists "Asks whose fallbacks bind at M2: UA-05, -06, -07, -08, -09, -10, -14, -17, -19, -23".

**Changes.**

§56.2 (Part IX):
```diff
-| BD-012 | File the M0–M1 asks: UA-01, -02, -03, -12, -22, -26, -27, -28 | WP-38 | BD-001 | UA ledger rows with priority, needed-by and fallback per Appendix F; the KILL-SUB-05 two-quarter clock started for the pack-family asks |
+| BD-012 | File every ask Appendix F needs by M2 or at RECONV, plus UA-16: UA-01…06, -09…17, -19, -22…24, -26…28 (UA-07 and UA-08 in BD-011) | WP-38 | BD-001 | UA ledger rows with priority, needed-by and fallback per Appendix F; the KILL-SUB-05 two-quarter clock started on the filing date of each of UA-01, -05, -06, -09, -10 and -11 |
```
§54.1 row 9 (Part IX):
```diff
-| 9 | File UA-07 and UA-08, and the asks the local fallbacks lean on at M0–M1 (UA-01, UA-02, UA-03, UA-12, UA-22) plus UA-26, UA-27 and UA-28, through the owner | …
+| 9 | File UA-07 and UA-08, and every other ask Appendix F needs by M2 or at RECONV, plus UA-16 (BD-012), through the owner | …
```

### R1-cc_1-09 (high): month-6 kills with no bead that measures them

**Analysis.**

*How the kills are recorded:*
- §54.3 and §54.12 list KILL-WEDGE-02, KILL-GYM-04 and KILL-DATA-04 at month 6.
- No §56 bead names KILL-WEDGE-02, KILL-GYM-04, BET-20 or KILL-DATA-04 (§6 command 6).
- BD-142 only says "the §54.3 kill checks recorded".

*KILL-WEDGE-02:*
- **Test:** "a property family fails to beat NULL-0 by ≥ 20% MAE, or Spearman ρ < 0.70, after one repair pass" on the sealed MVC-0 holdout.
- **What BD-133 measures instead:** "Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K … (TARGETs), recorded as correctness gates". There is no NULL-0 arm, no per-family split and no repair pass.
- **Result:** by §54.0 rule 3 the kill fires `UNMEASURED-KILLED` and "Kill[s] the bottom-up prediction claim for that family", for every family, even when BD-133 passes.

*KILL-GYM-04 / BET-20:*
- **Test:** "realistic instrument cards improve agreement with *independent raw traces*".
- **What exists:** no bead builds a `Realistic` card. BD-088's G-GYM-02 uses "synthetic raw traces (PO-GYM-05)", which the bet excludes.
- **Result:** the kill fires by omission. Its fallback ("Ideal instrument only") is already the default, so the harm is a false `UNMEASURED-KILLED` record rather than a change in behaviour.
- **Open question:** whether MVC-0 holds PCM DSC traces at two or more scan rates is **[U]**.

*KILL-DATA-04:* covered in substance by BD-123 and by BD-142's "KILL-RUNG-01's no-data arm", but never named.

**Changes.**

§56.4 (Part IX):
```diff
-| BD-133 | Wedge-1A Tg coupon | WP-31 | BD-114, BD-125, BD-096 | On the sealed MVC-0 scaffold holdout: Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global and ≤ 25 K in-family; PCM T_m/ΔH_f ranking ρ ≥ 0.85 (TARGETs), recorded as correctness gates, never value evidence |
+| BD-133 | Wedge-1A Tg coupon | WP-31 | BD-114, BD-125, BD-096 | On the sealed MVC-0 scaffold holdout: Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global and ≤ 25 K in-family; PCM T_m/ΔH_f ranking ρ ≥ 0.85 (TARGETs), recorded as correctness gates, never value evidence; and, per property family, MAE against NULL-0 and Spearman ρ after at most one recorded repair pass, giving KILL-WEDGE-02 PASS or `MEASURED-MISS` for that family |
+| BD-142.1 | BET-20 realistic-instrument test (child of BD-142) | WP-18 | BD-088, BD-125 | One `Realistic` DSC card (scan-rate lag and thermal-mass broadening as a data card with its own uncertainty, §23) against the `Ideal` card on independent MVC-0 PCM raw traces at ≥ 2 scan rates: agreement gain at the tolerance and cost stated before the run, and the rate-refusal count on real traffic; KILL-GYM-04 PASS or `MEASURED-MISS`, or `UNMEASURED-KILLED` with the data shortfall named |
-| BD-142 | G-WEDGE-01 gate record (M1 exit) | … | … the §54.3 kill checks recorded, including KILL-RUNG-01's no-data arm; …
+| BD-142 | G-WEDGE-01 gate record (M1 exit) | … (add BD-142.1 to Depends on) | … the §54.3 kill checks recorded by name, among them KILL-WEDGE-02 (BD-133), KILL-GYM-04 (BD-142.1), KILL-DATA-04 and KILL-RUNG-01's no-data arm (BD-123); …
```

### R1-cc_1-10 (medium): KILL-RUNG-01's SR3 clause is circular

**Analysis.**
- **The clause.** §54.10 reads: "SR3 gets no new budget until its own G-RUNG-06 passes". §51.1 KILL-RUNG-01 says the same.
- **Why it is circular.** G-RUNG-06 is per-slot admission, and it needs SR3 runs (W3, W1) that cost budget.
- **Why it matters.** KILL-RUNG-01 is likely to fire at month 6 (its no-data arm). Read literally, the clause then also stops BD-174.1 and the M3 battery, which is another quiet drop of SR3.

**Change.** §54.10 (Part IX), with the same wording proposed for §51.1 (cross-part):
```diff
-| KILL-RUNG-01 fires (month 9 miss, or month 6 unmeasured) | Months 6–9 | Rungs stay Prior/Rank tooling; no further rung investment; data-led design with physics-guided interpolation; SR3 gets no new budget until its own G-RUNG-06 passes |
+| KILL-RUNG-01 fires (month 9 miss, or month 6 unmeasured) | Months 6–9 | Rungs stay Prior/Rank tooling; no further rung investment; data-led design with physics-guided interpolation; SR3 keeps the envelope already scheduled for it in §54.9 (W7, the G-RUNG-15 timing case, the G-RUNG-05 battery and its G-RUNG-06 tests) and gets no budget beyond that until its own G-RUNG-06 passes |
```

### R1-cc_1-11 (medium): BD-006's honest arm fails in week 1

**Analysis.**
- **Which crates bring in asupersync.** On FrankenSim `93cb0d8678d2dcfe5db39238bd9127cdaa588a76`, the normal-dependency closures were computed from each crate's `Cargo.toml` (§6 command 5):
  - **No asupersync:** fs-qty, fs-evidence, fs-matdb, fs-thermochem, fs-ivl and fs-obs (V0/V1). This matches §0.4's "asupersync-free leaf" and G-SUB-03's "0 asupersync".
  - **Asupersync through fs-exec:** fs-material, fs-bo and fs-thermal (`crates/fs-exec/Cargo.toml:26`, `asupersync = { path = "../../../asupersync" }`).
- **The week-1 main workspace has none.** It holds only the empty skeleton (BD-003) and the V0+V1 consumer (BD-005). The first fchem crate that needs asupersync is `fchem-runtime`, the sole `Cx` constructor (BD-028/BD-029).
- **Consequence.** An unused `[patch]` entry does not add a package. So `cargo metadata` on the honest workspace shows zero asupersync packages, and "exactly one" fails. That inference about Cargo is **[U]** here: I did not run it, because builds go through rch and the repository is read-only.
- **The same problem on the exit row.** G-WEDGE-00 row 1 ("One asupersync package id in the main lock on every CI run") has the same problem before BD-029.

**Changes.**

§56.2 (Part IX):
```diff
-| BD-006 | G-SUB-02 singleton check (A-10), week-1 script | WP-23 | BD-004 | `cargo metadata --format-version 1 --locked` shows exactly one `asupersync` (0.7.0); a planted `^0.6` requirement fails the script; both arms logged |
+| BD-006 | G-SUB-02 singleton check (A-10), week-1 script | WP-23 | BD-004 | `cargo metadata --format-version 1 --locked` shows at most one `asupersync` package in the main workspace (zero is honest until BD-029 adds `fchem-runtime`'s dependency; exactly one, 0.7.0, from then on) and exactly one in `probes/r002-tierb/`; a planted `^0.6` requirement fails the script in both; both arms logged |
```
§54.1 row 6 (Part IX): change "per workspace shows exactly one `asupersync` package (0.7.0)" to "per workspace shows at most one `asupersync` package (0.7.0), and exactly one wherever a crate depends on it".
§37.5 G-WEDGE-00 row 1 (cross-part): change "One asupersync package id" to "At most one asupersync package id (exactly one from `fchem-runtime` on)".

### R1-cc_1-12 (medium): ratchet semantics and the missing opcode count

**Analysis.**
- **Ceiling or equality?** "fixes kernels = 7" fits BD-087's planted "eighth kernel" if 7 is a ceiling. It contradicts BD-087 (4 kernels at M1) and BD-152 ("Six of seven kernels") if 7 is an equality.
- **The opcode count.** "IR opcodes" has no number, although §26.2 says "TARGET count 8".
- **Why it matters.** A ratchet usually freezes the current count, so a fresh agent will pick one reading or the other.

**Change.** §56.2 (Part IX):
```diff
-| BD-025 | Enumeration ratchet | WP-27 | BD-017 | `fchem-enumeration-ratchet.json` fixes kernels = 7, IR opcodes, worker request kinds ≤ 12; a planted enum growth without a ratchet edit fails (INV-SUB-06) |
+| BD-025 | Enumeration ratchet | WP-27 | BD-017 | `fchem-enumeration-ratchet.json` holds a `ceiling` and a `current` count per closed enum: protocol kernels ceiling 7 (current 0 at M0, 4 after BD-087, 6 after BD-152, 7 at M3), `fchem-ir` opcodes ceiling 8 (§26.2; current set by BD-092), worker request kinds ceiling 12 (current 7 after BD-077). The check fails when an enum's variant count differs from `current` or `current` exceeds `ceiling`; `current` changes only in the bead that adds the variant, `ceiling` only by ADR. Planted: an enum growth without a ratchet edit fails; a `current` raised past `ceiling` fails (INV-SUB-06) |
```

### R1-cc_1-13 (medium): CGX-05 at M1 with no BO and no surrogate

**Analysis.**
- **The gate is live at M1.** CGX-05 (§48): "A BO optimum in a surrogate hole is flagged `surrogate-exploited`; out-of-domain refusal via fs-evidence `DiscrepancyModel` | PD-48 an optimum planted in a hole | M1"; owner `fchem-gym`.
- **There is nothing at M1 to test.**
  - §26.4: "M1 (no fs-bo; meta §4)", and fs-bo arrives through the worker "M2 onward".
  - FD-07 fs-surrogate has consumer "none named" (§41.4).
  - BD-099 asserts "no fs-bo edge in the M1 graph".
- **The terms are undefined in Part IX.** "Hole" and "band" appear only in §26.4 ("a gap above the surrogate's band").

**Change.** §56.4 (Part IX):
```diff
-| BD-105 | Surrogate-hole and artefact exploits | WP-22 | BD-099, BD-101 | CGX-05 fails PD-48 (an optimum planted in a hole); non-MD CGX-03 exploits flagged |
+| BD-105 | Surrogate-hole and artefact exploits | WP-22 | BD-099, BD-101 | `fchem-gym::SurrogateView` (prediction, band, training-support set) defined at M1 with a fixture surrogate, since no fs-bo or fs-surrogate edge exists before M2 (§26.4; FD-07); a hole is a point outside the `DiscrepancyModel` validity box or farther than the declared distance from every training point; an optimum is flagged `surrogate-exploited` when its physics-rung re-evaluation differs from the surrogate by more than the band (§26.4). CGX-05 fails PD-48 (an optimum planted in a hole) and passes an in-support optimum; BD-161 maps the fs-bo reply into `SurrogateView` at M2; non-MD CGX-03 exploits flagged |
```

### R1-cc_1-14 (medium): gates with no implementing bead

**Analysis.** `gatecover.py` (§6 command 4) found these gaps:

- **No bead implements:**
  - at M0: CG1-02;
  - at M1: CG0-02, CG1-01, CG1-03, CGX-07 and CGX-08.
- **Implemented only after its phase exit:** CG3-07 (live at M0, owner "`fchem-formulation`, `fchem-rung-gc`, `fchem-rung-meso`") appears first in BD-114 (M1).
- **Implicit only:** CGX-07 is covered in substance by BD-077 (PD-50) but never named.
- **Bundle gates never recorded by name:** the acceptance rows cite G-RUNG-01 (M0) and G-RUNG-02 (M1). Their component gates are implemented, but no bead names the bundle id, so no `gate_evidence` row with that id is ever produced.

**Changes** (Part IX, additions to the done-when):

| Bead | Add |
|---|---|
| BD-058 | "G-VV-CG1-02: the asymptotic-range rule rejects the PD-04 T-ladder global fit (1.81) and qualifies local orders 2.00, 2.00" |
| BD-041 | "G-VV-CG3-07 (formulation part): pure endpoint bitwise, zero-fraction component inert, same-identity split equals merged; PD-31 fails" |
| BD-079 | "G-VV-CG1-03: enthalpy-method front position at p = 1 and T away from the front at p = 2 against the Neumann similarity solution; PD-04 (1.008) reported as a mis-declared gate. G-VV-CG1-01: the worker composition MMS rows declared as data with gaps explicit" |
| BD-079 or BD-153 | G-VV-CG0-02 (mass audit ≤ 1e-11·‖A·c(0)‖∞; PD-15 fails) on whichever owner exists at M1; if none does, move CG0-02's live date to M2 in §48 (cross-part) |
| BD-077 | Name "G-VV-CGX-07" beside PD-50 |
| BD-089 | "G-VV-CGX-08: a cross-rate comparison without a rate card refuses `FCHEM-PROT-RATE-EXTRAPOLATION` [303]; PD-51 fails" (this also gives NS-04's refusal a bead) |
| BD-063 / BD-136 | "G-RUNG-01 bundle record (M0)" / "G-RUNG-02 bundle record (M1)" |

### R1-cc_1-15 (medium): bets that no milestone decides

**Analysis.**
- **BET-18** ("Tested at: Month 12"): no bead measures it, and no 30k-atom engine exists before M3.
- **BET-10** ("When the data exist"), with KILL-WEDGE-13 and KILL-RUNG-08 ("When data exist"): there is no date, so E036 can never apply. Meanwhile M2 claims "G′ as a 'Rank screen, unvalidated' view".
- **BET-13** ("After M1"): its test, G-GYM-08, runs in months 9–12 (BD-162).

**Change.** §2 BET table (Part I):
```diff
-| BET-10 | … | When the data exist | G′ stays a covariate; the screen never accepts or discards (D-006). |
+| BET-10 | … | When the data exist; decided at the M4 exit (month 24) at the latest, `UNMEASURED-KILLED` if no powered paired set exists (E036) | G′ stays a covariate; the screen never accepts or discards (D-006); KILL-WEDGE-13 withdraws the Rank screen view. |
-| BET-13 | … | After M1 | The deterministic gap ladder stays the scheduler. |
+| BET-13 | … | Months 9–12 (M2; G-GYM-08, BD-162) | The deterministic gap ladder stays the scheduler. |
-| BET-18 | … | Month 12 | MD replay stays `one-host` … |
+| BET-18 | … | Month 12, on the G-RUNG-15 timing case (BD-174.1) | MD replay stays `one-host` … |
```
§54.6 (Part IX), Kill/freeze at exit: add "KILL-WEDGE-13 and KILL-RUNG-08 decided (measured, or `UNMEASURED-KILLED`)".

### R1-cc_1-16 (medium): North-Star "first demonstrable" phases that Part IX does not deliver

**Analysis.** Each NS scenario's "first demonstrable" phase was checked against the beads in Part IX.

- **NS-09 [M2]** ("A third flagship added as data"):
  - No bead builds it.
  - NS-09 needs "`fchem journey lint` and `task.audit` run on it". `journey lint` is defined nowhere (BD-108 lists only "`journey run`").
  - OPEN-WEDGE-06's default is "None adopted. §37.6 stays illustrative". So the M2 demonstration can only run on §37.6's unregistered sketch.
- **NS-08 [M2 shell]:**
  - §54.4 lists "J-A-04 (physical part)" as an M2 artifact.
  - §37.4 schedules "scored physical values on MVC-1 data and PROT-CS-03 at M2".
  - §56.5 has no J-A-04 bead, and §56.6 has it only at M3.
- **NS-01 [M2 foam] and NS-02 [M2 screen]** depend on the D-003 data branch (BD-170 and BD-171 slip under the freeze). The NS table does not say so.
- **The rest are achievable as stated.** NS-03 (subject to BD-165's edge, R1-cc_1-03), NS-04 (with R1-cc_1-14), NS-05, NS-06 and NS-07 can be delivered in their stated phases.

**Changes.**
- **§5 NS table (Part I):** change "M2 foam" to "M2 foam (D-003 data branch; otherwise the month-3 record refuses it)", and change "M2 screen" in the same way.
- **§56.4 BD-112 (Part IX):** add "`fchem journey lint <dir> --json`: schema, observables resolve to admitted kernels, foils and nulls present, thresholds or the bounds-only default; planted: a requirement on a non-existent observable fails".
- **§56.5 (Part IX), new child bead listed directly above BD-177** (R1-cc_1-19), with BD-177.1 added to BD-177's Depends on:
  ```diff
  +| BD-177.1 | NS-09 and J-A-04 M2 stages (child of BD-177) | WP-31 | BD-112, BD-152, BD-166 | §37.6's unregistered J-C sketch linted, audited and run with zero new crates and zero Rust outside `data/`, a missing observable returning `FCHEM-PROT-NO-ADMITTED-RUNG`; J-A-04 physical part scored on MVC-1 data with PROT-CS-03, chemical part `Refused(FCHEM-DUR-CHEMICAL-SET)`; fresh receipts |
  ```

### R1-cc_1-17 (medium): NS refusal codes missing from the canonical catalogue

**Analysis.**
- **The rule.** §5 says "§29 holds the canonical catalogue".
- **The gap.** A search of §29.6 (§6 command 11) finds 0 hits for the following codes, which the NS table and narratives use:

  | Code | Used by | In Appendix K's FCHEM index? |
  |---|---|---|
  | FCHEM-PROT-NO-ADMITTED-RUNG | NS-01, NS-08, NS-09 | no |
  | FCHEM-CLM-NO-TIME-WITNESS | NS-06 | no |
  | FCHEM-GYM-SPEC-LOOPHOLE | NS-07 | no |
  | FCHEM-WK-UNAVAILABLE | §43.4, §51 | no |
  | FCHEM-WK-NOT-ADMITTED | §37.4, BD-130 | yes |

- **Why it matters.** §29.6's "Codes owned by other areas surface unchanged" names only FCHEM-ID-* and FCHEM-RUNG-*. An agent building the refusal enum from §29.6 omits the headline refusal of three NS scenarios.

**Change.**
- **§29.6 (cross-part):** add a row "FCHEM-PROT-NO-ADMITTED-RUNG · FCHEM-GYM-SPEC-LOOPHOLE · FCHEM-CLM-NO-TIME-WITNESS | No admitted rung serves the observable (names the rung gap); a foil satisfies the requirement (task amended under a new `TaskId`); ER-V without an independent time witness (C145) | Lower rung or `lab.sheet`; amend task; ER-E1 with blocker". Also extend the "surface unchanged" list with FCHEM-WK-* and FCHEM-IO-*.
- **Alternatively, §5 (Part I):** rename FCHEM-PROT-NO-ADMITTED-RUNG to the existing FCHEM-PROT-NO-PHYSICS [101].

### R1-cc_1-18 (medium): bootstrap gaps

**Analysis.**
- **No `AGENTS.md`.**
  - The project root has none (§6 command 9).
  - BD-070 writes RULE 1.1 into it only "once ruled". If OPEN-OWN-02 is never ruled and the default governs, the file is never created.
  - The rules every agent needs from commit 1 (rch for all cargo, RULE 1.1, never delete, the toolchain) have no home.
- **No README.** No bead creates one.
- **A circular import.** §56.7 item 1 has the `br` import script "checked in under `docs/delivery/`", but `docs/` and the repository come from BD-003, which is itself one of the beads to be imported.
- **A misplaced sentence.** §54.1 says "`registries/schedule.toml` records the §44.3 rows in the first commit". In the beads, BD-003 creates only a "`registries/` skeleton" and BD-017 writes the rows.
  - Every one of the 25 row beads has BD-017 as an ancestor (§6 command 12), so the intent ("live before any crate exists") holds. Only the sentence is wrong.

**Changes.**
- **BD-003 (Part IX):** add "`AGENTS.md` with RULE 1.1 (default binding), rch for every cargo command, the no-deletion rule, the toolchain pin and a pointer to this plan; `README.md` skeleton naming the two flagships and `fchem` as not yet built".
- **BD-070 (Part IX):** change "once ruled, RULE 1.1 copied into `franken_chemistry/AGENTS.md`" to "`AGENTS.md`'s RULE 1.1 section updated to the ruling, or marked 'default governs'".
- **§56.7 item 1 (Part IX):** add "The import runs once, before BD-001 is worked; its script and the exported graph are committed in BD-003's first commit."
- **§54.1 (Part IX):** change "records the §44.3 rows in the first commit" to "records the §44.3 rows in BD-017, before any crate exists (every row bead descends from BD-017)".

### R1-cc_1-19 (low): §56.0's id rule versus children and later beads

**Analysis.**
- **The conflict.** "the table is in topological order (every dependency has a smaller id)", together with §56.6's "ids continue after BD-180", forbids adding a bead that an existing bead must depend on.
- **What it blocks.** R1-cc_1-01, -09 and -16 each need such a bead.
- **What already allows it.** §56.7 item 2 allows children, but §56.0 never mentions them.

**Change.** §56.0 (Part IX):
```diff
-stable and never reused; the table is in topological order (every dependency has a smaller id).
+stable and never reused; the table is in topological order (every dependency has a smaller id). A bead found
+missing later is minted as a child of the bead that depends on it (`BD-174.1`), listed directly above its parent;
+the graph check (§56.1) verifies topological order over parents and children.
```

### R1-cc_1-20 … R1-cc_1-28 (low)

| ID | Current text (quoted) | Change |
|---|---|---|
| 20 | BD-140: "local `FCH*` codecs (manifest-compatible, never presented as FrankenSim formats)" | "the §32.6 local fallbacks (`material-tsv-v1` and `constitutive-v1` cards plus the `fchem.sidecar.v1` block, emitted under `fchem-*` pack ids)". Reconcile with KILL-SUB-05's fallback wording in §51 (cross-part), which says the same thing differently |
| 21 | BD-010: "a simulated V0 public-item change opens a bead" | "the tripwire diffs a rustdoc-JSON public-item digest per V0 crate (nightly `--output-format json`) against the stored baseline; a planted public-item change makes it run `br create` with the crate, the item and both revisions" |
| 22 | §54.13 OPEN-OWN-13: "(c), (e) month 1; (b) month 6; (a) before W7 parameters leave dev-only"; Recorded by: "BD-071, BD-139" | Add "(d) month 2 (MVC-0 inputs; default: PI1070 for ρ, c_p and k only), recorded by BD-071; (a) recorded by BD-174". Mirror the change in §53.2 (cross-part) |
| 23 | §0.3 prefix table (no WP row); Appendix K "### G — Gates (164)" against §50.0 "**Total** \| \| **162**" | Add a "WP \| Work package \| `WP-01` \| §55" row to §0.3. Add WP and BD sections to Appendix K. Mark G-FC-0 and G-FC-1 as aliases of G-WEDGE-00 and -01, making the count "162 (+2 aliases)" |
| 24 | §53.2 OPEN-OWN-09: "…the cli hosted in gym), reaching 15 by month 6?" | "reaching 18 by month 6?" (to match "11 / 18 / 22 / 23" in §44.3, §54.10 and §54.11; cross-part) |
| 25 | §54.4 Acceptance: "Data: G-DATA-04, -05, -07, -10, -11, -12, -13, -16" | Move G-DATA-05, -07, -12, -13 and -16 to §54.3 Acceptance, since BD-079, BD-126, BD-127 and BD-128 exercise them at M1 and §54.0 rule 2 makes a gate live with its first owner crate |
| 26 | §54.0 M2 kill column "…KILL-WEDGE-06 (month-12 arm), -07, -08, -12…" and §54.4 "Months 12–14: KILL-WEDGE-07"; §54.12 assigns it to the "M3 epic" | Move KILL-WEDGE-07 to the M3 column and to §54.5 |
| 27 | BD-066: "returns `FCHEM-DUR-SERVICE-LIFE` [402] and a measurement plan citing PROT-TACK-01, PROT-AGE-01 and -03 by id" | Add: "the §39.11 planted variant ('estimate time to tack onset at 25 °C from 85 °C/85% RH data') is also refused" |
| 28 | §0.2 item 7: "**Docs:** a documented `fchem --json` schema, … a `robot-docs` example executed in CI (§29)" | Add: "At M0, before `fchem-cli` exists (M1), item 7 is met by the `xtask journey` receipt schema and its executed example; status documents say so." |

---

## 5. Checked and sound

**Bead graph (§56.1).** Re-run with my own script (§6 command 1):
- 180 beads and 401 edges, with no duplicate edges, no undefined dependency, and no forward or self edge.
- The table order is sorted and contiguous, and Kahn's algorithm visits all 180 beads, so the graph is acyclic.
- Sources are BD-001 and BD-013; the one sink is BD-180, and every bead reaches it, so there are no orphans.
- Section counts are 16 / 59 / 67 / 38.
- The longest chains are 7 / 26 / 38 / 45 nodes, ending at BD-016 / BD-075 / BD-142 / BD-180, and they are the same chains §56.1 prints.
- All 39 WPs own at least one bead, and no BD id cited in Part IX is undefined.

**WP graph (§55.1).**
- "Draws on" is re-derived from bead edges, ignoring the exit-record beads BD-016, 075, 142, 143 and 180: 0 of 39 rows differ.
- The largest strongly connected component holds 33 WPs. Outside it are WP-04, -07, -15, -16, -21 and -39, exactly as §56.1 says.

**Milestone acceptance (§54).**
- **Gate ids:** every gate named in §54, §55, §56 and Part I exists in §50 (95 gates) or §48 (67 G-VV gates).
- **G-VV staging (§48.14):** 29 + 18 = 47, 47 + 14 = 61, 61 + 6 = 67, matching the §54.2–§54.5 acceptance lists.
- **Kill ids:** every kill in the §54.0 kill column exists in §51. The four §51 kills §54 never names are expected:
  - KILL-DATA-02, KILL-GYM-05 and KILL-SUB-04 are continuous or annex kills;
  - KILL-WEDGE-03 is retired.
- **Coverage of §50/§48:** every gate is named somewhere in Part IX.
- **Crate counts:** §54.2, §54.3, §54.4, §54.5 and §54.11 match §44.3: 12 / 22 / 26 (25 without io) / 27, worker 0 / 1 / 2 / 2, MCP 0 / 0 / 1 / 1.
- **Row-bead closure:** each row bead's `fchem-*` dependencies match §44.2's dependency column.

**OPEN-OWN deadlines.** §54.13 matches §53.2 for OPEN-OWN-01…14 in deadline and default. The only gap is OPEN-OWN-13 (d) (R1-cc_1-22).

**Part I against delivery.**
- Every BET-01…23 has a falsifier.
- These bets have a deciding milestone consistent with Part IX: BET-01, -02, -03, -04, -05, -06, -07, -08, -09, -11, -12, -14, -15, -16, -17, -19, -21, -22 and -23.
- BET-20 has a date but no bead (R1-cc_1-09). BET-10, -13 and -18 are covered by R1-cc_1-15.
- §1.6's claim ceilings match §54's "May claim at exit" rows.
- §4.4's defaults match §53.2.
- §0.4 sentence 7 matches the journey staging in §37.4 and §54.

**NS scenarios.** NS-02 (refusal journey at M1), NS-03, NS-04, NS-05, NS-06 and NS-07 are achievable in their stated phases, given the fixes noted above.

**Executable beads.** BD-048 and BD-064 can be implemented from their cited structs. `crates_exercised` is now "from trace spans" in §37.3, §44.4, G-SUB-06 and BD-064 alike, so the integrators have resolved the contradiction I saw on first reading.

**Delivery basics present.**
- **Toolchain:** `nightly-2026-08-31` (BD-003, BD-005).
- **Lock files:** `Cargo.lock` (BD-003); `franken-stack.lock` with `.deps/` (BD-004).
- **xtask gates:** BD-017–BD-027, matching §47.5's list.
- **Docs:** BD-074, BD-141, BD-179.
- **First journey receipts:** BD-065–BD-068, under the M0 runner design of §37.3.

**SR3/SRM wording.**
- These statements say "gated, not dropped" or "None is dropped", in line with ADR-015: §54.4 (D-003 freeze branch), the §54.9 DESIGN paragraph, the §54.9 SRM-QM row ("lane stays designed with only its test harness"), §54.14 ("Molecular lanes quietly dropped") and §56.5.
- **No sentence drops a lane on paper.** The drops are mechanical (R1-cc_1-01, -02 and -10).

---

## 6. Commands run

`$S = /var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/r1_cc_1` and `$P = /Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`.

1. **Bead DAG.** `python3 -I $S/dag.py $P $S/beads.json`
   - Parses every `| BD-nnn |` row in §56.
   - Checks for duplicates, undefined and forward edges, runs Kahn's algorithm, and lists sources, sinks, reachability to BD-180, longest chains, section counts, WPs used, and BD ids cited but undefined.
   - Writes `beads.json`.
2. **WP graph.** `python3 -I $S/wpcheck.py $S/beads.json $P`
   - Re-derives §55.1's "Draws on" column from the bead edges.
   - Computes strongly connected components with Tarjan's algorithm.
3. **Freeze closure.** An inline Python snippet over `beads.json` that computes the downstream closure of BD-144…148 (with and without BD-153) and BD-180's slipped dependencies.
4. **Gate coverage.**
   - `python3 -I $S/ids.py $P` expands abbreviated id lists ("G-SUB-01, -02", "CG2-03…05") and checks them against §50, §48, §51, the PD table and the OPEN table.
   - `python3 -I $S/gatecover.py $S $P` finds, for each staged G-VV gate and each acceptance gate, the beads that implement it (excluding the activation beads 063, 136 and 178), and flags gates implemented only after their phase exit.
5. **FrankenSim asupersync closure.**
   - `grep -l asupersync /Users/jemanuel/projects/frankensim/crates/*/Cargo.toml`.
   - A Python closure over the `[dependencies]` tables (including `name.workspace = true`) for fs-qty, fs-evidence, fs-matdb, fs-thermochem, fs-ivl, fs-obs, fs-material, fs-bo and fs-thermal.
   - FrankenSim HEAD `93cb0d8678d2dcfe5db39238bd9127cdaa588a76`. Read only.
6. **Beads naming things.** `awk '/^## 56\./,/^# APPENDICES/' $P | grep -n -i '<term>'` for:
   - `all-atom|bonded|erfc|PME|Coulomb|30k|30,000`;
   - `KILL-WEDGE-02|KILL-GYM-04|BET-20|KILL-DATA-04|BET-18|BET-10|KILL-RUNG-08|KILL-WEDGE-13`;
   - `realistic|raw trace`.
7. **"Shelved".** `grep -n -i 'shelved\|shelve' $P`: every hit is the phrase "graduated or shelved" and none defines it.
8. **CI terms.** For each of `GitHub Actions`, `self-hosted`, `pre-push`, `git init`, `.gitignore`, `merge queue`, `CI runner`, `every merge`, `blocks the merge` and `every PR`, `grep -c -F '<term>' $P`.
9. **Project root.** `ls -a /Users/jemanuel/projects/franken_chemistry`: no `.git`, no `AGENTS.md`, no `README.md`.
10. **UA ids used by beads.**
    - `awk '/^## 56\./,/^# APPENDICES/' $P | grep -o 'UA-[0-9][0-9]…' | sort | uniq -c`.
    - Appendix F's "Needed" column read with `awk -F'|'`.
11. **Refusal codes.** `awk '/^### 29.6 /,/^# PART V/' $P | grep -c '<code>'` for each NS refusal code, plus the same check against Appendix K's FCHEM index.
12. **Row beads descend from BD-017.** An inline Python snippet over `beads.json`: 25 row beads, all with BD-017 as an ancestor.
13. **External evidence.**
    - `sed -n 9p planning/brenner/analyses/B2_scale_ladder.md`.
    - `sed -n 32p planning/brenner/analyses/X3_cc3_on_B2.md`.

No repository file was edited or deleted. The scratch files live only under `$S`.
