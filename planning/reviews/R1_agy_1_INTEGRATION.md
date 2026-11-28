# R1_agy_1 — Integration log (integrator I2)

Review: `planning/reviews/R1_agy_1.md` (11 findings: 2 critical, 6 high, 2 medium, 1 low).
Plan: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Edited only through targeted exact-string Edit calls. Part IX was
not touched, and Parts II–IV and VIII were left to the other integrator. In Part VIII, only the §50–§53 register rows
these findings name were changed.

Repositories were read only, at their HEAD commits, using `git show HEAD:` wherever the working tree was dirty:

| Repository | Commit |
|---|---|
| frankensim | `93cb0d8678` (dirty tree) |
| asupersync | `9c64d5d890` |
| franken_networkx | `16d42659c9` |
| frankensympy | `62d3fbbca1` |
| frankensqlite | `9433883bb3` |
| frankenscipy | `f2545c6b0f` |
| franken_numpy | `9e586244c7` |

No cargo builds were run. Crate closures were computed by parsing manifests, with target-specific sections included.

## Verdict summary

| Verdict | Findings |
|---|---|
| Agree wholeheartedly | 04, 05, 07, 10, 11 (5) |
| Agree somewhat (adapted) | 01, 02, 03, 06, 08, 09 (6) |
| Disagree (rejected outright) | none (0). The partial rejections are recorded inside the adapted findings below. |

**New ID:** ADR-016.13 (thin M0 slices). This changes the Appendix K ADR count from 29 to 30 and the total from 822
to 823.

**Changed IDs (text only, no renumbering):**
- G-SUB-02: adds the fs-\* singleton clause.
- G-SUB-05: an edge to a crate whose row has not opened; composition-root rule.
- G-SUB-06: `crates_linked` never counts; adds a planted defect.
- KILL-WEDGE-10: now keyed on `crates_exercised`.
- OPEN-SUB-02: dual CI over the 2-crate wire closure.
- OPEN-DATA-10: partly decided by inspection.
- FD-01: `wire` added to `confined_to`.
- FD-07: feature note added.
- FD-11: adds fs-system.
- FD-12: adds fs-conduction.

---

## R1-agy_1-01 (critical): fs-\* package identity in the worker; the wire closure

**Verdict: agree somewhat.** The core defect is real and the fix was applied. Three parts were adapted.

**Evidence.**
- fs-material names FD-01…03 by path: `crates/fs-material/Cargo.toml:15-25`, e.g.
  `fs-qty = { path = "../fs-qty" }`, `fs-evidence = { path = "../fs-evidence" }` and
  `fs-matdb = { path = "../fs-matdb" }`.
- `fchem-wire` names them by git rev (§41.5 FD-01…03 rows).
- Cargo treats a git source and a path source of the same crate as distinct package IDs. Unpatched, the worker would
  link two fs-evidence packages and two fs-qty packages, and the wire's values would not type-check against
  fs-material's.
- The fix is a `[patch."https://github.com/Dicklesworthstone/frankensim"]` that sends the git URL to the `.deps`
  paths. The clone sits at the FD-01 rev, so both sides compile the same sources.
- The wire closure was 9 `fchem-*` crates plus franken_networkx (via molgraph), per the old §43.1 text and the §44.2
  row 21 edges `specimen, claim`.

**Adaptations.**
- *Where the IDs go.* The reviewer proposed a new L0 home for the IDs. They go instead into the existing
  `fchem-elements` canonical-encoding module, which is OPEN-SUB-07's default (§47.1). No new crate is added. Owners
  keep the content rules (§30.2) and re-export the types.
- *Which kinds.* The kinds named are the real §30.2 kind tags (`specimen`, `exposure`, `checkpoint`, `protocol`,
  `run`, `seal`, plus `SlotClaimRef`), not the reviewer's ad hoc list.
- *Registers.* The fs-\* singleton check became its own lock key (`at_most_one_per_name`) and a G-SUB-02 clause.
  `wire` was added to FD-01's `confined_to`, and FD-02 and FD-03 now appear on row 21.
- *Workspace `exclude`.* Recorded as defensive only. The main workspace does not glob those directories, so the
  `exclude` adds no correctness.

**Sections changed.**
- §41.4 FD-01; §41.5 (`patch_git`, `at_most_one_per_name`).
- §42.7 (Worker and Proof bullets, including the planted git-vs-path fs-evidence split).
- §43.1 (Salt and patch, Shared crates, Toolchain); §43.2 sketch comment.
- §44.1 (`exclude`); §44.2 rows 1 and 21.
- §50.1 G-SUB-02; §53.1 OPEN-SUB-02; the Part VII ID index (OPEN-SUB-02).

## R1-agy_1-02 (critical): xtask in `.deps/frankensim` cannot load its workspace

**Verdict: agree somewhat.** The defect is real. The proposed fix (reuse the FD-17/19/20 pins) was rejected, and
OPEN-DATA-10 was only partly closed.

**Evidence.**
- *External manifests are admitted.* `xtask/src/matdb_pack.rs`:
  - `resolve_cli_path` at :1027-1034 takes absolute paths verbatim;
  - `load_sources` at :1528 resolves sources relative to the manifest directory;
  - `write_new_verified` at :5818-5850 needs only an existing non-symlink output directory.
- *xtask's closure* is 12 in-repo crates: xtask, fs-blake3, fs-evidence, fs-govern, fs-ivl, fs-matdb, fs-math, fs-obs,
  fs-qty, fs-tropical, fs-vvreg, fs-wedge. It contains no asupersync and no fs-la.
- *The workspace load still fails.* FrankenSim has 175 members, and Cargo resolves every member's normal, dev and
  optional edges before it builds one. The sibling paths are:
  - frankensqlite (fs-ledger, fs-matdb-store, fs-vskeleton);
  - franken_networkx (fs-truss, fs-rep-voxel);
  - frankenscipy (12 dev edges, 9 pinned `=0.4.0`);
  - asupersync (26 non-optional edges; root `Cargo.toml:201` `asupersync = { path = "../asupersync" }`);
  - franken_numpy and frankentorch (optional, but present in the committed `Cargo.lock`).
- *The siblings add no further hops.* A parse of the siblings' own manifests finds no outward `../` path dependency,
  so the set is closed at six.

**Corrections to the review.**
- The review omitted franken_numpy and frankentorch.
- FD-19 cannot serve: its observed frankenscipy 0.5.1 fails FrankenSim's `=0.4.0` edges. The siblings must be at
  FrankenSim's own requirements (its `constellation.lock` heads), with asupersync at FD-16.
- The committed FrankenSim `Cargo.lock` has a single path asupersync 0.6.2. The reviewer read the dirty working
  tree's lock, which has two entries. `constellation.lock` names 0.5.0, and FD-16 is 0.7.0. `--locked` may therefore
  refuse, so the procedure re-resolves and then restores and re-hashes the clone's files.
- OPEN-DATA-10 is not closed by inspection. A week-1 xtask build must still pass. It matters at M0, because G-ID-02
  reads seed-v1 Tg packs, and those enter only by `UpstreamPackRef`.

**Sections changed.**
- §32.5: FACT block (manifests, closure, workspace load, disagreeing pins) and DESIGN block (one build per pin, the
  sibling-clone revs, re-resolution, binary BLAKE3 in `upstream.lock`).
- §32.10 OPEN-DATA-10 (partly decided).
- §41.5 lock-check sentence (sibling clones checked against `upstream.lock`).
- §43.1 Layout; §44.1 `.deps/` line; §53.1 OPEN-DATA-10.

## R1-agy_1-03 (high): §44.2 reachability, `fchem-runtime` and FD-16, M0 freeze

**Verdict: agree somewhat.** Every missing edge was added. Two further defects that the review missed were fixed.

**Evidence (§44.2 as it stood).**
- `fchem-gym` lacked `runtime`, `packs` and the rungs.
- `fchem-cli` lacked `runtime` and FD-16.
- `fchem-fsim-client` and `fchem-ledger` lacked FD-16, although both use `Cx`.
- `fchem-vv` reached neither `admit` nor `runtime` at M0.
- On unreachable crates, the review said 7 crates were unreachable from `fchem-cli`; the count over the old edges is
  8.

**Adaptations.**
- *Runtime layer.* `fchem-runtime` was L5. Every L4 user of it (fsim-client, ledger) then had an upward edge. It is
  re-layered as an L0 leaf, beside fs-exec (L0). The §42.2 sketch comment and §44.2 row 24 were updated.
- *Schedule rule.* `fchem-gym` (M1) cannot name M2 or M3 crates without breaking ADR-016's dependency-closed
  schedule. The §44.3 rule now lets an existing crate gain a downward edge to a later-row crate once that row opens.
  G-SUB-05 was reworded to match ("an edge to a crate whose row has not opened"). The gym edges are marked
  "from M2 / from M3".
- *vv deps.* `fchem-vv` now depends on formulation, specimen, claim, admit, packs and runtime.

**Sections changed.**
- §42.2 sketch; §44.2 intro note and rows 22–27; §44.3 rule paragraph; §44.4 G-SUB-05 bullet.
- §50.1 G-SUB-05.

## R1-agy_1-04 (high): fs-system and fs-conduction missing from FD-11 and FD-12

**Verdict: agree wholeheartedly.** The closure counts were corrected.

**Evidence.**
- fs-system exports `thermal_effusivity` and `effusivity_partition` (`crates/fs-system/src/system.rs:4404-4449`).
  J0-touch's contact stage uses them (§38.2 row 6).
- fs-system's default closure is 10 in-repo crates: fs-alloc, fs-blake3, fs-exec, fs-iface, fs-math, fs-obs,
  fs-ports, fs-qty, fs-substrate, fs-system. All lie inside fs-material's default closure, which is 39 in-repo crates
  plus asupersync; fs-exec comes in via fs-fft at `crates/fs-fft/Cargo.toml:23`. fs-material names fs-system only as a
  dev-dependency (`fs-material/Cargo.toml:35`). fs-system therefore adds only itself.
- fs-conduction is 45 in-repo crates plus asupersync, with no fsqlite.
- The review's counts were wrong: it gave fs-system 43 crates (actually 10) and fs-conduction 47 (actually 45). FD-11
  keeps R1's "41" and adds the observed 39 + asupersync at `93cb0d8678`.

**Sections changed.**
- §41.3 Tier B row; §41.4 FD-11 and FD-12; §41.5 FD-11 `crates`; §43.1 Law set.
- Appendix F FD-11 and FD-12; Appendix K FD-11 and FD-12.

## R1-agy_1-05 (high): the finite-rate PCM composite on the stateful crystallization seam

**Verdict: agree wholeheartedly.**

**Evidence.**
- `ThermalLaw` is immutable through an advance and a restart (`crates/fs-thermal/src/enthalpy.rs:93-97`).
- The stateful seam:
  - `CrystallizationCaloric` (`fs-thermal/src/crystallization.rs:94`);
  - `CrystallizationLaw` (:229);
  - `fs_thermal::enthalpy::crystallization::CrystallizationMaterial` (`enthalpy/crystallization.rs:61`), which carries
    the per-cell exposure coordinate, with opt-in `EquivalentAgeRemelting`.
- The other traits cited:
  - cellular solid: `SmallStrainLaw` (`fs-material/src/lib.rs:195`) and `ConductivityLaw`
    (`fs-thermal/src/enthalpy/conduction.rs:41`);
  - film T seam: `TemperatureShift::shift_modified_zener` (`visco/temperature/scalar.rs:91`) on
    `ResolvedCoating::law()` (`coating.rs:113`).

**Added beyond the review.** The two composite branches H_a and H_c. The moisture half of the film seam refuses until
a measured moisture-shift card exists.

**Sections changed.** §38.2 row 5b; §43 New-laws row; §43.1 Law set (three adapter sub-bullets).

## R1-agy_1-06 (high): M1 versus M2 ownership of physical compression set

**Verdict: agree somewhat.** The contradiction is real.

**Evidence.**
- G-WEDGE-01 row 2 (M1 exit) requires GF-03.
- §37.4 J-A-04 and §38.2 row 8 put physical compression set at M2 under `fchem-durability`, which does not exist at M1
  (§44.2 row 17, M2).

**Adaptations.**
- The PROT-CS-01/-02 kernel and GF-03 (on synthetic cards) move to M1 under the worker (`visco`) plus
  `fchem-protocol` (`load_unload`).
- Scored physical values on MVC-1 data, and PROT-CS-03, come at M2.
- `fchem-durability` consumes the PROT-CS-03 series from M2.
- Mechanism discrimination stays at M3 (G-WEDGE-03 row 4).
- The reviewer gave PROT-CS-03 ownership to durability. It stays a `fchem-protocol` card that durability consumes.

**Sections changed.** §37.4 J-A-04 row; §38.2 row 8.

## R1-agy_1-07 (high): `crates_exercised` versus linked crates in G-SUB-06

**Verdict: agree wholeheartedly.**

**Evidence.**
- §37.3 defined the set by runtime trace spans.
- §44.4 defined it by an xtask build manifest of linked crates. Once `fchem-cli` links every product crate, the
  freeze could never fire.

**Change.**
- `JourneyReceipt` now carries both sets:
  - `crates_linked` (provenance only);
  - `crates_exercised` (runtime spans; the only set that counts).
- Planted defect: a crate linked into `fchem-cli` but called by no stage must freeze.

**Sections changed.**
- §37.1 Reachability bullet; §37.3 struct and freeze row; §40.5 KILL-WEDGE-10; §44.4 freeze bullet.
- §50.1 G-SUB-06; §51.1 KILL-WEDGE-10.

## R1-agy_1-08 (high): thin M0 slices

**Verdict: agree somewhat.** The load problem is real, and the slices were adopted as ADR-016.13. The reviewer's sizes
and their sums were corrected.

**Evidence (§44.2 M0 row).**

| Ranges counted | Without xtask | With xtask |
|---|---|---|
| Existing polymer and specimen slices, before this change (the reviewer's 39.5–80.5k is correct) | 36.5–74.5k | 39.5–80.5k |
| All full ranges | 42–85.5k | 45–91.5k |
| With the three new slices | 28.0–57.5k | 31.0–63.5k |

The reviewer's sliced total of "24.5–48.5k" does not follow from the reviewer's own slices, which give 26.0–53.5k
(29.0–59.5k with xtask).

**Adaptations.**
- *molgraph* is sliced at 3–6k, not 1.5–3k. The M0 gates need CG3-01/-02 canonical identity, valence refusals, rings,
  the declared aromaticity model and an OpenSMILES read with `*` attachment sites for the PolyMetriX PSMILES set
  (G-WEDGE-00 row 4). SMARTS and SMILES write move to M1, before rung-gc, their first consumer.
- *runtime* is sliced at 1.5–3k, not 1–2k. CG4-01 (lab) and CG4-05 (lineage charging) are live M0 gates, so `enter`,
  `lab::run`, `Envelope`, `KernelBudget`/`Checkpoint` and lineage charging stay in M0. The watchdog and the G-SUB-09
  battery move to M1, when their first child, the worker, exists.
- *packs* is sliced at 2–4k, as proposed. The slice keeps tiers, licence-map, quarantine, the card lint, `CorpusSeal`,
  `import-upstream` and a `material-tsv-v1` round trip. The other two emitters and full G-DATA-05 parity move to M1.
- *RDKit parity.* The review proposed "5k RDKit parity to M1". This is already M3 (G-ID-07), so nothing moved.
- No crate leaves M0 and no M0 gate moves.

**Sections changed.**
- §37.5 G-WEDGE-00 row 4 (the PSMILES path and SMARTS at M1).
- §44.2 intro and rows 3, 11 and 24; §44.3 ADR-016.13.
- The Part VII header table and ID index (ADR-016.1…13).
- Appendix K ADR register: count, new row, the ADR-016 row, and the total.

## R1-agy_1-09 (medium): frankenlab, frankensympy, fnx-algorithms and rayon, `SendPermit::send`

**Verdict: agree somewhat.** All four facts check out. Two of the fixes were changed.

**Evidence.**
- *frankenlab* is binary-only: `frankenlab/Cargo.toml:11-12` has one `[[bin]]` and no `[lib]`. Programmatic tests use
  `pub use lab::{LabConfig, LabRuntime}` (`src/lib.rs:502`, under `full-runtime`, which the default
  `service-protocols` enables).
- *`SendPermit`*: `send` returns `Outcome<(), SendError<T>>` and `try_send` returns `Result`
  (`src/channel/mpsc.rs:1630-1639`).
- *frankensympy* 0.1.0 is on `nightly-2026-08-20`. Its root `Cargo.toml:96-99` names `../franken_numpy-pin`,
  `../frankenscipy-pin` and `../asupersync` by path. That is three sibling paths, not only asupersync as the review
  said, so it becomes a pinned binary from an offline clone.
- *fnx-algorithms* links `rayon = "1.10.0"` unconditionally (`crates/fnx-algorithms/Cargo.toml:24`). Its private pool
  reads `RAYON_NUM_THREADS`, then `RAYON_RS_NUM_CPUS`, then `available_parallelism()`
  (`src/lib.rs:27`, `:107-131`).

**Adaptation.**
- The reviewer had `fchem-runtime` set `RAYON_NUM_THREADS`. That needs `std::env::set_var`, which is `unsafe` from
  edition 2024 and barred by INV-SUB-08.
- Instead, `fchem_runtime::enter` checks the variable and re-executes the binary once with it set when it is unset or
  above the grant. Child spawns set it through `Command::env`.
- The franken_networkx bodies used do not call the pool. Their callees were not audited and are marked [U].

**Sections changed.** §41.3 (asupersync, franken_networkx, frankensympy and franken_numpy rows); §42.1 (two bullets);
§46.3 Threads row.

## R1-agy_1-10 (medium): `PcmComposite::try_new`, J0-touch profiles, fs-matdb constructors

**Verdict: agree wholeheartedly.**

**Evidence.**
- `PcmComposite::try_new(&matrix_curve, &pcm_curve, w, lower_specific_enthalpy_j_kg)` takes 4 arguments, with its
  curve requirements at `crates/fs-material/src/phase/composite.rs:95-134`.
- The real anchor pack carries `unstated` uncertainty on all 8 rows. Its runs are therefore `NoClaim`, and the GF-02a/b
  synthetic profile is the known-answer path.
- The per-family `Normalized*Pack` constructors are listed in §32.7 with their file:line references.

**Sections changed.** §32.7 step 2; §38.8 intro and rows 2, 4 and 6.

## R1-agy_1-11 (low): unlisted licence strings, non-sparse asupersync, count polish

**Verdict: agree wholeheartedly.**

**Evidence.**
- *Licence strings.* seed-v1 at `93cb0d8678` has 28 distinct licence strings over 873 manifests. The 10 listed
  strings cover 831 packs; the other 18 strings cover 42. These are now curated at M0, two-key signed, and held in
  T-QUARANTINE until signed (INV-DATA-09).
- *Non-sparse asupersync.* fs-la's build script hashes asupersync's sources plus `asupersync-macros`,
  `franken_decision`, `franken_evidence`, `franken_kernel` and `assets/dashboard.html` (`fs-la/build.rs:225-280`;
  `build_identity_support.rs:20`). All are present in the asupersync checkout, so `.deps/asupersync` must be a full,
  non-sparse checkout.
- *varnish packs.* There are 7 `varnish-*` packs: 6 `lammlein2021` packs plus
  `varnish-stradivari-echard2010-stratigraphy`.
- *fs-surrogate.* Every dependency is optional (`fs-surrogate/Cargo.toml:14-20`). `abstraction-ladder` pulls
  asupersync and fs-exec (:24). The default closure is 1 crate.
- *franken_numpy.* Version 0.6.0 (`Cargo.toml:28`). asupersync `=0.7.0` with `default-features = false` (:50) is
  optional in `fnp-runtime` and required in `fnp-conformance`.

**Sections changed.** §32.3 varnish row; §33.3 (new row and FACT paragraph); §41.3 franken_numpy row; §41.4 FD-07;
§43.1 Layout.

---

## Follow-ups (not edited here)

### Part IX (owned by the Part IX drafter)

1. **BD-078.** Replace "path dependency on the 9-crate wire closure" with the 2-crate closure (`fchem-wire`,
   `fchem-elements`, FD-01…03). Add the second root patch (`[patch."https://github.com/Dicklesworthstone/frankensim"]`)
   and G-SUB-02's no-fs-\*-name-twice check, including the planted git-vs-path fs-evidence split.
2. **BD-004 and WP-23 (`.deps/`).**
   - Add the sibling clones frankensqlite, franken_networkx, frankenscipy, franken_numpy and frankentorch, at
     FrankenSim's own requirements, not the FD pins.
   - Make `.deps/asupersync` a full, non-sparse checkout.
   - Have `check-stack-lock` (BD-020) verify the sibling revisions recorded in `upstream.lock`.
3. **Week-1 xtask smoke-test bead (new).** Build xtask in `.deps/frankensim` with its siblings, re-resolving if
   `--locked` refuses, then restore and re-hash. Record the binary's BLAKE3 and the sibling revisions in
   `upstream.lock`. This closes OPEN-DATA-10 and must precede G-ID-02 at M0, not only BD-127 and G-DATA-05.
4. **ADR-016.13 slices in the M0 and M1 beads.**
   - *molgraph:* M0 covers graph, identity, valence, rings, aromaticity model and OpenSMILES read with `*`. SMARTS and
     SMILES write become an M1 bead before rung-gc.
   - *packs:* M0 covers tiers, licence-map, quarantine, card lint, seal, `import-upstream` and a `material-tsv-v1`
     round trip. The `interface-tsv-v1` and `constitutive-v1` emitters, and G-DATA-05 parity on every family, become
     M1 beads.
   - *runtime:* `enter`, `lab::run`, envelopes and lineage charging stay at M0. BD-030's child-process watchdog and
     the G-SUB-09 battery move to M1.
   - The §54 crate table (Part IX line "`fchem-runtime` | Airlock | M0 | … | 2–5") and the §55 or §56 tables that
     mirror §44.2 need the slices, `fchem-runtime` at L0, and the updated deps for rows 21–27.
5. **J-A-04.**
   - The physical stage (PROT-CS-01/-02 kernel, GF-03 on synthetic cards; `fchem-protocol` `load_unload`, worker
     `visco`) belongs at M1. BD-088 already lists GF-03 and -CS-01/02, which is consistent.
   - Scored MVC-1 values and PROT-CS-03 come at M2.
   - The §54 M3 row "Compression-set and coating mechanism discrimination journeys (J-A-04, …)" stays as the
     discrimination step only.
6. **`fchem-gym` composition-root edges.** The M2 and M3 bead rows add the gym's downward edges to rung-meso,
   durability, io and rung-md when those rows open (§44.3 rule). `xtask check-schedule` (G-SUB-05) needs the
   planted case "edge to an unopened row" failing and "downward edge once open" passing.
7. **`fchem-vv` deps** (formulation, specimen, claim, admit, packs, runtime) belong in the M0 journey-harness bead
   (BD-064).
8. **G-SUB-06 planted defect.** Add a linked-but-uncalled crate to the journey-coverage bead. Receipts carry both
   `crates_linked` and `crates_exercised`.
9. **§46.3 RAYON check.** The `fchem_runtime::enter` re-exec and the `Command::env` on child spawns belong in a WP-24
   bead, with a planted unset or too-large `RAYON_NUM_THREADS`.
10. **The M2 `fchem-laws` artifact line** ("cellular-solid law, finite-rate crystal-fraction composite, T/moisture
    seam") should name the three adapters as in §43.1. It should add fs-system at M1 (J0-touch contact stage) and
    fs-conduction only if SR2 (f) fires.

### Part III (other integrator)

- §20.1, row "Finite-rate crystal-fraction composite" (around line 2429), says "on the existing `ThermalLaw` and
  thermal timeline". It should name `CrystallizationCaloric` with `CrystallizationLaw` and `CrystallizationMaterial`,
  with `ThermalLaw` only for the all-amorphous branch (§43.1).

### Part VIII (other integrator)

- G-SUB-08 and G-SUB-09 descriptions: under ADR-016.13 the child-process watchdog, and with it the process-layer
  liveness half of G-SUB-08 and the G-SUB-09 battery, start at M1. The in-process envelope half stays at M0.
- §50.1 G-WK-04: wording is fine as is ("the wire closure"). Its scope is now 2 `fchem-*` crates plus FD-01…03.
- G-SUB-08 and G-SUB-09 are not M0 acceptance gates (§54 M0 acceptance lists G-SUB-01…07, -10, -11), so ADR-016.13
  moves no gate.

### Appendices

- The IW-15 row ("§28.4 hard envelopes; §46.3 enforcement | M0 | INV-SUB-10; G-SUB-08") should read: in-process
  budgets, thread grants and checkpoints at M0; the RSS watchdog half of G-SUB-08 at M1.
