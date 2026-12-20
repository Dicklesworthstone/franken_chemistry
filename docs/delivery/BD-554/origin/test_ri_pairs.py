"""Compare the small-occupied contraction with explicit four-index multiplication."""

import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ri_pairs
from study import DomainError


class Contraction(unittest.TestCase):
    def test_exact_dense_and_strided(self):
        rng = np.random.default_rng(79135)
        for channels, n in [(1, 3), (8, 4), (11, 8), (29, 12)]:
            factors = rng.normal(size=(channels, n, n))
            # Explicit virtual integrals, without assuming any symmetry.
            eri = np.einsum("pac,pbd->abcd", factors, factors)
            for leading in [(), (1,), (3,), (2, 2)]:
                t = rng.normal(size=(*leading, n, n))
                for pairs in (t, t.swapaxes(-1, -2)):
                    expected = np.einsum("abcd,...cd->...ab", eri, pairs)
                    actual = ri_pairs.contract(factors, pairs)
                    np.testing.assert_allclose(actual, expected, atol=1e-10, rtol=0)

    def test_output_buffer(self):
        f = np.eye(4)[None, :, :]
        pairs = np.arange(48, dtype=float).reshape(3, 4, 4)
        buf = np.full(53, -1.0)
        result = ri_pairs.contract(f, pairs, buf)
        self.assertTrue(np.shares_memory(result, buf))
        np.testing.assert_array_equal(result, pairs)
        np.testing.assert_array_equal(buf[48:], -np.ones(5))
        self.assertRaises(DomainError, ri_pairs.contract, f, pairs, pairs)
        self.assertRaises(DomainError, ri_pairs.contract, f, pairs, buf[:47])
        buf.setflags(write=False)
        self.assertRaises(DomainError, ri_pairs.contract, f, pairs, buf)

    def test_refuse_malformed(self):
        pairs = np.ones((3, 7, 7))
        for factors in [
            np.zeros(()),
            np.ones((2, 7, 6)),
            np.ones((0, 7, 7)),
            np.ones((2, 7, 7), dtype=complex),
            np.ones((2, 8, 8)),
        ]:
            self.assertRaises(DomainError, ri_pairs.contract, factors, pairs)


if __name__ == "__main__":
    unittest.main()
