# R4 fix integration: I-SUB log

Scope: substrate, build and the week-1/M0 beads. That covers the depgraph receipt and worker attestation, the stack
lock, contracts, the LOC ceiling and the registries. Findings: R3XA-V6-13, V6-15…20, V6-23…26 and R4-agy_1-01, -02,
-03, -06, -07, -08. Reconciliation rules 9–12 apply.

I checked every code claim read-only against FrankenSim at `819d36bd96a13087f08802f16c4de0148db36554`, using
`git show`, and built or ran nothing:
- `xtask/src/depgraph.rs`: `:26`, `:85-117`, `:131-158`, `:1466-1515`, `:1516-1580`, `:1647-1820` and `:1821-1918`
  (with `:1883-1888`).
- `xtask/src/main.rs`: `:212-223`, `:456-458`, `:8386-8397` and `:8561-8569`.
- `crates/fs-la/build.rs:283-349`, `crates/fs-la/depgraph_receipt_format.rs:10-11` and `:61-100`, and the
  `crates/{fs-material,fs-thermal,fs-system}/Cargo.toml` dependencies.

`git diff 819d36bd96 HEAD` on `depgraph.rs`, `main.rs`, `build.rs` and `depgraph_receipt_format.rs` is empty.

## 1. Dispositions

| Finding | Severity | Disposition | Plan sections changed | New IDs minted | Note |
|---|---|---|---|---|---|
| R4-agy_1-01 | High | Applied with correction (rule 9) | §41.5 FD-11 `qualification`; §41.7 FACT (4 bullets), Correction, DESIGN items 2 and 4, G-WK-101 paragraph; §50.1 G-WK-101; BD-079; App. F UA-100; App. J ADR-109; App. K UA-100 | — | All code claims confirmed. `xtask worker-attest` now always derives the full-closure item-3 artifact. `depgraph-receipt -- --package fchem-fsim-worker` runs with an absolute `CARGO_WORKSPACE_DIR` and only supplies fs-la's graph evidence. Corrections are in §2 |
| R3XA-V6-15 | Medium | Applied with correction; joined to agy_1-01 (rule 9) | §41.7 FACT, item 2(b), item 4, G-WK-101; §50.1 G-WK-101; BD-079; App. K | PD-251 | Confirmed: `build.rs:304-324` labels any canonical receipt `operator-observed-receipt`. The verify-before-and-after step is now part of `worker-attest` |
| R3XA-V6-16 | Low | Merged into R4-agy_1-01 | §41.7 FACT "A foreign workspace"; UA-100 | — | The remaining [U] is settled from source (§2). It is kept as a source reading that BD-079 still runs first |
| R4-agy_1-02 | High | Applied with correction (rule 12) | BD-005, BD-007, BD-010 (+ edge BD-010 → BD-005), BD-605; §54.12 cadence row; §54.1 row 7; §44.1 tree | — | Confirmed: the root has `members = []`, the probe cap is two, BD-005 is not an ancestor of BD-007 or BD-010, and `fchem-vv` (row 26) uses FD-08 and FD-09, which `tier-a-smoke` lacks |
| R3XA-V6-17 | Medium | Applied with correction; merged with agy_1-02 (rule 12) | BD-010, BD-605 | — | The planted upstream-commit arm moved to BD-605 (§2) |
| R4-agy_1-03 | High | Applied with correction | BD-017, BD-020; §41.5 prose after the TOML; §47.5 `check-stack-lock` row | — | Confirmed: "lock-bump" had one hit (BD-017); `check-stack-lock` first appears in BD-020; BD-028 must change `Cargo.lock` |
| R4-agy_1-06 | High | Applied (rule 10) | §44.5, §45.5 DESIGN sentence, §56.0 rule 2(c), BD-022, BD-604, App. A "Determinism class" | — | FrankenSim's heading is `## Determinism class` (`main.rs:217`), checked by `text.contains` (`:456-458`). It is kept verbatim everywhere and holds §45.5's per-operation table. BD-022 gains a planted renamed-heading arm |
| R3XA-V6-13 | Medium | Applied with correction; merged with agy_1-06 (rule 10) | §56.0 rule 2(c) | — | `#![forbid(unsafe_code)]` or §44.5's recorded `deny` exception. A row bead has an empty API, so its table is "empty until the first public operation, never one crate-level class" |
| R4-agy_1-07 | High | Applied with correction (rule 11) | BD-021, BD-064, BD-068, BD-019, BD-081, §50.1 G-SUB-106, BD-001, §54.1 row 1; residue in §44.4 (freeze paragraph), §37.1, §37.3 | — | All four items confirmed in the plan (§42.7 pipe arm; §53.2 packet). Corrections are in §2 |
| R3XA-V6-24 | High | Applied; merged with agy_1-07 item 1 at BD-021 (rule 11) | BD-021, §56.0 rule 5, §44.4 ceiling sentence, §50.1 G-SUB-07 | PD-252 | The `DEBT-nnn` exemption is now a planted arm in both directions: a fix merges with its record and is refused without one |
| R4-agy_1-08 | Medium | Applied with correction | §44.1 tree (registries, `plan/spec/`); BD-026, BD-606, BD-084; §42.8 (owner named); §44.5 (owner named); §47.5 `check-licenses` row | — | Confirmed: `storage.toml` and `trusted-boundary.toml` each had one mention and no owning bead |
| R3XA-V6-18 | Low | Applied | §47.2 item 5, OPEN-SUB-01 default, D-010 | — | — |
| R3XA-V6-19 | Low | Applied | §54.1 row 6, App. A "asupersync" | — | — |
| R3XA-V6-20 | Medium | Applied | §56.0 rule 4, §55.0 rule 1 | — | Consistent with §54.0 rule 2 and G-VV-100 as they stand |
| R3XA-V6-23 | Medium | Applied with correction | §56.7 item 6; BD-600 | — | §2 |
| R3XA-V6-25 | Low | Applied | BD-059; App. K | PD-253 | — |
| R3XA-V6-26 | Low | Applied | §12.3 rule 4 | — | `Succeeded` is defined in §42.8 item 3 |

Totals: 17 findings. 6 Applied; 9 Applied with correction; 2 merged into a partner finding (V6-16 into agy_1-01;
V6-17 into agy_1-02, with correction). None rejected. New IDs: PD-251, PD-252, PD-253 (unused when minted; grep
clean). They follow the audit's proposals; I used none of my 260–269 or PD-305–309 block. No new bead.

## 2. Corrections to proposed fixes, with evidence

1. **agy_1-01 and V6-16: the FACT stays a source reading.** In `depgraph.rs` and its dispatch (`main.rs:8561`) no code
   asserts FrankenSim's root:
   - `main.rs:8386-8397` takes `CARGO_WORKSPACE_DIR` verbatim, and `depgraph-receipt` is dispatched before any manifest
     read.
   - `hash_path_package` (`:1466-1515`) hashes each path package relative to its own manifest directory.
   - `Selection::parse` is generic.
   - The only root condition is reaching fs-la (`:1883-1888`). fs-material and fs-thermal both declare
     `fs-la = { path = "../fs-la" }`, so the worker root meets it.

   So V6-16's leftover [U] is settled by the code. Neither audit ran the tool, though, so the plan records this as a
   reading of the source, and BD-079 still runs it first. agy_1's "already accept" became "nothing refuses (source
   read)" in UA-100. The relative-path hazard is real: `Command::current_dir` resolves a relative path against the
   caller's working directory, so the absolute path stays.
2. **agy_1-01: what the receipt lacks.** The receipt's only tool identity is `CargoIdentity` (cargo's executable
   digest and version, `depgraph_receipt_format.rs:61-100`). So the plan says it carries no compiler or profile flags,
   no lock hash and no *worker*-executable digest, rather than "no executable digest". fs-system and `fchem-wire` lie
   outside the fs-la subtree but do not sit "above fs-la" (fs-system reaches it only through an optional
   fs-thermal), so the wording became "outside that subtree".
3. **V6-15: there is no workspace-path field.** V6-15 asked that the receipt's `root` and `selection` "name
   `workers/fsim-worker`". `RootRow` holds a package identity (name, version, path digest) and features. It holds no
   workspace path (`depgraph_receipt_format.rs:76-86`). The check is therefore:
   - verify-mode re-derivation (`:85-117`) over the absolute worker root, immediately before and after
     `cargo build`;
   - the root row being `fchem-fsim-worker`;
   - the selection being the qualification build's selection.

   Item 4 now also matches `Hello`'s receipt digest. PD-251's planted arms in BD-079 are a FrankenSim-root receipt
   minted in `.deps/frankensim`, a different feature selection, and a receipt minted before a `Cargo.lock` change.
4. **V6-17 with agy_1-02: the planted arm moves to BD-605.** V6-17 put the planted upstream-commit arm, which runs
   `br create`, in BD-010. BD-010 is a week-1 bead, and BD-605 (M0; depends on BD-020 and BD-010) builds the audit, so
   BD-010 cannot test it. That arm now lives in BD-605, alongside the weekly cadence, the scratch clone and the
   10-working-day bead rule. BD-010 instead gains a reproducibility arm: the baseline is generated twice and the two
   runs must match byte for byte.
5. **agy_1-02: three adjustments.**
   - `a-star-check/` gets its own `[workspace]` table, which by itself makes it a root, so BD-005's harness manifest
     needs no `exclude` edit. Requiring one would have coupled BD-005 to BD-007 with no edge between them.
   - BD-007 does not run the FD-08/FD-09 compile arm "in `tests/admission-smoke/`", because BD-007 is not downstream
     of BD-005. An admitted row joins `tier-a-smoke` and G-SUB-01 at its FD admission, which is BD-005's existing rerun
     rule.
   - BD-010's per-crate source hashes are not said to live in `franken-stack.lock`, whose per-row
     `normal_build_inputs_blake3` belongs to BD-004.
6. **agy_1-03: the lock-change rule.** "No existing pinned source shifts" became "a changed version, rev or checksum
   of an already-locked external package fails outside a §41.6 bump PR". The same rule is stated in §41.5's
   `check-stack-lock` prose and §47.5, so the spec and the bead agree. BD-020 gains three planted arms and one honest
   arm:
   - planted: a `--locked` rewrite, an unpinned source, and a re-resolution outside a bump PR;
   - honest: a scheduled crate entering.
7. **agy_1-07, G-SUB-106's pipe arm.** The arm needs a live worker. To match I-RT's AR01 consequence (§0.4 item 9 as
   now edited), the gate row says the arm is deferred under KILL-WK-03 and `Unavailable` until a qualified host runs
   the worker (§46.6). I dropped agy_1's "a present workspace with no approved row" from BD-019: it would wrongly fail
   the X-R1-8 `a-star-check/` workspace and the probes, which legitimately have no runtime-identity row.
8. **agy_1-07, residue swept.** §44.4 still defined `crates_exercised` as crates that "emitted a runtime trace span",
   and §37.1 and the §37.3 `JourneyReceipt` comment said the same. All three now use the capability rule (ADR-118). §37
   is in no integrator's partition, and the concept is AR23's.
9. **agy_1-08: the OS tools.** BD-026 declares `git`, `dsr` and `kill` (all on §44.5's list) from M0, and BD-606 adds
   `systemd-run`. Declaring `kill` only at BD-183 would have meant editing BD-183, which is I-RT's. Both beads gained
   planted arms: an undeclared tool fails, and an unlisted store refuses. `lifts.toml` has no owning bead beyond
   BD-003's `registries/` skeleton, which is correct for an empty file.
10. **V6-23: the crate rows are in §44.1–§44.3.** The crate rows sit in the §44.2 crate table and the §44.3 schedule,
    not in the "§44.1 topology". The text now reads "the crate rows of §44.1–§44.3 and the §54.11 crate schedule".
    BD-600's render scope was widened to match, so the implementing bead names the same registers.

## 3. Counts affected (for the consolidation pass; none edited)

- §56.1 dependency-edge count: +1 from this integrator (BD-010 → BD-005). The checker showed 657 at dispatch, 662
  after my edits, and 667 after others' edits.
- §56.1 longest chains: the BD-016 week-1 chain is still 7. BD-005 → BD-010 → BD-016 adds a tie, and the listed chain
  `001→002→003→004→007→010→016` stays valid. The BD-180 chain is now 51, through BD-306 → BD-302, which is not mine.
- App. K "PD — Planted defects (108)": +3 (PD-251, PD-252, PD-253).
- App. F UA-100 priority: P1 → P2. Recount any per-priority tally.
- §44.1 registries list: 7 entries added (no count printed).
- No gate, kill, OPEN, ADR, INV, refusal-code or bead counts change.

## 4. Cross-integrator notes

1. **I-PROC (agy_1-04).** BD-020 now carries the planted dev-kind breach of FD-19's dev-only `fsci-integrate` entry
   for `fchem-process`, taken from agy_1-03's diff. It relies on I-PROC adding that dev-kind confinement to the §41.4
   DESIGN. Please do not add a second copy to BD-020. If I-PROC does not adopt FD-19 dev-kind confinement, that clause
   must come out of BD-020.
2. **Checker failure, not mine.** `check_beads_dag.py` now reports `WK0/WK1 without BD-180 -> BD-400 -> orphans []
   -> NOT REFUSED`. The cause is the new edge BD-303 → BD-400 (agy_1-05). BD-400 now has a live dependent, so the
   tool's negative control is stale. The graph itself is fine: no cycle, no unknown or forward dependency, and all six
   projections OK. The consolidation pass should update that control in `planning/tools/check_beads_dag.py`; I may
   write only to the plan and this log. My own edge introduced no failure: the run after my edits, at 662 edges, was
   ALL OK.
3. **I-RT.**
   - G-SUB-106's pipe arm and BD-081 now use I-RT's `Unavailable` status for worker-dependent arms.
   - §47.2 item 5's "class" became "§45.5 properties" (V6-18), which matches V6-11 and V6-14.
   - I did not touch the adjacent `determinism: DeterminismClass` line in §37.3's `JourneyReceipt` (V6-11).
   - I did not touch the §29.6 "determinism class" or `FCHEM-WK-DETERMINISM-UNMET` wording (V6-14), which stays I-RT's.
4. **I-DATA.** §44.1's tree does not list `upstream.lock` (§32.5; written by BD-181). This is optional and was left
   alone.
5. **I-DEL.**
   - My §54.12 cadence-row edit (BD-010 → BD-605) and §54.1 rows 1, 6 and 7 sit in §54.
   - BD-605 now carries the weekly cadence. It depends on BD-020 and BD-010, so its row order is unchanged.
