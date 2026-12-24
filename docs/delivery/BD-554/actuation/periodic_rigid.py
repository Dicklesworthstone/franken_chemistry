"""Ewald interactions and small rigid motions of the one-site periodic tripods. Units kBT and Å."""
from itertools import product
from pathlib import Path
import runpy

import numpy as np
from scipy.special import erfc
from scipy.spatial.transform import Rotation

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
ps = ev["model"]("prestress")
cr, ew, st, check, KT = (ps[k] for k in ("cr", "ew", "st", "check", "KT"))
C, SCALE = ew["C"], 3.
INPUTS = [*cr["INPUTS"], "crystal.json", "prestress.json", "NEIGHBORHOOD_FORECAST.md", "buffered_scan.json"]
ZONES = np.array(list(product((0., .5), repeat=3)))
SIZES = ((14., 18., .37, 5.7), (19., 24., .32, 6.))


def radial(r, length, depth, buffered):
    """U(r), U'(r), U''(r) in the units of depth and r."""
    if not buffered:
        f = (length/r)**6
        return depth*f*(f-2.), 12.*depth*f*(1.-f)/r, 12.*depth*f*(13.*f-7.)/r**2
    x = r/length
    a = (1.07/(x+.07))**7
    b = 1.12/(x**7+.12)
    da, d2a = -7.*a/(x+.07), 56.*a/(x+.07)**2
    log = 7.*x**6/(x**7+.12)
    db, d2b = -b*log, b*(2.*log**2-6.*log/x)
    return depth*a*(b-2.), depth*(da*(b-2.)+a*db)/length, depth*(d2a*(b-2.)+2.*da*db+a*d2b)/length**2


def buffered_pairs(root):
    raw = cr["load"]("buffered_scan.json")
    check(raw["schema"] == "quiet.buffered-scan.v1" and raw["inputs"] ==
          {s: ev["sha"](s) for s in ("NEIGHBORHOOD_FORECAST.md", "axial_identities.json",
                                      "axial_scan.json", "strips.json")}
          and raw["id"] == cr["load"]("crystal_scan.json")["id"] and len(raw["tests"]) == 3, "changed parameters")
    ids = np.array(raw["ids"])
    x = root["body"]["xyz"]
    pair = np.array(raw["mixed"])[np.ix_(ids, ids)]
    s, e = pair.transpose(2, 0, 1)
    check(s.shape == (len(x), len(x)) and np.min(pair) > 0.
          and np.max(abs(pair-pair.swapaxes(0, 1))) < 1.e-10, "inconsistent mixed parameters")
    errors = []
    for t in raw["tests"]:
        delta = x[None, :]-x[:, None]+t["offset"]
        r = np.linalg.norm(delta, axis=2)
        u, f, _ = radial(r, s, e, True)
        errors.append([abs(np.sum(u)-t["energy"]), max(abs((f/r).ravel()@delta.reshape(-1, 3)-t["gradient"]))])
    check(np.max(errors) < 1.e-7, "force or energy disagrees with the independent two-molecule test")
    return s, e/KT, np.max(errors, axis=0)


def parameters(root, buffered):
    if buffered:
        return buffered_pairs(root)[:2]
    radius = root["body"]["radii"]
    v = radius[:, None]+radius
    return v, np.full(v.shape, .05/KT)


def switches(r, lo, hi):
    x = np.clip((r-lo)/(hi-lo), 0., 1.)
    return (1.-x)**3*(1.+3.*x+6.*x*x), -30.*(x*(1.-x))**2/(hi-lo), -60.*x*(1.-x)*(1.-2.*x)/(hi-lo)**2


def wavegrid(cell, alpha, cut, point):
    # Shifted reciprocal cell. Include the limiting uniform conductor with no k=0 term.
    lim = 2.*alpha*cut
    bounds = np.ceil(np.linalg.norm(cell, axis=1)*lim/(2.*np.pi)+abs(point)).astype(int)
    check(np.max(bounds) <= 14, "reciprocal search too large")
    grid = np.indices(2*bounds+1).reshape(3, -1).T-bounds+point
    k = grid@(2.*np.pi*np.linalg.inv(cell).T)
    sq = np.sum(k*k, axis=1)
    ok = (sq > 0.) & (sq <= lim*lim)
    return k[ok], C*(2.*np.pi/abs(np.linalg.det(cell)))*np.exp(-.25*sq[ok]/alpha**2)/sq[ok]


def system(item, root, strip, law, charge, size=SIZES[0], strain=0., hold=1.):
    cell = cr["basis"](root, strip, strain)
    x = root["body"]["xyz"]
    indices = np.asarray(item["family"]["arms"]).T.ravel()
    check(abs(x[indices].mean(axis=0)).max() < 1.e-7 and 0. <= hold <= 20., "bad contact reference")
    so = cr["so"]
    k = hold*500.*so["spring"](1.5)*np.linalg.inv(so["shells"](x[indices], 1.5))/KT
    check(law in ("lj", "buffered") and charge in (0, 1), "unknown force law")
    s, e = parameters(root, law == "buffered")
    q = root["charge"][charge]
    lo, hi, alpha, cutoff = size
    limit = max(hi, cutoff/alpha)
    # A rotation leaves the diameter invariant. Include the whole diameter in the image search.
    reach = limit+np.max(np.linalg.norm(x[:, None]-x[None, :], axis=-1))
    offsets = ps["images"](cell, reach)
    units = np.rint(offsets@np.linalg.inv(cell)).astype(int)
    check(abs(q.sum()) < 1.e-9 and np.max(abs(units@cell-offsets)) < 1.e-8
          and np.min(np.linalg.eigvalsh(k)) >= 0., "unresolved charge, cell or support")
    # Rotations of a rigid molecule leave its self and excluded intramolecular Coulomb energy constant.
    i, j = np.triu_indices(len(q), 1)
    r = np.linalg.norm(x[i]-x[j], axis=1)
    isolated = C*(alpha/np.sqrt(np.pi)*(q@q)+((1.-erfc(alpha*r))/r)@(q[i]*q[j]))
    return dict(x=x, cell=cell, size=size, idx=indices, K=k, law=law, charge=charge, q=q, s=s, e=e,
                volume=abs(np.linalg.det(cell)), grid=offsets, units=units, isolated=isolated,
                cutoff=limit, rec=wavegrid(cell, alpha, cutoff, ZONES[0]))


def interaction(d, r, i, j, sys):
    """Energy and the two radial curvature factors including real-space screened Coulomb."""
    lo, hi, alpha, cutoff = sys["size"]
    v, a, b = radial(r, sys["s"][i, j], sys["e"][i, j], sys["law"] == "buffered")
    w, u, t = switches(r, lo, hi)
    c = C*sys["q"][i]*sys["q"][j]
    # Energies exponentially small at the real Ewald cutoff are truncated independently of the switch.
    c *= r <= cutoff/alpha
    coul = c*erfc(alpha*r)/r
    gauss = c*(2.*alpha/np.sqrt(np.pi))*np.exp(-(alpha*r)**2)
    g = -(gauss+coul)/r
    h = 2.*alpha**2*gauss-2.*g/r
    energy = v*w+coul
    first = (w*a+v*u+g)/r
    second = (w*b+2.*a*u+v*t+h-first)/r**2
    return energy, first, second


def real(sys, x):
    """Half the translation lattice, all ordered atom pairs for each retained vector."""
    from scipy.spatial.distance import cdist
    n = len(x)
    delta = x[None, :]-x[:, None, :]
    a, b = np.nonzero(cdist(sys["grid"], -delta.reshape(-1, 3), "sqeuclidean") <= sys["cutoff"]**2)
    i, j = b//n, b % n
    d = sys["grid"][a]+delta[i, j]
    r = np.linalg.norm(d, axis=1)
    check(len(r) and min(r) > .3, "atom coincidence in periodic solve")
    y, f, h = interaction(d, r, i, j, sys)
    grad = d*f[:, None]
    force = np.stack([np.bincount(j, weights=v, minlength=n)-np.bincount(i, weights=v, minlength=n)
                      for v in grad.T], axis=1)
    return y.sum(), force, dict(a=a, b=b, d=d, f=f, h=h)


def rigidity(offset):
    spin = np.stack([np.cross(e, offset) for e in np.eye(3)], axis=2)
    return np.concatenate((np.broadcast_to(np.eye(3), spin.shape), spin/SCALE), axis=2)


def spatial(x, grad):
    z = x.T@grad
    return (.5*(z+z.T)-np.eye(3)*np.trace(z))/SCALE**2


def apply_turn(pose, step):
    rot, move = pose
    a = Rotation.from_rotvec(step[3:]/SCALE).as_matrix()
    return a@rot, move+step[:3]


def origin():
    return np.eye(3), np.zeros(3)


def evaluate(sys, pose):
    rot, move = pose
    x = sys["x"]@rot.T
    args = sys["idx"]
    changes = (x[args]+move-sys["x"][args]).ravel()
    loading = sys["K"]@changes
    hold = .5*(loading@changes)
    direct, gradient, detail = real(sys, x)
    k, weights = sys["rec"]
    amp = sys["q"]*np.exp(1.j*(k@x.T))
    rho = amp.sum(axis=1)
    coul = weights@(abs(rho)**2)-sys["isolated"]
    interaction_energy = direct+coul
    gradient -= (2.*weights[:, None]*(amp*rho.conj()[:, None]).imag).T@k
    check(np.max(abs(gradient.sum(axis=0))) < 1.e-8, "nonzero internal force")
    gradient[args] += loading.reshape(-1, 3)
    jac = rigidity(x)
    tangent = jac.reshape(-1, 6).T@gradient.ravel()
    return dict(y=interaction_energy+hold, radial_electrical=interaction_energy, hold=hold, g=tangent,
                jac=jac, grad=gradient, x=x, detail=detail, weight=amp*rho.conj()[:, None], amp=amp)


def parts(sys, point):
    """Rigid Jacobians applied to real-space pair curvatures. Group by image before summing waves."""
    j, x, phase = point["jac"], point["x"], point["detail"]
    n = len(x)
    i, l = phase["b"]//n, phase["b"] % n
    a = phase["a"]
    # Group radial curvatures for each image, preserving the two endpoints separately.
    d, f, h = (phase[k] for k in ("d", "f", "h"))
    pair = d[:, :, None]*d[:, None, :]*h[:, None, None]+f[:, None, None]*np.eye(3)
    def diagonal(indices):
        atoms = np.stack([np.bincount(indices, weights=q, minlength=n)
                          for q in pair.reshape(-1, 9).T], axis=1).reshape(n, 3, 3)
        return (j.transpose(0, 2, 1)@atoms@j).sum(axis=0)
    onsite = diagonal(i)+diagonal(l)
    active, group = np.unique(a, return_inverse=True)
    transfer = np.zeros((len(active), 6, 6))
    for start in range(0, len(a), 3072):
        z = slice(start, start+3072)
        cross = j[i[z]].transpose(0, 2, 1)@pair[z]@j[l[z]]
        for index, q in enumerate(cross.reshape(-1, 36).T):
            transfer[:, index//6, index % 6] += np.bincount(group[z], weights=q, minlength=len(active))
    # Uniform second derivative of each structure factor, present at every perturbation wavevector.
    k, w = sys["rec"]
    q = -2.*w[:, None]*point["weight"].real
    blocks = (q.T@(k[:, :, None]*k[:, None, :]).reshape(-1, 9)).reshape(-1, 3, 3)
    onsite += (j.transpose(0, 2, 1)@blocks@j).sum(axis=0)
    onsite[3:, 3:] += spatial(x, point["grad"])
    useful = j[sys["idx"]].reshape(-1, 6)
    support = useful.T@sys["K"]@useful
    return dict(fixed=onsite+support, active=sys["units"][active], cross=transfer, support=support)


def wave(sys, point, packed, zone):
    """Hermitian 6 × 6 block per site at a wavevector in fractional reciprocal coordinates."""
    zone = np.asarray(zone, float)
    check(zone.shape == (3,) and max(abs(zone)) <= .5, "invalid zone")
    phase = np.exp(2.j*np.pi*(packed["active"]@zone))
    coupled = (phase@packed["cross"].reshape(-1, 36)).reshape(6, 6)
    if np.all(zone == 0.):
        k, w = sys["rec"]
        amp = point["amp"]
    else:
        k, w = wavegrid(sys["cell"], *sys["size"][2:], zone)
        amp = sys["q"]*np.exp(1.j*(k@point["x"].T))
    # A mode e^(+i Q.R) perturbs reciprocal components at G-Q. k = G+Q uses the conjugate phase.
    direction = np.einsum("ki,niq->knq", k, point["jac"], optimize=True)
    modes = np.einsum("kn,knq->kq", amp, direction)
    reciprocal = modes.T@((2.*w)[:, None]*modes.conj())
    h = packed["fixed"]-coupled-coupled.T.conj()+reciprocal
    check(np.max(abs(h-h.T.conj())) < 1.e-7, "nonreciprocal lattice mode")
    return (h+h.conj().T)*.5


def uniform(sys, point):
    hs = wave(sys, point, parts(sys, point), ZONES[0])
    check(np.max(abs(hs.imag)) < 1.e-7, "complex uniform mode")
    return hs.real


def equilibrium(sys, start=None):
    pose = origin() if start is None else start
    first = evaluate(sys, pose)
    current = first
    for step in range(80):
        h = uniform(sys, current)
        values, basis = np.linalg.eigh(h)
        norm = np.linalg.norm(current["g"])
        if norm < 3.e-8 and values[0] > 1.e-7:
            return pose, first, current, step
        direction = -basis@((basis.T@current["g"])/np.maximum(abs(values), .15))
        if norm < 1.e-9:
            direction = .01*basis[:, 0]
        size = np.linalg.norm(direction)
        if size > .5:
            direction *= .5/size
        slope = direction@current["g"]
        for power in range(25):
            scale = 2.**-power
            trial = apply_turn(pose, scale*direction)
            z = evaluate(sys, trial)
            if z["y"] <= current["y"]+.0001*scale*slope+2.e-11:
                current, pose = z, trial
                break
        else:
            raise ValueError("stationary search failed to descend")
    raise ValueError("no positive uniform minimum in the local budget")
