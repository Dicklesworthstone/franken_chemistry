"""Two inverted rigid sites under strain and relative slip. kBT at 298.15 K, Å, radians."""
from pathlib import Path
import runpy

import numpy as np
from scipy.optimize import minimize
from scipy.spatial.distance import cdist
from scipy.spatial.transform import Rotation

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
iv = ev["model"]("inversion")
pr, ps, fc, I, check, cr, st, MODELS, SIZES = (iv[k] for k in ("pr", "ps", "fc", "I", "check", "cr", "st", "MODELS", "SIZES"))
INPUTS = [*iv["INPUTS"], "inversion.json"]
STEP = 7.


def reduce_basis(cell):
    """Shorten real and reciprocal image bounds by elementary integer row operations."""
    check(320. < np.linalg.det(cell) < 1900. and np.linalg.cond(cell) < 25., "cell outside search")
    b = cell.copy()
    for _ in range(20):
        lengths = np.sum(b*b, axis=1)
        order = np.argsort(lengths)
        b = b[order]
        moves = np.tril(np.rint((b@b.T)/lengths[order]), -1)
        if not np.any(moves):
            break
        b -= moves@b
    if np.linalg.det(b) < 0.:
        b[0] *= -1
    check(abs(np.linalg.det(b)/np.linalg.det(cell)-1.) < 1.e-9 and np.linalg.cond(b) < 9., "cell reduction")
    return b


def real(model, a, b, grid):
    """Summed pair potentials, cell derivative at fixed atoms, energy gradients at atoms of A and B."""
    d = b[None, :]-a[:, None]
    n = len(a)
    v, index = np.nonzero(cdist(grid, -d.reshape(-1, 3), "sqeuclidean") <= model["cutoff"]**2)
    i, j = index//n, index % n
    d = d[i, j]+grid[v]
    r = np.linalg.norm(d, axis=1)
    check(len(r) and np.min(r) > .1, "near-coincident atom pair")
    y, f, _ = pr["interaction"](d, r, i, j, model)
    gradient = f[:, None]*d
    left, right = [-np.array([np.bincount(site, weights=z, minlength=n) for z in gradient.T]).T
                   for site in (i, j)]
    return np.sum(y), gradient.T@grid[v], left, -right


def reciprocal(model, cell, x):
    alpha, cutoff = model["size"][2:]
    vectors, weights = pr["wavegrid"](cell, alpha, cutoff, np.zeros(3))
    # Halve the ±k grid before evaluating the phase. The missing factor two
    # is canceled by the two sites per cell in the energy normalization.
    count = len(vectors)//2
    check(2*count == len(vectors) and np.max(abs(vectors+vectors[::-1])) < 1.e-9, "reciprocal parity")
    k, w = vectors[:count], weights[:count]
    xyz = x.reshape(-1, 3)
    z = np.tile(model["q"], 2)*np.exp(1.j*(k@xyz.T))
    rho = z.sum(axis=1)
    power, diff = abs(rho)**2, (z*rho.conj()[:, None]).imag
    slope = -2.*(1./np.sum(k*k, axis=1)+.25/alpha**2)
    derivative = (power*slope)[:, None]*k-2.*diff@xyz
    potential = w@power
    virial = -potential*I-k.T@(w[:, None]*derivative)
    grad = -(2.*w[:, None]*diff).T@k
    return potential-model["isolated"], virial, grad.reshape(x.shape)


def evaluate(model, cell, offset, spin=None):
    """Energy per molecule at offset in lab coordinates, with the molecule centered at its atomic centroid."""
    basis = reduce_basis(cell)
    a0, b0 = iv["geometry"](model, np.zeros(3))
    check(np.max(abs(model["K"])) == 0. and np.linalg.norm(offset) < 30., "unreleased or disconnected pair")
    if spin is not None:
        rotation = Rotation.from_rotvec(spin).as_matrix()
        a0, b0 = a0@rotation.T, b0@rotation
    x = np.stack([a0, b0+offset])
    extent = model["cutoff"]+2.*np.max(np.linalg.norm(a0, axis=1))
    grid = ps["images"](basis, extent)
    syn, syn_t, f, g = real(model, a0, a0, grid)
    if spin is None:
        same_grad = np.stack([f+g, -f-g])*.5
    else:
        second, ht, r, s = real(model, b0, b0, grid)
        syn, syn_t = .5*(syn+second), .5*(syn_t+ht)
        same_grad = np.stack([f+g, r+s])*.5
    # Include both signs and the zero image between the unlike sublattices.
    full = ps["images"](basis, extent+np.linalg.norm(offset))
    shifts = np.vstack([np.zeros(3), full, -full])
    full = shifts[np.sum((shifts+offset)**2, axis=1) <= extent**2+1.e-7]
    opp, opp_t, f, g = real(model, x[0], x[1], full)
    electric, rec_t, rec_grad = reciprocal(model, basis, x)
    gradient = same_grad+np.stack([f, g])*.5+rec_grad
    moment = np.sum(np.cross(np.stack((a0, b0)), gradient), axis=1)
    translation = np.sum(gradient[1], axis=0)
    stress = syn_t+.5*opp_t+rec_t
    balance = np.cross(offset, translation)+np.sum(moment, axis=0)+fc["TURN"].T@stress.ravel()
    check(np.max(abs(balance)) < 1.e-6 and np.max(abs(gradient.sum(axis=(0, 1)))) < 1.e-6, "unbalanced torque")
    return syn+.5*opp+electric, stress, translation, moment[0]-moment[1]


def value(model, cell, offset, v):
    f = I+v[:9].reshape(3, 3)
    p = offset+v[9:]*STEP
    y, stress, t, _ = evaluate(model, cell@f.T, p)
    return y, np.r_[(stress@np.linalg.inv(f).T).ravel(), STEP*t]


def matrix(model, cell, offset, h):
    """Hessian in the 12 coordinates preserving inversion, plus 3 antisymmetric rotations."""
    even = np.empty((12, 12))
    odd = np.empty((3, 3))
    for i, v in enumerate(np.eye(12)):
        a, b = (value(model, cell, offset, sign*h*v)[1] for sign in (1., -1.))
        even[:, i] = (a-b)*(.5/h)
    mixed = []
    for i, v in enumerate(I):
        a, b = (evaluate(model, cell, offset, sign*h*v) for sign in (1., -1.))
        odd[:, i] = (a[3]-b[3])*(.5/h)
        mixed.append(np.max(abs(np.r_[(a[1]-b[1]).ravel(), STEP*(a[2]-b[2])]))*.5/h)
    error = max(np.max(abs(even-even.T)), np.max(abs(odd-odd.T)), max(mixed))
    check(error < .01, "mode coupling or curvature asymmetry")
    return .5*(even+even.T), .5*(odd+odd.T), error


def optimize(model, cell, offset):
    def function(v):
        return value(model, cell, offset, v)
    initial, _ = function(np.zeros(12))
    # Bound the initial step by reducing the inverse stiffness at very high overlap.
    result = minimize(function, np.zeros(12), method="BFGS", jac=True, options={
        "maxiter": 180, "gtol": 2.e-6, "hess_inv0": np.eye(12)*(.00032/max(1., (initial+20.)/25.))})
    new = cell@(I+result.x[:9].reshape(3, 3)).T
    p = offset+STEP*result.x[9:]
    for j in range(5):
        y, g = value(model, new, p, np.zeros(12))
        h, odd, err = matrix(model, new, p, 1.e-5)
        if np.max(abs(g)) < 2.e-6:
            break
        correction = np.linalg.solve(h, g)
        check(np.linalg.norm(correction) < .005, "incomplete two-site descent")
        new = new@(I-correction[:9].reshape(3, 3)).T
        p -= STEP*correction[9:]
    else:
        raise ValueError("stationary solution unresolved")
    fine, release, err2 = matrix(model, new, p, .5e-5)
    change = max(np.max(abs(h-fine)), np.max(abs(odd-release)))
    check(y < initial+1.e-8 and change < .01, "no resolution of the stationary cell")
    even, extra = np.linalg.eigvalsh(fine), np.linalg.eigvalsh(release)
    check(min(abs(even[0]), abs(extra[0])) > 1.e-5, "unresolved curvature sign")
    return dict(original=initial, final=y, cell=new.tolist(), offset=p.tolist(), volume=np.linalg.det(new)*.5,
                curvature=even.tolist(), rotation=extra.tolist(), residual=np.max(abs(g)), bfgs=result.nit,
                newton=j, status=result.status, symmetry=max(err, err2), change=change,
                positive=even[0] > 0., stable=even[0] > 0. and extra[0] > 0.)
