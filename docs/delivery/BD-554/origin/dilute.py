"""Independent dilute limits of the fixed-bond nitrogen interaction at the crossing temperature."""

import json
import math
import sys
import time
from collections import Counter
from itertools import pairwise, product
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.stats import qmc

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bond_check
import fluid
import matched_fluid
import score
import triangle
from study import check, refusal, report

BOXES = (18.5, 21.5)
R = 9.0
M = fluid.MOLAR
REPS = 16
MESHES = (900, 1800, 3600)
MESH_POWER, IMAGE_POWER, DIRECT_POWER = 17, 16, 19
PI = math.pi


def partition_check(length, diameter):
    """Compute Q_n/V^n (including 1/n!) from excluded volumes, then invert log Xi.

    For 3 spheres, subtract from the third particle's free volume two excluded balls.
    Add their overlap at allowed separations d..2d. The integral of the overlap
    pi(4d+r)(2d-r)^2/12 over this shell is 17/32 of a squared excluded volume.
    """
    check(0 <= diameter <= length / 3 and length > 0, "sphere exclusion can wind")
    volume = length**3
    s = (4 * PI / 3) * diameter**3 / volume
    a = (1 - s) / 2
    b = ((1 - s) * (1 - 2 * s) + 17 / 32 * s**2) / 6
    b2 = volume * (a - 0.5)
    b3 = volume**2 * (b - a + 1 / 3)
    return {
        "length_A": length,
        "diameter_A": diameter,
        "Q_over_Vn": [1, 1, a, b],
        "B2": -b2 / M,
        "B3": (4 * b2**2 - 2 * b3) / M**2,
        "exact_B2": 2 * PI * diameter**3 / (3 * M),
        "exact_B3": 5 * PI**2 * diameter**6 / (18 * M**2),
    }


def shells(length, cutoff):
    """Only offsets with norm below three cutoffs have positive measure."""
    check(0 < 2 * cutoff < length, "overlapping cutoff balls")
    # 3R/L < 1.5, so each lattice component is -1, 0 or 1.
    counts = Counter(sum(i * i for i in v) for v in product((-1, 0, 1), repeat=3))
    return [
        (length * math.sqrt(k), counts[k]) for k in sorted(counts) if k and length * math.sqrt(k) < 3 * cutoff
    ]


def sphere_image(distance, radius):
    """Exact positive B3 contribution per noncentral image of a hard-core Mayer ball."""
    check(distance > 2 * radius > 0, "invalid sphere image")
    slack = max(3 * radius - distance, 0)
    integral = sum(
        math.comb(3, j) * (-1) ** j * radius ** (3 - j) * slack ** (4 + j) / math.factorial(4 + j)
        for j in range(4)
    )
    return 4 * PI**2 * integral / (3 * distance * M**2)


def stats(values):
    values = np.asarray(values)
    check(values.ndim == 1 and len(values) >= 2 and np.isfinite(values).all(), "invalid replicates")
    return {"mean": float(values.mean()), "se": float(values.std(ddof=1) / math.sqrt(len(values)))}


def draws(dim, start, power, deadline):
    for seed in range(start, start + REPS):
        check(time.monotonic() < deadline, "dilute integration budget exhausted")
        yield qmc.Sobol(dim, seed=seed).random_base2(power)


def midpoint(potential, weights, bins, count, deadline):
    dr = R / count
    r = (np.arange(count) + 0.5) * dr
    f = -np.ones((len(weights), count))
    active = r >= potential.x[0]
    f[:, active] = np.expm1(potential(r[active]))
    mean = weights @ f
    b2 = -2 * PI * dr * (mean @ (r * r)) / M
    independent = triangle.radial(mean, dr) / M**2
    prob = r * (weights @ abs(f) + 1e-12)
    prob /= prob.sum()
    cdf = prob.cumsum()
    cdf[-1] = 1
    # Identical scrambles on each mesh for the uncertainty of *differences*.
    values = [
        independent + triangle.correction(x, f, mean, dr, bins, cdf, r * dr / prob) / M**2
        for x in draws(9, 19100, MESH_POWER, deadline)
    ]
    return {
        "bins": count,
        "B2": b2,
        "independent_edges_B3": independent,
        "replicate_B3": values,
        "B3": stats(values),
    }


def image_geometry(points, distance, radius):
    """Integrate a closed three-edge path ending at one periodic image.

    With d the resultant length of the first two edges, the measure after
    averaging rotations is 4 pi^2 r s t dr ds dt dd / D. For D>2R the
    interval D-t < d < r+s suffices. Sample the three deficits R-r etc.
    uniformly on their simplex, then d uniformly conditional on the sides.
    """
    check(2 * radius < distance < 3 * radius, "empty or overlapping image")
    slack = 3 * radius - distance
    a, b, c = np.sort(points[:, :3], axis=1).T
    r, s, t = radius - slack * a, radius - slack * (b - a), radius - slack * (c - b)
    width = slack * (1 - c)
    d = distance - t + width * points[:, 3]
    phi = 2 * PI * points[:, 4]
    u = np.clip((d * d + r * r - s * s) / (2 * d * r), -1, 1)
    v = np.clip((distance**2 - d * d - t * t) / (2 * d * t), -1, 1)
    x, y = np.sqrt(1 - u * u), np.sqrt(1 - v * v)
    ab = np.column_stack((x, np.zeros_like(x), u))
    bc = np.column_stack((-r * x / s, np.zeros_like(x), (d - r * u) / s))
    ca = np.column_stack((y * np.cos(phi), y * np.sin(phi), v))
    measure = (4 * PI**2 / distance) * (slack**3 / 6) * r * s * t * width
    return ((r, ab), (s, bc), (t, ca)), measure


def image_sample(points, distance, potential, bins):
    edges, measure = image_geometry(points, distance, R)
    axes = [triangle.unit_vectors(points[:, k : k + 2]) for k in (5, 7, 9)]
    for i, (r, direction) in enumerate(edges):
        mask = r >= potential.x[0]
        row = triangle.cells(axes[i][mask], axes[(i + 1) % 3][mask], direction[mask], *bins)
        f = -np.ones_like(r)
        f[mask] = np.expm1(potential(r[mask])[row, np.arange(len(row))])
        measure *= f
    return -measure.mean() / (3 * M**2)


def images(length, start, potential, bins, deadline):
    rows = []
    for i, (distance, count) in enumerate(shells(length, R)):
        seed = start + 100 * i
        values = [
            count * image_sample(x, distance, potential, bins) for x in draws(11, seed, IMAGE_POWER, deadline)
        ]
        rows.append(
            {"D_A": distance, "count": count, "seed": seed, "replicate_B3": values, "B3": stats(values)}
        )
    return rows


def direction(points):
    azimuth = 2 * PI * points[:, 0]
    cosine = 1 - 2 * points[:, 1]
    sine = np.sqrt((1 - cosine) * (1 + cosine))
    return np.stack((sine * np.cos(azimuth), sine * np.sin(azimuth), cosine), axis=1)


class Cartesian:
    """Use the actual simulation's piecewise cubics and fold rule on continuous 3D positions."""

    def __init__(self, grid, temperature, weights):
        self.knots = np.array(grid["knots"])
        self.coeff = np.array(grid["polynomials"])
        self.temp = temperature
        self.boundaries = np.array(grid["boundaries"])
        self.cells = np.array(grid["cells"])
        # This table affects efficiency alone. Every volume element has positive probability.
        edges = np.linspace(0, self.knots[-1], 901)
        mid = (edges[1:] + edges[:-1]) / 2
        absolute = sum(w * abs(self.mayer(mid, i)) for i, w in enumerate(weights))
        self.lower = edges[:-1] ** 3
        self.vol = np.diff(edges**3)
        mass = (absolute + 0.003) * self.vol
        self.cdf = mass.cumsum()
        self.cdf /= self.cdf[-1]
        self.prob = np.diff(self.cdf, prepend=0)
        check(np.all(self.prob > 0), "incomplete radial proposal")

    def mayer(self, r, row):
        active = (r >= self.knots[0]) & (r < self.knots[-1])
        j = np.searchsorted(self.knots, r[active], side="right") - 1
        x = r[active] - self.knots[j]
        a, b, c, d = self.coeff[np.broadcast_to(row, r.shape)[active], j].T
        f = np.where(r < self.knots[0], -1.0, 0.0)
        f[active] = np.expm1(-(((a * x + b) * x + c) * x + d) / self.temp)
        return f

    def edge(self, xyz, u, v):
        r = np.linalg.norm(xyz, axis=1)
        n = xyz / np.where(r > 0, r, 1)[:, None]
        a, b = (np.einsum("ij,ij->i", axis, n) for axis in (u, v))
        den = np.sqrt(np.maximum((1 - a * a) * (1 - b * b), 1e-30))
        az = (np.einsum("ij,ij->i", u, v) - a * b) * np.where(a * b < 0, -1, 1) / den
        i, j = (np.searchsorted(self.boundaries, abs(c)) for c in (a, b))
        k = np.searchsorted([-math.sqrt(0.5), 0, math.sqrt(0.5)], -az, side="right")
        return self.mayer(r, self.cells[i, j, k])

    def position(self, points):
        q = points[:, 0]
        j = np.searchsorted(self.cdf, q, side="right")
        fraction = 1 - (self.cdf[j] - q) / self.prob[j]
        r = np.cbrt(self.lower[j] + fraction * self.vol[j])
        return r[:, None] * direction(points[:, 1:]), (4 * PI / 3) * self.vol[j] / self.prob[j]

    def sample(self, points):
        x, wx = self.position(points[:, :3])
        y, wy = self.position(points[:, 3:6])
        a, b, c = (direction(points[:, k : k + 2]) for k in (6, 8, 10))
        fx, fy = wx * self.edge(x, a, b), wy * self.edge(y, a, c)
        b2 = -np.mean(fx + fy) / (4 * M)
        factor = -fx * fy / (3 * M**2)
        z = y - x
        isolated = self.edge(z, b, c)
        shifts = []
        for length in BOXES:
            # x and y already lie inside the central cell. Only BC can wind.
            offset = np.rint(z / length)
            changed = (offset != 0).any(axis=1)
            image = self.edge((z - length * offset)[changed], b[changed], c[changed])
            shifts.append(factor[changed] @ (image - isolated[changed]) / len(points))
        return np.array([b2, np.mean(factor * isolated), *shifts])

    def integrate(self, deadline):
        # Keep the full Sobol net per replicate. Batch only for memory.
        rows = []
        for seed in range(22100, 22100 + REPS):
            sampler = qmc.Sobol(12, seed=seed)
            blocks = []
            for _ in range(2 ** (DIRECT_POWER - 15)):
                check(time.monotonic() < deadline, "Cartesian integration budget exhausted")
                blocks.append(self.sample(sampler.random(2**15)))
            rows.append(np.mean(blocks, axis=0))
        return np.array(rows)


def contrast(delta, se, ceiling=250, floor=0):
    limit = max(floor, 3 * se)
    return {
        "delta": delta,
        "se": se,
        "limit": limit,
        "se_ceiling": ceiling,
        "pass": bool(abs(delta) <= limit and se <= ceiling),
    }


def compare(left, right, floor=0):
    return contrast(left["mean"] - right["mean"], math.hypot(left["se"], right["se"]), floor=floor)


def summarize(meshes, shells_by_box, direct, gauss):
    fine = meshes[-1]
    b2, isolated = stats(direct[:, 0]), stats(direct[:, 1])
    checks = {
        "fine_minus_gauss_B2": contrast(fine["B2"] - gauss, 0, 0, 0.01),
        "direct_minus_gauss_B2": contrast(b2["mean"] - gauss, b2["se"], 0.6),
        "isolated_A_minus_B": compare(fine["B3"], isolated),
    }
    for previous, current in pairwise(meshes):
        drift = stats(np.subtract(current["replicate_B3"], previous["replicate_B3"]))
        checks[f"paired_B3_{current['bins']}_minus_{previous['bins']}"] = contrast(
            drift["mean"], drift["se"], floor=25
        )
    boxes = []
    for i, (length, rows) in enumerate(zip(BOXES, shells_by_box, strict=True)):
        # Each shell has its own independent scramble sequence. Pair each
        # scramble with one independent isolated draw. In B the shift and
        # the isolated estimate use the same positions and must stay paired.
        a = np.sum([row["replicate_B3"] for row in rows], axis=0)
        b = direct[:, 2 + i]
        shift_a, shift_b = stats(a), stats(b)
        total_a = stats(a + fine["replicate_B3"])
        total_b = stats(b + direct[:, 1])
        checks[f"periodic_A_minus_B_{length}"] = compare(total_a, total_b)
        checks[f"shift_A_minus_B_{length}"] = contrast(
            shift_a["mean"] - shift_b["mean"], math.hypot(shift_a["se"], shift_b["se"]), 5, 1
        )
        boxes.append(
            {
                "length_A": length,
                "shells": rows,
                "shift_A": shift_a,
                "shift_B": shift_b,
                "periodic_A": total_a,
                "periodic_B": total_b,
            }
        )
    return {
        "direct": {
            "B2": b2,
            "B3": isolated,
            "columns": ["B2", "isolated_B3", "shift_18.5", "shift_21.5"],
            "replicates": direct.tolist(),
        },
        "boxes": boxes,
        "checks": checks,
        "numerical_agreement": all(row["pass"] for row in checks.values()),
    }


def inputs():
    crossing = score.load_diagnostic("crossing.json")
    identity, pair, grid, _ = list(matched_fluid.cases())[1]
    label, energy, weights, _ = list(bond_check.matched_surfaces())[1]
    temp = crossing["T_K"]
    check(
        identity == crossing["interaction"]
        and identity["basis"] == label == "QZ"
        and crossing["length_A"] == BOXES[0]
        and crossing["cutoff_A"] == grid["knots"][-1] == R,
        "incompatible crossing interaction",
    )
    knots = grid["knots"]
    potential = PchipInterpolator(knots, -energy[:, : len(knots)] / temp, axis=1, extrapolate=False)
    bins = triangle.angular_bins(3, 4)
    return identity, temp, pair.state(temp), potential, weights, bins, Cartesian(grid, temp, weights)


def diagnose():
    deadline = time.monotonic() + 1000
    identity, temp, state, potential, weights, bins, cartesian = inputs()
    controls = [partition_check(length, d) for length in BOXES for d in (0, 3.5)]
    check(
        all(abs(c["B2"] - c["exact_B2"]) < 1e-9 and abs(c["B3"] - c["exact_B3"]) < 1e-7 for c in controls),
        "failed ideal or excluded-volume control",
    )
    meshes = [midpoint(potential, weights, bins, n, deadline) for n in MESHES]
    by_box = [images(length, 20100 + i * 1000, potential, bins, deadline) for i, length in enumerate(BOXES)]
    direct = cartesian.integrate(deadline)
    check(time.monotonic() <= deadline, "dilute integration exceeded budget")
    return report(
        schema="fchem.n2.dilute.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        crossing_sha256=score.DIAGNOSTICS["crossing.json"],
        interaction=identity,
        T_K=temp,
        cutoff_A=R,
        B2_unit="cm3/mol",
        B3_unit="cm6/mol2",
        controls=controls,
        scrambles=REPS,
        mesh_seed=19100,
        direct_seed=22100,
        samples_per_scramble={"mesh": 2**MESH_POWER, "image": 2**IMAGE_POWER, "direct": 2**DIRECT_POWER},
        gauss_B2=state.b2 / M,
        closure_B3=10 * (state.volume / M) ** 2,
        meshes=meshes,
        **summarize(meshes, by_box, direct, state.b2 / M),
    )


if __name__ == "__main__":
    try:
        print(json.dumps(diagnose(), allow_nan=False, indent=2))
    except (ValueError, KeyError, TypeError, IndexError, OSError, ArithmeticError, RuntimeError) as exc:
        refusal(
            exc, "invalid dilute calculation", "Check the archived fixed-bond grid and crossing temperature."
        )
