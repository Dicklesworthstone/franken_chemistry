"""Symmetry compression must preserve both sectors of the unlike-spin action."""

import sys
import time
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import four_electron
import spin_pairs
import test_excitation as reference
import triple
from study import DomainError


def sample(n):
    h, v, x = reference.example(n)
    m = n * (n - 1) // 2
    x = x.reshape(m, m)
    c = x + x.T
    return h, v, c / np.linalg.norm(c)


class Operator(unittest.TestCase):
    def test_both_sectors(self):
        for n in (2, 4, 5, 8):
            h, v, c = sample(n)
            op = spin_pairs.Pairs(h, v)
            x = op.pack(c)
            self.assertAlmostEqual(np.linalg.norm(x), 1)
            np.testing.assert_allclose(c, op.unpack(x), rtol=0, atol=1e-15)
            expected = reference.product_action(h, v, c).reshape(c.shape)
            np.testing.assert_allclose(spin_pairs.labelled(h, v, c), expected, atol=1e-13, rtol=0)
            np.testing.assert_allclose(op.unpack(op.action(x)), expected, atol=1e-13, rtol=0)
            z = x[::-1]
            self.assertAlmostEqual(x @ op.action(z), z @ op.action(x), delta=1e-12)
            old = four_electron.Hamiltonian(h, v)
            np.testing.assert_allclose(
                op.pre[: op.m], old.diagonal().reshape(op.m, op.m).diagonal(), atol=1e-14, rtol=0
            )
            self.assertRaises(DomainError, spin_pairs.Pairs, h, v[:1])

    def test_unfolded_does_not_require_spin_swap(self):
        h, v, x = reference.example(6)
        a = x.reshape(15, 15)
        np.testing.assert_allclose(
            spin_pairs.labelled(h, v, a),
            reference.product_action(h, v, a).reshape(a.shape),
            atol=1e-12,
            rtol=0,
        )


def synthetic():
    from pyscf import fci

    for n in (5, 8, 36):
        h, v, c = sample(n)
        op = spin_pairs.Pairs(h, v)
        stock = fci.direct_spin1
        a = stock.absorb_h1e(h, v, n, 4, 0.5)
        np.testing.assert_allclose(
            op.unpack(op.action(op.pack(c))), stock.contract_2e(a, c, n, 4), atol=1e-12, rtol=0
        )
        e, x, res, _ = spin_pairs.solve(h, v, 1e-9, time.monotonic() + 60)
        if res > 1e-9 or np.linalg.norm(stock.contract_2e(a, x, n, 4) - e * x) > 1.05e-9:
            raise ValueError("independent determinant action")
        mono, w, r, s = triple.two(h, v, 1e-9, time.monotonic() + 60)
        a = stock.absorb_h1e(h, v, n, 2, 0.5)
        if max(r, s, np.linalg.norm(stock.contract_2e(a, w, n, 2) - mono * w)) > 1.05e-9:
            raise ValueError("monomer residual")
        if n == 5:
            full = np.column_stack([reference.product_action(h, v, b).ravel() for b in np.eye(c.size)])
            np.testing.assert_allclose(e, np.linalg.eigvalsh(full)[0], rtol=0, atol=1e-12)
        print(n, "orbitals, monomer and dimer residuals agree with PySCF")


if __name__ == "__main__":
    if sys.argv[1:] == ["--solver"]:
        synthetic()
    else:
        unittest.main()
