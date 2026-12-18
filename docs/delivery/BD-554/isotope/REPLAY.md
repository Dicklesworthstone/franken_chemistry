# Replaying the isotope study

Use the pinned inputs for audit. Any later run on these now-visible targets is a replay.
Keep all downloaded bytes, extracted values and the HTML reader outside git on private
storage. The NIST material is quarantined. These files are a standalone research example
and add no build dependencies to FrankenChemistry.

Use an empty directory on the build SSD with `blind/` and `quarantine/`.
Set `C` to the absolute directory containing this file. The experiment used Bun,
the existing Rust WASM in `web/wasm/pkg`, Python 3.13, PySCF 2.15.0, NumPy 2.5.5,
SciPy 1.18.1 and RDKit 2026.9.3. Use one thread per process and SSD-backed temporary
storage. Keep assertions enabled. The scripts abort on malformed input or a mismatched
digest. Use fresh filenames to preserve the original evidence.

```sh
set -eC
export TMPDIR="$PWD" PYSCF_TMPDIR="$PWD" PYSCF_MAX_MEMORY=1800
export OPENBLAS_NUM_THREADS=1 BLIS_NUM_THREADS=1 MKL_NUM_THREADS=1 OMP_NUM_THREADS=1
export VECLIB_MAXIMUM_THREADS=1 NUMEXPR_NUM_THREADS=1
bun "$C/graphs.ts" > blind/graphs.json
bun "$C/swap.ts" < blind/graphs.json
cd blind
for n in formaldehyde acetaldehyde acetone butanone methyl_formate ethyl_formate \
  methyl_acetate methyl_propionate dimethyl_carbonate vinyl acetate water
do
  python -IB "$C/modes.py" "$n" > "$n.0.json"
done
python -IB "$C/retry.py" ethyl_acetate 0
python -IB "$C/retry.py" glycolate 0
python -IB "$C/retry.py" reporter 0
python -IB "$C/retry.py" reporter 1
python -IB "$C/anharmonic.py" formaldehyde acetaldehyde acetone butanone methyl_formate \
  ethyl_formate methyl_acetate ethyl_acetate methyl_propionate dimethyl_carbonate
```

The four retries above reproduce the successful optimizer paths. To examine the original
failures, run `modes.py NAME RANK` separately. The [early lock](isotope.sha256) also
covers `blind/shift.json`, the formaldehyde prediction made before the two ν₂ origins
were consulted. Its four fields are `normal`, `heavy`, `shift` and `diatomic` in cm⁻¹.
The latter is the parent frequency times one minus the square root of the ratio of
light to heavy C=O reduced masses. Preserve this input when replaying the original.

```sh
# For a fresh calculation only, create the shift file once before predict.py.
python -IB - "$C" <<'PY'
import json, math, sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import modes
r = json.loads(Path("formaldehyde.0.json").read_bytes())
light, = modes.spectrum(r)["frequencies"]
heavy, = modes.spectrum(r, 0)["frequencies"]
o = modes.MASS["O"]
null = light * (1 - math.sqrt((1/modes.C13+1/o)/(1/12+1/o)))
with Path("shift.json").open("x") as out:
    print(json.dumps(dict(normal=light, heavy=heavy, shift=light-heavy, diatomic=null), sort_keys=True), file=out)
PY
python -IB "$C/predict.py" > forecast.json
python -IB "$C/rotor.py" > rotors.json
python -IB "$C/tracer.py" > tracer.json
python -IB "$C/energy_check.py" water.0 acetate.0 glycolate.0 acetaldehyde.0 vinyl.0 reporter.0 reporter.1
python -IB "$C/energy_check.py"
python -IB "$C/curvature.py" methyl_acetate.0 ethyl_formate.0 reporter.0 reporter.1
python -IB "$C/mixing.py" 0
python -IB "$C/mixing.py" 1
python -IB "$C/dipole.py" 0 > intensity0.json
python -IB "$C/dipole.py" 1 > intensity1.json
cd ..
```

The NIST WebBook files are `quarantine/NAME.0.jdx` from
`https://webbook.nist.gov/cgi/cbook.cgi?JCAMP=CNUMBER&Index=0&Type=IR`,
with the hyphen-free registry numbers in [score.py](score.py). Use the exact private
snapshots for re-scoring. Even changes to WebBook headers or floating-point differences
in regenerated Hessians may invalidate checksums. Do not replace an old digest to make
a new calculation match. The original locks cover inputs and predictions, not laboratory
custody or prior exposure outside this run.

For the rotor score, use the same numbers excluding formaldehyde and store the
CCCBDB pages from `https://cccbdb.nist.gov/exp2x.asp?casno=NUMBER&charge=0`
as `quarantine/NAME.abc.html`. [rotors.sha256](rotors.sha256) is a post-reveal
snapshot manifest. The original run is in the private SSD scratch directory
`fchem-isotope.dmYFExKY`. From its root the following are read-only checks
apart from the optional HTML generation.

```sh
digest=b80633809848fb3011c3cfdbd5cb721f57071f60b98cb9f561be02c9a4c68990
python -IB "$C/check.py" "$digest"
python -IB "$C/score.py" "$digest"
python -IB "$C/rotor_score.py" "$digest"
# Only if report.html does not already exist
python -IB "$C/view.py" "$digest"
```
