"""Reconcile the Valladolid butanol/hexene tables without changing the original pressure trial."""

import argparse
import hashlib
import json
import math
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from collections import Counter, defaultdict
from decimal import Decimal
from fractions import Fraction as F
from itertools import combinations, pairwise, permutations, product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_coordinates as old
from thermal_equilibrium import outward
from thermal_estimates import DomainError, check, report

FIX = "Inspect the original balance sheets, vibrating-tube periods and calibration logs for the same runs."
XML_PIN = "8b68faed0b420cda5e1188574e0dac29d2a4223a7a608035755f174d860301c3"
GRID = tuple(product(old.TEMPS, old.PRESSURES))
MASSES = 74123, 84162  # g/kmol, butanol then hexene
X_WIDTH = F(1, 2000)  # mole fraction
E_WIDTH = F(1, 2000)  # half the last digit in cm³/mol


def pure(pdf, page, table, headings, name):
    """Read only the original pure reference columns at the 40 matched states."""
    check(hashlib.sha256(pdf).hexdigest() == old.THESIS, "changed thesis", FIX)
    cmd = ["pdftotext", "-layout", "-f", str(page), "-l", str(page), "-", "-"]
    text = subprocess.run(cmd, input=pdf, capture_output=True, check=True, timeout=20).stdout.decode()
    body = text.partition(f"Tabla 3.{table}.")[2].split("Tabla 3.", 1)[0]
    title = " ".join(body.lower().split())
    check(
        "densidad" in title
        and name in title
        and "0.7 kg" in title
        and "p/mpa" in title
        and " ".join(map(str, headings)) in title,
        "pure axes changed",
        FIX,
    )
    values = {}
    for line in body.splitlines():
        if not re.match(r"^\s*\d+\.\d\s+\d{3}\.\d\s", line):
            continue
        fields = line.split()
        check(
            len(fields) == len(headings) + 1 and all(re.fullmatch(r"\d{3}\.\d", s) for s in fields[1:]),
            "malformed pure row",
            FIX,
        )
        p = F(fields[0]) * 1_000_000
        for t, s in zip(headings, fields[1:], strict=True):
            if (t, p) in GRID:
                check((t, p) not in values, "duplicate pure row", FIX)
                values[t, int(p)] = F(s)
    check(values.keys() == set(GRID), "incomplete pure panel", FIX)
    return values


def xml_check(data, raw):
    """The XML and JSON are encodings of the same submission. Compare every property and axis."""
    check(hashlib.sha256(raw).hexdigest() == XML_PIN, "changed ThermoML XML", FIX)
    root = ET.fromstring(raw)
    for item in root.iter():
        item.tag = item.tag.split("}")[-1]
    total = 0
    groups = root.findall("PureOrMixtureData")
    check(len(groups) == len(data["PureOrMixtureData"]) == 7, "wrong group count", FIX)
    for g, a in zip(groups, data["PureOrMixtureData"], strict=True):
        check(
            int(g.findtext("nPureOrMixtureDataNumber")) == a["nPureOrMixtureDataNumber"],
            "ThermoML group mismatch",
            FIX,
        )
        for v, b in zip(g.findall("Variable"), a["Variable"], strict=True):
            owner = v.findtext("VariableID/RegNum/nOrgNum")
            check(
                (int(owner) if owner else None) == b["VariableID"].get("RegNum", {}).get("nOrgNum")
                and int(v.findtext("nVarNumber")) == b["nVarNumber"],
                "composition owner mismatch",
                FIX,
            )
        for r, b in zip(g.findall("NumValues"), a["NumValues"], strict=True):
            for axis, other in zip(r.findall("VariableValue"), b["VariableValue"], strict=True):
                check(
                    int(axis.findtext("nVarNumber")) == other["nVarNumber"]
                    and Decimal(axis.findtext("nVarValue")) == other["nVarValue"],
                    "axis mismatch",
                    FIX,
                )
            (prop,) = r.findall("PropertyValue")
            (value,) = b["PropertyValue"]
            check(
                Decimal(prop.findtext("nPropValue")) == value["nPropValue"]
                and Decimal(prop.findtext("CombinedUncertainty/nCombExpandUncertValue"))
                == value["CombinedUncertainty"]["nCombExpandUncertValue"],
                "reading or band mismatch",
                FIX,
            )
            total += 1
    return total


def read_sources(with_xml):
    pdf = Path("quarantine/Tesis1601-191120.pdf").read_bytes()
    densities, excess = old.tables(pdf)
    hexene = pure(pdf, 67, 7, old.TEMPS, "1-hexeno")
    butanol = pure(pdf, 72, 15, tuple(Decimal("273.15") + 10 * i for i in range(7)), "1-butanol")
    doc = old.study.nap.paper(*old.curvature.SOURCES["1-hexene"])
    old.curvature.project(doc, "1-hexene")
    source = old.density_cells(doc, "1-hexene")
    matched = old.match_series(source, densities)
    by_thesis = {v: k for k, v in matched.items()}
    sets = {row["nPureOrMixtureDataNumber"]: row for row in doc["PureOrMixtureData"]}
    axes = []
    for num, idx, owner in ((5, 2, 2), (6, 1, 1), (7, 0, 1)):
        group = sets[num]
        axis = group["Variable"][idx]["VariableID"]
        check(
            axis["RegNum"]["nOrgNum"] == owner
            and axis["VariableType"]["eComponentComposition"] == "Mole fraction",
            "wrong composition axis",
            FIX,
        )
        axes.append({v["VariableValue"][idx]["nVarValue"] for v in group["NumValues"]} - {0, 1})
    zero = {}
    pure_set = {}
    for row in sets[4]["NumValues"]:
        p, t = (v["nVarValue"] for v in row["VariableValue"])
        check((t, p * 1000) not in pure_set, "repeated pure reference", FIX)
        pure_set[t, p * 1000] = F(row["PropertyValue"][0]["nPropValue"])
    for row in sets[5]["NumValues"]:
        p, t, x = (v["nVarValue"] for v in row["VariableValue"])
        if x == 1:
            check((t, p * 1000) not in zero, "repeated endpoint", FIX)
            zero[t, p * 1000] = F(row["PropertyValue"][0]["nPropValue"])
    check(hexene.keys() <= zero.keys() == pure_set.keys(), "unmatched pure coordinates", FIX)
    info = {
        "matched_mixture_readings": len(source),
        "pure_hexene_archive_endpoint_repeats": sum(zero[k] == v for k, v in pure_set.items()),
        "pure_hexene_archive_endpoints": len(zero),
        "pure_hexene_matches": sum(zero[k] == hexene[k] for k in GRID),
        "pure_hexene_max_gap_kg_m3": float(max(abs(zero[k] - hexene[k]) for k in GRID)),
        "density_x2_in_both_x1_grids": len(set.intersection(*axes)),
        "density_x1_in_both_x1_grids": len({1 - x for x in axes[0]} & axes[1] & axes[2]),
        "archive_density_widths": dict(Counter(str(u) for _, u in source.values())),
        "xml_rows": xml_check(doc, Path("quarantine/je301301j.xml").read_bytes()) if with_xml else None,
    }
    feeds = sorted({k[0] for k in densities})
    xs = tuple(map(F, feeds))
    alt = tuple(F(by_thesis.get(x, x)) for x in feeds)
    check(
        len(by_thesis) == 5 and len(xs) == 6 and xs[4] == F(8689, 10000) and feeds[4] not in by_thesis,
        "unexpected unmatched series",
        FIX,
    )
    readings = [
        (
            tuple(F(densities[x, t, p]) for x in feeds),
            tuple(F(excess[x, t, p]) for x in feeds),
            butanol[t, p],
            hexene[t, p],
        )
        for t, p in GRID
    ]
    return xs, alt, tuple(i for i, x in enumerate(feeds) if x in by_thesis), readings, info


def x_interval(rho, excess, b, h, width, masses=MASSES):
    """All x compatible with one state. V^E is affine in x at fixed densities."""
    check(
        len(masses) == 2
        and all(type(v) in (F, int) for v in (rho, excess, b, h, width, *masses))
        and min(masses) > 0,
        "expected exact inputs and positive masses",
        FIX,
    )
    check(0 <= width < min(rho, b, h), "invalid density interval", FIX)
    m_b, m_h = masses
    ends = []
    for sign in (1, -1):
        # Minimum x takes large Vmix and small pure volumes. Reverse at maximum x.
        d = F(width * sign)
        intercept = m_h / (rho - d) - m_h / (h + d)
        right = m_b / (rho - d) - m_b / (b + d)
        check(intercept < right, "need increasing inverse endpoints", FIX)
        ends.append((excess - sign * E_WIDTH - intercept) / (right - intercept))
    return max(ends[0], F(0)), min(ends[1], F(1))


def inverse(xs, alt, readings, width, masses=MASSES):
    rows = []
    for i, x in enumerate(xs):
        bands = [x_interval(d[i], e[i], b, h, width, masses) for d, e, b, h in readings]
        left, right = max(a for a, _ in bands), min(z for _, z in bands)

        def support(q, bands=bands, left=left, right=right):
            flags = [a <= min(z, q + X_WIDTH) and z >= q - X_WIDTH for a, z in bands]
            return {
                "compatible": sum(flags),
                "up_to_20_MPa": sum(ok for ok, (_, p) in zip(flags, GRID, strict=True) if p <= 20_000_000),
                "common": left <= min(right, q + X_WIDTH) and right >= q - X_WIDTH,
            }

        rows.append(
            {
                "thesis_x": float(x),
                "alternative_x": float(alt[i]),
                "common_x": [outward(left, True), outward(right, False)] if left <= right else None,
                "thesis_band": support(x),
                "alternative_band": support(alt[i]),
            }
        )
    return rows


def restrictions(xs, density, indices, width=F(7, 10)):
    """For a line to meet all strips, each interior interval must intersect every bracketing chord.

    In two dimensions the triple test suffices (Helly). Precompute inclusive integer limits on
    the e-dependent part in 0.001 cm³/mol units for all permutations at this state.
    """
    check(
        3 <= len(indices) <= len(xs) <= 6
        and len(set(indices)) == len(indices)
        and all(type(i) is int and 0 <= i < len(xs) for i in indices),
        "invalid subset",
        FIX,
    )
    check(all(type(v) in (int, F) for v in (*xs, *density, width)), "expected exact strips", FIX)
    check(
        len(set(xs)) == len(xs) and all(0 < x < 1 and (10000 * x).denominator == 1 for x in xs),
        "expected distinct four-place feeds",
        FIX,
    )
    check(len(density) == len(xs) and 0 <= width < min(density), "bad density bounds", FIX)
    strips = {}
    for i in indices:
        mass = xs[i] * MASSES[0] + (1 - xs[i]) * MASSES[1]
        strips[i] = (mass / (density[i] + width) - E_WIDTH, mass / (density[i] - width) + E_WIDTH)
    cuts = []
    for i, j, k in combinations(sorted(indices, key=xs.__getitem__), 3):
        a = int((xs[k] - xs[j]) * 10000)
        b = int((xs[j] - xs[i]) * 10000)
        lo = (a + b) * strips[j][0] - a * strips[i][1] - b * strips[k][1]
        hi = (a + b) * strips[j][1] - a * strips[i][0] - b * strips[k][0]
        cuts.append((i, j, k, a, b, math.ceil(1000 * lo), math.floor(1000 * hi)))
    return cuts


def feasible(cuts, values):
    return all(
        lo <= (a + b) * values[j] - a * values[i] - b * values[k] <= hi for i, j, k, a, b, lo, hi in cuts
    )


def permutations_test(xs, readings, indices):
    """Use one column map across all temperatures and pressures. No relabeling per state."""
    panels = []
    for d, e, _, _ in readings:
        check(
            len(e) == len(xs) and all(type(x) in (int, F) and (1000 * x).denominator == 1 for x in e),
            "excess digits changed",
            FIX,
        )
        panels.append((restrictions(xs, d, indices), tuple(int(x * 1000) for x in e)))
    check(panels and len(indices) >= 5, "expected at least five columns and one state", FIX)

    def score(order):
        return sum(feasible(cuts, tuple(values[i] for i in order)) for cuts, values in panels)

    original = tuple(range(len(xs)))
    counts = Counter()
    nonzero = []
    for shuffled in permutations(indices):
        order = list(original)
        for i, j in zip(indices, shuffled, strict=True):
            order[i] = j
        hits = score(order)
        counts[hits] += 1
        if hits:
            nonzero.append({"source_indices": [order[i] for i in indices], "compatible": hits})
    omitted = []
    for n in (1, 2):
        for skip in combinations(indices, n):
            tested = sum(
                feasible([row for row in cuts if set(skip).isdisjoint(row[:3])], values)
                for cuts, values in panels
            )
            omitted.append({"skip": [float(xs[i]) for i in skip], "compatible": tested})
    return {
        "printed": score(original),
        "mapping_scores": dict(sorted(counts.items())),
        "omissions": omitted,
        "nonzero": nonzero,
    }


def shared_pure(xs, readings, keep, width):
    """At a state, both reference volumes must jointly serve every retained mixture."""
    fits = 0
    for d, e, b, h in readings:
        cells = {}

        def add(q, rho, excess, rounding, cells=cells):
            check(rho > width > 0 and q not in cells, "invalid shared reference", FIX)
            mass = q * MASSES[0] + (1 - q) * MASSES[1]
            lo = mass / (rho + width) - excess - rounding
            hi = mass / (rho - width) - excess + rounding
            cells[q] = ((lo + hi) / 2, (hi - lo) / 2)

        add(F(0), h, 0, 0)
        add(F(1), b, 0, 0)
        for i in keep:
            add(xs[i], d[i], e[i], E_WIDTH)
        fits += old.line_fit(cells)[0] <= 1
    return fits


def plot_limits(xs, readings):
    """A vertical range exclusion is sufficient at any x. No raw point markers are visible."""
    check(len(readings) == len(GRID), "missing plot grid", FIX)
    outside = [0] * len(xs)
    count = 0
    # Manual transcription of PDF pp. 97–98. Last two frames have lower limit -0.7.
    for (t, p), (_, values, _, _) in zip(GRID, readings, strict=True):
        if p not in (100000, 5000000, 15000000, 30000000):
            continue
        count += 1
        low = F(-6 if t in old.TEMPS[:2] else -7, 10)
        pad = F(1, 100) + E_WIDTH
        for i, v in enumerate(values):
            outside[i] += not low - pad <= v <= F(6, 10) + pad
    return {"points_per_series": count, "outside_frame": outside, "central_x_identifiable": False}


PRESSURE_MPA = (5, 10, 15, 20)
DRIFT = {"global": (), "feed": (0,), "state": (1, 2), "feed_temperature": (0, 1), "reading": (0, 1, 2)}


def chord(xs):
    """Coefficients of the middle feed less the endpoint chord, including molar mass."""
    a, x, b = xs
    check(
        all(isinstance(v, F) for v in xs) and 0 < a < x < b < 1, "unordered or approximate composition", FIX
    )
    w = (x - a) / (b - a)
    return tuple(c * (q * MASSES[0] + (1 - q) * MASSES[1]) for q, c in zip(xs, (w - 1, 1, -w), strict=True))


def pressure_terms(xs, densities):
    """Signed numerator and denominator of each contribution to the 5 to 20 MPa trapezoid."""
    coeff = chord(xs)
    scale = F(old.TEMPS[1]) / 20**2
    check(len(densities) == 36, "expected 36 density cells", FIX)
    terms = {}
    for i, j, k in product(range(3), range(3), range(4)):
        d = densities[i, j, k]
        check(isinstance(d, F) and d > 1, "expected exact density above 1 kg/m3", FIX)
        weight = F(5, 2) if k in (0, 3) else F(5)
        terms[i, j, k] = coeff[i] * scale * (-1, 2, -1)[j] * weight, d
    return terms


def pressure_ceiling(terms, group, r, shift=F(13, 20)):
    """Enclose the maximum over independent reading errors plus one offset per group.

    The lower endpoint is attained at a concrete corner. The upper endpoint uses the
    exact remainder in 1/(d+u) = 1/d - u/d² + u²/[d²(d+u)].
    """
    check(
        group in DRIFT and all(type(v) in (int, F) and v >= 0 for v in (r, shift)),
        "invalid calibration scenario",
        FIX,
    )
    blocks = defaultdict(list)
    for key, (c, d) in terms.items():
        check(isinstance(c, F) and isinstance(d, F) and d > shift + r, "unsafe reciprocal band", FIX)
        block = tuple(key[i] for i in DRIFT[group])
        blocks[block].append((c, d - r if c > 0 else d + r))
    lower = upper = F(0)
    for values in blocks.values():
        lower += max(sum(c / (d + u) for c, d in values) for u in (-shift, 0, shift))
        upper += sum(c / d for c, d in values) + shift * abs(sum(c / d**2 for c, d in values))
        upper += sum(c * shift**2 / (d**2 * (d - shift)) for c, d in values if c > 0)
    check(blocks and lower <= upper, "could not bound calibration effect", FIX)
    return lower, upper


def compression_witness(xs, densities):
    """Construct two strictly compressing C² interpolants with the same endpoint densities."""
    coeff = chord(xs)
    volumes = {}
    for i, j in product(range(3), repeat=2):
        mass = xs[i] * MASSES[0] + (1 - xs[i]) * MASSES[1]
        volumes[i, j] = [mass / densities[i, j, k] for k in range(4)]
    linear = min(a - b for row in volumes.values() for a, b in pairwise(row)) / 2
    check(linear > 0, "noncompressing input series", FIX)
    center = delta = F(0)
    for (i, j), row in volumes.items():
        mass = xs[i] * MASSES[0] + (1 - xs[i]) * MASSES[1]
        c = 5 * coeff[i] / mass * F(old.TEMPS[1]) / 20**2 * (-1, 2, -1)[j]
        for a, b in pairwise(row):
            center += c * (a + b) / 2
            # Reserve the same linear drop on every segment. For its residual drop, use
            # 10u³-15u⁴+6u⁵ ± 10u³(1-u)³, with means 1/2 ± 1/14 on 0..1.
            delta += abs(c) * (a - b - linear) / 14
    return {
        "trapezoid": float(center),
        "linear_drop_cm3_mol": float(linear),
        "two_integrals": [outward(center - delta, False), outward(center + delta, True)],
    }


def pressure_design(xs, alt, readings):
    """Conditional design for one matched stock at each of three uncertain compositions."""
    indices = (0, 2, 3)
    data = {k: v[0] for k, v in zip(GRID, readings, strict=True)}
    densities = {
        (i, j, k): data[old.TEMPS[j], p * 1_000_000][index]
        for i, index in enumerate(indices)
        for j in range(3)
        for k, p in enumerate(PRESSURE_MPA)
    }
    hull = [(min(xs[i], alt[i]) - X_WIDTH, max(xs[i], alt[i]) + X_WIDTH) for i in indices]
    # For fixed densities, multiplying by b-a makes the chord multiaffine in (a,x,b).
    # The denominator stays positive, so a maximum over the box is attained at a vertex.
    vertices = [pressure_terms(q, densities) for q in product(*hull)]
    cp_error = F(1, 100)
    curvature = F(1, 1000)
    coefficient = F(sum((b - a) ** 3 for a, b in pairwise(PRESSURE_MPA)), 12)
    budget = 8 * cp_error + coefficient * curvature
    scenarios = {}
    for r in (F(1, 200), F(1, 20)):
        cases = {}
        for group in DRIFT:
            lo, hi = (max(v) for v in zip(*(pressure_ceiling(t, group, r) for t in vertices), strict=True))
            status = "separated" if hi < -budget else "insufficient" if lo >= -budget else "unresolved"
            cases[group] = {
                "max_trapezoid": [outward(lo, True), outward(hi, False)],
                "budget_test": status,
                "sufficient_curvature_below": outward(max(0, (-hi - 8 * cp_error) / coefficient), True),
            }
        scenarios[str(r)] = cases
    return {
        "densities": len(densities),
        "x_hulls": [list(map(float, pair)) for pair in hull],
        "shift_kg_m3": 0.65,
        "endpoint_error_J_mol_K": float(cp_error),
        "curvature_J_mol_K_MPa3": float(curvature),
        "budget_J_mol_K": float(budget),
        "scenarios": scenarios,
        "monotone_only": {
            label: compression_witness(tuple(q[i] for i in indices), densities)
            for label, q in (("thesis", xs), ("archive", alt))
        },
    }


def audit(with_xml=False):
    xs, alt, matched, readings, info = read_sources(with_xml)
    choices = {
        "thesis": xs,
        "archive": alt,
        "central_only": (*xs[:2], alt[2], *xs[3:]),
        "nominal": tuple(round(x, 2) for x in xs),
        "reverse_thesis": tuple(1 - x for x in xs),
        "reverse_archive": tuple(1 - x for x in alt),
    }
    groups = {"matched": matched, "all": tuple(range(len(xs)))}
    keep = {"matched": matched, "outer_and_center": (0, 2, 5), "three_middle": (1, 2, 3)}
    return report(
        sources=info,
        conditions=len(GRID),
        plot_limits=plot_limits(xs, readings),
        pressure_design=pressure_design(xs, alt, readings),
        with_shared_pure={
            label: {
                str(width): {k: shared_pure(q, readings, ids, width) for k, ids in keep.items()}
                for width in (F(7, 10), F(1, 20))
            }
            for label, q in choices.items()
        },
        unrestricted_pure={
            key: {label: permutations_test(q, readings, ind) for label, q in choices.items()}
            for key, ind in groups.items()
        },
        printed_pure={
            mode: inverse(xs, alt, readings, width, mass)
            for mode, width, mass in (
                ("reported", F(7, 10), MASSES),
                ("rounding", F(1, 20), MASSES),
                ("thesis_masses", F(1, 20), (74120, 84160)),
            )
        },
        basis="Post-reveal table consistency. Composition and density bands are conditional scenarios. "
        "The unmatched sixth feed retains its thesis label. No recovered sample assignment or correction.",
        next_experiment=FIX,
    )


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--xml", action="store_true", help="Check the XML against JSON as a second encoding.")
    args = cli.parse_args()
    try:
        print(json.dumps(audit(args.xml), indent=2, sort_keys=True, allow_nan=False))
        return 0
    except DomainError as exc:
        print(json.dumps(exc.detail), file=sys.stderr)
    except (ArithmeticError, ValueError, LookupError, ET.ParseError, OSError, subprocess.SubprocessError):
        print(json.dumps(DomainError("incomplete source comparison", FIX).detail), file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
