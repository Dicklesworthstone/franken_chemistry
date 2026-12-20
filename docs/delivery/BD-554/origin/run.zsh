#!/bin/zsh
# From the checkout root. Use an existing PySCF environment. No reference-data files are read.
set -euo pipefail
setopt noclobber
: "${BUILD_SSD:?set BUILD_SSD to the build volume}"
here=${0:A:h}
py=${FCHEM_QM_PYTHON:-python3}
TMPDIR="$(mktemp -d "$BUILD_SSD/scratch/phase-origin.XXXXXXXX")"
export TMPDIR
export PYSCF_TMPDIR="$TMPDIR" PYSCF_MAX_MEMORY=1100
export OPENBLAS_NUM_THREADS=1 BLIS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
export NUMEXPR_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 RAYON_NUM_THREADS=1
echo "Output directory $TMPDIR" >&2
rch exec -- "$py" -IB -c 'import pyscf,numpy,scipy; print(pyscf.__version__,numpy.__version__,scipy.__version__)' >&2
rch exec -- bun "$here/molecule.ts" "$@" > "$TMPDIR/graph.json"
surfaces=()
for grid in primary angular basis; do
    output="$TMPDIR/$grid.cp.json"
    rch exec -- "$py" -IB "$here/surface.py" "$TMPDIR/graph.json" "$output" --grid "$grid" --workers 3
    surfaces+=("$output")
done
rch exec -- "$py" -IB "$here/check.py" "${surfaces[@]}"
rch exec -- "$py" -IB "$here/forecast.py" "${surfaces[@]}" > "$TMPDIR/forecast.json"
cat "$TMPDIR/forecast.json"
