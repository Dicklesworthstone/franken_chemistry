"""Re-evaluate all 32 saved 1.5 mm endpoint geometries without using the Newton tangents."""
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
raw = runpy.run_path(str(D/"excursion_scan.py"))
x, scan, check, k, conv = (raw[r] for r in ("x", "scan", "check", "k", "conv"))


def direct(a, xyz, strain, field, k=k):
    pos = xyz.ravel()
    ff, c, t = (a[r] for r in ("ff", "c", "t"))
    charge = a["drive"][:, 1]/conv
    delta = pos-a["x0"]
    departure = c@delta-strain*t
    force = scan["gradient"](ff, pos)+k*c.T@departure-conv*field*charge
    def energy(q, gamma, e):
        r = c@(q-a["x0"])-gamma*t
        return ff.CalcEnergy(tuple(q.tolist()))-a["energy"]+.5*k*(r@r)-conv*e*(charge@q)
    step = 1.e-4
    stress = (energy(pos, strain+step, field)-energy(pos, strain-step, field))/(2.*step)
    electrical = (energy(pos, strain, field+step)-energy(pos, strain, field-step))/(2.*step)
    # Cancel the common initial transverse dipole when comparing individual members.
    electrical += conv*(charge@a["x0"])
    relative = energy(pos, strain, field)+conv*field*(charge@a["x0"])
    # Directional checks perturb the full intramolecular potential at finite field.
    vec = np.sin(np.arange(len(pos))*.71)
    vec /= np.linalg.norm(vec)
    derivative = (energy(pos+vec*step, strain, field)-energy(pos-vec*step, strain, field))/(2.*step)
    check(abs(derivative) < 2.e-6, "nonstationary directional derivative")
    return np.array([relative, stress, electrical]), np.max(abs(force)), abs(derivative)


def audit():
    content = (D/"excursion_scan.jsonl").read_bytes()
    x["analyze"](content)
    cases = [json.loads(s) for s in content.splitlines()][2::2]
    stats = []
    for spec, case in zip(x["specimens"](), cases, strict=True):
        entry = case["path"][16]
        for a, xyz, part in zip(raw["assemble"](spec, 8), entry["xyz_A"], entry["parts"], strict=True):
            expected, residual, derivative = direct(a, np.array(xyz), entry["strain"], entry["field"])
            stats.append([max(abs(expected-part[:3])), residual, derivative])
    check(len(stats) == 32 and np.max(stats) < 2.e-6, "independent Cartesian residual or derivative mismatch")
    print("32 endpoint checks. Max energy/derivative error, atomic force, directional derivative", np.max(stats, axis=0))


if __name__ == "__main__":
    try:
        audit()
    except (ValueError, ArithmeticError, OSError, KeyError, TypeError, IndexError, RuntimeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              admitted=False, grants=[], next="Inspect the Cartesian endpoint and energy terms.")),
              file=sys.stderr)
        sys.exit(2)
