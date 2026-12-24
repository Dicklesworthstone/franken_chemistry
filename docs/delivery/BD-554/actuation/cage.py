"""Q125–126. Reconstruct six-contact film balance and assess all equilibrated states."""
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
grip = ev["model"]("grip")
tr, fa, check, load, MODELS = (grip[k] for k in ("tr", "fa", "check", "load", "MODELS"))
ex = fa["ex"]
F, ADD, PRESSURE, K = .4, .5, ex["P"]*1.e-6, 25.*fa["g"]["K0"]
SHEAR, Z = fa["SHEAR"], fa["Z"]
CONTROL = (0, 23, 24, 47)
INPUTS = ["CAGE_FORECAST.md", "tripod_scan.json", "tripod_identities.json", "tripods.json", "grip.json",
          "coupled.json", "inventory.json", "balance_roles.json", "support_scan.json", "pins.json",
          "junctions.json", "junction_identities.json", "face_scan.json", "isomer_scan.json", "cap_scan.json"]


def directions(body, n):
    """Tilt the axis and the test vector by a common rotation, then check all quadratic averages."""
    check(n in (16, 32), "unsupported circle rule")
    d = fa["around"](body["n"], n)
    a = np.deg2rad(2.)
    t = d[(4*np.arange(n)) % n]
    axis = np.cos(a)*body["n"]+np.sin(a)*d
    test = t+np.sum(d*t, axis=1)[:, None]*((np.cos(a)-1.)*d-np.sin(a)*body["n"])
    # Terms involving t once must average to zero at rest. Its second moment is exact under the rank rule.
    check(np.max(abs(np.sum(axis*test, axis=1))) < 1.e-12 and
          np.max(abs(np.linalg.norm(test, axis=1)-1.)) < 1.e-12 and max(abs(test.mean(axis=0))) < 1.e-12
          and np.allclose(test.T@test/n, .5*(np.eye(3)-axis.T@axis/n), atol=1.e-12, rtol=0.),
          "wrong orientation rule")
    return axis, test


def population():
    items = next(fam for name, fam in tr["families"]() if name == "A3")
    jd = items["record"]
    check(len(items["rows"]) == 48 and not any("failure" in r for r in items["rows"]), "changed A3 population")
    return jd, items["arms"], [(r, tr["geometry"](items, r)) for r in items["rows"]]


def conditions(i, density):
    return dict(fraction=F, p=fa["host"]()[i, 3], arm=dict(density=density))


def mixture(spec, u, parts):
    theta, value, grad, h, _ = ex["mixture"](spec, *u, parts)
    value += .5*ADD*u[0]**2
    grad[0] += ADD*u[0]
    h[0, 0] += ADD
    return theta, value, grad, h


def equilibrium(spec, u, parts, mounted):
    theta, value, grad, h = mixture(spec, u, parts)
    port = ex["rails"](u[1], grad, h)
    fixed = mounted is not None
    pressure = PRESSURE+(fa["PRESSURE"] if fixed else 0.)
    goal = np.array([grad[0]+pressure, u[0]-mounted-SHEAR if fixed else grad[1]-u[1]/Z])
    check(max(abs(goal)) < 1.e-7 and port["M"] > 0. and h[1, 1] < 0., "common equilibrium or voltage tangent failed")
    return dict(**port, strain=u[0], field=u[1], host_angle=theta, stress=grad[0],
                enthalpy=value-.5*Z*grad[1]**2, residual=max(abs(goal)))


def linear(b, mid, n):
    """Quadrature over the actual orientations, separately from the analytic roll average."""
    axes, test = directions(b, n)
    def along(x):
        return ((test@x.T)[:, :, None]*axes[:, None, :]).reshape(n, 9)
    desired = np.hstack((along(b["positions"]), along(b["bonds"])))
    loads = desired*np.repeat([2.*K, .5*K], 9)
    coords = [*range(9), *range(17, 26)]
    h = tr["grip"](mid, 1., 2.*K)[0]
    response = loads@h[coords]
    cost = np.sum(loads*(desired-response[:, coords]))/n
    den = b["density"]
    scale = den*fa["g"]["charge"]
    both = []
    for i, dip in enumerate(b["dipole"]):
        q = slice(11+3*i, 14+3*i)
        slope = np.sum(test*response[:, q])/n
        eps = 3.*fa["g"]["EPS"]+scale*fa["g"]["field"]*1.e-6*np.sum((test@h[q, q])*test)/n
        both.append([cost*den*4184., scale*slope, eps, scale*np.mean(axes@dip)])
    return np.array(both)


def reference(pop, source):
    faces = []
    errors = np.zeros(4)
    for raw, b in pop:
        mid = grip["shift"](tr["recover"](raw["grids"][-1]), 2.*K)
        exact = tr["coefficients"](b, mid, b["n"], 2., k=2.*K)[1]
        for n in (16, 32):
            value = linear(b, mid, n)
            errors = np.maximum(errors, np.max(abs(value-exact[:, :4]), axis=0))
        faces.append(exact)
    check(np.all(errors < [.05, 1.e-8, 1.e-16, 1.e-9]), "angular rule does not recover the linear law")
    data = grip["budget"](fa["host"](), np.mean(faces, axis=0), F, ADD)
    ev["replay"]["compare"](ev["replay"]["canonical"](data),
                            {k: v for k, v in source["extra"].items() if k != "complete"})
    return errors.tolist()


def reconstruct(row, indices, spec, mount):
    u, blocks, audit = (np.array(row[k]) for k in ("control", "components", "quality"))
    count = len(indices)
    check(u.shape == (2,) and blocks.shape == (count, 7) and audit.shape == (count, 9)
          and np.min(audit) >= 0. and np.min(audit[:, 1:4]) > 0. and np.max(audit[:, 0]) < 2.e-8
          and np.max(audit[:, 4:7]) < 2.e-6 and np.max(audit[:, 7]) < .002 and np.max(audit[:, 8]) < .002
          and 0 < row["iterations"] <= 18 and np.max(abs(blocks[:, 4]-blocks[:, 5])) < 1.e-7
          and np.max(blocks[:, 6]) < 0. and np.isfinite(audit).all(), "unresolved local check")
    check(all((t[7] > 0.) == (i in CONTROL) for i, t in zip(indices, audit, strict=True)), "lost spacing check")
    want = [(i, j) for i in CONTROL for j in (0, 4)] if row["n"] == 16 else []
    check([(w["start"], w["j"]) for w in row["witnesses"]] == want, "missing Cartesian check")
    state = equilibrium(spec, u, blocks, mount)
    check((mount is not None or abs(state["voltage"]) < 1.e-6) and state["permittivity"] > 0.,
          "incorrect mounting or permittivity")
    ev["replay"]["compare"](ev["replay"]["canonical"](state), row["state"])
    low = np.max(audit, axis=0)
    low[1] = np.min(audit[:, 1])
    return dict(**state, quality=dict(zip(("force", "least", "width", "grip", "direct", "gradient",
                                            "directional", "spacing", "asymmetry"), low, strict=True)))


def analyze(sample, content, density):
    header, *cases = [json.loads(t) for t in content.splitlines()]
    ctrl = sample == "control"
    ns = (16, 32) if ctrl else (16,) if sample == "primary" else (32,)
    indices = list(CONTROL) if ctrl else list(range(48))
    check(header["schema"] == "quiet.cage-scan.v1" and header["inputs"] == {s: ev["sha"](s) for s in INPUTS}
          and header["sample"] == sample and header["admitted"] is False and header["grants"] == []
          and header["status"] == "Estimated" and abs(header["k"]-K) < 1.e-10 and header["extra"] == ADD
          and header["indices"] == indices and len(cases) == 4*len(ns), "changed samples or inputs")
    states = {}
    for n in ns:
        model = {}
        for i, m in enumerate(MODELS):
            spec = conditions(i, density)
            pair, mount = {}, None
            for key in ("mounted", "loaded"):
                row = cases.pop(0)
                check((row["n"], row["model"], row["name"]) == (n, m, key), "wrong field or orientation")
                state = reconstruct(row, indices, spec, mount)
                mount, pair[key] = state["strain"], state
            model[m] = pair
        states[str(n)] = model
    return states


def study():
    _, _, pop = population()
    source = load("grip.json")["Q121"]["groups"]["A3"]["rows"][4]
    check(source["s"] == 50 and source["alpha"] == 1. and source["eligible"] == 48, "different strength")
    errors = reference(pop, source)
    files = {key: "cage_"+key+".jsonl" for key in ("control", "primary", "refined")}
    raw = {k: analyze(k, (D/name).read_bytes(), pop[0][1]["density"]) for k, name in files.items()}
    primary, fine, control = raw["primary"]["16"], raw["refined"]["32"], raw["control"]
    def changes(a, b):
        return {m: abs(a[m]["loaded"]["voltage"]-b[m]["loaded"]["voltage"]) for m in MODELS}
    subset, full = changes(control["16"], control["32"]), changes(primary, fine)
    details = {}
    for m, v in primary.items():
        ref = source["extra"][m]
        pre, end = v["mounted"], v["loaded"]
        details[m] = dict(voltage=end["voltage"]/ref["voltage"]-1., field=end["field"]-pre["field"],
                          slope=abs(end["e"]/ref["e"])-1., M=pre["M"]/(ref["M"]+ADD)-1.)
    a, b = [primary[m]["loaded"]["voltage"] for m in MODELS]
    q = dict(voltage=0. < a <= 50. and 0. < b <= 50., linear=all(abs(t["voltage"]) <= .1 for t in details.values()),
             charges=b >= 1.7*a, field=all(abs(v["field"]) <= 10. and abs(primary[m]["mounted"]["field"]) <= .5
                                           for m, v in details.items()),
             mounted=all(-.03 <= t["mounted"]["strain"] <= -.01 for t in primary.values()),
             slope=all(abs(t["slope"]) < .1 for t in details.values()))
    all_states = [x for group in primary.values() for x in group.values()]
    worst = max(x["quality"]["width"] for x in all_states)
    delta = worst-source["worst_core"]
    quality = dict(stable=all(x["quality"]["least"] > 0. and x["M"] > 0. for x in all_states),
                   width=worst <= .3, ends=all(x["quality"]["grip"] <= 1. for x in all_states),
                   change=delta >= .002, subset=max(subset.values()) <= .5,
                   mounting=any(abs(v["M"]) >= .02 for v in details.values()))
    return ev["report"]("cage", [*INPUTS, *files.values()],
                        Q125=dict(score=q, primary=primary, differences=details),
                        Q126=dict(score=quality, width_change=delta, control=control, control_delta=subset,
                                  refined=fine, population_delta=full, angular_error=errors))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "cage.json"))
