"""Estimate carbonyl isotope placement from one SMILES. No experimental files or fit parameters."""
from concurrent.futures import ProcessPoolExecutor
from hashlib import sha256
import json
from math import isfinite
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
CODE = "FCHEM-RUNG-OUT-OF-DOMAIN"
METHOD = "gas PBE/def2-SVP, density fitting, grid 1, fixed-grid Hessian and responsive two-mode check"


def issue(smiles):
    proc = subprocess.run(["bun", str(HERE / "sites.ts"), smiles], check=False,
                          capture_output=True, timeout=30)
    if proc.returncode not in (0, 2) or not proc.stdout:
        raise RuntimeError("Could not run Bun and the prebuilt FrankenChemistry WASM")
    try:
        result = json.loads(proc.stdout)
    except json.JSONDecodeError as exc:
        raise ValueError("Failed to decode the Rust graph response") from exc
    if (proc.returncode == 2) != ("refusal" in result):
        raise ValueError("Graph response and status disagree")
    return result


def check_geometry(graph, record):
    """Check connectivity after optimization, including potential proton transfer."""
    import numpy as np
    from rdkit import Chem
    from rdkit.Chem import rdDetermineBonds
    import modes
    mol = modes.molecule(graph)
    if record["symbols"] != [a.GetSymbol() for a in mol.GetAtoms()]:
        raise ValueError("Atom order changed")
    coords = np.asarray(record["bohr"]) * 0.52917721092
    if not np.isfinite(coords).all() or not np.isfinite(record["hessian"]).all():
        raise ValueError("Non-finite geometry or force constants")
    xyz = Chem.Conformer(mol.GetNumAtoms())
    for i, point in enumerate(coords):
        xyz.SetAtomPosition(i, point)
    seen = Chem.Mol(mol)
    seen.AddConformer(xyz)
    rdDetermineBonds.DetermineConnectivity(seen)

    def edges(m):
        return {tuple(sorted((b.GetBeginAtomIdx(), b.GetEndAtomIdx()))) for b in m.GetBonds()}

    if edges(mol) != edges(seen):
        raise ValueError("Optimized structure no longer has the input connectivity")


def solve(packet, rank):
    import scipy
    import modes
    from retry import retry
    from tracer import screen
    from mixing import gaps
    from dipole import derivatives

    graph = packet["parent"]
    r = retry(graph, rank)
    check_geometry(graph, r)
    if not isfinite(r["gradient"]) or r["gradient"] > 5e-5:
        raise ValueError("Geometry did not converge")
    labels = {p["graph"]["molecule_id"]: p["index"] for p in packet["candidates"]}
    bonds = sorted((i, e["b"] if e["a"] == i else e["a"]) for i in labels.values()
                   for e in graph["bonds"] if e["o"] == 2 and i in (e["a"], e["b"]))
    parent = modes.spectrum(r)
    if parent["bonds"] != bonds:
        raise ValueError("Graph carbonyls disagree with the optimized geometry")
    variants = {key: screen(r, site, bonds) for key, site in labels.items()}
    responsive = gaps(r, labels)
    strengths = derivatives(r, labels)
    return dict(rank=rank, steps=r["steps"], gradient_max_au=r["gradient"], electronic_hartree=r["hartree"],
                versions=dict(pyscf=r["pyscf"], rdkit=r["rdkit"], numpy=r["numpy"], scipy=scipy.__version__),
                parent=parent, substitutions=variants, responsive=responsive, strengths=strengths,
                hessian_sha256=sha256(json.dumps(r["hessian"], allow_nan=False).encode()).hexdigest())


def compare(packet, runs):
    """Require agreement across both starts and derivative methods. A site selection is an estimate."""
    if len(runs) != 2 or [r["rank"] for r in runs] != [0, 1]:
        raise ValueError("Need both distinct starting geometries")
    scores = []
    for c in packet["candidates"]:
        key = c["graph"]["molecule_id"]
        fixed = [r["substitutions"][key] for r in runs]
        checks = [r["responsive"][key] for r in runs]
        valid = all(v["passes"] for v in fixed) and all(t["gap"] >= 30 for t in checks)
        scores.append(dict(molecule_id=key, index=c["index"], canonical=c["graph"]["canonical"],
                           minimum_gap_cm=min(v["separation"] for v in fixed),
                           minimum_responsive_gap_cm=min(t["gap"] for t in checks), eligible=valid))
    eligible = [s for s in scores if s["eligible"]]
    winner = None
    if len(eligible) == 1:
        winner = eligible[0]
    elif len(eligible) == 2:
        for a, b in (eligible, eligible[::-1]):
            if all(a[k] > b[k] for k in ("minimum_gap_cm", "minimum_responsive_gap_cm")):
                winner = a
    return scores, winner


def run(smiles):
    packet = issue(smiles)
    if "refusal" in packet:
        return packet
    import modes
    graph = packet["parent"]
    _, _, starts = modes.start(graph, 0)
    if len(starts) < 2:
        raise ValueError("Fewer than two distinct MMFF starting energies. No two-start decision.")
    # Each optimizer gets a separate interpreter and BLAS thread. No shared PySCF state.
    with ProcessPoolExecutor(max_workers=2) as pool:
        runs = list(pool.map(solve, (packet, packet), (0, 1)))
    scores, winner = compare(packet, runs)
    result = dict(schema="fchem.research.carbonyl-screen.v1", colour="Estimated", admitted=False, grants=[],
                  input=smiles, parent=graph["canonical"], parent_id=graph["molecule_id"],
                  wasm_sha256=packet["wasm"], method=METHOD, units="cm^-1 for frequencies and gaps",
                  candidates=scores, selected=winner, runs=runs,
                  imaginary_modes=any(r["parent"]["minimum"] < 0 for r in runs),
                  scope="Spectral separation only. No stable minimum, synthesis, yield, solution spectrum or mechanism established.")
    if winner is None:
        result.update(refusal=CODE, reason="No unique placement survives both geometry and derivative checks.",
                      action="Measure isotope-resolved spectra for the candidate sites.")
    return result


def main():
    if sys.argv[1:] in (["-h"], ["--help"]):
        print(__doc__)
        print("Usage: python -IB screen.py 'CC(=O)COC=O'")
        print("Supply one neutral acyclic C/O molecule with two distinct carbonyls, at most "
              "9 heavy atoms and 17 atoms including H. Uses Bun, the Rust WASM, RDKit and PySCF.")
        print("Exit 0 for an estimated site choice or 2 for a JSON refusal. "
              "A numerical disagreement returns both estimates with selected=null.")
        return 0
    for name in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS", "BLIS_NUM_THREADS",
                 "VECLIB_MAXIMUM_THREADS", "NUMEXPR_NUM_THREADS"):
        os.environ[name] = "1"
    try:
        if not __debug__ or len(sys.argv) != 2:
            raise ValueError("Run python -IB screen.py SMILES with assertions enabled")
        report = run(sys.argv[1])
        out = json.dumps(report, sort_keys=True, allow_nan=False)
    except (AssertionError, ArithmeticError, ImportError, IndexError, KeyError, OSError, RuntimeError,
            ValueError, subprocess.SubprocessError) as exc:
        report = dict(admitted=False, grants=[], refusal=CODE, reason=str(exc) or type(exc).__name__,
                      action="Check solver dependencies, molecular connectivity and convergence. Obtain independent spectra.")
        out = json.dumps(report)
    print(out)
    return 2 if "refusal" in report else 0


if __name__ == "__main__":
    raise SystemExit(main())
