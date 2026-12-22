"""Check periodic geometry and size choices for the five pinned Bond even-acid crystals."""

import argparse
import hashlib
import itertools
import json
import math
import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from thermal_estimates import DomainError, check, report

PINS = {
    6: "fe4436901b284b78c88811d3620bd6f9642e70699554578f4b90b17654d58367",
    8: "8c91c90effdd74a2d278a5dad9d6625d4e68c4ac151e9bb31fb729f71ec52f67",
    10: "db678e65ee53754672b92c8c78260b4822e4553caf2d8e735f29c8d952471507",
    12: "ec9a3a1d0976c906693b826aec1be5864095bbdf01f9459ed2ac69736090ce34",
    14: "cb3d9982d8a82fa0ad90aa3c0cdb0714b04272fa05d9e6991ad1dded79cd807b",
}
FIX = "Check the original COD cell, setting, full occupancies, atom identities and bonds against Bond's deposit."
ORIGIN = (0, 0, 0)


def number(token):
    """Central coordinate or cell value, excluding its parenthesized standard uncertainty."""
    check(re.fullmatch(r"-?\d+(?:\.\d+)?(?:\(\d+\))?", token), "unexpected CIF number", FIX)
    value = float(token.split("(")[0])
    check(math.isfinite(value), "nonfinite CIF number", FIX)
    return value


@dataclass(frozen=True)
class Cell:
    a: float
    b: float
    c: float
    beta: float

    @property
    def heights(self):
        scale = math.sin(math.radians(self.beta))
        return self.a * scale, self.b, self.c * scale

    def cart(self, xyz):
        x, y, z = xyz
        angle = math.radians(self.beta)
        return self.a * x + self.c * z * math.cos(angle), self.b * y, self.c * z * math.sin(angle)

    def nearby(self, delta, radius):
        """All images in a ball. A vector's projection on each face normal bounds its fractional step."""
        bounds = []
        for step, h in zip(delta, self.heights, strict=True):
            reach = radius / h
            bounds.append(range(math.ceil(-step - reach - 1e-12), math.floor(-step + reach + 1e-12) + 1))
        for offset in itertools.product(*bounds):
            vec = self.cart(tuple(x + n for x, n in zip(delta, offset, strict=True)))
            if math.hypot(*vec) <= radius:
                yield offset, vec


def boxes(cell):
    """All diagonal replications within 5% of the literature comparison count."""
    scored = []
    for units in range(1, 116):
        if 20 * abs(4 * units - 437) > 437:
            continue
        for i in range(1, units + 1):
            if units % i:
                continue
            for j in range(1, units // i + 1):
                if units % (i * j):
                    continue
                copies = i, j, units // (i * j)
                spans = tuple(n * h for n, h in zip(copies, cell.heights, strict=True))
                ratio = max(spans) / min(spans)
                scored.append(
                    {"molecules": 4 * units, "copies": copies, "heights_A": spans, "aspect": ratio}
                )
    scored.sort(key=lambda item: item["aspect"])
    feasible = [box for box in scored if min(box["heights_A"]) > 28]
    return {
        "enumerated": len(scored),
        "beyond_28_A": len(feasible),
        "best_for_436": next(box for box in scored if box["molecules"] == 436),
        "best_after_spacing": feasible[0] if feasible else None,
        "qualifying": [box for box in feasible if box["aspect"] <= 1.25],
    }


def orbit(x, y, z):
    return (x, y, z), (-x, y + 0.5, 0.5 - z), (-x, -y, -z), (x, -0.5 - y, z - 0.5)


def cross(u, v):
    x, y, z = u
    p, q, r = v
    return y * r - z * q, z * p - x * r, x * q - y * p


def shear(cell, pairs, k):
    """Count distinct molecules and image-paired dimers in one of three explicit C6 boxes."""
    check(k in (0, 1, 2), "unscored shear", FIX)
    rows = (3, 1, 0), (0, 9, 1), (k, 0, 4)
    a, b, c = map(cell.cart, rows)
    volume = math.fsum(x * y for x, y in zip(a, cross(b, c), strict=True))
    spans = tuple(volume / math.hypot(*cross(u, v)) for u, v in ((b, c), (c, a), (a, b)))
    ratio = max(spans) / min(spans)
    units = 108 + k
    check(math.isclose(volume, units * cell.heights[0] * cell.b * cell.c), "supercell volume", FIX)
    # In this periodic box, b = -3a and c = -9b = 27a modulo cell translations.
    # Thus every primitive image is represented by a single step along a, modulo 108+k.
    mates = {}
    for r in range(units):
        for i, (j, (x, y, z), _, _) in pairs.items():
            mates[r, i] = ((r + x - 3 * y + 27 * z) % units, j)
    check(
        len(mates) == 4 * units and all(p != q and mates[q] == p for p, q in mates.items()),
        "incorrect dimer replication",
        FIX,
    )
    return {
        "rows": rows,
        "molecules": len(mates),
        "dimers": len(mates) // 2,
        "heights_A": spans,
        "aspect": ratio,
        "passes": min(spans) > 28 and ratio <= 1.25,
    }


def graph(n):
    """Expected connectivity of a neutral unbranched saturated acid in this deposit's labels."""
    edges = [("O1", "H1"), ("C1", "O1"), ("C1", "O2")]
    for i in range(2, n + 1):
        edges.append((f"C{i - 1}", f"C{i}"))
        edges.extend((f"C{i}", f"H{i}{letter}") for letter in ("ABC" if i == n else "AB"))
    return {frozenset(pair) for pair in edges}


def decode(text, n):
    """Narrow reader for these byte-pinned files only. No phase transition field enters this projection."""
    lines = text.splitlines()

    def get(key):
        values = [line.split(None, 1)[1].strip("'") for line in lines if line.startswith("_" + key + " ")]
        check(len(values) == 1, f"missing or ambiguous {key}", FIX)
        return values[0]

    def loop(first):
        check(lines.count(first) == 1, "missing or duplicate CIF loop", FIX)
        start = lines.index(first)
        end = lines.index("loop_", start)
        return [line for line in lines[start:end] if not line.startswith("_") and line.strip()]

    check(
        n in PINS
        and get("cod_database_code") == str(7050140 + n)
        and get("journal_paper_doi") == "10.1039/b307208h"
        and get("chemical_formula_sum") == get("chemical_formula_moiety") == f"C{n} H{2 * n} O2"
        and get("space_group_IT_number") == "14"
        and get("cell_formula_units_Z") == "4"
        and get("symmetry_space_group_name_Hall") == "-P 2ybc"
        and number(get("cell_angle_alpha")) == number(get("cell_angle_gamma")) == 90
        and loop("_symmetry_equiv_pos_as_xyz")
        == ["'x, y, z'", "'-x, y+1/2, -z+1/2'", "'-x, -y, -z'", "'x, -y-1/2, z-1/2'"],
        "wrong chemical identity, setting or orbit",
        FIX,
    )
    cell = Cell(*(number(get("cell_length_" + k)) for k in "abc"), number(get("cell_angle_beta")))
    check(0 < cell.beta < 180 and min(cell.heights) > 4, "invalid cell", FIX)
    vol = cell.heights[0] * cell.b * cell.c
    density = 4 * number(get("chemical_formula_weight")) / (0.602214076 * vol)
    check(abs(vol - number(get("cell_volume"))) <= 0.005 * vol, "volume discrepancy", FIX)
    check(abs(density - number(get("exptl_crystal_density_diffrn"))) < 0.002, "density discrepancy", FIX)
    sites = {}
    for line in loop("_atom_site_label"):
        fields = line.split()
        label = fields[0]
        check(
            len(fields) == 13
            and label not in sites
            and label[0] == fields[1]
            and fields[7:9] == ["1", "1"]
            and fields[-2:] == [".", "."],
            "partial, disordered or ambiguous site",
            FIX,
        )
        sites[label] = tuple(map(number, fields[2:5]))
    bonds = {}
    for line in loop("_geom_bond_atom_site_label_1"):
        left, right, length, image, _ = line.split()
        pair = frozenset((left, right))
        check(pair not in bonds and image == ".", "unexpected bond image", FIX)
        bonds[pair] = number(length)
    check(bonds.keys() == graph(n) and set(sites) == set().union(*bonds), "incomplete acid topology", FIX)
    expected = {
        (center, frozenset((left, right)))
        for center in sites
        for left, right in itertools.combinations(
            (other for other in sites if frozenset((center, other)) in bonds), 2
        )
    }
    angles = set()
    for line in loop("_geom_angle_atom_site_label_1"):
        left, center, right, _, s1, s2, _ = line.split()
        name = center, frozenset((left, right))
        check(name not in angles and s1 == s2 == ".", "unexpected angle image", FIX)
        angles.add(name)
    check(angles == expected, "inconsistent angle topology", FIX)
    meta = {
        "COD": 7050140 + n,
        "T_K": number(get("diffrn_ambient_temperature")),
        "volume_A3": vol,
        "calculated_density_g_cm3": density,
    }
    return cell, sites, bonds, meta


def difference(a, b):
    return tuple(x - y for x, y in zip(a, b, strict=True))


def contacts(cell, sites, bonds):
    """Count bonds and intermolecular contacts over a full primitive cell, retaining image labels."""
    positions = {label: orbit(*point) for label, point in sites.items()}
    shortest = math.inf
    max_bond = worst_error = 0
    pairs = {}
    for i in range(4):
        seen = set()
        for left, right in itertools.product(positions, repeat=2):
            pair = frozenset((left, right))
            for j in range(4):
                delta = difference(positions[right][j], positions[left][i])
                for shift, vec in cell.nearby(delta, 3.0):
                    length = math.hypot(*vec)
                    if i == j and shift == ORIGIN:
                        if pair in bonds:
                            seen.add(pair)
                            max_bond = max(max_bond, length)
                            worst_error = max(worst_error, abs(length - bonds[pair]))
                        elif left != right:
                            check(length > 1.55, "unexpected short intramolecular contact", FIX)
                        continue
                    shortest = min(shortest, length)
                    if (left, right) == ("O1", "O2") and length < 2.80:
                        oh = cell.cart(difference(positions["H1"][i], positions["O1"][i]))
                        ha = difference(vec, oh)
                        scale = math.hypot(*oh) * math.hypot(*ha)
                        check(scale > 0, "undefined hydrogen bond angle", FIX)
                        cosine = -math.fsum(x * y for x, y in zip(oh, ha, strict=True)) / scale
                        angle = math.degrees(math.acos(max(-1, min(1, cosine))))
                        if angle > 150:
                            check(i not in pairs, "nonunique dimer partner", FIX)
                            pairs[i] = j, shift, length, angle
        check(seen == bonds.keys(), "missing covalent contact", FIX)
    check(worst_error < 0.01 and shortest > max_bond, "bond or periodic overlap discrepancy", FIX)
    check(len(pairs) == 4, "incomplete hydrogen-bonded dimers", FIX)
    for i, (j, shift, _, _) in pairs.items():
        check(j == (i + 2) % 4 and pairs[j][:2] == (i, tuple(-v for v in shift)), "nonclosing dimer", FIX)
    return pairs, {
        "molecules": 4,
        "atoms": 4 * len(sites),
        "bonds": 4 * len(bonds),
        "max_bond_error_A": worst_error,
        "longest_bond_A": max_bond,
        "shortest_inter_A": shortest,
        "dimers": 2,
        "max_OO_A": max(p[2] for p in pairs.values()),
        "min_OHO_deg": min(p[3] for p in pairs.values()),
    }


def pinned(n):
    check(n in PINS, "unavailable crystal", FIX)
    with Path(f"quarantine/{7050140 + n}.cif").open("rb") as stream:
        raw = stream.read(16385)
    check(hashlib.sha256(raw).hexdigest() == PINS[n], "changed crystal source", FIX)
    return raw.decode("ascii")


def audit(n):
    cell, sites, bonds, meta = decode(pinned(n), n)
    pairs, geometry = contacts(cell, sites, bonds)
    if n == 6:
        meta["sheared_controls"] = [shear(cell, pairs, k) for k in range(3)]
    return dict(**meta, **geometry, boxes=boxes(cell))


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--controls", action="store_true", help="Also cross-check C8, C10, C12 and C14.")
    args = cli.parse_args()
    try:
        data = report(
            scope="Measured crystal geometry only. No fixed-pressure free energy or size convergence.",
            phase_data=None,
            crystals={f"C{n}": audit(n) for n in (PINS if args.controls else [6])},
        )
        print(json.dumps(data, allow_nan=False, indent=2))
        return 0
    except DomainError as exc:
        print(json.dumps(exc.detail), file=sys.stderr)
    except (OSError, LookupError, ValueError, ArithmeticError):
        print(json.dumps(DomainError("missing or malformed crystal", FIX).detail), file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
