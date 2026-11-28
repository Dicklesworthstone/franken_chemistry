# R6 fix integration — J-DEL

## Dispositions

| Finding | Severity | Disposition | Plan sections changed | New IDs minted | Note |
|---|---|---|---|---|---|
| R6-agy_1-01 | High | Applied with correction | §37.4, §43.4, §46.1, §54.4, §54.10–§54.11, §54.16, §56.1–§56.2, §56.4–§56.7 | None | BD-187 has both forms. BD-177 and BD-178 carry the resulting worker-free M2 battery and gate dispositions. Newly minted M3 rows inherit the host requirement and applicable fallback. |
| R6-agy_1-02 | High | Applied with correction | §44.1, §47.6, §50.1, §53.1, §56.3 | None | BD-017 defines the locked alias. BD-603 materializes candidate-pinned checkouts, refuses a dirty checkout before dispatch, and verifies both hosted snapshots against the clean candidate before integration. |
| R6-agy_1-03 | High | Applied with correction | §46.1, §46.3, §50.1, §54.2–§54.3, §54.16, §56.1, §56.4–§56.7 | None | BD-183 has no qualified-runner execution criterion. BD-606 owns host qualification, full-size arms and child e2e. BD-081, BD-120 and BD-189 depend on it. |
| R6-agy_1-04 | Medium | Applied | §44.5, §56.3 | None | Added `br`, shimmed `cargo`, the BD-181 binary and dev-only `frankenlab` to the existing trusted boundary. |
| R6-agy_1-05 | Medium | Applied with correction | §56.1–§56.2, §56.4–§56.5, §56.7 and both authorized Python files | None | Parsed full worker form lists and compared them against explicit row markers. Rejected malformed bead and WP rows, malformed list tokens, descending ranges and orphan WPs. |
| R6-agy_1-06 | Medium | Applied with correction | §41.5–§41.6, §44.3, §50.1, §54.2, §54.11, §56.2–§56.3 | None | Standalone probe workspaces, intentional R002 lock generation, locked checks, and active probe locks included in pin bumps until recorded retirement. |
| R6-agy_1-07 | Low | Applied with correction | §54.3, §54.16, §56.4 | None | BD-136 and the M1 acceptance summary defer all six live-worker CG arms after G-WK-00 failure. BD-081 owns the deferred CG4 worker arms. The pilot run is BD-120. |
| R6-cc_6-01 | Medium | Applied | §54.16, §56.1, §56.4 and `check_beads_dag.py` | None | BD-451 takes the existing BD-505 OC driver as a predecessor. |
| R6-cc_6-08 | Low | Applied | §54.0 rule 2 | None | §50 supplies each milestone's gate inventory. The acceptance lists identify exit-critical gates. |

## Verification before editing and corrections to the proposals

- **Worker delivery (R6-agy_1-01, -03 and -07).** BD-187 was live with unconditional PROT-CS-03 worker scoring
  even when BD-079 was gated. The `visco` recovery path is in the pinned FrankenSim source: `819d36bd96`,
  `crates/fs-material/src/visco.rs:560` and `visco/stress_control.rs:77,206`. §43.4 already refuses continuum scores
  while unadmitted. BD-187 now takes the existing refusal and still checks its card, strain and moisture rules.
  Its chemical refusal still composes with the widest D-003 form. BD-148, BD-161 and BD-169 already gate under
  both worker branches. BD-177 and BD-178 stay live, so their shared fallback now records unavailable worker arms
  even when a containing crate exists. BD-173 already records no RECONV measurement under KILL-WK-03. BD-400's
  capsule kernel and the M2 BD-403/404 measured-card and fixture paths remain live. §56.6 applies the same rule to
  later worker-backed work. The M3 SR3 row waits for BD-120 to pass, and its runner-backed arms remain deferred.
- **Host order (R6-agy_1-03).** BD-606 already depended on BD-183 and only BD-142 directly consumed BD-606.
  BD-183's acceptance required the later host boundary. Moved the full-size G-SUB-08 arms and live e2e into
  BD-606 after G-SUB-100 qualification. BD-183 records availability and closes on its local, bounded arms.
  Existing BD-120 and BD-189 host-conditional closures became explicit no-runner forms after the new qualification
  edges. The current graph gives all 19 known live-process or timed-run consumers BD-606 ancestry. BD-119 builds
  and checks the bounded pilot engine. BD-120 runs it. The three host edges stay within existing WP-26 → WP-24 and
  WP-15 → WP-24 draws-on relationships. BD-136's CG4-03/04 arms name BD-081, which actually owns them.
- **DSR (R6-agy_1-02).** Read only `doodlestein_self_releaser@e58169f330`, `src/quality_gates.sh:115–204`
  (snapshot bytes), `:405–407` (check working directory), `:673–689,732–734` (run directory), `:761–775`
  (source and config transitions), `:801–868,874–891` (receipt and exit contract), and
  `scripts/verify_quality_receipt.sh:123–171` (stable-source, config and log predicates). The pinned verifier
  compares the two observations with each other. The project join now compares each to a third value computed
  from the clean Git tree. Both worktrees must be rch-eligible. The outer checkout refuses tracked, staged or
  unignored untracked changes before it invokes the adapter. The inner checkout uses detached source objects from
  the candidate locks, including the §32.5 sibling sources that `check-stack-lock` expects. A mutable source-tree
  symlink cannot supply those candidate inputs. The qualification receipt binds `upstream.lock` as well.
- **Boundary and probes (R6-agy_1-04 and -06).** BD-605 invokes `br create`. CI invokes plain shimmed `cargo`.
  BD-052, BD-079 and BD-127 use the BD-181 FrankenSim `xtask` binary (`819d36bd96:xtask/Cargo.toml`), verified by
  `upstream.lock`. `9c64d5d890:frankenlab/Cargo.toml` declares the dev CLI as `[[bin]]`. The pinned
  `819d36bd96:crates/fs-la/build.rs:305–349` requires the salt or receipt, and the `fs-exec`/`fs-fft` manifests use
  the `.deps/asupersync` relative checkout. Cargo's installed workspace reference confirms that `[patch]` applies
  at the workspace root. The nested R002 patch uses `../../.deps/asupersync` from the probe directory. BD-008 only
  commits an R002 lock on PASS and BD-605 rejects a stale active probe on a coordinated bump. An unavailable
  G-WK-01 does not retire the probe by itself. A recorded retirement removes it from the active workspace set.
- **Graph checker and OC dependency (R6-agy_1-05 and R6-cc_6-01).** The old checker exited 0 on the real plan,
  orphan WP, stray dependency tokens, reversed manifest range, BD-016 and BD-082 form-list drift and a removed
  actual worker-form marker. It skipped tokens by using regex extraction. §56.5's widest manifest starts with the
  literal qualifier `at its widest`, which is kept outside the strict list. Shelved-input headers have their own
  explicit `or` plus `shelved` grammar. The WK0/WK1 lists are read from BD-016 and BD-082. WK0 compares with all
  marked clauses, WK1 with the marked descendants of BD-082. A general KILL-WK-03 mention cannot satisfy a marker
  check. BD-607 is WK0-only and also has a host-only form. BD-132 and BD-187 participate in both worker branches.
  BD-451 originally had only BD-450 upstream, so it could be ready without BD-505's driver. The new edge uses
  WP-05's existing WP-28 draw. No statistical design or cutoff changed.
- **Milestone lists (R6-cc_6-08).** Expanded the review's abbreviated IDs and verified each against its §50 phase
  cell and §54 milestone text in Python. All 44 omissions are in the register at the stated first phase (M0 10,
  M1 17, M2 17). The evaluator already uses the register. The revised rule declares it the source of applicability,
  retains the branch and host coverage rules, and requires every applicable due arm even when the summary omits it.

## Decidability statements

The Python test vectors below check rule arithmetic or data identity when they concern future plan tests. The DAG
and mutation rows are executions of the implemented checker. DSR hosting, Cargo compilation and qualified-runner
execution are future bead evidence.

| Test or decision | Defect input and computed failure | Honest input and computed pass | Rule |
|---|---|---|---|
| BD-187 PROT-CS-03 worker-free close, BD-177 journey consumer | No admission, valid dry in-domain card, fabricated numerical physical result. There is zero admission evidence, so the score receipt fails. A card with missing RH, above-cap strain, or an unsupported moisture shift also fails its own check. | With the same valid card and no admission, the sequence `isothermal_hold` → `load_unload` has both required segments, the valid tooling checks close, and the physical stage returns `FCHEM-WK-NOT-ADMITTED`; under no-runner its live score is `Unavailable`. For a fixture strain cap 0.05, 0.04 passes the strain predicate and 0.06 yields `FCHEM-PROT-STRAIN-DOMAIN`. | Compare the declared sequence and card axes, apply the pre-evaluation domain checks, then require admission before evaluating the physical stage. The chemical refusal is `FCHEM-DUR-CHEMICAL-SET`, or `FCHEM-PROT-NO-ADMITTED-RUNG` under the widest D-003 closure. |
| BD-136, BD-178 and §56.6 host-dependent arms | No runner, but one CG4-03 process arm in the PASS set, or one CG1-04/06 worker arm reported green with zero live-run evidence. The intersection of green worker-backed arms and unavailable arms has size 1, so the record fails. | The no-runner manifest leaves that intersection empty, keeps bounded or analytic arms eligible and defers the live arms with owners and status `Unavailable`. On WK0, the six CG worker-arm IDs in BD-136 are deferred. | Close only on the branch's applicable honest and planted arms, with zero live-worker PASS claims without qualifying run evidence. M3 rows that open only on a passing host gate remain gated. |
| BD-183 scaled G-SUB-08 and BD-606 full-size G-SUB-08 | Scaled fixture holds 2 GiB against 1 GiB, or loops past its short wall deadline. Full-size fixture attempts 20 GiB against at most 16 GiB, or exceeds the wall contract without checkpoints. Each crosses its boundary and must be stopped and charged. | Example controls use 0.5 GiB under 1 GiB and 8 GiB under 16 GiB and finish before the same respective deadlines. Neither is stopped. | In the scaled test require sampled detection and termination before the independent backstop. Run the full-size arms only after G-SUB-100 qualifies the required limits, and require terminal accounting and zero overruns of the hard envelope. |
| BD-183/606 PD-250 and relocated child e2e | `macos-dev` has zero eligible hard-boundary receipts. Launching even one full-size arm or the heavy `J0-touch` child there fails. | Zero such launches there, with `FCHEM-SUB-HOST-UNQUALIFIED`; on a host with a current qualifying receipt, the capped honest child has one reaped leader, zero surviving descendants, and watchdog RSS samples in its log. | Check the required limits before spawning. Accept the refusal on `macos-dev`; on the qualified route require termination, zero residue and recorded RSS samples. |
| BD-120 and BD-189 timed close; OPEN-SUB-100 | A timed BD-120 or BD-189 claim with zero qualifying host receipts has no eligible execution receipt. Calling it a measured miss also fails. | No eligible host yields zero timed launches and `Unavailable` with a dated `UNMEASURED-KILLED` record (KILL-RUNG-04 at BD-120 or KILL-RUNG-02 at BD-174). A qualified, capped run yields a measured receipt under the existing timing docket. | Check BD-606 disposition before timing. Count zero timed launches on no-runner and require the corresponding non-measured status. |
| BD-017 alias and BD-603 exported inputs | Without the alias, `cargo xtask ci` has no configured Cargo subcommand. A clean export without `.deps/` has one or more unsatisfied pins even when its commit is correct. A single wrong locked checkout or upstream binary digest fails. | Alias parses to `run --package xtask --locked -- ci`; candidate-local detached checkouts and any consumed pinned binary have zero hash or revision mismatches. | Require that exact locked alias and equality for each named source and binary identity before CI in the exported worktree can qualify the candidate. |
| BD-603 dirty-worktree refusal and clean snapshot join | A changed source fixture preserves both HEADs and the lock hash but gives `dirt_sha` prefix `65fd1bc7e9a1` in both snapshots. A changed lock gives dirt `1e717b79decb`, lock `368397aff655`. Both fail the clean join. A move from clean to dirty during the run fails DSR's snapshot equality. | The clean fixture gives identical triples with dirt `99e4e0b890e2` and lock `083791b01c1a`, and the pre-launch porcelain result is empty. | Refuse a nonempty or failed status before dispatch. At integration require `before = after = clean(candidate)` over all three fields with exact digest equality. |
| BD-603 aggregate verification | Model mutations for failed status, dry run, skipped run, missing execution, nonzero per-check exit, changed config, changed log and split artifact directory each return false (8/8). | The model returns true for one registered check, one execution, one pass, per-check exit 0, stable and matching config and log digests, and co-located artifacts. | Require all the aggregate predicates in §47.6 and the independent qualification receipt. |
| BD-026 tool boundary | A planted call outside the registry gives one unmatched identity and is refused. The prior list missed all four proposed legitimate tool or binary identities. An altered BD-181 binary also fails exact hash equality. | All declared tool identities match with zero unknowns, including `frankenlab` in dev scope and the unmodified BD-181 binary. | Check tool membership and any registered scope or pin at the process boundary. Keep the existing undeclared-tool and external chemistry-tool refusals. |
| BD-008/009 workspace and BD-008 lock checks | The standalone manifest lacks `[workspace]`, or an otherwise resolved probe invokes `--locked` without a lock or with changed lock bytes. The declared root or hash check fails. | Both probe manifests declare their own workspace, the R002 path patch normalizes to `.deps/asupersync`, one lock is generated intentionally, and locked commands leave its initial hash intact. | Check the two manifest roots, then require the R002 locked commands to succeed with the same hash before committing the lock on PASS. An unresolvable probe gets an unavailable record and no committed lock. |
| BD-020/605 active-probe bump | Candidate pin B and main/admission locks at B, with the active R002 probe alone at A, produce one active-lock mismatch. | With all three at B, the mismatch count is zero. A documented retired probe drops out of the active check. | For every active workspace lock, the shared revision must equal the candidate pin. Fail on any mismatch before merge. |
| BD-451 OC gate registration and PD-121 | BD-451 has zero upstream OC drivers after the BD-505 edge is cut. At fixed observed count 6/400 the unchanged OC cutoff also rejects. Using §6.9's per-frame mutant rate 0.9999967, the exact envelope pass probability has log10 upper bound −2153.49. | The graph provides one upstream owner, BD-505. At 5/400 the count oracle passes. At the registered selected rate 0.0041004, the recomputed binomial pass probability is 0.9933522791. | Keep BD-505 upstream before registration. Judge the existing count of frames reaching ≥34/37 against the unchanged cutoff of at most 5/400. The computation takes the plan's two per-frame rates as supplied inputs. |
| §54.0 phase evaluation | At the M1 exit select only the summary names, omitting G-GYM-50 despite its §50 M1 row. One applicable registered gate is missing and the exit fails. | Include G-GYM-50's applicable passing arms as well as the summary names. For that gate the omitted-arm count is zero. All 44 review omissions use this rule. | Determine the gate set from the §50 phase cells and applicable arms from §54.0 rule 2. Reject an exit missing a required arm, subject to the registered branch and host dispositions. |

## Executed checker controls

I supplied each mutation to the real checker in memory via `runpy.run_path`, replacing only `open(plan)` with a
`StringIO` view of the mutated plan. No fixture plan file was created. The unmodified plan exited 0 with `ALL OK`
and is the honest input for each case below. Each case requires exit 1 **and** the corresponding diagnostic.

| Mutated input | Computed result | Separation rule |
|---|---|---|
| Add an unowned `WP-99` row | 1, `FAIL empty work package`, one WP without beads | Zero registered WPs without a bead. |
| Replace BD-006's ID with `BD-XYZ`; separately, remove its Depends on column | Both 1, `malformed bead row` | Every bead row has a valid ID and five columns. |
| Append `FOO-999, BD-XYZ` to BD-006; separately, replace its dependency cell with `BD-004…BD-005` | Both 1, `malformed dependency tokens` | Every non-sentinel dependency token is a single bead ID. |
| Append `GARBAGE-999` to the widest manifest's BD-177 release targets | 1, `unparsed bead token in manifest` | Every list item must parse as an ID or an ascending range. |
| Append `BD-099…BD-090` to the no-runner form list | 1, `reversed bead range in manifest` | Reject ranges with end below start. |
| Remove BD-607 from BD-016's WK0 list; remove BD-132 from BD-082's WK1 list | Both 1, recorder-specific `worker manifest/form mismatch`, missing clause ID shown | Zero difference between each recorder's list and relevant marked clauses. |
| Remove BD-187's worker-form marker with ordinary KILL-WK-03 text still present in the plan; separately remove its no-runner marker | Both 1, the corresponding `manifest/form mismatch`, BD-187 listed-only | Require a matching explicit clause for each listed form. |
| Replace WP-05's ID with `WP-X`; append garbage in its Draws on cell; insert a duplicate WP-05 row | Each 1, respectively `malformed work-package row`, `malformed Draws on cell for WP-05`, `duplicate work-package row: WP-05` | All WP rows parse fully, their draws cells contain only WP IDs or the sentinel, and each ID occurs once. |
| Cut BD-081 → BD-606, BD-120 → BD-606, BD-189 → BD-606, or BD-451 → BD-505, one at a time | Each 1, `qualification-predecessor-not-ancestor` naming the removed pair | Each named qualification owner must stay live and upstream of its live consumer in every projection. |

## Counts affected and handoff

- Consolidation counts: 257 beads, 671 edges (+4), 41 work packages, exit chain lengths 7 / 27 / 41 / 51.
  The current WK0 and WK1 form counts are 15 and 9. The no-runner host list contains 15 forms before composition.
  Both no-runner compositions have 19 forms. Gate, ID and bead totals have no J-DEL additions. Full worker-path tier
  counts keep their previous meaning. The release, seed and projected-edge sets were preserved.
- `check_beads_dag.py` exited 0 with 75/75 projections, 29/29 retained negative controls refused, no draws-on drift
  and no empty work packages. The 18 separate mutated-plan controls exited 1 with their expected diagnostics.
  `check_plan_ids.py` exited 0 with zero duplicates in Appendix K, unknown dependencies, cycles or topology
  violations and the 21 existing provenance references. `r3x_coverage.py` found all 99 entries with no missing
  disposition or plan citation. `git diff --check` passed.
- BD-603 owns the first hosted DSR run. BD-606 and its consumers own qualified-runner execution evidence.
  The runs in this pass verify the plan, its checker and the computed test vectors.

## Cross-integrator notes

- J-STAT1 owns the G-RUNG-140 seal and endpoint-risk design. §56.6's delivery rule applies to that chain's
  worker-backed arms when `J0-touch` cannot produce them. The chain's row and its seal, endpoints and analysis
  were left to J-STAT1.
- J-EPI owns the G-RUNG-60 home-row label and J-STAT2 owns the frequency controls. The M3 provider in §56.6 now names
  its host and worker prerequisites. Its causality and passivity definitions remain in the respective owned rows.
- No J-DEL IDs need new Appendix K rows. The existing G-SUB-08, G-SUB-103, OPEN-SUB-103 and PD-250 index entries
  still point to their owning sections. Part 0 rule 9 already states the no-runner host invariant and continues to
  point to §46.1. Leave R6 totals and the review history to consolidation.

PASS R6-FIX J-DEL DONE

## Final re-verification

- Checked 95 recorded edits by content in read-only mode before appending this section. The plan accounts for 77
  edits, `check_beads_dag.py` for 15, and `plan_beads_parse.py` for 3. Each complete replacement occurs exactly
  once in its intended scope, and the replaced text is absent there. For two overlapping edits I checked the
  final combined text and confirmed that the superseded text was absent.
- Edits reapplied: none.
- The bead checker exited 0 with 75/75 projections and all 29 retained negative controls refused. On the settled
  plan, all 18 mutated-plan controls again exited 1 with the expected diagnostics. The ID checker found zero
  duplicate Appendix K entries, unknown dependencies, cycles or topology violations. R3X coverage found no
  missing citations or dispositions across 99 entries. `git diff --check` passed.
- SHA-256 of the settled files checked:
  - `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` `779f627e6d4d2a0bc10a70cf669ea0eb626b07343f04c1b991455edcc666b073`
  - `planning/tools/check_beads_dag.py` `f57ebf462f2b8c21f8fa54145ea8183dd296f2868c15aaea18bf4df34a3cdc3c`
  - `planning/tools/plan_beads_parse.py` `13be278658510ec2543f0c9b2863830b1304c7bb5cee84bb50eca85b22c441c3`

PASS R6-FIX J-DEL REVERIFIED
