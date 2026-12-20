"""Exact contraction order for small occupied spaces in real closed-shell RI-CCSD."""

import sys
from contextlib import contextmanager
from functools import partial
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from study import check


def contract(factors, pairs, out=None):
    """Apply sum_P V_P @ T @ V_P.T without ever constructing (ac|bd).

    The final two axes of pairs are c,d. Leading axes label independent
    occupied pairs. Off-diagonal occupied pairs need not be symmetric.
    """
    check(factors.ndim == 3, "expected auxiliary matrices")
    n = factors.shape[-1]
    check(
        n > 0
        and factors.shape[0] > 0
        and factors.shape[1] == n
        and pairs.ndim >= 2
        and pairs.shape[-2:] == (n, n)
        and factors.dtype == pairs.dtype == np.float64,
        "expected real square virtual factors and doubles",
    )
    check(
        out is None
        or (
            out.dtype == pairs.dtype
            and out.flags.c_contiguous
            and out.flags.writeable
            and out.size >= pairs.size
            and not np.shares_memory(pairs, out)
            and not np.shares_memory(factors, out)
        ),
        "incompatible doubles output",
    )
    result = np.ndarray(pairs.shape, dtype=pairs.dtype, buffer=out)
    result.fill(0)
    for dst, t in zip(result.reshape(-1, n, n), pairs.reshape(-1, n, n), strict=True):
        for i in range(0, len(factors), 8):
            v = factors[i : i + 8]
            dst += ((v @ t) @ v.transpose(0, 2, 1)).sum(axis=0)
    return result


def _apply(factors, mycc, t2, direct=False, out=None, verbose=None):
    check(not direct and mycc.nocc in (1, 2), "unsupported CCSD contraction")
    return contract(factors, t2, out)


@contextmanager
def factorized(eris):
    """Adapt only this calculation's DF integrals. Keep stock amplitudes and triples."""
    from pyscf import lib
    from pyscf.cc import dfccsd

    key = "_contract_vvvv_t2"
    check(
        isinstance(eris, dfccsd._ChemistsERIs) and key not in vars(eris) and eris.nocc in (1, 2),
        "expected unmodified small occupied DF integrals",
    )
    n = len(eris.mo_energy) - eris.nocc
    check(
        0 < n <= 184 and eris.vvL.shape == (n * (n + 1) // 2, eris.naux) and 0 < eris.naux <= 320,
        "unsupported packed virtual space",
    )
    v = lib.unpack_tril(np.ascontiguousarray(eris.vvL[:].T))
    check(v.shape == (eris.naux, n, n) and np.isfinite(v).all(), "invalid RI virtual integrals")
    vars(eris)[key] = partial(_apply, v)
    try:
        yield
    finally:
        vars(eris).pop(key)
