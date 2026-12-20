"""Ground-state radial probability and its Gaussian rules for two independent hydrogen stretches."""

import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import CubicSpline
from scipy.linalg import eigh_tridiagonal

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import stretch_lock as plan
from study import check, number


def protocol():
    lock = score.load_diagnostic("H2.stretch-lock.json")
    check(lock == plan.design(), "changed bond experiment")
    return lock


def quadrature(r, p, n):
    """Lanczos on the diagonal position operator with initial vector sqrt(p)."""
    check(
        r.shape == p.shape
        and r.ndim == 1
        and type(n) is int
        and 1 <= n <= len(r)
        and np.isfinite(r).all()
        and np.all(np.diff(r) > 0)
        and r[0] > 0
        and np.all(p >= 0)
        and abs(p.sum() - 1) < 1e-11,
        "invalid radial probability",
    )
    q = np.sqrt(p)
    previous = np.zeros_like(q)
    diag, off = [], []
    for i in range(n):
        z = r * q - previous
        alpha = q @ z
        diag.append(alpha)
        if i + 1 < n:
            z -= alpha * q
            beta = np.linalg.norm(z)
            check(beta > 1e-12, "degenerate bond distribution")
            off.append(beta)
            previous, q = beta * q, z / beta
    x, vectors = eigh_tridiagonal(diag, off)
    w = vectors[0] ** 2
    check(
        x[0] >= r[0]
        and x[-1] <= r[-1]
        and np.all(w > 0)
        and all(abs(p @ r**k - w @ x**k) < 1e-10 for k in range(2 * n)),
        "inexact bond quadrature",
    )
    return {"length_A": x.tolist(), "weight": w.tolist()}


def solve(r, energies, kinetic, intervals):
    """Solve for u(r) = r ψ(r) with u=0 at both walls. p already includes the radial measure."""
    check(
        r.shape == energies.shape
        and r.ndim == 1
        and len(r) >= 5
        and r[0] > 0
        and np.all(np.diff(r) > 0)
        and np.isfinite(energies).all()
        and number(kinetic)
        and kinetic > 0
        and type(intervals) is int
        and 40 <= intervals <= 4096,
        "invalid radial Hamiltonian",
    )
    curve = CubicSpline(r, energies)
    minima = curve.derivative().roots(extrapolate=False)
    check(len(minima) > 0, "missing bond minimum")
    eq = float(minima[np.argmin(curve(minima))])
    bottom = float(curve(eq))
    check(bottom < min(energies[0], energies[-1]) and curve(eq, 2) > 0, "unbound monomer")
    grid, h = np.linspace(r[0], r[-1], intervals + 1, retstep=True)
    grid = grid[1:-1]
    t = kinetic / h**2
    eig, v = eigh_tridiagonal(
        curve(grid) - bottom + 2 * t, np.full(len(grid) - 1, -t), select="i", select_range=(0, 1)
    )
    p = v[:, 0] ** 2
    check(0 < eig[0] < eig[1] and abs(p.sum() - 1) < 1e-11, "invalid stretch spectrum")
    mean = float(p @ grid)
    props = {
        "equilibrium_A": eq,
        "mean_A": mean,
        "width_A": float(np.sqrt(p @ (grid - mean) ** 2)),
        "effective_A": float(1 / np.sqrt(p @ grid**-2)),
        "zero_point_K": float(eig[0]),
        "gap_K": float(eig[1] - eig[0]),
        "wall_probability": float(p[(grid < r[0] + 0.04) | (grid > r[-1] - 0.04)].sum()),
    }
    return props, grid, p


def analyze(lock, hartree):
    check(len(hartree) == len(lock["bond_A"]) and all(map(number, hartree)), "incomplete monomer")
    r = np.asarray(lock["bond_A"])
    u = (np.asarray(hartree) - min(hartree)) * lock["hartree_K"]
    lo, hi = lock["steps"]
    kinetic = lock["kinetic_K_A2"]
    base, x, p = solve(r, u, kinetic, hi)
    controls = {
        "kinetic": solve(r, u, kinetic, lo)[0],
        "knots": solve(r[::2], u[::2], kinetic, hi)[0],
        "walls": solve(r[2:-2], u[2:-2], kinetic, hi - 32)[0],
    }
    da = max(abs(c[k] - base[k]) for c in controls.values() for k in base if k.endswith("_A"))
    dz = max(abs(c["zero_point_K"] - base["zero_point_K"]) for c in controls.values())
    good = da <= lock["mesh_A"] and dz <= lock["mesh_K"] and base["wall_probability"] < lock["tail_mass"]
    check(
        good,
        "unresolved radial grid",
        "Check bond grid density, walls and ground-state energy before pair calculations.",
    )
    rules = {
        "0": {"length_A": [lock["rigid_A"]], "weight": [1.0]},
        "1": {"length_A": [base["equilibrium_A"]], "weight": [1.0]},
    }
    rules.update({str(n): quadrature(x, p, n) for n in lock["orders"]})
    return {
        "properties": base,
        "controls": controls,
        "max_length_error_A": da,
        "max_zero_point_error_K": dz,
        "rules": rules,
        "shape_within": 0.73 <= base["equilibrium_A"] <= 0.76
        and 0.75 <= base["mean_A"] <= 0.80
        and base["equilibrium_A"] < base["effective_A"] < base["mean_A"],
    }
