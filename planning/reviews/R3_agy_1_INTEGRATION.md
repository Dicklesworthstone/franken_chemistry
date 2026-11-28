# R3_agy_1 integration log (integrator I7)

Target: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. It was edited in place with the Edit tool only, as targeted
exact-string replacements; no script, Write, sed or redirection touched the plan. No file was deleted. Every repository
was read only, through `git -C <repo> show <rev>:<path>`. Cargo was run (plain `cargo`, the rch shim) only on
throw-away toy workspaces in the session scratchpad, as `cargo metadata`, `cargo tree` and `cargo generate-lockfile`.
The shim refuses `cargo check` outside the canonical root (exit 103), and that was not worked around.

- **Base:** SHA-256 `c3a40944…8edef1c`, 10,456 lines. Byte-identical to `snapshots/PLAN_R2.md`.
- **Result:** SHA-256 `3e466ae7…dba4dbc5`, 10,511 lines.
  - `diff` against the base shows 52 hunks, 115 lines added or changed and 60 removed.
  - Every hunk is this integration's. Up to the result hash, no other integrator's edit was present.
- **Inputs:**
  - `planning/reviews/R3_agy_1.md`: 7 findings, 5 High and 2 Medium, verdict NOT STEADY.
  - The R3 prompt `planning/brenner/intake/MO-07-plan-review-R3.md`.
  - The two R2 logs. Their rulings are kept: R2_cod_1's executable fallback branches, and the fail-closed worker
    ruling. While the worker is unadmitted, continuum-backed claims refuse `FCHEM-WK-NOT-ADMITTED`, batch runs are
    claim-free diagnostics, and §29.6 stays the catalogue.
- **Mid-task instruction from the lead.** Other integrators now share the file. App K, §50, §51 and §53 counts are
  left to the consolidation pass, and new beads would take BD-194…BD-299. This integration minted no ID of any kind,
  so there are no App K rows to add.
- **Scratch:** the scripts are in `$TMPDIR/i7r3/` (`dagcheck.py`, `extra.py`, `anc.py`), with the snapshots
  `plan_before.md` and `plan_after.md`. They read the plan and never write to it. The toy workspaces are in the
  scratchpad, under `…/scratchpad/i7/`: `treews`, `emptyws`, `patchws` and `cfgws`.

## 1. Verdict summary

| Finding | Severity | Verdict |
|---|---|---|
| R3-agy_1-01 `confined_to` semantics, worker FD-16 list, `fchem-claim` → FD-01, week-1 pins | High | Somewhat agree. Semantics, worker list and FD-01 accepted; the pin clause was rewritten and its "later rows enter later" part rejected |
| R3-agy_1-02 BD-003/005/006 bootstrap, a home for BD-005, BD-006 → BD-005 | High | Wholeheartedly agree (adapted) |
| R3-agy_1-03 visco APIs in BD-079; A-3/A-8 split in BD-088 | High | Wholeheartedly agree with the diagnosis. The proposed text was corrected, because its API facts were partly wrong |
| R3-agy_1-04 KILL-WK-03 wiring: BD-110, BD-135/§37.5 row 8, BD-132 → BD-082, BD-178 → BD-143 | High | Wholeheartedly agree (adapted: BD-110 gets no G-WK-01-miss form) |
| R3-agy_1-05 BD-028/031 → BD-021, BD-129 → BD-100 | High | Wholeheartedly agree |
| R3-agy_1-06 `license_file` and `LicenseRef-*` in `check-licenses` | Medium | Wholeheartedly agree (refined) |
| R3-agy_1-07 RAYON in config, probe salt, `cargo rustdoc` | Medium | Wholeheartedly agree (refined) |

Counts: 6 wholeheartedly (03 with corrected text), 1 somewhat (01), 0 disagree outright. Two parts were rejected:
01's "later rows enter later" pin clause, and 03's wrong `LoweredModel` facts.

The steady-state question is not mine to settle. The defects were real and five of them would break a fresh agent in
week 1 to M1, so the reviewer's NOT STEADY call stands for this round.

## 2. Findings, evidence and changes

### R3-agy_1-01. Somewhat agree

**Evidence.**
- *`cargo tree -i` is transitive.* In the toy workspace `treews` (a → b → c, plus a LICENSE probe),
  `cargo tree -i c` lists a. `--depth 1` lists only the direct dependent.
- *`cargo metadata` gives direct edges with their kinds.* `cargo metadata --format-version 1 --locked`
  `resolve.nodes[].deps[]` carries `dep_kinds`, so a direct-dependency check with kinds is mechanical.
- *What the transitive reading would flag.* At FrankenSim `819d36bd96`, `fs-evidence/Cargo.toml` depends directly on
  fs-blake3, fs-obs and fs-qty. Under `cargo tree -i`, `fchem-admit` (which reaches fs-qty only through `fchem-claim`
  and fs-evidence) and every crate above `fchem-molgraph` (FD-20) would fail.
- *`fchem-claim` names fs-qty.* §6.3 L758 says: "Deps by exact rev: fs-evidence, fs-matdb, fs-qty, …". That alone
  decides the point. The reviewer's `Interval` argument is not decisive, because `fs_evidence::balance::Interval`
  exists (`balance.rs:669`). Neither crate re-exports `fs_ivl::Interval`, which was confirmed.
- *Worker crates may name asupersync.* §42.7 already permits a worker crate to name asupersync directly, by path. At
  `819d36bd96`, fs-exec re-exports `asupersync::types::Budget` (`cx.rs:10`), and `fs_exec::Cx::new` takes it. So the
  worker can mostly avoid a direct edge, but one is allowed. `fchem-laws` lives in the same workspace (§44.1).

**Rejected part.** The proposed clause "later rows (FD-06, -12, -17, -19, -28) enter in the pin-bump PR that opens
their first consumer" is rejected, for two reasons:
- It contradicts §41.4 DESIGN ("Every FD row appears in `franken-stack.lock` under the same id") and §47.5 ("FD rows
  equal").
- It is wrong for FD-12: BD-008 probes fs-bo (FD-12) in week 1.

The replacement:
- Lock v1 lists every row.
- The FrankenSim rows FD-01…15 and FD-18 share the one FrankenSim rev, as the §41.5 comment says: "one rev for every
  FrankenSim row".
- FD-16 and FD-20 have their own week-1 revs.
- Every consumed row carries `normal_build_inputs_blake3`. That is all rows except FD-07, FD-13 and FD-14.
- The other suite rows stay rev-less until their first consumer's bump PR, and `check-stack-lock` fails a `Cargo.lock`
  source on a rev-less row.
- The "pinning is not admission" list now covers FD-04, FD-06, FD-08…12, FD-13/14 and FD-18.

**Changes.**
- §41.4:
  - FD-01's "Confined to" gains `claim`.
  - FD-16's gains the worker crates, by path only.
  - A new DESIGN sentence defines "Confined to" as a list of direct dependencies (normal, dev or build), with FD-15
    allowed the dev kind only and examples of transitive chains that pass.
- §41.5:
  - The toml gains `worker_confined_to`.
  - The paragraph now specifies the `cargo metadata` direct-dependency check over every `fchem-*` package in each
    workspace graph, worker path packages included, and the rev-less-row rule.
  - It keeps `cargo tree -i` for G-SUB-04's transitive forbidden-package check, which is correct as written.
- §44.2 row 9: the FD column is now `01, 02, 03`.
- BD-004 is rewritten as described above.
- BD-020: direct confinement with `dep_kinds`. Planted defects: `fchem-admit` naming fs-qty, a dev-kind breach of
  FD-15 and a source on a rev-less row. Honest transitive chains pass.

### R3-agy_1-02. Wholeheartedly agree (adapted). The exact fix, for the later architecture integrator

**Evidence.** Toy workspace `emptyws`, a virtual `Cargo.toml` with `members = []`:
- `cargo metadata --no-deps` exits 0.
- `cargo generate-lockfile` writes a lock that holds only `version = 4`.
- A resolving `cargo metadata --format-version 1 --locked` and `cargo tree` both exit 101 with "The manifest is
  virtual, and the workspace has no members". `cargo check` cannot be run through the shim here, but it resolves the
  same way.
- Toy workspace `patchws`: with a path `[patch.crates-io] asupersync` pointing at a missing clone,
  `cargo generate-lockfile` exits 101 ("patch location … does not contain packages matching `asupersync`").
- The main patch in the plan is git+rev (§42.7), and FD-16's rev is chosen only in BD-004. Either way, the patch
  cannot sit in BD-003.
- BD-005's consumer had no legal home:
  - In the main workspace it would break §54.0's "0 crates at week-1 exit", `check-schedule` and FD-04's confinement.
  - Under `probes/` it would breach ADR-016.8's two-probe cap.
- BD-005 cited "BD-006's script on the same lock" with no edge between the two beads.
- §41.3 names G-SUB-01 as FD-16's week-1 gate, yet nothing compiled asupersync in week 1.

**Exact fix as applied.** Later edits should build on this.

1. **BD-003** (title "Repository and workspace skeleton"; it was "… and lock file"):
   - The root `Cargo.toml` is virtual, with `members = []` and the §44.1 `exclude` list, `tests/admission-smoke`
     included.
   - There is no `[patch]` yet; BD-004 adds it at FD-16's rev.
   - `.cargo/config.toml` carries `[build] jobs = 8` and `[env] RAYON_NUM_THREADS = "8"`.
   - The check is `cargo metadata --format-version 1 --no-deps` exiting 0 through rch.
   - The bead states that `cargo check`, `cargo tree` and a resolving `cargo metadata` refuse a memberless workspace,
     so the main `Cargo.lock` and its first `--locked` build come with BD-017's `xtask`.
   - The `cargo check --locked` and "Cargo.lock committed" items were removed from BD-003.
   - The planted manifests of the import script's projection check now also include "recorder not an ancestor in the
     projected graph" (from finding 04).
2. **BD-004** adds the root `[patch.crates-io] asupersync` at FD-16's rev. The same patch goes into
   `tests/admission-smoke/` with BD-005.
3. **BD-005** (deps unchanged, BD-004):
   - The consumer is `tests/admission-smoke/`, a separate workspace excluded from the root. It is not a probe, has no
     logic and is never a dependency.
   - Its members are not `fchem-*` and sit on no §44.3 row, so INV-SUB-15 and the `fchem-*` confinement check do not
     apply, but `check-stack-lock` still matches every source in its lock.
   - Two members share one committed `Cargo.lock` and the root patch:
     - `tier-a-smoke`: FD-01…04, FD-05, FD-15 as dev-dependencies, and FD-20 with `fnx-runtime` at default features.
     - `runtime-smoke`: asupersync at FD-16's rev.
   - The command is `cargo check --tests --locked` through rch on `nightly-2026-08-31`, run from inside the harness.
   - On failure, FD-20 takes its §41.3 fallback, and a `runtime-smoke` failure holds BD-029 until a re-pin compiles
     (§41.6 rule 1).
   - The harness is permanent: G-SUB-01 reruns at every pin bump and every later FD admission (FD-19 "per crate").
4. **BD-006** (deps now BD-004, BD-005; this is the new edge BD-006 → BD-005):
   - `cargo metadata --format-version 1 --locked` in the harness shows exactly one asupersync (0.7.0, through
     `runtime-smoke`), none in `tier-a-smoke`'s resolved closure (which confirms FD-20 on the same lock; otherwise
     FD-20's §41.3 fallback) and no fs-\* name twice. A planted `^0.6` fails it.
   - The main arm starts once BD-017 gives the workspace a member: at most one until BD-029, exactly one after. It is
     folded into `check-substrate` by BD-019.
   - The probe arm stays in BD-008.
5. **BD-017:**
   - `xtask` is the main workspace's first member; the main `Cargo.lock` is generated and committed with it, and
     `cargo check --locked` is green.
   - The harness is recorded as excluded, neither a probe nor a row crate.
   - A dependency on the harness fails the check.
6. **Other places updated:**
   - §44.1: the `exclude` list with `members = []`, the harness line, and the config line.
   - §42.7 Proof: the week-1 arm runs in the harness.
   - §50.1 G-SUB-01: the harness, with reruns at bumps and admissions.
   - §50.1 G-SUB-02: the harness from week 1, the main workspace from BD-017.
   - §54.0 week-1 row: the harness, which is not a probe.
   - §54.1 rows 3, 4 and 6.
   - §55.1 WP-23: crates column.

### R3-agy_1-03. Agree with the diagnosis; the text is corrected

**Evidence.** FrankenSim `819d36bd96`, `crates/fs-material/src/`. The same holds at `40fe38f418` and at HEAD
`b21249bd88`.
- `LoweredModel` (`visco.rs:805`) has public fields: `model: GeneralizedMaxwell`, `band: (f64, f64)` in rad/s,
  `sup_rel_err`, `sup_rel_storage_err`, `sup_rel_loss_err`, and `verification_points: usize`.
- `modulus_checked` (`:826`) returns `Result<(f64, f64), ViscoError>`. Out of band, it returns `OutOfBand` (`:80`).
- `GeneralizedMaxwell` (`:391`, built by `new`, `:434`) has no lowering method. Lowering exists only from a fractional
  model: `lower_to_prony` and `lower_to_prony_components` (`:920`, `:958`; they take the band in Hz), and
  `ModifiedFractionalZener::lower_to_prony` (`visco/modified_zener.rs:191`).
- FrankenSim itself wraps an authored Prony law directly, at
  `fs-euler-disc-e2e/src/structural_acoustics.rs:8630`: `band (1.0, 2.0e6)`, errors 0.0, `verification_points: 2`,
  with the comment "Manufactured … not measured".
- `TemperatureShift` is at `visco/temperature.rs:50`, its model enum at `:33`, `new` at `:88`. `evaluate` (`:153`)
  refuses outside `validity_k`.
- `shift_maxwell` (`visco/temperature/scalar.rs:48`) and `shift_lowered` (`:119`): the latter shifts the band to
  [ω_lo/a_T, ω_hi/a_T] and refuses fewer than 2 verification points.
- `StressControlledMaxwell::new` (`visco/stress_control.rs:77`) and `step` (`:206`), "including holds, reversal and
  zero-load recovery". It shares the original `PronyState` (doc at `:60`).
- `GeneralizedMaxwell::step` (`visco.rs:560`).
- `ResolvedPronyReference::resolve` (`visco/source.rs:146`), `equilibrium_modulus_pa` and `branches` (`:305`, `:308`),
  `coupon` (`:316`), `PronyReferenceCoupon` (`:375`), `advance_strain` (`:430`) and `advance_force` (`:459`, "zero
  force recovers").
- The Hongda pack (`data/matdb/seed-v1/hongda-pu65-deng2025-prony-reference/properties.tsv`): "absolute axial Prony
  coefficients", `source_frequency 1 20 Hz`, `source_test_temperature_known 0 0 1`.

So a 32–34 °C shear query is A-3: `FCHEM-PROT-FIT-SCOPE`, §29.6 and §23.3. `FCHEM-PROT-OUT-OF-BAND` is A-8, which
DR-X4-4 places "only via the lowered model".

**Reviewer errors rejected.** In the proposed BD-079 text:
- `LoweredModel` fields "`band: FrequencyBand`, `max_relative_error`, `source_description`" do not exist.
- No type named `FrequencyBand` or `ComplexModulus` exists in `visco`.
- `modified_zener.rs:196` should be `:191`.
- `temperature.rs:34` and `:52` should be `:33` and `:50`.

**Changes.**
- **BD-079** is rewritten with the verified API:
  - Authored Prony cards (GF-01; Hongda through `resolve` and its `equilibrium_modulus_pa`/`branches`) are wrapped,
    never lowered. The band is the declared fit support in rad/s (Hongda: 2π–40π rad/s), the errors are 0.0 and
    `verification_points` is 2, after FrankenSim's precedent. The receipt states that the band is declared fit
    support, not a lowering certificate.
  - Fractional cards are lowered, with measured errors.
  - Evaluation goes through `modulus_checked`, mapped to OUT-OF-BAND.
  - `TemperatureShift` is added, with `shift_lowered` for BD-132's master curve and `shift_maxwell` for histories.
  - Compression set is a strain hold with `step`, then zero-load recovery with `StressControlledMaxwell` on the same
    `PronyState`; on reference cards, the coupon's `advance_strain` and then `advance_force(0.0, dt)`.
- **BD-088:**
  - A-3 (FIT-SCOPE) runs at the card boundary in `fchem-protocol`, before any law runs, so it still holds under
    KILL-WK-03.
  - A-8 (OUT-OF-BAND through `modulus_checked`) runs in the worker and is deferred under KILL-WK-03.
  - The "arms that evaluate a law" list now names the A-8 arm.
- **§23.5 G-PROT-01** names both codes. §50.2 already did.

### R3-agy_1-04. Wholeheartedly agree (adapted)

**Evidence.**
- `$TMPDIR/i7r3/dagcheck.py`, run on the base, reproduces the reviewer's composed-branch defect. Under D3+WK0 and
  D3+WK1, BD-178's projected dependencies are `[BD-136]` only. Recorder ancestry fails on the projected graph, and
  BD-178 loses BD-142 and BD-143.
- The R2 check tested ancestry only on the ordinary graph, which is why it passed.
- BD-082 was not an ancestor of BD-132.
- §37.5 row 8 had no KILL-WK-03 fallback. Under §43.4 the refused worker stages cannot count, so KILL-WK-03 would
  have fired KILL-WEDGE-06 and frozen new crates. That contradicts §54.10 and §56.5, where M2 proceeds on the worker
  branches.

**Adaptation.**
- BD-110 gets a KILL-WK-03 form on the G-WK-00 failure branch only: main-workspace receipts and golden-frame client
  replay, with the live-worker arm deferred.
- On the G-WK-01 miss branch, the live-worker replay is a receipt and never a PASS, exactly as before admission
  (§43.4). That mirrors BD-088's "After a G-WK-01 miss …" sentence, so it is no form, and BD-082 need not be an
  ancestor of BD-110. The reviewer's BD-082 text implied a miss form for BD-110 without an edge, which would have
  broken the recorder rule.

**Changes.**
- §37.5 G-WEDGE-01 row 8: a KILL-WK-03 tooling fallback. At least 3 distinct protocol cards run end to end through
  `fchem-protocol` and the gym harness on analytic and synthetic-oracle traces, tooling-only and never a continuum
  PASS; fewer than 3 fires KILL-WEDGE-06.
- BD-135:
  - The census excludes refused stages.
  - It gets the matching KILL-WK-03 form on either branch.
- BD-110: as described under Adaptation.
- BD-132:
  - The new edge to BD-082, with its reason.
  - "No branch record changes it" is kept, because the refusal reads the admission record.
- BD-178:
  - The new edge to BD-143, with its reason.
- BD-016's form list is now BD-082, 088, 097, 110, 130, 135, 136, 173 and 186, plus BD-081, 177 and 178 through the
  released edges. Its projection check now includes recorder ancestry.
- BD-082:
  - Its miss branch lists BD-130, 135, 136, 173 and 186 as forms.
  - It runs before BD-130, 132, 135, 136, 173, 186 or any M2 dependent.
  - It notes why BD-110 has no miss form.
- BD-142, §50.4 G-WEDGE-01 and §54.10: "rows 1, 2, 6 and 8".
- §51.1 KILL-WEDGE-06 and §54.3: the kill counts on the row-8 fallback under KILL-WK-03.
- §50.1 G-WK-06:
  - The owner is now "`fchem-cli` (`fchem replay`) + worker".
  - The pass criterion gains the KILL-WK-03 arms.
  - §43.4's definition row is unchanged.
- §56.5: the BD-178 → BD-143 sentence.
- §56.7 item 5: the projection check refuses a recorder that is not an ancestor in the projected graph.
- §56.1: a new R3 branch FACT.

### R3-agy_1-05. Wholeheartedly agree

**Evidence.**
- §56.0 rule 2(c) requires a `loc_budget.toml` row, which BD-021 creates.
- On the base, `extra.py` found 12 of the 25 row beads without BD-021 ancestry: BD-028, 031, 033, 035, 037, 040, 042,
  044, 046, 049, 051 and 057. After the two edges, none lack it; the other ten reach BD-021 through BD-031.
- BD-129 requires "passport present", but BD-100 (`fchem.passport.v1`) was not its ancestor. BD-130 and BD-186 have
  that edge.

**Changes.**
- BD-028 → BD-021, BD-031 → BD-021 and BD-129 → BD-100, each with a one-line reason in "Done when".
- §55.1 WP-33's "Draws on" gains WP-20 and WP-26. The second comes from 04's BD-132 → BD-082.
- §56.1 is updated.

### R3-agy_1-06. Wholeheartedly agree (refined)

**Evidence.**
- `frankensim/Cargo.toml:191` (`819d36bd96`) has `license-file = "LICENSE"` in `[workspace.package]`, inherited by
  every crate.
- `franken_networkx/Cargo.toml:21` has `license-file = "LICENSE"`, at both `ab73033517` and `16d42659c9`. The
  reviewer cited `:22`. `fnx-algorithms/Cargo.toml:6` has `license-file = "../../LICENSE"`.
- `asupersync/Cargo.toml:26` (`9c64d5d890`) has `license = "LicenseRef-MIT-OpenAI-Anthropic-Rider"`, and so do
  asupersync-macros, franken_kernel, franken_decision and franken_evidence.
- `cargo metadata` emits `license: null` and the `license_file` path, resolved per manifest directory (toy `treews`).
- The three LICENSE texts are byte-identical. SHA-256 `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`
  at asupersync `9c64d5d890`, frankensim `819d36bd96` and franken_networkx `ab73033517`, re-hashed at the end.
- `LicenseRef-*` is valid SPDX syntax, but not on the SPDX list.

**Refinement over the reviewer's text.**
- A `license_file` is resolved against the package's manifest directory.
- SPDX expressions have defined semantics: `OR` needs one allowed alternative, `AND` needs all.
- More planted defects fail: an unmapped `LicenseRef-*`, an edited `LICENSE`, and `license: null` with no file.

**Changes.** §47.2 item 3, and BD-026.

### R3-agy_1-07. Wholeheartedly agree (refined)

**Evidence.**
- *Salt.* `fs-la/build.rs` at `819d36bd96` reads the receipt or salt at `:305–306`, checks the salt at `:327–333`
  (non-empty, ≤ 128 bytes, printable ASCII) and panics at `:343–349` if neither is set. The reviewer cited `:349–356`.
  FrankenSim's own salt is `frankensim-workspace-dev-v1`, set in `.deps/frankensim/.cargo/config.toml`.
- *Config discovery (new evidence).* Cargo reads config from the working directory upward, not from the manifest
  path. Toy `cfgws`: `cargo metadata --manifest-path inner/Cargo.toml` run from outside ignored `inner/.cargo/config.toml`
  (target `…/inner/target`), while running inside used it. So FrankenSim's salt never reaches the probe, and the
  probe's own config applies only when cargo runs inside `probes/r002-tierb/`.
- *RAYON.* `fnx-algorithms` sizes its pool from `RAYON_NUM_THREADS` (§41.3 FD-20), and BD-036 does not depend on
  BD-030. The R2 FACT that the used functions never call the pool makes this defence in depth, which is still worth
  having from commit 1.

**Changes.**
- RAYON_NUM_THREADS:
  - BD-003 and the §44.1 config line set `[env] RAYON_NUM_THREADS = "8"`.
  - §44.1 also notes that nested workspaces are built from inside their directories.
  - BD-030 now checks that the BD-003 entry is present and ≤ 8.
- The probe salt:
  - BD-008: the probe's `.cargo/config.toml` sets `FRANKENSIM_DEPGRAPH_SALT = "franken-chemistry-r002-probe-v1"`, a
    class name of its own (distinct from the worker's `franken-chemistry-worker-dev-v1`, since the graphs differ),
    recorded in the probe receipt.
  - The probe inherits the root jobs and RAYON settings, and every probe command runs inside the probe.
  - §50.1 G-WK-00 "FrankenSim's salt" is now "its own salt", which agrees with §43.1's "a FrankenChemistry name".
- BD-010: `cargo rustdoc -p <crate> -- -Z unstable-options --output-format json` through rch.

## 3. IDs changed

No ID was minted, renumbered or retired.

**Beads edited:** BD-003, -004, -005, -006, -008, -010, -016, -017, -020, -026, -028, -030, -031, -079, -082, -088,
-110, -129, -132, -135, -142 and -178. BD-003's title changed; its id did not.

**Edges added (6):** BD-006 → BD-005, BD-028 → BD-021, BD-031 → BD-021, BD-129 → BD-100, BD-132 → BD-082 and
BD-178 → BD-143.

**FD rows:** FD-01 and FD-16 ("Confined to"). The `franken-stack.lock` sketch gains `worker_confined_to`.

**Gates and kills edited in place, meaning unchanged:**
- G-SUB-01: the receipt host and the rerun cadence.
- G-SUB-02: the harness arm, and the main arm from BD-017.
- G-WK-00: the salt wording.
- G-WK-06: the owner and the KILL-WK-03 arms.
- G-PROT-01 (§23.5): the codes are named.
- §37.5 G-WEDGE-01 row 8: the fallback.
- G-WEDGE-01 (§50.4): its row list.
- KILL-WEDGE-06: its counting under KILL-WK-03.

**Other sections:**
- §0 document control: the Version and Date rows, the R2 row's snapshot, and a new R3 row in §0.6.1.
- §41.4 DESIGN, §41.5, §42.7, §44.1, §44.2 row 9, §47.2 item 3.
- §54.0, §54.1 rows 3, 4 and 6, §54.3, §54.10.
- §55.1 WP-23 and WP-33.
- §56.0, §56.1, §56.5, §56.7 item 5.

## 4. DAG and branch check

Both runs use my own script, `$TMPDIR/i7r3/dagcheck.py`.

**Baseline** (`plan_before.md`, without `--r3`):
- 193 beads, 453 edges, cycle-free.
- Sources BD-001 and BD-013; sink BD-180; no orphans.
- Chains 7, 27, 39 and 47. No draws-on drift. WP SCC 33.
- **D3+WK0 and D3+WK1 FAIL:** `recorder-not-ancestor(projected)=[('BD-178','BD-143')]` and
  `phase-record-lost=[('BD-178','BD-142'), ('BD-178','BD-143')]`.

**After** (`plan_after.md --r3`, with the R3 forms: WK0 adds BD-110 and BD-135, WK1 adds BD-135):

```
beads 193 edges 459
duplicate ids []   duplicate deps in a row []   bad deps (missing or not earlier) []
kahn visited 193 of 193 (cycle-free)
sources ['BD-001', 'BD-013'] sinks ['BD-180']   orphans (not reaching BD-180) []
per section {'56.2': 17, '56.3': 60, '56.4': 72, '56.5': 44}
chain BD-016 7: 001 -> 002 -> 003 -> 004 -> 005 -> 006 -> 016      (tie with … 004 -> 007 -> 010 -> 016)
chain BD-075 27 / BD-142 39 / BD-180 47 (unchanged lengths; the §56.1 table rows stay valid tied chains)
WPs 39 draws-on mismatches []   (after WP-33 += WP-20, WP-26; before that edit: derived-only ['WP-20','WP-26'])
BD ids cited in Part IX but missing []
largest WP SCC 33 outside ['WP-04', 'WP-07', 'WP-15', 'WP-16', 'WP-21', 'WP-39']
normal  live=193                                              -> OK
WK0     live=188 gated=5  released=4  added=0 forms=12        -> OK
WK1     live=190 gated=3  released=3  added=0 forms=7         -> OK
D3      live=177 gated=16 released=15 added=4 forms=4         -> OK
D3+WK0  live=174 gated=19 released=17 added=4 forms=14        -> OK
D3+WK1  live=176 gated=17 released=16 added=4 forms=9         -> OK
neg1 (D3 without added edges) orphans: ['BD-154', 'BD-158', 'BD-162', 'BD-191']
neg2 (BD-178 without its BD-143 edge): D3+WK0 FAIL, D3+WK1 FAIL -> composed branches refused: True
BD-178 projected deps under D3+WK0 / D3+WK1: ['BD-136', 'BD-143']
ALL OK
```

**What each projection tests.** For every projection, the script checks:
- no live bead depends on a gated bead;
- every released edge is a real edge;
- no added edge touches a gated bead;
- no orphan, and Kahn's algorithm visits every live bead;
- no exit record is gated;
- each part's recorder (BD-016, BD-082, BD-143) is an ancestor, in both the ordinary and the projected graph, of
  every bead whose edges or form its branch changes;
- no live bead loses ordinary ancestry to BD-016, BD-075, BD-142 or BD-143.

The R3 forms satisfy the recorder rule. BD-016 is an ancestor of BD-110 and BD-135, and BD-082 of BD-135, BD-136
and BD-132.

**Extra check** (`extra.py`): every live M2 bead descends from BD-143 in every projection except BD-173, BD-174,
BD-188 and BD-189, on the base and after. This is by design:
- BD-173 is the quarterly RECONV from month 6. It is a WK form, and its recorders, BD-016 and BD-082, are its
  ancestors.
- BD-174, BD-188 and BD-189 are SR3 campaign-lane beads (ADR-015).
- The D-003 freeze touches none of them.

This is recorded in §56.1; no edge was changed.

## 5. Registers

- Counted from the result:
  - §50: 95 gate rows.
  - §51: 56 kill rows.
  - §53: 110 OPEN rows.
  - App K: the "Total: 991 IDs" line is unchanged.
- A token scan found no ID token in the result that is absent from the base.
- The App K rows for G-SUB-01, G-SUB-02, G-WK-06, G-PROT-01, KILL-WEDGE-06, FD-01 and FD-16 keep their meanings,
  because their gate names and the truncated kill prefix are unchanged. No App K edit was needed, and per the lead
  none of its counts was touched.

## 6. Kept, flagged and [U]

- **Kept:** R2_cod_1's executable branches, and the fail-closed ruling. Every new form refuses
  `FCHEM-WK-NOT-ADMITTED` for continuum work and counts no batch diagnostic. §29.6 is untouched.
- **[U] `cargo rustdoc -p`:** that it accepts a non-member dependency package was not executed; the rch shim refused
  build commands outside the canonical root. BD-010 names no workspace, so the polishing round picks the harness (our
  toolchain) or `.deps/frankensim`. Note that the latter may pin FrankenSim's own toolchain.
- **[U] Week-1 harness:** that `cargo check --tests --locked` succeeds there remains week-1 evidence by design.
- **Flagged for the architecture integrator:** the bootstrap decisions in §2 (02) are the baseline to build on. The
  harness name, its two members, the BD-006 → BD-005 edge and the main lock at BD-017 are all load-bearing in §50.1,
  §54.1 and BD-017.

## 7. Agreement statement

- **Wholeheartedly agree:**
  - 02: the bootstrap and harness.
  - 04: the KILL-WK-03 wiring and BD-178 → BD-143. This was the most serious finding, because it made M2 gate
    activation ready in M1 on two fallback branches.
  - 05: the missing edges.
  - 06: the licences.
  - 07: the paper cuts.
  - 03's diagnosis and its A-3/A-8 split.
- **Somewhat agree:** 01. The direct-dependency semantics, the worker list and `claim` → FD-01 are right. The pin
  clause is rewritten so that every FD row is in lock v1 and every FrankenSim row shares one rev.
- **Disagree (rejected parts):**
  - 01's "later rows enter later", because it breaks §41.4/§47.5 and BD-008's week-1 fs-bo probe.
  - 03's `LoweredModel` field names, `FrequencyBand`/`ComplexModulus` and two line numbers, which are wrong at
    `819d36bd96`.
  - 04's implied G-WK-01-miss form for BD-110 with no BD-082 ancestry, replaced by the §43.4 receipt rule.
