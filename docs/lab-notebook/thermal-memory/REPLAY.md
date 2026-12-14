# Replaying the thermal-memory experiments

These outcomes have already been exposed. The two freezes cover their respective computations.
The interactive reader, compiler check, uncertainty diagnostics and comparison with the 2013
experiment came afterward. A new blind study needs new data and independent custody.

| Before reveal | SHA-256 | Record |
|---|---|---|
| [First lock](lock.json) | `9012ffa23671a013546a179ae7b51397726932e078ad2c182c379bbeb2ca1f45` | fc-bd-001-5h7ga comment 1105, 2026-12-14 21:01:54 UTC |
| [Second lock](transfer-lock.json) | `523d824d70aa3684701cc17d4b1b28443e6aeb705bbf0fd007872ebea0e3ce6c` | comment 1106, 21:06:05 UTC |

Inputs were selected through ThermoML identifiers and structural metadata. The first calculation
used [pure-property and composition extraction](mask.py) and [the inverse design](design.py).
The second used [a different allowlist](transfer_mask.py) to limit new pure-pressure measurements.
The scoring processes verify digests, regenerate the mask and recompute forecasts before joining
to mixture outcomes. Group numbers are ThermoML data-set IDs, rows start at zero within each set.
Hashes identify local bytes. They do not establish a trusted timestamp or exclude prior knowledge.

## Repeat both scores

Run from the repository root using a fresh directory on the build SSD. The six source payloads
and masks stay in its quarantine directory. Use the same source bytes as the original run.
Any change including JSON reordering or a platform-dependent floating-point difference can cause
an exact replay to refuse. Do not replace a lock to make a comparison pass. The recorded run
used Python 3.15 on arm64 macOS with assertions enabled.

```sh
set -e
D="$PWD/docs/lab-notebook/thermal-memory"
S=$(mktemp -d "${BUILD_SSD:?}/scratch/fchem-replay.XXXXXXXX")
mkdir "$S/quarantine"
(
  cd "$S"
  python3 -IB "$D/../pressure/intake.py" \
    10.1016/j.fluid.2014.01.004 10.1016/j.tca.2016.02.008 10.1016/j.fluid.2019.05.020 \
    10.1016/j.tca.2014.05.022 10.1021/acs.jced.5b00330 10.1016/j.tca.2017.03.015
  python3 -IB "$D/replay.py"
)
node "$D/check.cjs"
```

If the original files are already in a fresh scratch directory's quarantine folder, skip intake.
[Replay](replay.py) verifies nine generated outputs byte for byte. Outputs and masks use exclusive
creation. The browser check exercises 19,291 model states offline. It needs neither source data
nor a compiler. All grid entries are predicted residual masses rounded to 0.0001 g for display.

## Exercise the actual recipe compiler

In the same shell, after scoring, use the project's plain Cargo shim on an x86-64 Linux worker.
Keep build products on the SSD. Only the successful recipe JSON from stdout is used.

```sh
export RCH_REQUIRE_REMOTE=1 RCH_BUILD_SLOTS=1 CARGO_BUILD_JOBS=1
for state in split pooled
do
  export CARGO_TARGET_DIR=$(mktemp -d "$BUILD_SSD/build/rch-target/fchem-thermal.XXXXXXXX")
  cargo run --locked -j 1 --target x86_64-unknown-linux-gnu -p fchem-formulation --example recipe -- \
    "docs/lab-notebook/thermal-memory/$state.toml" > "$S/$state.json"
done
(
  cd "$S"
  python3 -IB "$D/routes.py" split.json pooled.json
  cmp routes.json "$D/routes.json"
)
```

The native runs used the recipe code at 2d243963bb6ce0fa61c151bff075e4470b2266d1 with the two
new TOML inputs. Remote jobs 30152259505491781 (split) and 30152259505491764 (pooled)
finished with exit 0 and terminal acknowledgement. An earlier host-target mismatch rejected artifact
transfer and an earlier split invocation timed out. Neither was counted as a successful run.

The check requires identical formulation identity, different route and candidate identities, exact
gram commands and matching document BLAKE3. It passes the issued compartments to the existing
phase model and verifies its 32 °C liquid mass and latent contribution against the pre-reveal
calculations. The inputs are illustrative commands. No measured specimen or synthesis is implied.
