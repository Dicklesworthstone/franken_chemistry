# CI: one command, `cargo xtask ci` (BD-027)

Plan §46.1, §46.5, §47.5, §47.6, §45.4, §54.10, §56.0; RULE 1.1; ADR-113; G-SUB-103. Beads: BD-027 (.01-.06),
BD-068.01, BD-603.

## The command

CI is one command, run on the candidate's working tree through the rch shim (`cargo` on `PATH`):

```
FCHEM_GIT_REV="$(git rev-parse HEAD)" FCHEM_MERGE_BASE="$base" timeout 3600 cargo xtask ci --lane merge
```

No week-1 CI script exists in this tree (BD-003 wrote none), so nothing is replaced and no script is a CI command.
`cargo xtask ci --list` (with `--lane`) prints what a lane runs without running it. `--only a,b` runs a subset and is
reported as PARTIAL, never as a CI verdict.

Six more checks hold a rule about the past and read it from the merge base: `check-contracts` (as
`--contract-base`), `check-chem-claims`, `check-journey-coverage`, `check-non-deletion`, `check-ratchet` and
`check-tolerances` (as `--base`). Run alone, each compares with `HEAD`. In a lane `HEAD` is the candidate, so the
lane passes `FCHEM_MERGE_BASE` to all six, and an absent or unknown base fails them.

For `check-non-deletion`, an exported snapshot also needs Git objects. The revision string alone cannot
resolve protected paths. Supply a read-only Git directory containing the candidate commit, comparison
base, trees and blobs. Verify the exported files against the candidate tree and verify object connectivity.
For a worker snapshot with that directory at `git-input`, forward `GIT_DIR=git-input`, `GIT_WORK_TREE=.`
and `FCHEM_GIT_REV` via `RCH_ENV_ALLOWLIST`. Keep credentials, configuration and unrelated history out
of the snapshot. Run `cargo xtask check-non-deletion --base "$base" --json` for the explicit comparison
and `cargo xtask ci --lane merge --jobs 1 --only check-non-deletion` for the registered check and its arms.

For the merge lane's LOC check, set `base` to the full installed commit being advanced. Include the
ancestry from the candidate back to that base in the Git export. Forward `FCHEM_MERGE_BASE` along
with the candidate and Git settings above. An absent base, a comparison against the candidate itself,
missing history or different Rust sources on disk stop the check. To replay it directly, run
`cargo xtask loc --no-git-churn --merge-base "$base" --git-rev "$candidate" --json`. A standalone
`loc` without a comparison remains a diagnostic.

The merge lane supplies the same pair to `check-stack-lock`. Export the tracked manifests, locks,
Cargo configuration and probe retirement records byte for byte. The comparison resolves live
locked metadata from each workspace. It checks both `.cargo/config.toml` and `.cargo/config` up
to the repository root and rejects local additions. Use `--metadata` only for standalone diagnostics
without `--git-rev`. Stage clean, pinned dependency clones separately for the path-based probes.
The closure check reads the candidate's tracked `.beads/issues.jsonl` when RCH
omits that directory. The Git inventory's HEAD must match the full candidate ID. A different local
export fails the check.

Include the recorded commits and their objects for every resolved evidence locator, even when they
predate the comparison base. For bundle v1 this includes `873b852aecaa9ffc0681062273282cce7cf90062`.
The bundle control checks both checkout and explicit Git inventories. A snapshot without either must
refuse to resolve the 18 recorded objects. The other 29 entries retain their unavailable dispositions.

The checker derives touched paths and non-test line counts from both commits. To claim a recorded fix
or amendment, supply the reviewed JSON file through `FCHEM_MERGE_DELTAS` (also forward that variable
on RCH) or use `--merge-deltas PATH` in direct replay. Include every touched budgeted crate, all its
changed paths and its signed line delta. See `xtask/tests/fixtures/loc/delta_fix_with_debt.json` for
the format. Omitting the file leaves growth subject to the ordinary thresholds. A supplied file must
match the measured changes, including both paths of a move. CI cannot infer the scope of an owner
approval from an earlier amendment for the same crate.

#### Run the lane on a worker (BD-027.07, BD-027.14)

One worker job can run the whole lane. `lane_job.py export` writes a commit to a new directory with its history in a
Git directory that is read-only, because no second clone may exist (`AGENTS.md`, owner ruling of 2026-12-22). On the
worker, `lane_job.py run` fetches the clones `upstream.lock` pins and then starts the lane.

```sh
candidate=$(git rev-parse HEAD)                    # base is the last merged commit before it
job=docs/delivery/records/lane_job.py
python3 -I $job export "$export" "$candidate" --site web/out && cd "$export"
rch exec --job --require-remote --result-dir lane-out -- python3 -I $job run --base "$base" --emit-log
```

To try uncommitted files, name a commit made with a separate index instead. `main` and the shared index do not move, and
the commit is never pushed. The result is a diagnosis. Evidence for a bead needs a commit that is on main.

```sh
cp .git/index "$tmp/index" && export GIT_INDEX_FILE="$tmp/index" && git add -- $changed_files
candidate=$(git commit-tree "$(git write-tree)" -p HEAD -m "Scratch candidate. Never push.") && unset GIT_INDEX_FILE
```

- **Time.** On 2026-12-24 the whole lane took 20 minutes of worker time on one build slot (`FCHEM_LANE_JOBS=1`).
  On a busy worker it needed more than an hour. The lane stops a minute before its job does, so its log still comes back
  and shows which checks had no time left.
- **Parts.** `--only a,b` splits it. Each split run says PARTIAL, and no set of partial runs is a CI verdict.
- **Failed tests.** The lane shows the end of a failed run's output. `lane_job.py run` then runs each failed test target
  once more and keeps the whole output in `lane-out/failed-tests.txt`. The lane's result stays as it was.
- **Disk.** A job starts with a 6 GiB allowance. On 2026-12-19 the whole lane passed 6.5 GB and was stopped before any
  check reported. The export's `.rch/config.toml` asks for 16.
- **Location.** Put the export under the projects folder, where rch expects projects. Elsewhere it also needs
  `RCH_CANONICAL_PROJECT_ROOT` and `RCH_ALIAS_PROJECT_ROOT` set to its parent. Keep `--require-remote` either way.
- **Time.** The lane has 3,600 s. On 2026-12-19 `journeys` and the five chemistry checks together were stopped at that
  limit, and nothing came back. At 1b94d7b, builds included, the 32 static checks took 505 s, check-color,
  check-substrate and check-ratchet 453 s, the five chemistry checks 76 s and the journeys 555 s.
- **Slots.** The shared queue starts one-slot jobs much sooner: on 24 December two-slot jobs had waited up to 9.7 hours. For
  one slot set `RCH_BUILD_SLOTS=1` here and put `env FCHEM_LANE_JOBS=1` before `python3` in the job's command. `remote`
  sets both from `FCHEM_LANE_JOBS`. Whether the whole lane fits its time limit on one slot is not measured yet.
- **The site.** `web-gates` needs the rendered site described below, built from the candidate. `run` installs the
  packages `web/bun.lock` pins and takes the engine from that site. Build the site where `web/media/share/` holds every
  page's card. Those 212 images are not in Git (FW-79.03), and a site built without them fails the wording review.
  The gate bundles the two calculators again and compares the bytes. On 24 December a site built with Bun 1.4.0 failed on a
  worker with Bun 1.5.0. `export` now notes the version on its PATH, so use the same one for the build, and `run` fetches it.

What a run does, in order (`xtask/src/ci/`):

1. The registry self-check: every check §47.5 lists is registered in its lane, no name twice, every existing check has
   a planted and an honest arm, and every registered arm is a live `#[test]` (not `#[ignore]`d) (BD-027.02, CGR-06).
2. The RULE 1.1 config check accepts `[build] jobs`, `RAYON_NUM_THREADS` and `RUST_TEST_THREADS` from 1 to 8.
   The committed `.cargo/config.toml` sets all three to 8. Workers can use fewer build jobs.
3. On the nightly and weekly lanes, the disk preflight `sbh check --need 20G <workspace>`; when it fails the lane does
   not start and every check of the lane fails.
4. Every registered check of the lane, as a child of the same xtask binary (or a `cargo test` battery, or in process),
   at most `--jobs` (1..=8) at once, each under its own timeout and the lane's shared deadline. Children get
   `RUST_TEST_THREADS=8`, `RAYON_NUM_THREADS=8` and the candidate revision (`FCHEM_GIT_REV`).
   To limit build output, the lane sets `CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_PROFILE_TEST_DEBUG=0` and
   forwards both settings to remote workers through `RCH_ENV_ALLOWLIST` (FW-79.14).
   The merge lane passes that revision to `check-gates --target-rev` in the selected workspace. A missing or
   malformed revision fails the check. The report shows historical and matching counts separately. The comparison
   preserves structural failures, including a bundle claiming PASS with stale components. It cannot authenticate
   a source export. Use `check-gates --target-rev "$FCHEM_GIT_REV" --strict-m0` for the separate M0 requirement. It
   reads the Git history: run it in the checkout, or in an export whose history `GIT_DIR` and `GIT_WORK_TREE` name.
5. On the merge lane, every journey whose `data/journeys/INDEX.toml` cadence is `EveryMerge`, once per declared profile,
   through `cargo xtask journey run` (BD-068.01, below).
6. The arm suites: one `cargo test -j 1 --locked -p <package> --test …` per package over the registered arms. A check
   passes only when its own run passed and, in the same CI run, each planted arm caught its plant and each honest arm
   passed its control. An arm that did not run, failed or was ignored fails its check. If a package suite panics,
   times out or dies from a signal, earlier success lines give no credit. An RCH admission refusal blocks the
   affected checks. A completed suite can report individual successes alongside a separate test failure. That
   failure still fails the lane and is named as `arms:<package>` even when every registered test passed.

Keep the independent required list (`EXPECTED`) in sync with each new `REGISTRY` entry. The merge lane runs
`ci_registry` with each entry omitted in turn and each implemented check stripped of its witnesses. These
controls guard against losing a gate or its tests. They do not establish what a particular test detects.

It prints one line per check (and per lane step), the last output lines of each failure, and a summary naming every
failed check. Exit codes: 0 green; 1 any failure, each named (a failing check, a check that cannot start, a panic, a
timeout, a MISSING check, a red journey, a failed arm, a failed lane step); 3 nothing failed but the rch build path
refused something (`Unavailable`, §46.1: blocked, never failed and never green); 2 a usage or I/O error.

The log is §56.0 JSON lines (`--log`, default `<out-root>/ledger/ci/<lane>.<rev12>.jsonl`), each validated with
`cargo xtask check-log`'s reader before it is written: one registry line per check (lane, kind, owner, ids,
invocation), one line per check run (outcome, cause, arm counts), one line per arm and direction
(`ci/<check>/<suite>::<test>/planted|honest`, with libtest's verdict), one line per arm suite run, one line per
journey run (with the receipt's digest) and one lane line (checks, failed, unavailable, partial).

## Lanes (BD-027.03)

| Lane | Runs | Schedule |
|---|---|---|
| merge | every per-merge check of §47.5 and the `EveryMerge` journeys | every candidate, before the DSR compare-and-swap (§47.6, BD-603) |
| nightly | the batteries: the G-SUB-08 envelope battery, the lab (CG4-01, replay) battery, the G-SUB-101/102 accounting battery; MISSING: G-SUB-09 and the worker batteries (BD-183), G-SUB-100 (BD-606), G-SUB-104 and G-GYM-100 (BD-084) | the local scheduler entry below |
| weekly | LIVE: `check-stack-lock --integrity` and read-only `upstream-audit` (BD-605, G-SUB-105) | the local scheduler entry below |

Each lane runs under RULE 1.1: `timeout 3600` (a lane that does not fit is split, never given a longer limit;
`--lane-timeout` above 3600 is refused), at most 8 threads, 1 to 8 build jobs, and `sbh` first on the heavy lanes.

Registered checks of the merge lane: check-schedule, check-scope, loc, check-contracts, check-layers,
`journey --check-schema --lint`, check-chem-claims, check-slots, check-corpus-licenses, check-non-deletion,
`check-tolerances --base HEAD`, check-closures, check-oracles, check-det-lints, check-cargo-env, check-color,
check-substrate, check-runtime-identity, check-stack-lock, check-licenses, check-journey-coverage, check-ratchet,
check-maturity, plan-check, plan-schedule, bundle-check, check-leads, check-gates, check-durability-horizon,
no-github-actions, web-gates, formula-balance, weighed-recipe, exposure-history, alkane-census, bridge-edges and the journeys.
A §47.5 check that does not exist yet is registered MISSING
with its owning bead and fails every run until it exists. A check created later joins the registry in its own bead.

The merge lane requires the candidate site at `<out-root>/web/out` (FW-68.01). Stage the checked module
in `web/wasm/pkg` and the locked web dependencies in the candidate, then render with `bun run build`
from `web/` using an absolute `OUT_DIR` pointing to that site. Supply the output, module and dependencies
to the CI worker, including when an export omits ignored files. The worker needs Bun, Python 3 and
`b3sum`. The lane checks the clean site and four scratch copies with altered claims, language, priority
wording and module bytes. It requires the expected diagnostic for each change and includes the
revision-bound §56.0 record in the lane log. The source log stays untouched. A missing site fails
the check. Use `--only web-gates` for a partial replay. No site is published.

### Website release (FW-68.02)

Build the merge candidate with `FCHEM_PUBLICATION=1`. The weighing figure then requires a conflict
certificate from the engine for every incompatible reading. Its reviewed JSON includes that setting.
Keep the complete merge log at `ledger/ci/merge.<first 12 characters of HEAD>.jsonl` in the release
checkout. When CI runs elsewhere, return that file unchanged. A preview or a partial CI run cannot
qualify a release.

`bun run deploy` in `web/` enters `planning/tools/web_release.py`. The script checks the revision, lane,
required checks, individual planted and honest results, and four site rejections. It runs the publication
build again. The build checks evidence, landing claims and uses before writing pages. The rendered page
check and the four altered copies must finish, and the fresh site digest must match CI. The Worker and
Wrangler configuration must match the checked revision. Only then can the script start Wrangler.
The receipt records the preflight result. It supplies no evidence of a successful upload.

Run `python3 -IB planning/tools/test_web_release.py` from the repository root and `bun run test` in
`web/` for the omission tests. To check a real merge log without uploading, run
`python3 -IB planning/tools/web_release.py` in a fresh release checkout. This rebuilds `web/out`.
This check trusts the CI log supplied by the release operator. It cannot prevent someone with credentials
from invoking Wrangler directly.

### Chemistry and corpus checks

The three chemistry checks run the complete `formula_cli`, `recipe_cli`, `weighed_feed` and
`exposure_history` integration targets. The journeys step also requires the `journey_e2e` tests
for J-A and J-B output when evidence is withheld or revoked. These tests check software behavior
on illustrative records. They cannot establish material performance.

`alkane-census` runs the `fchem-molgraph` `alkane_census` target (FW-64.01). It enumerates every
acyclic saturated carbon skeleton with 1 to 12 carbons, writes several SMILES spellings of each, and
counts distinct MoleculeIds against OEIS A000602. Its planted arm requires that a branch-erasing
identity fails the count and that a literal-text identity fails invariance. The result covers only
those skeletons. It says nothing about rings, heteroatoms or stereo.
The same check runs `substituted_census` (FW-64.02). One alcohol and one chloride per alkyl group
are counted against A000598, through C12 and C10. Every tetrahedral marking of every C1-C12
skeleton is counted against A000628, with enantiomers apart. The test also recomputes all three
sequences from Pólya's cycle-index counts. Its planted arm requires that dropping stereo marks, or
ignoring the substituent, changes the count. These results cover only those classes and ranges.

`bridge-edges` runs the FW-63 edge tables in `crates/fchem-elements/tests/data/edges.toml` from the
web/wasm bridge's own workspace: `cargo test --manifest-path web/wasm/Cargo.toml --lib edges::`.
Each row goes through the library, the CLI example and the bridge function the browser calls,
compiled natively. Its arms carry libtest's `edges::` names. Its planted arm requires that a row with
a wrong code, colour or answer fails. The browser's own WebAssembly run of the same table is
`web/src/edges.test.ts`, which this lane does not run.

- `check-corpus-licenses` runs on every change under `data/` and on every merge (both through the merge lane), and before every `fchem-pack seal` (a seal proceeds only on the green receipt the check writes; §33.6, G-DATA-06).

### Standalone lock and probe checks (BD-027.18)

Run `cargo metadata --offline --locked --format-version 1` from **each workspace directory** so Cargo
reads its local config. Count distinct roots. The harness and admission smoke names share a directory.
The annex has its own lock. A green main build alone leaves these graphs untested.

For remote tests, start at the repository root and supply the probe config explicitly. For example,

```sh
probe=probes/r003-thermochem  # or probes/r004-abinitio
RCH_REQUIRE_REMOTE=1 cargo test --locked -j 1 --manifest-path "$probe/Cargo.toml" \
  --config "$probe/.cargo/config.toml" --workspace --all-targets --no-fail-fast -- --test-threads=1
```

Use a verified snapshot with the pinned path dependencies under `.deps/`. Include the sibling workspace
manifests and declared targets, both FrankenSim fingerprint inputs (`Cargo.lock` and `constellation.lock`)
and the Rust sources under `asupersync/src/atp/cache/`. For a staged parent containing the snapshot, set
`RCH_CANONICAL_PROJECT_ROOT` to that isolated parent. Keep local caches, evidence, quarantine and credentials
out of the transfer. The probe salt identifies a development build. These tests grant no scientific admission.

## Journeys on every merge (BD-068.01)

The merge lane runs every `EveryMerge` profile against `FCHEM_GIT_REV` using the Git inventory described above.
It reads the previous clean receipt for that profile from `FCHEM_MERGE_BASE` at
`ledger/journeys/<id>/baseline[.<profile>].json`. A missing pointer in that tree means a first run.
The candidate may add `ledger/invalidations/*.event` files. Removing or replacing a prior event fails the comparison.
The target reports every event it accepts or rejects and the baseline it used. A rejected event derives nothing.

The merge writes fresh receipt and log pairs under `<out-root>/ledger/journeys/<id>/` and leaves the baseline
unchanged. A conflicting baseline or event set in the output directory stops the run. The runner checks the exact
revision, bundle, profile, phase, scheduled stages, contexts and the receipt digest in the final log record.
To replay one comparison use `cargo xtask journey run J-B-02 --merge-base "$FCHEM_MERGE_BASE" --out-root "$out" --json`.
Without `--merge-base`, a standalone run reads the output directory's ledger and updates its pointer on a clean run.
For remote checks add `--emit-log` to `cargo xtask ci` to mirror the saved §56.0 lines to stdout alongside their
count and BLAKE3 digest, including on failure.

A journey is red on an integrity failure, a cancelled run, a `Failed`
stage, a stage outcome outside its allowed set that no registered event derives, or a regression; a red journey fails
the merge lane (exit 1) naming the journey and the stage. `Absent` is neither green nor red, and a withdrawal an event
requires is never red (INV-WEDGE-03).

## Nightly and weekly scheduling (no GitHub Actions)

The plan does not fix how the nightly and weekly lanes are scheduled without GitHub Actions [U]. Default: a local
scheduler entry on the operator's machine, in the checkout, that runs the lane through rch (crontab form, local time):

```
0 2 * * * cd <checkout> && FCHEM_GIT_REV=$(git rev-parse HEAD) RCH_ENV_ALLOWLIST=FCHEM_GIT_REV timeout 3600 cargo xtask ci --lane nightly
0 3 * * 0 cd <checkout> && FCHEM_GIT_REV=$(git rev-parse HEAD) RCH_ENV_ALLOWLIST=FCHEM_GIT_REV timeout 3600 cargo xtask ci --lane weekly
```

## No GitHub Actions

No GitHub Actions workflow exists or is relied on, and no file is present under `.github/workflows/` (§47.6 rule 1).
Integration goes through the local DSR qualification and compare-and-swap (BD-603; G-SUB-103). The merge lane's
`no-github-actions` check fails on any entry under `.github/workflows/`, tracked or not.

## ISA matrix (BD-027.04; the input to OPEN-SUB-102)

A recorded lane is an ISA the gate suite runs on through rch. The inventory is the rch worker inventory observed on
2026-12-01 (the single-ISA branch record's observation), given as counts with no worker names.

| ISA | Recorded lanes | Inventory (observed 2026-12-01) | Status |
|---|---|---|---|
| x86_64 | 16 | 16 `x86_64-unknown-linux-gnu` workers with a Rust runtime | live: every gate runs here |
| aarch64 | 0 | 1 `aarch64-apple-darwin` worker with a Rust runtime | not a recorded lane (OPEN-SUB-102) |

Two further workers in the inventory have no Rust runtime and run no gate.

With one recorded ISA the single-ISA branch holds (§45.4; §54.10; ADR-113): no operation claims `cross-isa`, and
CG5-02's cross-ISA arm is deferred, never `PASS` (owner: the operator, OPEN-SUB-102; date: month 2, at the BD-063
decision point; acquisition: an aarch64 rch lane recorded in this table with the CG5-02 goldens run debug and release on
it). The deferred entry is `docs/delivery/SINGLE_ISA_BRANCH.md`. **OPEN-SUB-09**: no GPU in the fleet; no lane, check or
gate assumes one.

## What a green run does NOT prove

A check that ran proves only that it ran on this candidate and passed; it says nothing about what the check cannot
see (each check's own NOT-checked list). The registered arms are the arms CI shows, not every arm a check needs. A run
on a local machine is not the rch ISA matrix. A green journey is not a passed exit or a scientific verdict
(INV-WEDGE-04, INV-WEDGE-06).

---

## Integration repository, mirror policy & `OPEN-SUB-12` (`BD-003.01`, `ADR-124`)

Under **`ADR-124`** (accepted 2026-12-09T04:17:14Z under explicit `AGENTS.md` Rule-0 owner delegation; `custody: cooperative`; revocable by owner at any time), **`BD-003.01` selects Option A**:

- **Canonical branch policy (`AGENTS.md` Rule 5 owner override):** All development runs directly on `main` in `/Users/jemanuel/projects/franken_chemistry` (`/dp/franken_chemistry`) with **zero git worktrees** (`git worktree list --porcelain` shows only the primary checkout) and no detached development HEAD. Local `main` is kept synchronized with `origin/main` and mirrored to local `master` and `origin/master`.
- **No external bare authority clone (Option A amendment to §47.6 rule 3):** Rather than detaching the checkout against a separate bare repository, hermetic DSR qualification builds from a **clean exported candidate snapshot** (`git archive` / clean checkout created inside the DSR runner) so reproducibility invariants stay intact without a bare authority repo.
- **Publication & never-forced divergence rule:** `origin` is never force-pushed (`AGENTS.md` Rule 5 / §47.6 rule 5). Any rejected non-fast-forward push is recorded as a mirror divergence in the merge log below and resolved strictly by fast-forward / non-destructive integration.
- **`OPEN-SUB-12` (CI host and git remote):** CI runs on the owner's host through the `rch` shim directly under DSR (never GitHub Actions; DSR remote hosting stays `[U]` until `BD-603` executes it once).

## Merge definition, interim operator CAS & hooks rule (`BD-003.02`, `ADR-103`)

- **Merge definition:** A merge is an advance of `main` only after the one CI command (`cargo xtask ci --lane merge`, or the week-1 checks prior to `BD-017`) passes on the exact candidate revision (or its scoped verified gates under explicit Rule-0 direction), with each run's command and log BLAKE3 digest recorded in the merge log table below.
- **`xtask integrate` (`BD-603.11`; plan §47.6 rule 3):** the target is a clean checkout of `main` whose `master` matches it. No clone or worktree may stand in for the shared checkout (`AGENTS.md`, owner ruling of 2026-12-22), and it normally holds other agents' uncommitted files. So this runs during a freeze, when `git status --porcelain=v1 --untracked-files=all` prints nothing:
  1. Qualify the tip `<old>` where it is, on `main`: `TMPDIR=<a directory under the projects folder> cargo xtask dsr-qualify <old> --repo . --base <last merged commit> --site <web/out built from it> --out-dir <run>`. It runs the merge lane in an export with a read-only Git directory, copies of the clones `upstream.lock` pins, that site and the packages `web/bun.lock` pins. It writes `qualification.json` with the lane's output and `ledger/` beside it. rch refuses a project outside the projects folder, which is why `TMPDIR` matters.

     A pinned clone that is absent from `.deps/` refuses (`dsr/pinned-clone-missing`), and so does a candidate whose `rust-toolchain.toml` asks for another toolchain than the policy (`dsr/toolchain-mismatch`). The lane gets the caller's `PATH`, home, scratch, `RCH_*` and job-count variables and no others, because the receipt would not show them. In a traced run a connection to another machine counts as an undeclared read. A datagram sent without connecting first is not seen.

     `--policy <file>` names the installed policy, which lies outside the repository. Its `verifier_digest` is the BLAKE3 of the installed `xtask` binary, so run that binary itself here and in step 3: another one is refused (`dsr/verifier-not-installed`), and `cargo xtask` would build another one. After an upgrade give `--policy` once per version, oldest first. A version that its predecessor did not approve is refused. Without `--policy` both commands use the policy compiled into the binary, and the receipt's `writer_authority_id` shows it.

     For the run that DSR hosts (`BD-603.06`), put this entry in a file of its own, outside the repository. DSR keeps a copy of its whole config beside the receipt, so do not use a `repos.yaml` that lists other projects.

     ```yaml
     tools:
       franken_chemistry:
         required_checks:
           - test -z "$(git status --porcelain=v1 --untracked-files=all --ignore-submodules=none)" && "${FCHEM_XTASK:?}" dsr-qualify "$(git rev-parse HEAD)" --repo . --base "${FCHEM_MERGE_BASE:?}" --site "${FCHEM_SITE:?}" --policy "${FCHEM_POLICY:?}" --on-worker --out-dir "$DSR_QUALITY_RUN_DIR"
     ```

     Set `FCHEM_XTASK` to the installed `xtask` binary and `FCHEM_POLICY` to the policy that names it, and use both for step 3 too.
     `--on-worker` submits the merge lane as a single remote job. The runner waits up to 12 hours for admission.
     It retries only after an explicit refusal before execution and confirmation that any named job has ended.
     An unknown outcome stops the run. The receipt records that no read trace was taken.

     The worker must return a fresh `ledger/ci/merge.<rev12>.jsonl`. The last line must report a full
     `ci/lane/merge` pass for the exact candidate, with no failed or unavailable checks. A partial run can
     report `PASS` for its selected checks and still cannot qualify a merge.

     With those four variables and `TMPDIR` set, `DSR_REPOS_FILE=<that file> DSR_QUALITY_LOG_DIR=<outside the repository> dsr quality --tool franken_chemistry --work-dir . --check-timeout 50400` (by default DSR stops a check after an hour) leaves `receipt.json` beside `qualification.json`. Step 3 then also takes `--dsr-receipt <run>/receipt.json`.
  2. File both receipts, but not the logs or DSR's config copy, in a commit `<new>` on top of it that touches only `docs/delivery/dsr/`, built with a separate index (`GIT_INDEX_FILE`, `git write-tree`, `git commit-tree`) so that `main` does not move yet. A commit that changes anything else has another input digest and is refused as `dsr/stale-receipt`.
  3. `cargo xtask integrate <new> --repo . --receipt <run>/qualification.json --expected-base <old> --check` reports any refusal and writes no ref. The same command without `--check` advances `main`, `master` and `refs/fchem/qualified/main` together and updates the files. It reads the receipt from `<run>` and refuses one inside the repository, because that one could have come with the candidate. It also refuses a receipt whose commit, tree or lockfile digests are not the candidate's, or whose kept output `qualification-<n>.log` is missing or altered.
  4. Push without force to `origin main` and `origin master`. A rejected push means the base moved: record it, then qualify again on the new base.
  - `reads_observed: false` in its output means the qualification saw no read trace, so it is not hermetic (§47.6 rule 2).
  - `dsr/checkout-left-behind` is the one failure after the refs have moved. Run the `git read-tree` command it prints before committing anything.
- **Interim operator compare-and-swap (CAS) procedure (until the first real `xtask integrate`, `BD-603.09`):**
  1. Verify independent controls and required checks on the exact candidate commit `<new>`.
  2. Advance the ref exclusively with an expected-old-value compare-and-swap:
     ```sh
     git update-ref refs/heads/main <new> <expected-old>
     ```
     A stale `<expected-old>` fails fail-closed with exit code `128` (verified in `docs/delivery/BD-003/log.jsonl` under `merge-rule/stale-base-cas`).
  3. Mirror the verified commit to local `master` (`git update-ref refs/heads/master <new> <expected-old-master>`) and push non-force to `origin main` and `origin master`.
- **Hooks rule (§47.6 rule 4):** Any Git hooks live under `.githooks/` (installed via `git config core.hooksPath .githooks`; none currently required) and are **developer conveniences only, never an authority boundary**. A checked-in `pre-push` hook does **not** run on a local `git merge --ff-only` (reproduced in scratch repo; logged under `merge-rule/pre-push-bypass-ff`), and a same-user agent can bypass client hooks. No file exists under `.github/workflows/`.

## Merge log (`BD-003.02`)

| Date (UTC) | Candidate rev | Command | Log / Receipt BLAKE3 | Note |
|---|---|---|---|---|
| 2026-12-09 | `832d09651ce74c7d398cbfd716d268e52a01e090` | `BD-003.01` + `BD-003.02` Option-A controls & `xtask` verification | See `docs/delivery/BD-003/log.jsonl` | Baseline pre-ADR-124 HEAD |
| 2026-12-09 | `ac4612180a41def1b3e0403b757bae8fefb7c033` | 6 logical commits (`c557373..ee0e595`) + non-destructive merge of `origin/main` (`17a5e1a`) + CAS mirror `master` & push `origin`; verified via `j-30145091876159707`, `j-30145091876159750`, `j-30145091876159778` | `docs/delivery/BD-008/bd_008_02_log.jsonl` (`b3:89afa2f1ac0b…`), `docs/delivery/BD-008/log.jsonl` (`b3:5a67ce9c3b3c…`), see `docs/delivery/FW-50/CLOSEOUT_RECEIPT.md` | First `ADR-124` Option-A publication + `FW-50.05` 4 sealed CC-BY-4.0 packs + `BD-008` close-out (`0` deletions) |
