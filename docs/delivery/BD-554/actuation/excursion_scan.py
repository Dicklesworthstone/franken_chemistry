"""Q108–109. Full Cartesian Newton solves on a field-loaded supported neutral molecule at each azimuth."""
import argparse
import json
import os
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
scan = runpy.run_path(str(D/"pinned_scan.py"))
ev, Chem, AllChem, check = (scan[k] for k in ("ev", "Chem", "AllChem", "check"))
x = ev["model"]("excursion")
k, kt, conv = x["SPRING"], x["g"]["KT"], x["g"]["field"]


def assemble(spec, n):
    graph = json.loads((D/"isomer_identities.json").read_bytes())["molecules"][0]
    mol = scan["structures"]["graph"](graph)
    check([a.GetSymbol() for a in mol.GetAtoms()] == spec["jd"]["atoms"], "wrong site order")
    xyz = np.array(spec["start"]["geometry"])
    conf = Chem.Conformer(len(xyz))
    for i, a in enumerate(xyz):
        conf.SetAtomPosition(i, a.tolist())
    mol.AddConformer(conf, assignId=True)
    props = AllChem.MMFFGetMoleculeProperties(mol, mmffVariant="MMFF94")
    ff = AllChem.MMFFGetMoleculeForceField(mol, props)
    ff.Initialize()
    # Recover stationarity after the decimal coordinate round trip.
    zero, _ = scan["equilibrium"](ff, xyz)
    check(np.max(abs(zero-xyz)) < 1.e-7 and np.max(abs(scan["gradient"](ff, zero))) < 1.e-8,
          "different zero state")
    xyz = zero
    a = np.zeros((3, len(xyz)))
    for i, arm in enumerate(spec["start"]["arms"]):
        a[i, arm[:2]] = .5
    c = np.kron(a, np.eye(3))
    h = k*c.T@c
    base = dict(ff=ff, c=c, h=h, x0=xyz.ravel(), energy=ff.CalcEnergy(tuple(xyz.ravel().tolist())),
                ends=spec["jd"]["ends"])
    rot = spec["arm"]["rot"]
    for phi in np.arange(n)*(2.*np.pi/n):
        v = rot[:, 1:]@np.array([np.cos(phi), np.sin(phi)])
        target = np.outer((a@xyz-(a@xyz).mean(axis=0))@v, -rot[:, 0]).ravel()
        q = np.outer(spec["q"], v).ravel()
        drive = np.column_stack((k*c.T@target, conv*q))
        yield dict(**base, t=target, drive=drive)


def invariant(curvature, pos, gradient):
    """Restore exact translational and rotational derivatives of the internal force field."""
    xyz = pos.reshape(-1, 3)
    r = xyz-xyz.mean(axis=0)
    force = gradient.reshape(-1, 3)
    rigid = np.column_stack([v.ravel() for e in np.eye(3) for v in (np.broadcast_to(e, r.shape), np.cross(e, r))])
    change = np.column_stack([v.ravel() for e in np.eye(3) for v in (np.zeros_like(force), np.cross(e, force))])
    u, rr = np.linalg.qr(rigid)
    diff = np.linalg.solve(rr.T, change.T).T-curvature@u
    extra = diff@u.T
    exact = curvature+extra+extra.T-u@(u.T@diff)@u.T
    check(np.max(abs(exact@rigid-change)) < 1.e-7 and np.max(abs(exact-exact.T)) < 1.e-7,
          "rigid derivatives inconsistent")
    return .5*(exact+exact.T)


def molecule(a, pos, u, spacing, k=k):
    ff, drive = a["ff"], a["drive"]
    delta = pos-a["x0"]
    shift = a["c"]@delta-u[0]*a["t"]
    internal = scan["gradient"](ff, pos)
    force = internal+k*a["c"].T@shift-drive[:, 1]*u[1]
    energy = ff.CalcEnergy(tuple(pos.tolist()))-a["energy"]+.5*k*(shift@shift)-u[1]*(drive[:, 1]@delta)
    direct = np.array([-k*(a["t"]@shift), -drive[:, 1]@delta])
    curvature, asym = scan["curvature"](ff, pos, spacing)
    h = invariant(curvature, pos, internal)+a["h"]
    b = scan["frame"](pos.reshape(-1, 3), a["ends"])[2].reshape(-1, 2)
    solution = np.linalg.solve(h, np.column_stack((-force, drive, b)))
    schur = np.diag([k*(a["t"]@a["t"]), 0.])-drive.T@solution[:, 1:3]
    correction = -drive.T@solution[:, 0]
    tilt = b.T@solution[:, 3:]
    return dict(force=max(abs(force)), parts=np.r_[energy, direct, schur.ravel()], correction=correction,
                solution=solution[:, :3], tilt=tilt, asym=asym, h=h)


def step(spec, assembly, positions, controls, start, progress, factor, double):
    pressure = x["loading"](start, progress, factor)[0]
    fixed = start is not None
    for it in range(1, 21):
        current = [molecule(a, y, controls, 1.e-4) for a, y in zip(assembly, positions, strict=True)]
        parts = [c["parts"] for c in current]
        _, _, grad, h, _ = x["mixture"](spec, *controls, parts)
        correction = np.mean([c["correction"] for c in current], axis=0)*spec["fraction"]*spec["arm"]["density"]*4184.e-6
        goal = np.array([grad[0]+pressure, controls[0]-start-progress*x["SHEAR"] if fixed
                         else grad[1]-controls[1]/x["Z"]])
        res = max(c["force"] for c in current)
        if res < 2.e-8 and max(abs(goal)) < 2.e-10:
            least = min(np.linalg.eigvalsh(c["h"])[0] for c in current)
            rms = max(np.linalg.eigvalsh(c["tilt"])[-1]*kt for c in current)**.5
            check(least > 0., "molecular instability")
            row = dict(strain=controls[0], field=controls[1], least=least, rms=rms, residual=res, iters=it,
                       asym=max(c["asym"] for c in current), parts=[z.tolist() for z in parts])
            if double:
                other = [molecule(a, y, controls, 2.e-4) for a, y in zip(assembly, positions, strict=True)]
                check(min(np.linalg.eigvalsh(c["h"])[0] for c in other) > 0., "second spacing unstable")
                comparison = x["mixture"](spec, *controls, [c["parts"] for c in other])[3]
                row["spacing_error"] = np.max(abs(h-comparison))
                row["rms_error"] = max(abs((np.linalg.eigvalsh(c["tilt"])[-1]*kt)**.5-
                                           (np.linalg.eigvalsh(b["tilt"])[-1]*kt)**.5)
                                       for b, c in zip(current, other, strict=True))
            return row
        jac = h.copy()
        if fixed:
            jac[1] = [1., 0.]
            correction[1] = 0.
        else:
            jac[1, 1] -= 1./x["Z"]
        du = np.linalg.solve(jac, -goal-correction)
        dy = np.array([c["solution"]@np.r_[1., du] for c in current])
        # Limit the largest single Cartesian coordinate move on the predictor.
        scale = .16/max(.16, np.max(abs(dy)))
        positions += scale*dy
        controls += scale*du
        check(max(abs(controls)) < 30 and abs(controls[0]) < .20, "outside small-displacement branch")
    raise ValueError(f"finite equilibrium unresolved at {progress} and {factor}, residual {res:.3g}")


def track(spec, n, verbose):
    assembly = list(assemble(spec, n))
    controls = np.zeros(2)
    positions = np.array([a["x0"] for a in assembly])
    start, mount = None, None
    rows = []
    for j, (progress, factor) in enumerate(x["protocol"](n)):
        row = step(spec, assembly, positions, controls, start, progress, factor, j in (0, n, 2*n))
        if j == n:
            start, mount = float(controls[0]), positions.copy()
        if j == 2*n and n == 8:
            row["xyz_A"] = positions.reshape(n, -1, 3).tolist()
        rows.append(row)
        if verbose:
            print(j, controls, row["iters"], row["asym"], row["rms"], flush=True)
    delta = positions-mount
    result = ev["replay"]["canonical"](dict(seed=spec["seed"], index=spec["index"], model=spec["name"], n=n,
                                            distance_A=np.max(np.linalg.norm(delta.reshape(-1, 3), axis=1)),
                                            path=rows))
    x["verify"](spec, result, n)
    return result


def acquire(dest, pilot):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a new SSD output")
    with dest.open("x", encoding="utf8") as out:
        def write(data):
            print(json.dumps(data, allow_nan=False, separators=(",", ":")), file=out, flush=True)
        write(ev["report"]("excursion-scan", x["INPUTS"], rdkit=scan["rdkit"].__version__, numpy=np.__version__))
        for item in x["specimens"]():
            for n in (4, 8):
                print(item["seed"], item["name"], n, flush=True)
                write(track(item, n, pilot))
                if pilot:
                    return


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pilot", action="store_true", help="one coarse calculation for numerical checks")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output, args.pilot)
    except (ValueError, OSError, RuntimeError, ArithmeticError, KeyError, MemoryError, np.linalg.LinAlgError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", grants=[], admitted=False,
                              reason=str(error), next="Examine the selected minimum and local continuation.")),
              file=sys.stderr)
        sys.exit(2)
