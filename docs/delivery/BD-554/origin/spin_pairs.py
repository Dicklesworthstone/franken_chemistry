"""Four electrons, real spatial orbitals and even exchange of the two spin populations."""

import math
import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from study import check


def exchange_map(n, source, target):
    """Gather the (ik,jl) and (il,jk) entries for every (ij,kl), including fermion signs."""
    i, j = np.tril_indices(n, 0 if target == 1 else -1)
    a, b = np.tril_indices(n, 0 if source == 1 else -1)
    # Reuse native offsets across Davidson steps. A 32-bit table forces NumPy
    # to convert roughly 17 million indices on each gather at n=92.
    index = np.zeros((n, n), dtype=np.intp)
    index[a, b] = index[b, a] = np.arange(len(a))
    sign = np.zeros_like(index, dtype=np.int8)
    sign[b, a] = source
    sign[a, b] = 1

    def table(k, l):
        where = index[i[:, None], k] * len(a) + index[j[:, None], l]
        phase = sign[i[:, None], k] * sign[j[:, None], l] if source == -1 else None
        return where, phase

    first, second = table(i, j), table(j, i)

    def gather(x, pair):
        where, phase = pair
        value = x.ravel()[where]
        if phase is not None:
            value *= phase
        return value

    def transform(x):
        value = gather(x, first)
        if target == 1:
            value += gather(x, second)
        else:
            value -= gather(x, second)
        return value

    return transform


class Pairs:
    """Use symmetric and antisymmetric unlike-spin pairs, with both sectors retained."""

    def __init__(self, h, eri):
        n = len(h)
        check(
            2 <= n <= 92 and h.shape == (n, n) and eri.shape == (n,) * 4, "unsupported integral dimensions"
        )
        p, q = np.tril_indices(n, -1)
        self.m = m = len(p)
        self.lower = np.tril_indices(m, -1)
        self.diag_idx = np.diag_indices(m)
        self.size = m * (m + 1) // 2
        i, j = p[:, None], q[:, None]
        self.odd = eri[i, p, j, q] - eri[i, q, j, p]
        self.like = (
            self.odd + h[i, p] * (j == q) + h[j, q] * (i == p) - h[i, q] * (j == p) - h[j, p] * (i == q)
        )
        a, b = np.tril_indices(n)
        self.norm = np.where(a == b, 1 / math.sqrt(2), 1.0)
        self.even = eri[a[:, None], a, b[:, None], b] + eri[a[:, None], b, b[:, None], a]
        self.even *= self.norm[:, None]
        self.even *= self.norm
        # Determinant diagonal is a preconditioner, not the diagonal of the folded matrix.
        diag = self.like.diagonal()
        direct = np.einsum("iijj->ij", eri)
        d = diag[:, None] + diag + direct[i, p] + direct[i, q] + direct[j, p] + direct[j, q]
        self.pre = np.concatenate((d.diagonal(), d[self.lower]))
        self.to_even = exchange_map(n, -1, 1)
        self.from_even = exchange_map(n, 1, -1)
        self.to_odd = exchange_map(n, -1, -1)

    def unpack(self, v):
        x = np.empty((self.m, self.m))
        x[self.diag_idx] = v[: self.m]
        x[self.lower] = x.T[self.lower] = v[self.m :] / math.sqrt(2)
        return x

    def pack(self, x):
        return np.concatenate((x.diagonal(), math.sqrt(2) * x[self.lower]))

    def action(self, v):
        x = self.unpack(v)
        y = self.like @ x
        result = y + y.T
        # The input commutes with simultaneous reversal of the two opposite-spin pairs.
        # Normalize diagonal pairs on input, undo this normalization on output.
        plus = self.to_even(x)
        plus *= self.norm[:, None]
        plus *= self.norm
        y = self.even @ plus
        plus = (y + y.T) * 0.5
        plus /= self.norm[:, None]
        plus /= self.norm
        result += self.from_even(plus)
        y = self.odd @ self.to_odd(x)
        result += self.to_odd((y + y.T) * 0.5)
        return self.pack(result)


def solve(h, eri, tol, deadline):
    from pyscf import lib

    op = Pairs(h, eri)
    calls = 0
    guess = np.zeros(op.size)
    guess[0] = 1

    def apply(vs):
        nonlocal calls
        check(time.monotonic() < deadline, "pair solver deadline")
        calls += len(vs)
        return [op.action(v) for v in vs]

    done, e, v = lib.davidson1(
        apply,
        [guess],
        op.pre,
        tol=1e-12,
        tol_residual=tol,
        max_cycle=55,
        max_space=22,
        max_memory=4600,
        lindep=1e-24,
        verbose=0,
    )
    check(done[0], "pair solver unconverged")
    x = v[0]
    residual = float(np.linalg.norm(op.action(x) - e[0] * x))
    check(residual <= tol and abs(np.linalg.norm(x) - 1) < 1e-10, "unresolved pair residual")
    return float(e[0]), op.unpack(x), residual, calls


def labelled(h, eri, c):
    """Independent full-space action. Explicit antisymmetry within each pair, no spin-swap folding."""
    n = len(h)
    p, q = np.tril_indices(n, -1)
    m = len(p)
    check(c.shape == (m, m) and eri.shape == (n,) * 4, "wrong labelled space")

    # Neither one-body nor like-spin terms change the spectator pair. Keep its m
    # ordered representatives and form only the m output rows we will read. The
    # summed electron labels a,b still run independently over all n*n possibilities.
    rows = eri[p, :, q, :].reshape(m, n * n)

    def same(coeff, integrals):
        t = np.zeros((n, n, m))
        t[p, q], t[q, p] = coeff, -coeff
        z = (h @ t.reshape(n, -1)).reshape(t.shape)
        out = z[p, q] - z[q, p]
        out += integrals @ t.reshape(n * n, m)
        return out

    y = same(c, rows)
    y += same(c.T, rows).T
    del rows

    # Opposite spins couple both pairs. Write directly in (i,k,j,l) order
    # and act on the full labelled tensor, independently of Pairs.action.
    block = np.zeros((m, n, n))
    block[:, p, q], block[:, q, p] = c, -c
    x = np.zeros((n, n, n, n))
    labelled_view = x.swapaxes(1, 2)
    labelled_view[p, q], labelled_view[q, p] = block, -block
    del block, labelled_view
    v = eri.transpose(0, 2, 1, 3).reshape(n * n, n * n)
    z = (v @ x.reshape(n * n, n * n)).reshape(x.shape).swapaxes(1, 2)
    del v, x
    t = z[p, q] - z[q, p]
    return y + t[:, p, q] - t[:, q, p]
