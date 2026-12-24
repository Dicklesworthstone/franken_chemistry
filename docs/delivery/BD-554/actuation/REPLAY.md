# Replaying the quiet-muscles calculations

**FrankenChemistry · BD-554 · fc-bd-001-w55pw · RS-20261224-quiet-muscles**

[Study overview](README.md) · [15-view workbench](workbench.html) ·
[Compression and release explorer](compression.html) · [Original material slate](PORTFOLIO.md) ·
[Campaign assumptions](CAMPAIGN.md)

The archive contains **225 questions in 112 result files**. Of 1,206 coded conditions,
995 held and 211 missed. This is a record of sequential predictions, sensitivities,
controls and exposed examples. The conditions are dependent and differ in difficulty.
Their fraction is **not** an estimate of reliability. Q7 used a signed ratio.
Using magnitude would change that one condition from a hit to a miss.
[Both interpretations and the work calculation](MOLECULES.md) remain available.

A successful replay means the computation reproduces those misses as well as the
hits. Every output here is **Estimated**, with no admission or grants. Nothing
writes to the measured corpus. No result certifies a physical material, acoustic
performance, electrical safety or useful lifetime.

## Start from the repository root

Use a Python environment with NumPy 2 and SciPy. The latest checks used
Python 3.15.0, NumPy 2.5.4 and SciPy 1.18.1. No downloads or input regeneration
are needed. Use the repository's resource limits and keep build scratch on the SSD.

```sh
D=docs/delivery/BD-554/actuation
rch exec -- python3 -IB -Werror "$D/check.py" --receipts-only --brief
rch exec -- python3 -IB -Werror "$D/check.py" -j 3
```

- **Inventory only.** [check.py](check.py) reads each saved result once, rejects
  duplicate keys and nonfinite numbers, checks the study identity and authority
  fields, hashes the declared local inputs and requires one ordered, nonempty
  Boolean score map per question. It also checks the saved arm comparison.
  The [forecast link record](#forecast-links) covers the four portable copies.
  This catches changed inputs. The hashes live alongside the calculations and
  cannot authenticate their origin or establish independence.
- **Recompute.** The second command recomputes every listed reduction, including
  the early [Q1–13 replay](replay.py). A worker reads fixed local inputs. With
  multiple workers, completion messages can arrive out of order. Scores print
  in question order, including the names of missed conditions. Use `--brief`
  for totals. One worker is the default. The maximum is five with single-threaded
  numerical libraries. Keep the total elapsed budget, including retries, within
  the repository limit. A timeout leaves that replay incomplete.
- **Compare.** [replay.py](replay.py) uses 12 significant digits for the canonical
  floating output. It requires the same keys, sequence lengths, strings, integer
  and Boolean results. Floating comparisons use 2 × 10⁻⁸ absolute or 2 × 10⁻⁶
  relative tolerance. Individual calculations have additional decision, event
  and convergence tests. An input or numerical mismatch stops the comparison.
  Keep the original reference and inspect the first difference.

To check just the frame, constitutive, pulse and repeated-contact work, run each
of the following from the same directory. The default compares with the saved file.
Where supported, `--write` creates a new file exclusively. A new output cannot
serve as its own independent forecast.

```sh
rch exec -- python3 -IB -Werror "$D/frame_test.py"
rch exec -- python3 -IB -Werror "$D/buckling.py"
rch exec -- python3 -IB -Werror "$D/compression_study.py"
rch exec -- python3 -IB -Werror "$D/pulse_study.py"
rch exec -- python3 -IB -Werror "$D/train_study.py"
```

To explore new bounded inputs, see the [stress interval calculator](COMPRESSION.md#try-an-interval)
and the [sampled-gap diagnostic](RELEASE_WINDOW.md). For full commands use the
[two-body trace reader](CONTACT.md#read-a-command-through-shutdown) and
[matched power ledgers](POWER.md#compare-your-own-matched-commands).
The [cycle ledger](cycle.py) and [signed film sweep](COUPON.md#start-from-reversal-traces) have their own
input conventions. Do not combine readings across specimens or change the
reference area without an explicit conversion. The
[polar order reader](JUNCTIONS.md#can-the-observations-clear-the-inventory-threshold)
compares a signed population with the saved junction inventories and a moving electrode.
Use the [dry overlap reader](CONTACT.md#test-both-directions-of-transfer) to check a
60 s hold, registration and transfer back to a second support.
[Check a dry interface cycle](PORTFOLIO.md#read-a-dry-interface-cycle) for counterelectrode
closure, slow return, finite heat supply and residual traction after joint controls.

## Tests and standalone pages

```sh
rch exec -- python3 -IB -Werror "$D/../test_actuation.py"
rch exec -- python3 -IB -Werror "$D/../test_actuation_mechanics.py"
rch exec -- python3 -IB -Werror "$D/../test_actuation_readout.py"
rch exec -- python3 -IB -Werror "$D/../test_actuation_material.py"
rch exec -- python3 -IB -Werror "$D/workbench.py" --check
rch exec -- python3 -IB -Werror "$D/compression_view.py" --check
rch exec -- node "$D/test_workbench.mjs"
rch exec -- node "$D/test_workbench.mjs" --webkit
rch exec -- node "$D/test_compression.mjs"
rch exec -- node "$D/test_compression.mjs" --webkit
```

The [original tests](../test_actuation.py) cover energy signs, cancellation,
contact and molecular controls, failure cases and the result inventory.
The [mechanics tests](../test_actuation_mechanics.py) add independent plate quadrature,
box-constraint vertices, stress and load roots, fixed-step branch-stress integration
and a wide-gap double strike despite positive post-cutoff clearance. They also
check the continuous gap bounds against linear programs and challenge source
comparisons with changed claims, changed samples and inconsistent builds.
The suite runner [discovers both files](../../../../planning/tools/check_research_suite.py)
in its default offline set.

The two generators compare the standalone pages byte for byte with their templates
and current inputs. Opening the pages requires no server. Browser tests use Node,
the [web workspace](../../../../web/package.json)'s Playwright Core, installed Chrome
and Playwright WebKit. The scripts run offline at 320, 375, 820 and 1,320 pixels,
exercise controls and inspect charts, errors and requests. The plots sample the
saved curves. Decisions use the numerical calculation at its own resolution.

## Where each input comes from

1. **Graph identity.** [identities.ts](identities.ts) uses the
   [Rust WebAssembly engine](../../../../web/wasm/src/lib.rs) to confirm the
   formula and round-trip canonical graph before electronic calculations.
   The saved identities establish which probe was modeled. A graph supplies no
   evidence for orientation, phase, mechanics or synthesis.
2. **Computational inputs.** [Electronic](electronic.py) and [packing](packing.py)
   calculations and the separate scan programs produce local inputs. Their method
   and restraint choices are discussed in the linked reports. Offline replay
   does not rerun electronic structure jobs or retrieve publications. The
   original scans can require RDKit, PySCF and extra scratch space.
3. **Chemistry controls.** [matrix.py](matrix.py) compares an illustrative phase
   calculation with the Rust annex. [host.py](host.py) and [pull.py](pull.py)
   record separate host and probe-tack controls. [tasks.py](tasks.py) uses the
   [dry network model](../reversible.py). [compression_pulse.py](compression_pulse.py)
   uses the [FW-82 relaxation response](../../FW-82/dma.py). Illustrative host inputs
   do not become properties of the proposed molecules.
4. **Mechanical transfer.** [bridge.py](bridge.py) and [arm_bridge.py](arm_bridge.py)
   check a single-frequency mechanical equivalent and a supported transfer in
   FrankenSim. The native runs supply [fixture](fixture.json) and [arm](arm.json)
   records. The offline replay checks the reductions and stored records. The
   nonlinear pad calculations in Q219–225 run in Python.

## What the Rust workspace can establish

The [formula parser](../../../../crates/fchem-formula/src/lib.rs) preserves isotope
counts and net charge. The [graph](../../../../crates/fchem-molgraph/src/lib.rs)
adds connectivity. A [polymer specification](../../../../crates/fchem-polymer/src/lib.rs)
also needs its architecture and distribution. Specifying a
[recipe and process route](../../../../crates/fchem-formulation/src/lib.rs) gives
a design. A [specimen](../../../../crates/fchem-specimen/src/lib.rs) binds it to
a lot or a simulation, geometry and history. A simulated trace cannot become
a measured observation by changing its label.

The [claim](../../../../crates/fchem-claim/src/claim/mod.rs) records origin,
evidence and scope. The [verifier](../../../../crates/fchem-admit/src/lib.rs)
can recompute model-free enclosures. At M0 the
[evidence path](../../../../crates/fchem-admit/src/verifier/evidence.rs)
refuses observation admission and promotion. The
[runtime](../../../../crates/fchem-runtime/src/lib.rs) bounds product runs.
The [journey runner](../../../../xtask/src/journey/run.rs) runs the
[verification drivers](../../../../crates/fchem-vv/src/lib.rs) on data bundles.
The Python work here is separate research. It writes no product receipt
and adds nothing to the [sealed packs](../../../../crates/fchem-packs/src/lib.rs).

## Rechecking the local engines

The optional [source check](check_sources.py) uses Bun with package installation
disabled and the existing `web/wasm/pkg/engine.wasm`. It can also compare
fresh output from the [staged chemistry CLI](../../../../annex/fchem-cli/src/lib.rs)
in `annex/target/release/fchem` and from the sibling FrankenSim checkout.
These checks require the specified local executables. The offline replay above
requires neither of them.

For molecular graphs alone, run the first command. For the native checks,
use a fresh SSD directory, leave the reference files in place and run only
the sections whose executables are present. Each optional flag can be used alone.

```sh
rch exec -- python3 -IB -Werror "$D/check_sources.py"

OUT=$(mktemp -d "${BUILD_SSD:?}/scratch/fchem-pad-sources-XXXXXXXX")
export RAYON_NUM_THREADS=1
rch exec -- python3 -IB -Werror "$D/matrix.py" "$OUT/phase.json"
rch exec -- python3 -IB -Werror "$D/host.py" "$OUT/host.json"
rch exec -- python3 -IB -Werror "$D/pull.py" "$OUT/pulls.json"

rch exec -- python3 -IB -Werror "$D/bridge.py" ../frankensim "$OUT/fixture"
rch exec -- python3 -IB -Werror "$D/arm_bridge.py" ../frankensim "$OUT/arm"
rch exec -- python3 -IB -Werror "$D/check_sources.py" --chemistry "$OUT" --simulator "$OUT"
```

On 24 December 2026 the following comparisons held.

- **Molecules.** All 11 inventories matched byte for byte. The 49 entries
  contained 48 distinct molecular identities. The WASM digest is part of
  [each inventory](identities.json).
- **Chemistry.** All 17 calls matched on every field except executable SHA-256
  and Git revision. The archive used `b8f701f0`, the local executable reported
  `557de92f`. Neither comparison identifies a fresh build of the current tree.
  The check includes two phase cases, one graph, six cure cases, one thermal
  calculation, six tack traces and the [refused product request](pulls.json).
  Any change in inputs, answers, refusal or scope fails the comparison.
- **FrankenSim.** Use `target/debug/frankensim` and the material pack named in
  [bridge.py](bridge.py). The executable reported a dirty build at `0ebab228`.
  The fixture result matched byte for byte. Both arm traces matched on all
  4,001 and 8,001 samples. Their raw hashes differed because each output embeds
  the absolute path of its scene. Comparing against the original raw files
  confirmed that substituting that one path reproduced each original byte stream.
  The checker verifies the new raw hash, scene path and scene hash, then compares
  a digest of every other field in sorted, compact JSON. It reports raw-file
  equality separately. The original raw files stay outside the repository.

Retain the scan files with the study. For instance, the isomer, cap, tripod,
axial and transfer scans supply fixed electronic or geometric inputs to the
reductions. A digest alone cannot regenerate a floating-point trajectory.
[viewer_crystal.json](viewer_crystal.json) is itself a comparison reference.

## Forecast links

**GOLDEN-CHANGE review, 24 December 2026.** Five private link destinations in
the [shoulder](SHOULDER_FORECAST.md), [annulus](ANNULUS_FORECAST.md),
[compression](COMPRESSION_FORECAST.md) and [pulse](PULSE_FORECAST.md)
forecasts now point to the [local campaign guide](CAMPAIGN.md). A byte
comparison with just those destinations removed found no other difference
in the four forecasts. All 174 JSON, JSONL, CSV and FSIM files retained
their original bytes. No score, tolerance or scientific input was revised.

The five archived results that directly cite these notes retain their
original hashes. [replay.py](replay.py) records one pair of SHA-256 values
per forecast, keyed by filename. For comparison it checks the original
digest in the archived result and expects the public digest in the replay.
The inventory checks the actual public file. A fresh calculation always
hashes the file it reads. A changed digest on either side fails the check.
This keeps the original records readable without access to private notes.

## Question register

Each row links the interpretation to the numbers. For an individual question,
find its module in [STUDIES](check.py), inspect the corresponding JSON key
and its `score`, then follow `inputs` to the dated forecast and prerequisite
records. Some modules cover several questions.

| Questions | Held / coded | What changed the decision |
|---|---:|---|
| 1–29 | 124 / 137 | [Molecular motion](MOLECULES.md), [contact, grip and transfer](CONTACT.md), [alternatives](PORTFOLIO.md) |
| 30–52 | 109 / 135 | [Polar shear, lag, leakage and mounting at rest](POLAR.md) |
| 53–54 | 13 / 13 | [Signed response and cancellation on one film](COUPON.md) |
| 55–64 | 50 / 62 | [Junction restraints](JUNCTIONS.md) and [matched dielectric control](POWER.md) |
| 65–69 | 26 / 30 | [Collective and independent sites](DOMAINS.md) |
| 70–78 | 46 / 54 | [Order and tilt](ORDER.md) |
| 79–87 | 36 / 54 | [Three-dimensional packing](PACKING.md) |
| 88–93 | 35 / 36 | [Opposite dipoles with additive shear](PAIRS.md) |
| 94–98 | 25 / 30 | [Rotation under mechanical restraint](GUIDES.md) |
| 99–107 | 33 / 54 | [Molecular shapes and attachments](SHAPES.md) |
| 108–113 | 32 / 36 | [Three-point attachment and electronic check](NEAR.md) |
| 114–116 | 15 / 18 | [Alignment and work](FACES.md) |
| 117–126 | 50 / 60 | [Cage attachments](CAGE.md) |
| 127–136 | 48 / 51 | [Stiff feet and mobile supports](SUPPORTS.md) |
| 137–148 | 47 / 55 | [Pivot and interfacial slip](PIVOT.md) |
| 149–156 | 32 / 39 | [Axial dipole probes](AXIAL.md) |
| 157–163 | 28 / 32 | [Finite surfaces and sliding](SURFACE.md) |
| 164–167 | 16 / 20 | [Crystal stress and prestress](CRYSTAL.md) |
| 168–175 | 28 / 40 | [Supported CN neighborhoods](NEIGHBORS.md) |
| 176–179 | 18 / 20 | [Longer travel and stress cancellation](CENTER.md) |
| 180–187 | 26 / 40 | [Free cells and polarity](FREE.md) |
| 188–195 | 29 / 40 | [Competing packings and vibrations](COMPETITION.md) |
| 196–199 | 17 / 20 | [Direct crystal actuation](PIEZO.md) |
| 200–203 | 16 / 20 | [Repeated two-level touch](TAPS.md) |
| 204–207 | 16 / 20 | [Loss and hidden electrical state](DEBIT.md) |
| 208–214 | 31 / 35 | [Frame, transverse instability and prestretch](FRAME.md) |
| 215–218 | 20 / 20 | [Static identifiability and a target measurement](COMPRESSION.md) |
| 219–222 | 17 / 20 | [Same 10 Hz modulus, different release](PULSE.md) |
| 223–225 | 12 / 15 | [Twelve consecutive commands and the cost of clearance](TRAIN.md) |

## Physical work remains open

The computational study is tracked in `fc-bd-001-w55pw`. The unresolved experiments
have their own records. Use `br show` with the corresponding ID.

| Question to test on physical evidence | Follow-up |
|---|---|
| Signed film response and a matched ordinary film | `fc-bd-001-hp4g3` |
| Recovered energy, leakage and heat | `fc-bd-001-0z4o1` |
| Same mounting, approach, late contact and adhesion | `fc-bd-001-gzynv` |
| Restraints and polar order | `fc-bd-001-35mkl` |
| Creep, alignment and supported handoff | `fc-bd-001-r5503` |
| Thermal and transport alternatives | `fc-bd-001-4r2xw` |

For the ordinary film, carry the target-compression and repeated-gap comparisons
into the matched-film and contact experiments. Keep every measured input separate
from the simulated witnesses. No stage of this replay requires a physical drive.
