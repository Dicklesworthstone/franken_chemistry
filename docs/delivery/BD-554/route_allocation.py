"""Equilibrium heat from three supported carrier allocations. See ROUTE_ALLOCATION.md."""

import json
import sys
from copy import deepcopy
from dataclasses import dataclass
from fractions import Fraction as F
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_score as score
import clearing_trial as trial
import melt_window as mw
import route_inventory as inventory
import route_support as support
import route_uncertainty as ledger
from thermal_estimates import DomainError, check, report

VERTICES = ((1, 0), (0, 1), (0, 0))
WORK = "Bound differential work, wall heat, excess interface area and surface enthalpy per area."
STATE = "Match final state, mass and work basis. Identify the dry and saturated polymorphs in every arm."
FRACTIONS = "Supply exact fractions of carrier only, or balanced carrier weighings with simultaneous errors."


def strings(values):
    return [str(x) for x in values]


def sign(lo, hi):
    return "positive" if lo > 0 else "negative" if hi < 0 else "unresolved"


def affine(form, point):
    return form[0] * point[0] + form[1] * point[1] + form[2]


def triangle(points):
    """Barycentric coordinates as three affine functions of (a,b)."""
    forms = []
    for i in range(3):
        x, y = points[(i + 1) % 3]
        u, v = points[(i + 2) % 3]
        line = (y - v, u - x, x * v - u * y)
        det = affine(line, points[i])
        check(det != 0, "collinear controls", support.REPLACE)
        forms.append(tuple(F(c, det) for c in line))
    return tuple(forms)


def combination(forms, values):
    return tuple(mw.dot(col, values) for col in zip(*forms, strict=True))


@dataclass(frozen=True)
class HeatPlane:
    bath: str
    dx: str
    certificate: str
    points: tuple
    weights: tuple
    # One lower and upper affine surface per joint calibration scenario.
    scenarios: tuple
    residual_g: tuple
    basis: str

    def interval(self, point):
        inventory.allocation(1, *point)
        check(all(affine(w, point) >= 0 for w in self.weights), "outside supported anchor hull", support.REPLACE)
        return (
            min(affine(lower, point) for _, lower, _ in self.scenarios),
            max(affine(upper, point) for _, _, upper in self.scenarios),
        )

    def describe(self, targets):
        check(targets, "missing target allocation", FRACTIONS)
        intervals = [self.interval(p) for p in targets]
        lo = min(pair[0] for pair in intervals)
        hi = max(pair[1] for pair in intervals)
        limits = [self.interval(p) for p in self.points]
        slopes = [f for _, low, high in self.scenarios for f in (low, high)]
        return report(
            scope="conditional terminal heat only, positive into active fill",
            basis=self.basis,
            bath_K=self.bath,
            dx=self.dx,
            support_sha256=self.certificate,
            supported_triangle=[strings(p) for p in self.points],
            anchor_reserves_g=[[strings(pair) for pair in bed] for bed in self.residual_g],
            anchor_q_J_g=[strings(v) for v in limits],
            hull_extrema_J_g=strings([min(v[0] for v in limits), max(v[1] for v in limits)]),
            slope_signs=[
                sign(min(x), max(x))
                for x in ([f[0] for f in slopes], [f[1] for f in slopes], [f[0] - f[1] for f in slopes])
            ],
            allocations=[strings(p) for p in targets],
            anchor_weights=[strings(affine(w, p) for w in self.weights) for p in targets],
            q_infinity_J_g=strings((lo, hi)),
            sign=sign(lo, hi),
            physical_use=DomainError("common state and phase evidence unverified", STATE).detail,
        )


def point(values):
    check(isinstance(values, list) and len(values) == 2, "expected carrier coordinates", FRACTIONS)
    p = tuple(map(ledger.number, values))
    inventory.allocation(1, *p)
    return p


def weighed_targets(rows, total):
    """Conserve a fixed total under each named transfer between compartments."""
    check(isinstance(rows, list) and len(rows) == 3, "expected M,T,isolated carrier g", FRACTIONS)
    nominal, effects = [], {}
    for i, r in enumerate(rows):
        check(
            isinstance(r, dict) and set(r) == {"g", "effects_g"} and isinstance(r["effects_g"], dict),
            "invalid carrier reading",
            FRACTIONS,
        )
        nominal.append(ledger.number(r["g"]))
        for source, value in r["effects_g"].items():
            check(ledger.identifier(source), "missing weighing source", FRACTIONS)
            effects.setdefault(source, [F(0)] * 3)[i] = ledger.number(value)
    check(
        total > 0 and sum(nominal) == total and len(effects) <= 8 and all(sum(v) == 0 for v in effects.values()),
        "unbalanced split or too many errors",
        FRACTIONS,
    )
    out = set()
    for signs in product((-1, 1), repeat=len(effects)):
        masses = [
            v + sum(s * e[i] for s, e in zip(signs, effects.values(), strict=True)) for i, v in enumerate(nominal)
        ]
        check(min(masses) >= 0, "negative carrier dose", FRACTIONS)
        out.add(tuple(v / total for v in masses[:2]))
    return sorted(out)


def heat_number(value):
    """Integrated areas produce reduced fractions longer than individual instrument readings."""
    if isinstance(value, str) and 32 < len(value) <= 1024 and "/" in value:
        numerator, _, denominator = value.partition("/")
        if numerator.removeprefix("-").isascii() and numerator.removeprefix("-").isdigit() and (
            denominator.isascii() and denominator.isdigit() and int(denominator) > 0
        ):
            exact = F(int(numerator), int(denominator))
            check(str(exact) == value, "noncanonical integrated heat", WORK)
            return exact
    return ledger.number(value)


def compile_plane(packet, panel, weighing=None, *, signed=None):
    """No unsigned import shortcut. Regenerate the archived support even on signed input."""
    trusted = (
        support.verify(packet, weighing, allow_synthetic=isinstance(panel, dict)
                       and panel.get("basis") == "synthetic")
        if signed is None
        else support.verify_signed(packet, *signed, weighing=weighing)
    )
    check(
        isinstance(panel, dict)
        and set(panel)
        == {
            "basis",
            "support_sha256",
            "bath_K",
            "dx",
            "pressure_kPa",
            "time",
            "anchors",
            "work_wall_J_g",
            "area_difference_cm2",
            "surface_enthalpy_J_m2",
            "gain_bound",
        }
        and panel["basis"] in ("synthetic", "conditional", "ideal")
        and panel["time"] == "equilibrium"
        and panel["pressure_kPa"] == 101
        and panel["support_sha256"] == trusted["certificate_sha256"],
        "wrong support, conditions or heat basis",
        STATE,
    )
    region = next(
        (r for r in trusted["regions"] if (r["bath_K"], r["dx"]) == (panel["bath_K"], panel["dx"])), None
    )
    check(region is not None, "unsupported bath or saturation stress", support.PHASE)
    corners, _ = support.charges(trusted["inventory"], weighing)
    anchors = panel["anchors"]
    check(isinstance(anchors, list) and len(anchors) == 3, "need three controls", support.REPLACE)
    points, reserves, heats, widths = [], [], [], []
    expected = {k: v["phase_ids"] for k, v in region["beds"].items()}
    for arm in anchors:
        check(
            isinstance(arm, dict)
            and set(arm)
            == {
                "fraction_C",
                "q_J_g",
                "error_J_g",
                "phases",
                "dry_form",
                "wet_form",
                "pure_saturated",
                "pooled_state",
                "loss_g",
                "work_corrected",
                "carrier_liquid",
            }
            and arm["phases"] == expected
            and arm["pure_saturated"] is True
            and arm["carrier_liquid"] is True
            and arm["work_corrected"] is True
            and ledger.number(arm["loss_g"]) == 0
            and ledger.identifier(arm["pooled_state"])
            and arm["pooled_state"] == anchors[0]["pooled_state"]
            and isinstance(arm["dry_form"], dict)
            and set(arm["dry_form"]) == {"M", "T"}
            and all(map(ledger.identifier, arm["dry_form"].values()))
            and arm["dry_form"] == arm["wet_form"] == anchors[0]["dry_form"],
            "incompatible anchor state, phase, loss or work",
            STATE,
        )
        p = point(arm["fraction_C"])
        check(support.membership(region, *p) == "positive", "unsupported anchor", support.REPLACE)
        points.append(p)
        row = []
        for i, bed in enumerate(("M", "T")):
            xs = list(map(F, region["beds"][bed]["saturation_x"]))
            values = [support.residual(m[i], p[i] * m[2], bed, x) for m in corners for x in xs]
            check(min(values) > 0, "exhausted bed", support.REPLACE)
            row.append((min(values), max(values)))
        reserves.append(tuple(row))
        heats.append(heat_number(arm["q_J_g"]))
        widths.append(heat_number(arm["error_J_g"]))
    try:
        work, area, surface, gain = [
            ledger.number(panel[k])
            for k in ("work_wall_J_g", "area_difference_cm2", "surface_enthalpy_J_m2", "gain_bound")
        ]
    except DomainError as exc:
        raise DomainError("missing work, surface or gain bound", WORK) from exc
    check(min(work, area, surface, gain, *widths) >= 0 and gain < 1, "invalid error bound", WORK)
    # The supplied area bounds the differential including the controls. 1 cm² = 1e-4 m².
    correction = work + area * surface / (10000 * min(map(sum, corners)))
    forms = triangle(points)
    scenarios = []
    for s in (-1, 1) if gain else (0,):
        bounds = [
            combination(
                forms, [q * (1 + s * gain) + side * (w + correction) for q, w in zip(heats, widths, strict=True)]
            )
            for side in (-1, 1)
        ]
        scenarios.append((s, *bounds))
    return HeatPlane(
        region["bath_K"],
        region["dx"],
        trusted["certificate_sha256"],
        tuple(points),
        forms,
        tuple(scenarios),
        tuple(reserves),
        panel["basis"],
    )


def panel_for(packet, row, heats, basis="synthetic", points=VERTICES):
    """Arithmetic examples only. No implicit phase or work declarations for real observations."""
    check(basis in ("ideal", "synthetic"), "explicit observations required", STATE)
    anchors = []
    for p, q in zip(points, heats, strict=True):
        anchors.append(
            {
                "fraction_C": strings(p),
                "q_J_g": str(q),
                "error_J_g": "0",
                "phases": {k: deepcopy(v["phase_ids"]) for k, v in row["beds"].items()},
                "dry_form": {"M": "assumed_M", "T": "assumed_T"},
                "wet_form": {"M": "assumed_M", "T": "assumed_T"},
                "pure_saturated": True,
                "carrier_liquid": True,
                "pooled_state": "common",
                "loss_g": "0",
                "work_corrected": True,
            }
        )
    return {
        "basis": basis,
        "support_sha256": packet["certificate_sha256"],
        "bath_K": row["bath_K"],
        "dx": row["dx"],
        "pressure_kPa": 101,
        "time": "equilibrium",
        "anchors": anchors,
        "work_wall_J_g": "0",
        "area_difference_cm2": "0",
        "surface_enthalpy_J_m2": "0",
        "gain_bound": "0",
    }


def issued(packet):
    split = packet["inventory"]["issued_split"]["carrier_fraction"]
    return tuple(F(split[k]) for k in inventory.ARMS[:2])


def ideal_heat(solids, masses, temp, p):
    """Direct extensive reference, including the isolated liquid at the same temperature."""
    a, b = p
    m, t, c = masses
    final, _ = mw.equilibrium(solids, masses, temp)
    initial = 0.0
    for i, dose in enumerate((a * c, b * c)):
        if dose:
            h, liquid = mw.equilibrium([solids[i], solids[2]], [masses[i], dose], temp)
            check(liquid < masses[i] + dose, "ideal bed exhausted", support.REPLACE)
            initial += h
    if a + b < 1:
        initial += mw.equilibrium([solids[2]], [c * float(1 - a - b)], temp)[0]
    return (final - initial) / (m + t + c)


def ideal_case():
    packet = support.replay()
    cards = trial.pure(score.fusion())
    solids = [cards[i] for i in (1, 2, 3)]
    masses = [float(F(packet["inventory"][k])) for k in ("menthol_g", "thymol_g", "total_carrier_g")]
    models, rows = [], []
    for row in packet["regions"]:
        temp = float(row["bath_K"])
        check(
            max(s.at(temp)[0] for s in solids[:2]) < 1 < solids[2].at(temp)[0],
            "ideal pure phase change",
            support.PHASE,
        )
        heats = [ideal_heat(solids, masses, temp, p) for p in VERTICES]
        model = compile_plane(packet, panel_for(packet, row, heats, "ideal"))
        models.append(model)
        record = model.describe([issued(packet)])
        interior = (F(1, 3), F(1, 6))
        record["interior_J_g"] = strings(model.interval(interior))
        record["reserve_basis"] = "exposed binary bounds, separate from ideal heat control"
        for p in (issued(packet), interior):
            direct = ideal_heat(solids, masses, temp, p)
            check(abs(direct - float(model.interval(p)[0])) < 1e-9, "extensive energy check failed")
        # Independent conditional threshold using measured branch brackets, NOT the ideal x.
        record["break_even_excess_J_mol_liquid"] = {
            bed: strings(
                -F(x) * F(str(solids[i].at(temp)[1])) for x in reversed(row["beds"][bed]["saturation_x"])
            )
            for i, bed in enumerate(("M", "T"))
        }
        rows.append(record)
    return models, report(
        scope="exposed ideal arithmetic and separate conditional excess-enthalpy thresholds",
        fusion_sha256=trial.FUSION,
        support_sha256=packet["certificate_sha256"],
        rows=rows,
        issued_fraction_C=strings(issued(packet)),
        physical_use=DomainError("missing wet-bed enthalpy and endpoint observations", STATE).detail,
    )


def read_panel():
    raw = sys.stdin.buffer.read(65537)
    check(len(raw) <= 65536, "oversized heat panel", STATE)
    try:
        data = json.loads(raw, object_pairs_hook=ledger.unique)
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid heat panel", STATE) from exc
    check(isinstance(data, dict), "expected a heat panel", STATE)
    return data


def main():
    if sys.argv[1:] == ["--ideal"]:
        return ideal_case()[1]
    check(not sys.argv[1:], "expected a private input on stdin or --ideal", STATE)
    data = read_panel()
    check(set(data) in ({"panel", "fraction_C"}, {"panel", "carrier_readings"}), "wrong target", FRACTIONS)
    packet = support.replay()
    model = compile_plane(packet, data["panel"])
    targets = (
        [point(data["fraction_C"])]
        if "fraction_C" in data
        else weighed_targets(data["carrier_readings"], F(packet["inventory"]["total_carrier_g"]))
    )
    return dict(model.describe(targets), inputs_sha256=support.digest(data))


if __name__ == "__main__":
    trial.run(main)
