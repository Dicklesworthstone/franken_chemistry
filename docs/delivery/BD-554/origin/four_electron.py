"""Full determinant action for two alpha and two beta electrons in real spatial orbitals."""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from study import check


class Hamiltonian:
    """C[pq,rs] represents the determinant p>q (alpha), r>s (beta), in bit-string order."""

    def __init__(self, h, eri):
        n = len(h)
        check(2 <= n <= 36 and h.shape == (n, n) and eri.shape == (n,) * 4, "unsupported orbital space")
        self.n = n
        self.m = n * (n - 1) // 2
        # Chemist's (pi|rk) as a matrix from incoming (i,k) to outgoing (p,r).
        self.coulomb = np.ascontiguousarray(eri.transpose(0, 2, 1, 3)).reshape(n * n, n * n)
        p, q = np.tril_indices(n, -1)
        self.pq, self.qp = p * n + q, q * n + p
        i, j = p[:, None], q[:, None]
        self.same = (
            h[p, i] * (q == j)
            + h[q, j] * (p == i)
            - h[p, j] * (q == i)
            - h[q, i] * (p == j)
            + eri[p, i, q, j]
            - eri[p, j, q, i]
        )

    def action(self, vector):
        """Sum one-body, like-spin and four unlike-spin terms without a determinant matrix."""
        n, m = self.n, self.m
        c = vector.reshape(m, m)
        block = np.zeros((n * n, m))
        block[self.pq], block[self.qp] = c, -c
        tensor = np.zeros((n * n, n * n))
        tensor[:, self.pq], tensor[:, self.qp] = block, -block

        def regroup(x):
            return x.reshape((n,) * 4).transpose(0, 2, 1, 3).reshape(n * n, n * n)

        # Contract alpha 1 with beta 1. Antisymmetry gives the other three choices.
        u = regroup(self.coulomb @ regroup(tensor))
        a = u[self.pq] - u[self.qp]
        return (self.same @ c + c @ self.same.T + a[:, self.pq] - a[:, self.qp]).ravel()

    def diagonal(self):
        n = self.n
        pair = np.zeros((self.m, n))
        pair[np.arange(self.m)[:, None], np.column_stack(np.tril_indices(n, -1))] = 1
        one = self.same.diagonal()
        return (one[:, None] + one[None, :] + pair @ self.coulomb.diagonal().reshape(n, n) @ pair.T).ravel()


def solve(h, eri, tolerance, deadline):
    """Find the lowest Ritz pair from the closed-shell determinant. Check its residual explicitly."""
    import time

    from pyscf import lib

    op = Hamiltonian(h, eri)
    guess = np.zeros(op.m**2)
    guess[0] = 1
    calls = 0

    def apply(vectors):
        nonlocal calls
        check(time.monotonic() < deadline, "four-electron time limit")
        calls += len(vectors)
        return [op.action(v) for v in vectors]

    converged, e, c = lib.davidson1(
        apply,
        [guess],
        op.diagonal(),
        tol=1e-12,
        tol_residual=tolerance,
        max_cycle=65,
        max_space=24,
        max_memory=700,
        lindep=1e-24,
        verbose=0,
    )
    check(converged[0], "unresolved four-electron eigenpair")
    residual = float(np.linalg.norm(op.action(c[0]) - e[0] * c[0]))
    check(residual <= tolerance and abs(np.linalg.norm(c[0]) - 1) < 1e-10, "large determinant residual")
    return float(e[0]), c[0], residual, calls
