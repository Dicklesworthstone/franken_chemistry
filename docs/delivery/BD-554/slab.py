"""Independent finite-volume thermal reference for BD-554. No scientific admission."""
import argparse
import json
from math import ceil, expm1, isfinite
from pathlib import Path
import runpy

import numpy as np
from scipy.linalg import solve_banded

common = runpy.run_path(str(Path(__file__).with_name("melt_window.py")))
check = common["require"]
read = common["read"]


def real(x):
    return isinstance(x, (int, float, np.integer, np.floating)) and not isinstance(x, bool) and isfinite(x)


def positive(x):
    return real(x) and x > 0


def nonnegative(x):
    return real(x) and x >= 0


def numeric_rows(rows, width):
    # Converting first would turn JSON true into one and strings into numbers.
    data = np.asarray(rows, dtype=object)
    check(data.ndim == 2 and data.shape[1] == width and all(real(v) for v in data.flat),
          "expected finite numeric rows of the specified width")
    return data.astype(float).T


def chart(nodes, cp, initial):
    """Invert the specific enthalpy graph, including vertical isothermal jumps."""
    check(2 <= len(nodes) <= 4096, "need 2 to 4096 chart rows")
    t, q = numeric_rows(nodes, 2)
    check(np.isfinite(t).all() and np.isfinite(q).all()
          and t[0] > 0 and q[0] == 0 and q[-1] > 0
          and (np.diff(t) >= 0).all() and (np.diff(q) >= 0).all(),
          "need a nondecreasing transition chart in K and J/g starting at zero J/g")
    sensible = cp * (t - initial)
    h = sensible + q
    check(np.isfinite(h).all() and (np.diff(h) > 0).all(), "duplicate or unresolved chart knots")
    # q is latent or other declared transition heat, never total heat capacity.
    # Outside the chart its contribution is constant and sensible heating continues.
    slope = np.r_[0., np.diff(q) / np.diff(h), 0.]
    return h, q, slope, sensible


def rate_chart(branch, dt, tau):
    """Invert one relaxation step at the unknown end temperature.

    At fixed T, q_new = (1-a) q_old + a Q(T), with a = 1-exp(-dt/tau).
    Remove the carried term from specific energy, then invert sensible(T)
    + a Q(T). This also handles a vertical jump without smearing it in T.
    """
    a = -expm1(-float(dt)/tau) if tau else 1.
    if a == 1.:
        return (*branch[:3], 0.)
    q = a*branch[1]
    h = branch[3]+q
    width = np.diff(h)
    check(a > 0 and (width > 0).all(), "unresolved time scale or latent jump")
    return h, q, np.r_[0., np.diff(q)/width, 0.], 1.-a


def relaxation_times(row):
    check(isinstance(row, dict) and row.keys() == {"melt_s", "freeze_s", "source"}
          and isinstance(row["source"], str) and row["source"].strip()
          and all(nonnegative(row[k]) for k in ("melt_s", "freeze_s")),
          "supply nonnegative relaxation times and their source")
    return float(row["melt_s"]), float(row["freeze_s"]), row["source"]


class Layer:
    def __init__(self, name, thickness_m, cells, k_W_mK, rho_kg_m3, cp_J_kgK, initial_K,
                 melt=None, freeze=None, initial_J_g=None, resistance_before=0., relaxation=None):
        check(isinstance(name, str) and name.strip() and type(cells) is int and 1 <= cells <= 1024
              and all(positive(x) for x in (thickness_m, k_W_mK, rho_kg_m3, cp_J_kgK, initial_K))
              and nonnegative(resistance_before),
              "check layer name, cell count, positive SI properties and contact resistance")
        self.name, self.n, self.initial = name, cells, initial_K
        dx = thickness_m / cells
        self.mass = rho_kg_m3 * dx * 1000.  # grams per m² per cell
        self.half = dx / (2 * k_W_mK)
        self.contact = resistance_before
        self.cp = cp_J_kgK / 1000.
        check(all(positive(v) for v in (self.mass, self.half, self.cp)), "unresolved layer scale")
        self.melt = self.freeze = None
        self.relaxation = self._rate_dt = None
        if relaxation is not None:
            check(melt is not None, "relaxation requires a melting chart")
            self.relaxation = relaxation_times(relaxation)
        self.start = self.capacity = 0.
        if melt is None:
            check(freeze is None and initial_J_g is None, "transition data need a melting chart")
            return
        self.melt = chart(melt, self.cp, initial_K)
        self.capacity = float(self.melt[1][-1])
        if freeze is not None:
            self.freeze = chart(freeze, self.cp, initial_K)
            # At every energy the freezing envelope has at least as much
            # transition enthalpy. Check both sets of breakpoints.
            u = np.union1d(self.melt[0], self.freeze[0])
            check(self.freeze[1][-1] == self.capacity
                  and np.all(np.interp(u, *self.melt[:2]) <= np.interp(u, *self.freeze[:2]) + 1e-11),
                  "incompatible transition capacities or crossing branches")
        low = self.at_temperature(initial_K, melt, False)
        high = self.at_temperature(initial_K, freeze if freeze is not None else melt, True)
        check(initial_J_g is not None or abs(high-low) <= 1e-10,
              "ambiguous initial state needs initial_J_g from prior history")
        self.start = low if initial_J_g is None else initial_J_g
        check(nonnegative(self.start) and self.start <= self.capacity and low-1e-10 <= self.start <= high+1e-10,
              "initial transition inventory outside chart")
        self.start = min(high, max(low, self.start))

    @staticmethod
    def at_temperature(t, nodes, upper):
        # Reversing the order at tied temperatures selects the lower endpoint.
        xx, yy = np.asarray(nodes, dtype=float).T
        if upper:
            return float(np.interp(t, xx, yy))
        return float(np.interp(-t, -xx[::-1], yy[::-1]))

    def transition(self, h, prior, slope, dt):
        if self.melt is None:
            return 0.
        if self.relaxation is not None and any(self.relaxation[:2]):
            if dt != self._rate_dt:
                warm = rate_chart(self.melt, dt, self.relaxation[0])
                cold = rate_chart(self.freeze or self.melt, dt, self.relaxation[1])
                self._rates, self._rate_dt = (warm, cold), dt

            def candidate(table):
                energy, latent, derivative, retained = table
                carried = retained*prior
                u = h-carried
                return carried+np.interp(u, energy, latent), derivative[np.searchsorted(energy, u, side="right")]

            low, heating = candidate(self._rates[0])
            high, cooling = candidate(self._rates[1])
            # With distinct rates the candidates can cross outside the
            # hysteresis band. Compare each to the last accepted inventory.
            slope[:] = np.where(prior < low, heating, np.where(prior > high, cooling, 0.))
            return np.clip(np.where(prior < low, low, np.where(prior > high, high, prior)), 0., self.capacity)
        hm, qm, sm, _ = self.melt
        low = np.interp(h, hm, qm)
        slope[:] = sm[np.searchsorted(hm, h, side="right")]
        if self.freeze is None:
            return low
        hf, qf, sf, _ = self.freeze
        high = np.interp(h, hf, qf)
        # Rate-independent scanning: hold the previous transition inventory
        # until the new enthalpy crosses a branch. Never reset at a reversal.
        slope[:] = np.where(prior < low, slope, np.where(
            prior > high, sf[np.searchsorted(hf, h, side="right")], 0.))
        return np.clip(prior, low, high)


class Column:
    """Energy per plan area, referenced to each layer's initial sensible temperature."""

    def __init__(self, layers, rear_resistance, *, front_insulated=False):
        check(1 <= len(layers) <= 32, "expected 1 to 32 layers")
        self.layers = [Layer(**spec) for spec in layers]
        self.n = sum(layer.n for layer in self.layers)
        check(self.n <= 2048 and len({p.name for p in self.layers}) == len(layers),
              "too many cells or duplicate layer names")
        self.slices = []
        g = np.empty(self.n+1)
        self.mass, self.cp, self.initial, self.start = np.empty((4, self.n))
        i = 0
        previous = 0.
        for layer in self.layers:
            sl = slice(i, i+layer.n)
            self.slices.append(sl)
            self.mass[sl], self.cp[sl] = layer.mass, layer.cp
            self.initial[sl], self.start[sl] = layer.initial, layer.start
            g[sl] = 1 / (2*layer.half)
            g[i] = 1 / (previous + layer.contact + layer.half)
            previous = layer.half
            i += layer.n
        check(rear_resistance is None or nonnegative(rear_resistance),
              "invalid rear resistance")
        g[-1] = 0. if rear_resistance is None else 1 / (previous + rear_resistance)
        check(np.isfinite(g).all() and min(g[:-1]) > 0, "invalid face conductance")
        if front_insulated:
            g[0] = 0.
        self.g = g
        self.diag = g[:-1] + g[1:]
        self.energy = self.mass * self.start
        self.q = self.start.copy()
        self.t = self.initial.copy()
        self.transfer = np.zeros(self.n+1)
        self.iterations = 0
        self.start_t = self.initial

    def carry(self, previous, names):
        """Transfer a material grid before a new stage. No interpolation or phase reset."""
        names = tuple(names)
        check(not self.iterations and names and len(set(names)) == len(names),
              "state transfer requires distinct layers and a fresh column")
        old = {p.name: (p, sl) for p, sl in zip(previous.layers, previous.slices)}
        new = {p.name: (p, sl) for p, sl in zip(self.layers, self.slices)}
        check(set(names) <= old.keys() & new.keys(), "unmatched layers between stages")

        def same(a, b):
            return (a is None and b is None) or (a is not None and b is not None
                                                 and all(np.array_equal(x, y) for x, y in zip(a, b)))

        # Validate the whole transfer before changing even the first cell.
        transfers = []
        for name in names:
            a, src = old[name]
            b, dst = new[name]
            check(a.n == b.n and abs(a.mass-b.mass) <= 1e-12*a.mass
                  and a.cp == b.cp and a.initial == b.initial and a.relaxation == b.relaxation
                  and same(a.melt, b.melt) and same(a.freeze, b.freeze),
                  "stage changed cell mass, material, grid or energy reference")
            transfers.append((a, src, b, dst))
        for a, src, b, dst in transfers:
            # Conserve grams exactly even when compression changes the last bit.
            b.mass = a.mass
            self.mass[dst] = a.mass
            self.energy[dst] = previous.energy[src]
            self.q[dst] = previous.q[src]
            self.t[dst] = previous.t[src]
        self.start = self.q.copy()
        self.start_t = self.t.copy()

    def flux(self, t, front, rear):
        flux = np.empty(self.n+1)
        flux[0], flux[-1] = front-t[0], t[-1]-rear
        flux[1:-1] = t[:-1]-t[1:]
        return flux*self.g

    def step(self, dt, front, rear):
        check(positive(dt) and positive(front) and positive(rear), "need positive time step and boundary kelvin")
        # Backward Euler in energy avoids an invented temperature width at
        # a latent jump. The inverse chart has nonnegative dT/dE even there.
        energy = self.energy.copy()
        q, slope = np.zeros((2, self.n))
        bands = np.zeros((3, self.n))
        anchor, best = None, None
        for iteration in range(40):
            self.iterations += 1
            h = energy/self.mass
            for layer, sl in zip(self.layers, self.slices):
                q[sl] = layer.transition(h[sl], self.q[sl], slope[sl], dt)
            t = self.initial + (h-q)/self.cp
            flux = self.flux(t, front, rear)
            residual = energy - self.energy + dt*np.diff(flux)
            error = np.max(abs(residual))
            # Always correct a nonzero imbalance at least once. Otherwise a
            # near-equilibrium flux can accumulate forever at a frozen state.
            if error == 0 or (iteration and error <= 1e-8 + 1e-11*np.max(abs(energy))):
                check(np.isfinite(t).all() and min(t) > 0, "invalid temperature")
                self.energy, self.t, self.q = energy, t, q
                self.transfer += dt*flux
                return True
            # A full Newton step from one isothermal plateau can jump past
            # the solution onto the opposite plateau and repeat forever.
            # Let ordinary branch changes settle, then backtrack an uphill
            # correction in energy. Neither dt nor the accepted state changes.
            if iteration >= 4:
                if anchor is not None and error >= best:
                    energy = anchor + .5*(energy-anchor)
                    continue
                anchor, best = energy, error
            derivative = (1.-slope)/(self.mass*self.cp)
            bands[1] = 1 + dt*self.diag*derivative
            off = -dt*self.g[1:-1]
            bands[0, 1:] = off*derivative[1:]
            bands[2, :-1] = off*derivative[:-1]
            energy = energy - solve_banded((1, 1), bands, residual)
        return False

    def report(self, time, front, rear):
        flux = self.flux(self.t, front, rear)
        sensible = self.mass*self.cp*(self.t-self.start_t)
        transition = self.mass*(self.q-self.start)

        def account(sl):
            incoming, outgoing = self.transfer[sl.start], self.transfer[sl.stop]
            stored, converted = sensible[sl].sum(), transition[sl].sum()
            residual = incoming - outgoing - stored - converted
            check(abs(residual) <= 1e-5 + 1e-7*(abs(incoming)+abs(outgoing)+abs(stored)+abs(converted)),
                  "integrated heat balance failed")
            return dict(front_J_m2=incoming, rear_J_m2=outgoing, sensible_J_m2=stored,
                        transition_J_m2=converted, residual_J_m2=residual)

        parts = {}
        for layer, sl in zip(self.layers, self.slices):
            t = self.t[sl]
            part = account(sl)
            full = layer.mass*layer.n*layer.capacity
            # Use the same arithmetic for both totals at saturation. Summing
            # many copies of the capacity can otherwise exceed the full value.
            inventory = full if (self.q[sl] == layer.capacity).all() else layer.mass*self.q[sl].sum()
            part.update(front_K=t[0]+layer.half*flux[sl.start], rear_K=t[-1]-layer.half*flux[sl.stop],
                        front_W_m2=flux[sl.start], rear_W_m2=flux[sl.stop],
                        center_K=(t[layer.n//2]+t[(layer.n-1)//2])/2,
                        mean_K=t.mean(), inventory_J_m2=min(inventory, full), full_transition_J_m2=full)
            parts[layer.name] = part
        return dict(time_s=time, front_W_m2=flux[0], rear_W_m2=flux[-1],
                    **account(slice(0, self.n)), layers=parts)


def simulate(layers, forcing, step_s, rear_resistance=None):
    return drive(Column(layers, rear_resistance), forcing, step_s)


def drive(col, forcing, step_s, *, on_step=None):
    """Observe accepted states, including subdivisions, without adding forcing knots."""
    check(not col.iterations, "each stage requires a fresh energy ledger")
    check(positive(step_s) and 2 <= len(forcing) <= 10000, "need positive step and 2 to 10000 forcing knots")
    times, faces, backs = numeric_rows(forcing, 3)
    check(np.isfinite([times, faces, backs]).all() and times[0] == 0 and min(np.diff(times)) > 0
          and min(faces) > 0 and min(backs) > 0, "need increasing times from zero and positive boundary kelvin")
    intervals = [max(1, ceil(float(dt)/step_s)) for dt in np.diff(times)]
    count = sum(intervals)
    check(count <= 100000 and count*col.n <= 20000000, "time and space grid too large")
    reports = [col.report(0., faces[0], backs[0])]
    steps = attempts = 0

    def advance(t0, t1, i, depth):
        nonlocal steps, attempts
        attempts += 1
        check(attempts <= 200000 and depth <= 14 and t1 > t0, "unresolved nonlinear thermal step")
        w = (t1-times[i-1])/(times[i]-times[i-1])
        front, rear = (v[i-1]+w*(v[i]-v[i-1]) for v in (faces, backs))
        if col.step(t1-t0, front, rear):
            steps += 1
            if on_step is not None:
                on_step(col, t0, t1, front, rear)
        else:
            mid = t0+(t1-t0)/2
            advance(t0, mid, i, depth+1)
            advance(mid, t1, i, depth+1)

    for i, n in enumerate(intervals, 1):
        a, b = times[i-1:i+1]
        for j in range(n):
            advance(a+(b-a)*j/n, a+(b-a)*(j+1)/n, i, 0)
        reports.append(col.report(b, faces[i], backs[i]))
    return dict(colour="Estimated", admitted=False, grants=[], cells=col.n, steps=steps,
                subdivisions=steps-count, iterations=col.iterations, rear_insulated=bool(col.g[-1] == 0),
                history=reports)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("input", help="JSON with layers, forcing, step_s and optional rear_resistance")
    try:
        print(json.dumps(simulate(**read(cli.parse_args().input)), allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, IndexError, AttributeError, ValueError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(err), admitted=False, grants=[],
                              repair="Check layer dimensions, chart branches and contacts. Measure the initial "
                                     "phase state and plate histories. Refine the grid where balances fail.")))
        raise SystemExit(2) from err
