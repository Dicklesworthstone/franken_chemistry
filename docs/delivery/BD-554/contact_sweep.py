"""Parallel contact settings for cycles.py on the *same* slab.Column materials.

The published single-column reference is also the fallback and the check
on this fast path. Use its phase law, state transfer and reporting directly.
A single banded solve advances only uncoupled systems. Accept a step here
only when every column converges on the very same Newton iteration.
"""
from math import ceil

import numpy as np
from scipy.linalg.lapack import dgtsv


def correction(bands, residual):
    """Solve the float64 tridiagonal Newton system, consuming both scratch arrays."""
    # Same LAPACK routine as solve_banded((1, 1), ...), without dispatching
    # on shape, dtype and bandwidth on every step. Validate before LAPACK.
    if not np.isfinite(bands).all() or not np.isfinite(residual).all():
        raise ValueError("array must not contain infs or NaNs")
    if residual.size == 1:
        return residual / bands[1, 0]
    _, _, _, step, info = dgtsv(bands[2, :-1], bands[1], bands[0, 1:], residual,
                                overwrite_dl=True, overwrite_d=True, overwrite_du=True, overwrite_b=True)
    if info > 0:
        raise np.linalg.LinAlgError("singular matrix")
    if info < 0:
        raise ValueError(f"illegal value in {-info}-th argument of internal gbsv/gtsv")
    return step


def same_chart(a, b):
    return (a is None and b is None) or (a is not None and b is not None
                                         and all(np.array_equal(x, y) for x, y in zip(a, b, strict=True)))


class _Sweep:
    """Independent columns with identical local enthalpy laws, possibly different contacts.

    Share only the layout of the Newton calculation. Stop together only if
    every row chooses the same iteration. On a tie with a plateau, damping
    or a different stopping time, return to individual scalar advances.
    """
    def __init__(self, columns, check):
        first = columns[0]
        for col in columns[1:]:
            check(col.slices == first.slices and np.array_equal(first.mass, col.mass)
                  and np.array_equal(first.cp, col.cp) and np.array_equal(first.initial, col.initial)
                  and all(a.relaxation == b.relaxation and same_chart(a.melt, b.melt)
                          and same_chart(a.freeze, b.freeze)
                          for a, b in zip(first.layers, col.layers, strict=True)),
                  "sweep requires identical cell grids, heat capacities and phase laws")
        self.mass, self.cp, self.initial = first.mass, first.cp, first.initial
        self.transitions = [(layer, sl) for layer, sl in zip(first.layers, first.slices, strict=True)
                            if layer.melt is not None]
        self.check = check
        self.g = np.stack([col.g for col in columns])
        self.diag = np.stack([col.diag for col in columns])
        self.columns = columns
        self.capture()

    def capture(self):
        self.energy = np.stack([col.energy for col in self.columns])
        self.t = np.stack([col.t for col in self.columns])
        self.q = np.stack([col.q for col in self.columns])
        self.transfer = np.stack([col.transfer for col in self.columns])
        self.iterations = 0

    def publish(self):
        for i, col in enumerate(self.columns):
            col.energy, col.t, col.q = self.energy[i], self.t[i], self.q[i]
            col.transfer = self.transfer[i]
            col.iterations += self.iterations
        self.iterations = 0

    def step(self, dt, front, rear):
        energy = self.energy
        q, slope = np.zeros((2, *energy.shape))
        flux = np.empty_like(self.g)
        bands = np.empty((3, *energy.shape))
        for iteration in range(5):
            h = energy/self.mass
            for layer, sl in self.transitions:
                q[:, sl] = layer.transition(h[:, sl], self.q[:, sl], slope[:, sl], dt)
            t = self.initial + (h-q)/self.cp
            flux[:, 0], flux[:, -1] = front-t[:, 0], t[:, -1]-rear
            flux[:, 1:-1] = t[:, :-1]-t[:, 1:]
            flux *= self.g
            residual = energy - self.energy + dt*(flux[:, 1:] - flux[:, :-1])
            error = abs(residual).max(axis=1)
            ready = error <= 1e-8 + 1e-11*abs(energy).max(axis=1) if iteration else error == 0
            if ready.all():
                self.check(np.isfinite(t).all() and t.min() > 0, "invalid temperature")
                self.energy, self.t, self.q = energy, t, q
                self.transfer += dt*flux
                self.iterations += iteration+1
                return True
            # A mixed stop or need for line search belongs to Column.step.
            if ready.any() or iteration == 4:
                return False
            derivative = (1.-slope)/(self.mass*self.cp)
            bands[1] = 1 + dt*self.diag*derivative
            off = -dt*self.g[:, 1:-1]
            bands[0, :, 1:] = off*derivative[:, 1:]
            bands[2, :, :-1] = off*derivative[:, :-1]
            # DGTSV overwrites all three diagonals. Restore both zeros
            # between each pair of independent systems before every solve.
            bands[0, :, 0] = bands[2, :, -1] = 0.
            update = correction(bands.reshape(3, -1), residual.ravel())
            energy = energy - update.reshape(energy.shape)
        return False


def drive_columns(slab, columns, forcing, step_s):
    """Apply the same schedule to independent columns. Keep all ledgers separate."""
    if len(columns) == 1:
        return [slab["drive"](columns[0], forcing, step_s)]
    check, positive = slab["check"], slab["positive"]
    count_cols = len(columns)
    check(1 <= count_cols <= 32 and len({id(c) for c in columns}) == count_cols
          and all(not c.iterations for c in columns), "each stage requires a fresh energy ledger")
    check(positive(step_s) and 2 <= len(forcing) <= 10000, "need positive step and 2 to 10000 forcing knots")
    times, faces, backs = slab["numeric_rows"](forcing, 3)
    check(np.isfinite([times, faces, backs]).all() and times[0] == 0 and min(np.diff(times)) > 0
          and min(faces) > 0 and min(backs) > 0, "need increasing times from zero and positive boundary kelvin")
    intervals = [max(1, ceil(float(dt)/step_s)) for dt in np.diff(times)]
    count = sum(intervals)
    check(count <= 100000 and all(count*c.n <= 20000000 for c in columns), "time and space grid too large")
    check(count*count_cols <= 300000 and count*sum(col.n for col in columns) <= 40000000,
          "reduce the total sweep size")
    sweep = _Sweep(columns, check)
    reports = [[col.report(0., faces[0], backs[0])] for col in columns]
    steps, attempts = [0]*count_cols, [0]*count_cols
    together = 0

    def boundary(t1, i):
        w = (t1-times[i-1])/(times[i]-times[i-1])
        return (faces[i-1]+w*(faces[i]-faces[i-1]), backs[i-1]+w*(backs[i]-backs[i-1]))

    def advance(t0, t1, i, depth, lane):
        col = columns[lane]
        attempts[lane] += 1
        check(attempts[lane]+together <= 200000 and depth <= 14 and t1 > t0, "unresolved nonlinear thermal step")
        front, rear = boundary(t1, i)
        if col.step(t1-t0, front, rear):
            steps[lane] += 1
        else:
            mid = t0+(t1-t0)/2
            advance(t0, mid, i, depth+1, lane)
            advance(mid, t1, i, depth+1, lane)

    for i, n in enumerate(intervals, 1):
        a, b = times[i-1:i+1]
        for j in range(n):
            t0, t1 = a+(b-a)*j/n, a+(b-a)*(j+1)/n
            check(max(attempts)+together < 200000 and t1 > t0, "unresolved nonlinear thermal step")
            front, rear = boundary(t1, i)
            check(positive(t1-t0) and positive(front) and positive(rear),
                  "need positive time step and boundary kelvin")
            if sweep.step(t1-t0, front, rear):
                together += 1
                continue
            # No partial acceptance. Only an independently failed column
            # gets a smaller time step. Preserve the ordinary iteration count.
            sweep.publish()
            for lane in range(count_cols):
                advance(t0, t1, i, 0, lane)
            sweep.capture()
        sweep.publish()
        for rows, col in zip(reports, columns, strict=True):
            rows.append(col.report(b, faces[i], backs[i]))
    return [dict(colour="Estimated", admitted=False, grants=[], cells=col.n, steps=k+together,
                 subdivisions=k+together-count, iterations=col.iterations, rear_insulated=bool(col.g[-1] == 0),
                 history=rows) for col, rows, k in zip(columns, reports, steps, strict=True)]
