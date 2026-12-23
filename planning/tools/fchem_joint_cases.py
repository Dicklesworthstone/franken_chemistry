"""FW-81.05 checks `fchem decide touch joint` with an exact calculation that shares neither code nor method with it.

The command cuts the box of declared errors into smaller boxes until each one is decided. This module never cuts a box.
Between two points of the published table both margins are linear in the temperature and in the fusion heat. At a fixed
fusion heat, the temperatures at which a margin is not negative form one interval, and its ends change order only at the
roots of polynomials of degree two at most. One test at each root and one between neighbouring roots settle a cell.

It reads records in the plain form that `record` writes, with at most one error for each value. It refuses all others.
Agreement says that two programs read one table the same way. It says nothing about the model behind the table.
"""
from bisect import bisect_left
from dataclasses import dataclass, replace
from fractions import Fraction as F
from functools import cache
from itertools import combinations, product
import json
from math import isqrt
from pathlib import Path
from random import Random
import tomllib

from fchem_e2e_cases import OUTSIDE, ROOT, USAGE, Case

GRID = ROOT / "docs/delivery/FW-77/touch_grid.json"
SCENARIO = ROOT / "docs/delivery/FW-73/scenario.toml"
EXAMPLE = ROOT / "annex/fchem-cli/examples/inputs/duty/assumed-lots.toml"
JOINT = ("decide", "touch", "joint")
SUPERCOOLING, UNRESOLVED = "FCHEM-PROT-SUPERCOOL-UNMODELLED", "FCHEM-RUNG-SOURCE-UNRESOLVED"
DIFFERS, INCOMPLETE, NO_LIMIT = "FCHEM-GYM-REPLAY-DIFFERS", "FCHEM-GYM-REPLAY-INCOMPLETE", "FCHEM-GYM-THRESHOLD-UNSET"
YES, NO, OPEN = "Satisfied", "Violated", "Indeterminate"
SLOTS = {("rival", "melting"): "melting", ("rival", "fusion-heat"): "fusion", ("rival", "supercooling"): "cold", ("rival", "freezing"): "frozen",
         ("reference", "melting"): "old_melting", ("reference", "fusion-heat"): "old_fusion"}
UNSURE = {"melting": "melting", "fusion-heat": "fusion", "supercooling": "cold", "freezing": "frozen",
          "reference melting": "old_melting", "reference fusion-heat": "old_fusion"}


class Outside(ValueError):
    """The table does not cover the question."""


@dataclass(frozen=True)
class Table:
    rows: list
    columns: list
    cells: list
    allowance: F

    def at(self, x, y):
        (i, u), (j, v) = place(self.rows, x), place(self.columns, y)
        low, high = self.cells[i], self.cells[i + 1]
        return (1 - u) * ((1 - v) * low[j] + v * low[j + 1]) + u * ((1 - v) * high[j] + v * high[j + 1])


def place(axis, x):
    if not axis[0] <= x <= axis[-1]:
        raise Outside(f"{float(x)} is outside {float(axis[0])} to {float(axis[-1])}")
    i = max(bisect_left(axis, x), 1) - 1
    return i, (x - axis[i]) / (axis[i + 1] - axis[i])


@dataclass(frozen=True)
class Study:
    contact: dict
    recharge: Table
    liquid_below: F  # the highest melting point of a layer that starts fully liquid at skin temperature
    supercooling_max: F


@cache
def read_study(grid=GRID, scenario=SCENARIO):
    data = json.loads(grid.read_text(encoding="utf-8"), parse_float=F, parse_int=F)
    fixed = tomllib.loads(scenario.read_text(encoding="utf-8"), parse_float=F)
    axes, heat = data["grid"], "heat_kJ_m2_by_melting_point_and_fusion_heat"

    def table(rows, cells, allowance):
        found = Table(axes[rows], axes["fusion_heat_J_g"], cells, allowance)
        if any(len(row) != len(found.columns) for row in cells) or len(cells) != len(found.rows):
            raise ValueError("the table has an omitted row or value")
        return found

    study = Study({s: table("melting_point_C", part[heat], part.get("allowance", F(0))) for s, part in data["contact"].items()},
                  table("recharge_melting_point_C", data["recharge"]["fraction"], data["recharge"].get("allowance", F(0))),
                  fixed["contact"]["temperature_C"]["value"] - fixed["foam"]["melting_width_K"]["value"] / 2,
                  F(max(fixed["grid"]["supercooling_K"])))
    # The sweep takes the reference's fusion heat and the supercooling at their ends. That needs these two directions.
    rising = all(a <= b for t in study.contact.values() for row in t.cells for a, b in zip(row, row[1:]))
    if not rising or any(a > b for low, high in zip(study.recharge.cells, study.recharge.cells[1:]) for a, b in zip(low, high)):
        raise ValueError("the table no longer rises with the fusion heat or the freezing temperature")
    return study


@dataclass(frozen=True)
class Value:
    center: F
    error: F = F(0)
    shared: str = None

    def ends(self):
        return self.center - self.error, self.center + self.error


@dataclass(frozen=True)
class Foams:
    """One question: the rival, the reference, and what is asked of them."""
    melting: Value
    fusion: Value
    cold: Value = None
    old_melting: Value = None
    old_fusion: Value = None
    seconds: str = None
    target: F = None
    frozen: Value = None  # the freezing temperature, if it was measured itself. Then `cold` is None


class Sweep:
    """Both margins over two axes from -1 to 1: `z` moves the temperatures and `w` the fusion heats.

    No foam freezes above its melting point. If both temperatures were measured, that cuts off an end of `z`.
    """

    def __init__(self, foams, study):
        self.f, self.study = foams, study
        z, w = foams.melting.shared, foams.fusion.shared
        named = [v.shared for v in (foams.cold, foams.frozen, foams.old_melting, foams.old_fusion) if v and v.shared]
        if (z and z == w) or any(name not in (z, w) for name in named):
            raise ValueError("this sweep needs every shared error to include the rival's own value")
        self.cold_moves = any(v and v.shared and v.shared == z for v in (foams.cold, foams.frozen))
        self.ends = F(-1), F(1)
        self.old_moves = bool(foams.old_melting and foams.old_melting.shared and foams.old_melting.shared == z)
        self.old_fusion_moves = bool(foams.old_fusion and foams.old_fusion.shared and foams.old_fusion.shared == w)
        if self.old_fusion_moves and foams.old_melting.error and not self.old_moves:
            raise ValueError("this sweep cannot take these errors together")
        low, high = foams.melting.ends()
        if foams.cold:
            cold = foams.cold.ends()
            if cold[0] < 0 or cold[1] > study.supercooling_max or high > study.liquid_below:
                raise Outside("the supercooling or the liquid start")
            # What does not move together can be at any two ends at once.
            both = [(z, side) for z in (F(-1), F(1)) for side in (0, 1)]
            for z_end, side in both:
                study.recharge.at(self.freezing(z_end, side), foams.fusion.ends()[0])
                study.recharge.at(self.freezing(z_end, side), foams.fusion.ends()[1])
        if foams.frozen:
            for t, h in product(foams.frozen.ends(), foams.fusion.ends()):
                study.recharge.at(t, h)
            self.ends = self.possible()
            deepest = max(self.melting(z) - self.freezing(z, 0) for z in self.ends)
            if deepest > study.supercooling_max or high > study.liquid_below:
                raise Outside("the supercooling or the liquid start")
        if foams.seconds:
            for value, heat in ((foams.melting, foams.fusion), (foams.old_melting, foams.old_fusion)):
                for t, h in product(value.ends(), heat.ends()):
                    study.contact[foams.seconds].at(t, h)
        self.z, self.w = self.knots()
        self.fixed = self.reference(F(0), F(0)) if foams.seconds else None

    def melting(self, z):
        return self.f.melting.center + z * self.f.melting.error

    def fusion(self, w):
        return self.f.fusion.center + w * self.f.fusion.error

    def freezing(self, z, side):
        """`side` 1 is the warmest freezing temperature at `z`, and 0 the coldest."""
        cold, frozen = self.f.cold, self.f.frozen
        if frozen:
            if self.cold_moves:
                return frozen.center + z * frozen.error
            return min(frozen.ends()[1], self.melting(z)) if side else frozen.ends()[0]
        moved = z * cold.error if self.cold_moves else (-1 if side else 1) * cold.error
        return self.melting(z) - cold.center - moved

    def possible(self):
        """The part of `z` in which the coldest freezing temperature is not above the melting point."""
        start, end = (self.melting(z) - self.freezing(z, 0) for z in (F(-1), F(1)))
        if max(start, end) < 0:
            raise Outside("the foam would freeze above its melting point")
        if min(start, end) >= 0:
            return F(-1), F(1)
        zero = 2 * start / (start - end) - 1
        return (zero, F(1)) if start < 0 else (F(-1), zero)

    def knots(self):
        z, w = {F(-1), F(1)}, {F(-1), F(1)}

        def add(found, axis, start, end):
            """Where the straight line from `start` at -1 to `end` at 1 crosses a value of the axis."""
            if start != end:
                found |= {s for x in axis if -1 < (s := 2 * (x - start) / (end - start) - 1) < 1}

        ends = (F(-1), F(1))
        if self.f.seconds:
            table = self.study.contact[self.f.seconds]
            add(z, table.rows, *map(self.melting, ends))
            add(w, table.columns, *map(self.fusion, ends))
            if self.old_moves:
                add(z, table.rows, *self.f.old_melting.ends())
            if self.old_fusion_moves:
                add(w, table.columns, *self.f.old_fusion.ends())
        if self.f.cold:
            add(w, self.study.recharge.columns, *map(self.fusion, ends))
            for side in (0, 1):
                add(z, self.study.recharge.rows, *(self.freezing(s, side) for s in ends))
        if self.f.frozen:
            add(w, self.study.recharge.columns, *map(self.fusion, ends))
            if self.cold_moves:
                add(z, self.study.recharge.rows, *self.f.frozen.ends())
            else:  # the warmest freezing temperature is the melting point or the end of the measured range
                add(z, [*self.study.recharge.rows, self.f.frozen.ends()[1]], *map(self.melting, ends))
        low, high = self.ends
        return [low, *sorted(s for s in z if low < s < high), high], sorted(w)

    def contact(self, z, w, side):
        """The end of the heat advantage at one state: 1 is the greatest that the free errors and the allowance permit."""
        table = self.study.contact[self.f.seconds]
        own = table.at(self.melting(z), self.fusion(w))
        low, high = self.reference(z, w) if self.old_moves or self.old_fusion_moves else self.fixed
        return own - low + 2 * table.allowance if side else own - high - 2 * table.allowance

    def reference(self, z, w):
        """The least and greatest heat into the reference foam at one state of the shared errors."""
        table, old = self.study.contact[self.f.seconds], self.f.old_melting
        heats = [self.f.old_fusion.center + w * self.f.old_fusion.error] if self.old_fusion_moves else self.f.old_fusion.ends()
        if self.old_moves:
            temperatures = [old.center + z * old.error]
        else:
            low, high = old.ends()
            temperatures = [low, *(x for x in table.rows if low < x < high), high]
        found = [table.at(t, h) for t in temperatures for h in heats]
        return min(found), max(found)

    def recharge(self, z, w, side):
        table = self.study.recharge
        moved = table.at(self.freezing(z, side), self.fusion(w)) - self.f.target
        return moved + table.allowance if side else moved - table.allowance

    def asked(self):
        """The margins that the record asks for, in the order of the duties' names in `record`."""
        return ([("overnight", self.recharge)] if self.f.cold or self.f.frozen else []) + ([("sitting-down", self.contact)] if self.f.seconds else [])

    def decide(self):
        points = list(product(self.z, self.w))
        each = {name: (min(m(*p, 0) for p in points), max(m(*p, 1) for p in points)) for name, m in self.asked()}
        verdicts = {name: YES if low > 0 else NO if high < 0 else OPEN for name, (low, high) in each.items()}
        if all(v == YES for v in verdicts.values()):
            both = YES
        elif NO in verdicts.values() or not self.somewhere():
            both = NO
        else:
            both = OPEN
        return both, verdicts, each

    def somewhere(self):
        """Is there a state in which no margin is certainly negative?"""
        margins = [m for _, m in self.asked()]
        if len(margins) == 1:
            margins *= 2
        for (z0, z1), (w0, w1) in product(list(zip(self.z, self.z[1:])), list(zip(self.w, self.w[1:]))):
            corners = [[[m(z, w, 1) for w in (w0, w1)] for z in (z0, z1)] for m in margins]
            if meet(*corners):
                return True
        return False


def meet(u, v):
    """Do two bilinear functions, given by their corners, reach zero or more at one point of the unit square?"""
    flat = [[x for row in corners for x in row] for corners in (u, v)]
    if any(max(values) < 0 for values in flat):
        return False
    if any(a >= 0 and b >= 0 for a, b in zip(*flat)):
        return True
    # At height y each function is p(y) + x q(y), and p and q are linear in y.
    lines = [((c[0][0], c[0][1] - c[0][0]), (c[1][0] - c[0][0], c[1][1] - c[1][0] - c[0][1] + c[0][0])) for c in (u, v)]
    (p, q), (r, s) = lines
    found = {F(0), F(1)}
    for a, b in (p, q, r, s, (p[0] + q[0], p[1] + q[1]), (r[0] + s[0], r[1] + s[1])):
        if b:
            found.add(-a / b)
    # The two functions have their zeros at the same x where p s = r q.
    found |= roots(p[1] * s[1] - r[1] * q[1], p[0] * s[1] + p[1] * s[0] - r[0] * q[1] - r[1] * q[0], p[0] * s[0] - r[0] * q[0])
    marks = sorted(y for y in found if 0 <= y <= 1)
    tests = marks + [(a + b) / 2 for a, b in zip(marks, marks[1:])]
    return any(row_meets([(a + b * y, c + d * y) for (a, b), (c, d) in lines]) for y in tests)


def row_meets(lines):
    low, high = F(0), F(1)
    for p, q in lines:
        if q > 0:
            low = max(low, -p / q)
        elif q < 0:
            high = min(high, -p / q)
        elif p < 0:
            return False
    return low <= high


def roots(a, b, c):
    """The real roots of a y^2 + b y + c. An irrational one is given by two fractions around it, 2^-80 apart."""
    if not a:
        return {-c / b} if b else set()
    square = b * b - 4 * a * c
    if square < 0:
        return set()
    # sqrt(n / d) = sqrt(n d) / d
    scale = square.denominator << 80
    whole = isqrt(square.numerator * square.denominator << 160)
    exact = whole * whole == square.numerator * square.denominator << 160
    sizes = [F(whole, scale)] if exact else [F(whole, scale), F(whole + 1, scale)]
    return {(-b + sign * size) / (2 * a) for size in sizes for sign in (1, -1)}


def together(verdicts):
    verdicts = set(verdicts)
    return verdicts.pop() if len(verdicts) == 1 else OPEN


# The record.

def record(melting=("27.0", "0.3"), fusion=("200", "10"), cold=("2", "0.5"), old_melting=("25.69", "0"), old_fusion=("103.4", "0"), frozen=None,
           seconds="1800", target="0.9", other_units=False, more="", before="prescribed-start", omit=(), pressure="ambient",
           endpoint="midpoint"):
    """A synthetic record. A value is (center, half-width) or (center, half-width, name of a shared error).

    `frozen` is a measured freezing temperature. It takes the place of the supercooling.
    """
    digest = tomllib.loads(EXAMPLE.read_text(encoding="utf-8"))["scenario"]["blake3"]
    out = ["# SYNTHETIC. No such lot exists.", 'schema = "fchem.foam-duty.v1"', "", "[scenario]", f'blake3 = "{digest}"',
           'status = "assumed"', 'source = "test"']
    for lot, role, sample in (("new", "rival", "A-1"), ("current", "reference", "B-1")):
        out += ["", f"[lot.{lot}]", f'role = "{role}"', 'material = "invented"', f'label = "SYNTHETIC-{sample}"',
                f'samples = ["{sample}"]', 'preparation = "in capsules"']
    for lot, name, value in (("new", "melting", melting), ("new", "fusion-heat", fusion), ("new", "supercooling", None if frozen else cold),
                             ("new", "freezing", frozen),
                             ("current", "melting", old_melting), ("current", "fusion-heat", old_fusion)):
        if value is None or f"{lot}-{name}" in omit:
            continue
        number, half, *shared = value
        unit, step = {"fusion-heat": ("J/g", "J/g"), "supercooling": ("K", "K")}.get(name, ("degC", "K"))
        if other_units and unit == "degC":
            number, unit = str(F(number) + F("273.15")), "K"
        if other_units and name == "fusion-heat":
            number, half, unit, step = str(F(number) * 1000), str(F(half) * 1000), "J/kg", "J/kg"
        basis = 'per = "pcm"' if name == "fusion-heat" else f'endpoint = "{endpoint if (lot, name) == ("new", "melting") else "midpoint"}"'
        tie = f', shared = "{shared[0]}"' if shared else ""
        out += ["", f"[evidence.{lot}-{name}]", f'lot = "{lot}"', f'sample = "{"A-1" if lot == "new" else "B-1"}"',
                f'property = "{name}"', basis, f'value = "{number}"', f'unit = "{unit}"', 'status = "assumed"', 'method = "none"',
                'source = "test"', 'preparation = "in capsules"',
                f'pressure = "{pressure if (lot, name) == ("new", "melting") else "ambient"}"',
                f'error = [{{ half_width = "{half}", unit = "{step}", means = "range", source = "test"{tie} }}]']
    if seconds:
        out += ["", "[duty.sitting-down]", 'question = "contact"', f'seconds = "{seconds}"', 'start_phase = "warmed-from-solid"',
                'start_C = "22"', 'before = "prescribed-start"', 'counts = "heat-taken-up"', 'of = "skin-area"']
    if target:
        out += ["", "[duty.overnight]", 'question = "recharge"', 'seconds = "28800"', 'start_phase = "liquid"', 'start_C = "34"',
                f'before = "{before}"', 'counts = "latent-heat-given-back"', 'of = "full-capacity"', f'target = "{target}"',
                'target_source = "test. No owner threshold is set (OPEN-OWN-11)"']
    return "\n".join(out) + "\n" + more


def alternative(name, **values):
    keys = {"melting": ("new-melting", "degC"), "fusion": ("new-fusion-heat", "J/g"), "cold": ("new-supercooling", "K"),
            "frozen": ("new-freezing", "degC")}
    rows = ", ".join(f'{{ evidence = "{keys[k][0]}", value = "{v}", unit = "{keys[k][1]}" }}' for k, v in values.items())
    return f'\n[alternative.{name}]\nsource = "test"\nvalues = [{rows}]\n'


def measurement(name, property, half, shared=""):
    unit, basis = ("J/g", 'per = "pcm"') if property == "fusion-heat" else ("K", 'endpoint = "midpoint"')
    tie = f', shared = "{shared}"' if shared else ""
    return (f'\n[measurement.{name}]\nlot = "new"\nproperty = "{property}"\n{basis}\n'
            f'error = [{{ half_width = "{half}", unit = "{unit}", means = "range", source = "test"{tie} }}]\n')


def read_record(text):
    """The question of each alternative, or the single question under the name None."""
    data = tomllib.loads(text)
    known = {"schema", "scenario", "lot", "evidence", "duty", "alternative", "measurement"}
    if set(data) - known or data["schema"] != "fchem.foam-duty.v1":
        raise ValueError("this checker reads only the plain form of a record")
    roles = {name: lot["role"] for name, lot in data["lot"].items()}

    def center(number, unit, difference):
        number = F(number)
        return {"degC": number, "K": number if difference else number - F("273.15"), "J/g": number, "J/kg": number / 1000}[unit]

    values, where = {}, {}
    for key, row in data["evidence"].items():
        slot = SLOTS[roles[row["lot"]], row["property"]]
        [error] = row["error"]
        if slot in values or error["means"] != "range":
            raise ValueError("this checker reads one bounded value for each input")
        values[slot] = Value(center(row["value"], row["unit"], slot == "cold"),
                             center(error["half_width"], error["unit"], True), error.get("shared"))
        where[key] = slot
    for row in data["duty"].values():
        if row["question"] == "contact":
            values["seconds"] = row["seconds"]
        else:
            values["target"] = F(row["target"])
    if ("target" in values) != ("cold" in values or "frozen" in values) or {"cold", "frozen"} <= set(values):
        raise ValueError("a recharge needs the supercooling or the freezing temperature, and only a recharge does")
    if set(values) & {"melting", "fusion", "old_melting", "old_fusion"} != {"melting", "fusion", "old_melting", "old_fusion"}:
        raise ValueError("the record omits a value")
    base = Foams(**values)
    questions = {}
    for name, row in sorted(data.get("alternative", {}).items()):
        changed = {}
        for new in row["values"]:
            slot = where[new["evidence"]]
            changed[slot] = replace(getattr(base, slot), center=center(new["value"], new["unit"], slot == "cold"))
        questions[name] = replace(base, **changed)
    return questions or {None: base}, data.get("measurement", {})


def reading(foams, name):
    """What a measurement of the rival would read, and how far each error of the record moves that."""
    def plain(slot, sign=1):
        value = getattr(foams, slot)
        return sign * value.center, {value.shared or slot: sign * value.error}

    def both(a, b):
        return a[0] + b[0], {key: a[1].get(key, 0) + b[1].get(key, 0) for key in a[1] | b[1]}

    if name == "freezing":
        return plain("frozen") if foams.frozen else both(plain("melting"), plain("cold", -1))
    if name == "supercooling":
        return plain("cold") if foams.cold else both(plain("melting"), plain("frozen", -1))
    return plain({"melting": "melting", "fusion-heat": "fusion"}[name])


def common_reading(one, other, measurements):
    """Can some result of all these measurements come from both foams?

    The unknowns are the differences between the errors behind the two results, in half-widths, so each is from -2 to 2. An
    error of the record is one unknown, whatever it moves, and so is a scale that measurements share. The alternatives of a
    record have the same errors and other centers.
    """
    rules = []
    for row in measurements:
        [error] = row["error"]
        half, tie = F(error["half_width"]), error.get("shared")
        (a, moves), (b, _) = reading(one, row["property"]), reading(other, row["property"])
        moves = {f"record {key}": by for key, by in moves.items()} | ({f"scale {tie}": half} if tie else {})
        slack = 0 if tie else 2 * half
        rules += [(moves, slack - (a - b)), ({key: -by for key, by in moves.items()}, slack + (a - b))]
    unknown = sorted({key for moves, _ in rules for key in moves})
    return solvable(rules + [({key: F(sign)}, F(2)) for key in unknown for sign in (1, -1)], unknown)


def solvable(rules, unknown):
    """Is there a point that meets every rule "sum of factor times unknown is at most this"? The unknowns go one by one."""
    for name in unknown:
        up, down, kept = [], [], []
        for moves, most in rules:
            by, others = moves.get(name, 0), {key: v for key, v in moves.items() if key != name}
            if by:
                (up if by > 0 else down).append(({key: v / abs(by) for key, v in others.items()}, most / abs(by)))
            else:
                kept.append((others, most))
        for (a, p), (b, q) in product(up, down):
            kept.append(({key: a.get(key, 0) + b.get(key, 0) for key in a | b}, p + q))
        least = {}
        for moves, most in kept:
            key = frozenset((k, v) for k, v in moves.items() if v)
            least[key] = min(most, least.get(key, most))
        rules = [(dict(key), most) for key, most in least.items()]
    return all(most >= 0 for _, most in rules)


# The answer.

def check_joint(text, payload, study=None, program=None):
    """Compare every decided part of one answer with this module's own calculation. `program` replaces its digests in tests."""
    study = study or read_study()
    questions, planned = read_record(text)

    def same(what, found, expected):
        if found != expected:
            raise ValueError(f"{what}: the command says {found!r}, and the exact calculation {expected!r}")

    if program is not None:
        same("table", payload["source"]["grid_blake3"], program["grid"])
        same("scenario", payload["source"]["scenario_blake3"], program["scenario"])
    same("schema", payload["schema"], "fchem.decide-touch-joint.v1")
    same("product verdict", payload["product_verdict"], OPEN)

    def of(key, name):
        return [row for row in payload[key] if row["alternative"] == name]

    verdicts = {}
    for name, foams in questions.items():
        sweep = Sweep(foams, study)
        both, verdicts_each, ranges = sweep.decide()
        # A search that stopped with open boxes may stay undecided. It may never decide otherwise.
        [search] = of("search", name)
        shown = [row["verdict"] for row in of("alternatives", name)] if name else [payload["verdict"]]
        verdicts[name] = shown[0] if search["open"] and shown == [OPEN] else both
        same(f"verdict {name or ''}".strip(), shown, [verdicts[name]])
        used = {SLOTS[row["role"], row["property"]]: row for row in of("inputs", name)}
        same("inputs", {slot: F(row["exact"]) for slot, row in used.items()},
             {slot: getattr(foams, slot).center for slot in SLOTS.values()
              if getattr(foams, slot) and (foams.seconds or not slot.startswith("old"))})
        for slot, row in used.items():
            half = getattr(foams, slot).error
            if not half <= F(str(row["half_width"])) <= half + F(1, 10**6):
                raise ValueError(f"inputs: {slot} has the half-width {row['half_width']}, and the record says {float(half)}")
            same(f"inputs: shared error of {slot}", {e["shared"] for e in row["errors"]}, {getattr(foams, slot).shared})
        rows = of("margins", name)
        same("duties", [row["duty"] for row in rows], list(verdicts_each))
        wider = foams.frozen or any(v and v.shared for v in (foams.melting, foams.fusion))
        for row in rows:
            low, high = F(row["exact_lo"]), F(row["exact_hi"])
            true = ranges[row["duty"]]
            same(f"{row['duty']} alone", row["verdict"], verdicts_each[row["duty"]])
            if (low, high) != true and not (wider and low <= true[0] and high >= true[1]):
                raise ValueError(f"{row['duty']}: the command gives {row['exact_lo']} to {row['exact_hi']}, and exact is {true[0]} to {true[1]}")
            if not (F(str(row["lo"])) <= low and F(str(row["hi"])) >= high):
                raise ValueError(f"{row['duty']}: the printed range is narrower than the exact one")
        for row in of("witnesses", name):
            check_witness(row, foams, study)
        kinds = {row["shows"] for row in of("witnesses", name)}
        if verdicts[name] != OPEN:
            same("kinds of states", kinds, {"holds" if verdicts[name] == YES else "fails"})
        elif not search["open"] and not (kinds >= {"holds", "fails"} or "unclear" in kinds):
            raise ValueError(f"an open verdict shows only {sorted(kinds)}")
        better = [row["together"] for row in of("settled_by", name) if row["by"] == "better values"]
        same("better values that settle it", sorted(better), sorted(settling(foams, study)) if verdicts[name] == OPEN else [])
    same("verdict", payload["verdict"], together(verdicts.values()))
    # The advice says that nothing is left to do only when nothing is.
    same("advice says that the verdict stands", payload["next"].startswith("Nothing inside the declared ranges"), payload["verdict"] != OPEN)
    for row in payload["settled_by"]:
        if any(name not in payload["next"] for name in row["together"]):
            raise ValueError(f"the advice leaves out {row['together']}")

    opposed = [pair for pair in combinations(questions, 2) if {verdicts[n] for n in pair} == {YES, NO}]
    pairs = {key: [(row["one"], row["other"]) for row in payload[key]] for key in ("opposed", "not_told_apart")}
    same("opposed pairs", pairs["opposed"], opposed)

    def left(names):
        chosen = [planned[n] for n in names]
        return [pair for pair in opposed if common_reading(*(questions[n] for n in pair), chosen)]

    sets = [set(row["together"]) for row in payload["settled_by"] if row["by"] == "planned measurements"]
    # Without shared errors the command finds every pair that can be told apart. With them it may miss one, never the reverse.
    scales = any(error.get("shared") for row in planned.values() for error in row["error"])
    if scales or any(v and v.shared for foams in questions.values() for v in (foams.melting, foams.cold, foams.frozen)):
        missed = [pair for pair in left(planned) if pair not in pairs["not_told_apart"]]
        if missed or any(left(names) for names in sets) or bool(sets) != bool(opposed and not pairs["not_told_apart"]):
            raise ValueError(f"measurements: the command says that {sets} separate all pairs, and {missed or 'some pair'} can read the same")
        return verdicts
    same("pairs that no planned measurement separates", pairs["not_told_apart"], left(planned))
    enough = []
    if opposed and not left(planned):
        enough = next(found for size in range(1, len(planned) + 1)
                      if (found := [set(names) for names in combinations(sorted(planned), size) if not left(names)]))
    if sorted(map(sorted, sets)) != sorted(map(sorted, enough)):
        raise ValueError(f"smallest sets of measurements: the command says {sets}, and enumeration {enough}")
    return verdicts


def settling(foams, study):
    """The smallest sets of inputs that decide the question once their center values are confirmed."""
    there = [name for name, slot in UNSURE.items() if getattr(foams, slot) and getattr(foams, slot).error
             and (foams.seconds or not slot.startswith("old"))]
    for size in range(1, len(there) + 1):
        found = []
        for names in combinations(there, size):
            try:
                verdict = Sweep(confirmed(foams, names), study).decide()[0]
            except Outside:  # these center values cannot both be right
                continue
            if verdict != OPEN:
                found.append(list(names))
        if found:
            return found
    return []


def confirmed(foams, names):
    """The foams once these values are at their centers. An error that such a value shares is then zero wherever it occurs."""
    slots = [UNSURE[n] for n in names]
    zero = {getattr(foams, slot).shared for slot in slots} - {None}
    known = {slot: value for slot in UNSURE.values() if (value := getattr(foams, slot)) and (slot in slots or value.shared in zero)}
    return replace(foams, **{slot: replace(value, error=F(0), shared=None) for slot, value in known.items()})


def check_witness(row, foams, study):
    """The state must lie inside the declared errors, and its margins must show what the command says."""
    seen = {"melting": row["melting_C"], "fusion": row["fusion_J_g"]}
    if foams.seconds:
        seen.update(old_melting=row["reference_melting_C"], old_fusion=row["reference_fusion_J_g"])
    state = {slot: F(value) for slot, value in seen.items()}
    if foams.cold:
        state["cold"] = state["melting"] - F(row["freezing_C"])
    if foams.frozen:
        state["frozen"] = F(row["freezing_C"])
        if state["frozen"] > state["melting"]:
            raise ValueError(f"a state that {row['shows']} freezes above its melting point")
    for slot, value in state.items():
        low, high = getattr(foams, slot).ends()
        if not low <= value <= high:
            raise ValueError(f"a state that {row['shows']} has {slot} {float(value)}, outside {float(low)} to {float(high)}")
    # Errors with one name are at the same place in their ranges.
    places = {}
    for slot, value in state.items():
        given = getattr(foams, slot)
        if given.shared and given.error:
            places.setdefault(given.shared, set()).add((value - given.center) / given.error)
    if any(len(found) > 1 for found in places.values()):
        raise ValueError(f"a state that {row['shows']} moves a shared error to two places at once")
    ranges = at_state(foams, state, study)
    if [m["duty"] for m in row["margins"]] != list(ranges):
        raise ValueError("a state shows other duties than the record asks for")
    for margin in row["margins"]:
        low, high = ranges[margin["duty"]]
        if not (F(str(margin["lo"])) <= low and F(str(margin["hi"])) >= high):
            raise ValueError(f"a state shows {margin}, and exact is {float(low)} to {float(high)}")
    if row["shows"] != (kind := shows(ranges)):
        raise ValueError(f"a state is said to be {row['shows']}, and it is {kind}")


def at_state(foams, state, study):
    """Each margin at one state, with the allowance on both sides."""
    ranges = {}
    if foams.cold or foams.frozen:
        table = study.recharge
        freezing = state["frozen"] if foams.frozen else state["melting"] - state["cold"]
        margin = table.at(freezing, state["fusion"]) - foams.target
        ranges["overnight"] = margin - table.allowance, margin + table.allowance
    if foams.seconds:
        table = study.contact[foams.seconds]
        margin = table.at(state["melting"], state["fusion"]) - table.at(state["old_melting"], state["old_fusion"])
        ranges["sitting-down"] = margin - 2 * table.allowance, margin + 2 * table.allowance
    return ranges


def shows(ranges):
    return ("holds" if all(low > 0 for low, _ in ranges.values())
            else "fails" if any(high < 0 for _, high in ranges.values()) else "unclear")


# The questions that the end-to-end run asks.

NONE = ("0", "0")
CONTACT = dict(cold=None, target=None)
WORKED = {  # from the bead: each error alone leaves the answer standing, and both together do not
    "melting-error-alone": (dict(melting=("26.19", "0.2"), fusion=("113.4", "0"), **CONTACT), YES),
    "fusion-error-alone": (dict(melting=("26.19", "0"), fusion=("113.4", "2"), **CONTACT), YES),
    "both-errors": (dict(melting=("26.19", "0.2"), fusion=("113.4", "2"), **CONTACT), OPEN),
    "refined-table": (dict(melting=("23.50", "0.1"), fusion=("88", "1"), **CONTACT), YES),
    "recharge-alone": (dict(melting=("27.10", "0"), fusion=("100", "0"), cold=("4", "0.1"), seconds=None), OPEN),
    "never-both": (dict(melting=("26.75", "0.75"), fusion=("113.4", "0"), cold=("4", "0")), NO),
    "both-at-2-K": (dict(melting=("26.19", "0"), fusion=("113.4", "0"), cold=("2", "0")), YES),
    "tie": (dict(melting=("25.69", "0"), fusion=("103.4", "0"), **CONTACT), OPEN),
    "one-scale": (dict(melting=("26.19", "0.5", "dsc"), fusion=("113.4", "0"), old_melting=("25.69", "0.5", "dsc"), **CONTACT), YES),
    "two-scales": (dict(melting=("26.19", "0.5"), fusion=("113.4", "0"), old_melting=("25.69", "0.5"), **CONTACT), OPEN),
    "freezing-measured": (dict(melting=("27", "0.2"), frozen=("25", "0.2")), YES),
    # Every state that would hold freezes above its melting point.
    "freezing-near-melting": (dict(melting=("23.4", "0.1"), fusion=("250", "0"), frozen=("23.4", "0.1"), old_melting=("23.315", "0"),
                                   old_fusion=("248.7", "0"), target="0.95"), NO),
    "warmest-liquid-start": (dict(melting=("32.685", "0"), fusion=("200", "0"), cold=("8", "0")), NO),
}


def readings(radius):
    """Four foams of which melting point and fusion heat tell the good from the bad only together."""
    foams = {"a": ("27.0", "200", "2"), "b": ("27.2", "204", "2"), "c": ("27.0", "204", "6"), "d": ("27.2", "200", "6")}
    more = "".join(alternative(name, melting=t, fusion=h, cold=s) for name, (t, h, s) in foams.items())
    return record(melting=("27.0", "0"), fusion=("200", "0"), cold=("2", "0"), more=more
                  + measurement("melt", "melting", str(F(radius) / 5)) + measurement("heat", "fusion-heat", str(F(radius) * 4)))


def by_difference():
    """Heating and cooling one lot tells these two apart. Neither run alone does, because the melting point is a kelvin off either way."""
    more = alternative("mild", melting="27", cold="2.4") + alternative("deep", melting="27", cold="5.2")
    return record(melting=("27", "1"), fusion=("200", "0"), cold=("2.4", "0"), seconds=None, more=more
                  + measurement("cooling", "freezing", "0.5") + measurement("heating", "melting", "0.5"))


def other_order(text):
    """The same tables, last one first."""
    head, *tables = text.split("\n[")
    return "\n[".join([head, *(table.rstrip("\n") + "\n" for table in reversed(tables))])


def transfer(start, shift, half):
    return (f'\n[transfer.crystal-to-lot]\nfrom = "{start}"\nlot = "new"\nproperty = "melting"\nendpoint = "midpoint"\n'
            f'shift = "{shift}"\nunit = "K"\nstatus = "assumed"\nsource = "test"\n'
            f'error = [{{ half_width = "{half}", unit = "K", means = "range", source = "test" }}]\n')


def questions():
    """(name, record, exit, refusal code, words that the answer must show)"""
    for name, (values, _) in WORKED.items():
        yield name, record(**values), 0, "", ()
    yield "example", EXAMPLE.read_text(encoding="utf-8"), 0, "", ("OPEN-OWN-11",)
    yield "other-units", record(other_units=True), 0, "", ()
    yield "other-order", other_order(record(melting=("26.19", "0.2"), fusion=("113.4", "2"))), 0, "", ()
    yield "told-apart-together", readings("0.49"), 0, "", ("heat with melt",)
    yield "told-apart-by-the-difference", by_difference(), 0, "", ("cooling with heating", "taken to be the real foam")
    yield "common-reading", readings("0.5"), 0, "", ("not_told_apart",)
    old = dict(old_melting=("25.69", "0.2"), old_fusion=("103.4", "2"))
    # Confirming one value also fixes the error that the other one shares with it.
    yield "shared-and-cancelling", record(melting=("28.5", "0.6", "dsc"), fusion=("170", "5"), cold=("0.8", "0.6", "dsc"), **old), 0, "", ()
    yield "measured-on-one-scale", record(melting=("26.83", "0.54", "dsc"), fusion=("106.82", "5.33"), frozen=("24.23", "0.11", "dsc"), **old), 0, "", ()
    cool = alternative("cool", melting="21", cold="0.5") + alternative("warm", melting="27", cold="2")
    yield "no-mixture", record(melting=("27", "0"), fusion=("200", "0"), cold=("2", "0"), more=cool), 0, "", ()
    draw = Random(8105)
    for i in range(24):
        def near(low, high, most):
            return str(F(draw.randrange(low, high), 100)), str(F(draw.randrange(most), 100))

        melting, old = near(2500, 2800, 60), ("25.69", str(F(draw.randrange(30), 100)))
        if draw.randrange(2):
            melting, old = (*melting, "scale"), (*old, "scale")
        yield f"random-{i:02}", record(
            melting=melting, fusion=near(8000, 17000, 600), cold=near(150, 350, 80), old_melting=old,
            seconds=draw.choice(["60", "1800", "28800"]), target=draw.choice(["0.8", "0.9", "0.95"]), other_units=bool(i % 2)), 0, "", ()

    for i in range(12):
        melting, frozen = near(2350, 2650, 80), near(2250, 2550, 80)
        if F(frozen[0]) > F(melting[0]):
            melting, frozen = frozen, melting
        if i % 3 == 0:
            melting, frozen = (*melting, "scale"), (*frozen, "scale")
        yield f"random-measured-{i:02}", record(
            melting=melting, fusion=near(12000, 22000, 600), frozen=frozen, seconds=draw.choice(["60", "1800", "28800"]),
            target=draw.choice(["0.8", "0.9", "0.95"]), other_units=bool(i % 2)), 0, "", ()

    yield ("freezes-above-melting", record(melting=("25", "0.5", "dsc"), frozen=("25.5", "0.5", "dsc")), 2, OUTSIDE,
           ("above its melting point",))
    yield "deep-measured", record(melting=("32", "0.5"), fusion=("240", "5"), frozen=("23.4", "0.4")), 2, OUTSIDE, ("the supercooling leaves",)
    yield "no-supercooling", record(omit=("new-supercooling",)), 2, SUPERCOOLING, ("supercooling", "after melting it fully")
    yield "no-fusion-heat", record(omit=("new-fusion-heat",)), 2, UNRESOLVED, ("per gram of PCM",)
    yield "peak", record(endpoint="peak"), 2, UNRESOLVED, ("It is the peak value",)
    yield "other-pressure", record(pressure="10 MPa"), 2, UNRESOLVED, ("10 MPa",)
    yield "a-cycle", record(before="after sitting-down"), 2, OUTSIDE, ("never make a sequence",)
    yield "freezes-outside", record(melting=("22", "0"), cold=("4", "0")), 2, OUTSIDE, ("the freezing temperature",)
    yield "not-liquid", record(melting=("32.686", "0"), cold=("8", "0")), 2, OUTSIDE, ("fully liquid",)
    yield "mixture-outside", record(melting=("21", "0"), fusion=("200", "0"), cold=("2", "0")), 2, OUTSIDE, ()
    yield "target-not-in-the-study", record(target="0.85"), 2, OUTSIDE, ()
    exact = "0" * 21 + "1"
    yield ("too-many-digits", record(melting=("27." + exact, "0.3"), fusion=("200." + exact, "10")), 2, "FCHEM-NUM-OVERFLOW", ())
    far = alternative("near", melting="27") + alternative("far", melting="40")
    yield "one-of-two-outside", record(more=far), 2, OUTSIDE, ("alternative far: ",)
    yield "claims-authority", record() + "\n[authority]\nadmitted = true\n", 1, USAGE, ()
    yield "twice", record().replace('value = "200"', 'value = "200"\nvalue = "100"'), 1, USAGE, ()
    yield "cut-off", record()[:900], 1, USAGE, ()


def joint_cases(folder):
    for name, text, code_exit, code, prints in questions():
        path = folder / f"joint-{name}.toml"
        with path.open("x", encoding="utf-8") as stream:
            stream.write(text)
        yield Case("joint-refusal" if code else "joint-control", (*JOINT, str(path)), (code_exit,), code,
                   claim="" if code else "Estimated", prints=prints)
    # Measured under pressure, and carried over to ambient pressure by a statement with an error of its own.
    path = twins(folder, "pressure-bridged", (record(pressure="10 MPa") + transfer("new-melting", "0.2", "0.1"), record(melting=("27.2", "0.4"))))
    yield Case("joint-control", (*JOINT, str(path)), claim="Estimated", prints=("crystal-to-lot",))
    yield Case("joint-refusal", (*JOINT, str(EXAMPLE), "--product"), (2,), NO_LIMIT, prints=("OPEN-OWN-11",))
    yield Case("joint-refusal", (*JOINT, "-"), (3,), "FCHEM-WK-BUDGET", stdin=b"#" * ((16 << 20) + 1))
    yield from chain(folder)


DODECANOL = ("screen", "melting", "alcohol:12", "--reference", "alcohol:10=290", "--reference", "alcohol:14=310")
WATER = ROOT / "annex/fchem-cli/examples/results/propane-combustion.json"


def dodecanol():
    """In kelvin. Halfway between its neighbours in 1/(414.3 K - melting point), the rule of FW-73.02. The two are invented."""
    limit = F("414.3")
    return limit - 2 / (1 / (limit - 290) + 1 / (limit - 310))


def carried(shift, half):
    """A record that takes the melting point from the screen, and one that states the same value itself."""
    taken = record(omit=("new-melting",)).replace('role = "rival"', 'role = "rival"\nstructure = "alcohol:12"')
    return taken + transfer("screen", shift, half), record(melting=(str(dodecanol() + F(shift) - F("273.15")), half))


def question(args):
    """The record behind one invocation. One that carries a value over has a plain twin beside it, with the final value."""
    path = Path(args[len(JOINT)])
    twin = path.with_name(f"{path.stem}-plain.toml")
    return (twin if twin.exists() else path).read_text(encoding="utf-8")


def twins(folder, name, texts):
    path = folder / f"joint-{name}.toml"
    for file, text in zip((path, path.with_name(f"{path.stem}-plain.toml")), texts):
        with file.open("x", encoding="utf-8") as stream:
            stream.write(text)
    return path


def chain(folder):
    """Screen, decide, replay and explain, each from the file that the step before it saved. The cases run in this order."""
    def saved(name):
        return str(folder / f"joint-chain-{name}.json")

    def case(args, code="", claim="Estimated", prints=(), exit=2, after=None):
        return Case("joint-chain", args, (exit if code else 0,), code, claim="" if code else claim, prints=prints, after=after)

    def looked_at(name, refused):
        yield case(("replay", saved(name)), claim="NoClaim", prints=('"same":true',))
        yield case(("explain", saved(name)), claim="NoClaim", prints=(f'"refused":{refused}',))

    def altered(name, old, new):
        """A copy of a saved answer with one value changed."""
        text = Path(saved(name)).read_text(encoding="utf-8")
        if old not in text:
            raise ValueError(f"{name} has no {old}")
        with Path(saved(f"{name}-altered")).open("x", encoding="utf-8") as stream:
            stream.write(text.replace(old, new, 1))

    screen = ("--screen", saved("screen"))
    yield case((*DODECANOL, "--out-receipt", saved("screen")), prints=(f'"tm_K_exact":"{dodecanol()}"',))
    # A melting point alone decides nothing. The answer says what else to measure.
    yield case((*JOINT, *screen, "--out-receipt", saved("needs")), SUPERCOOLING, prints=("fusion-heat",))
    yield from looked_at("needs", "true")
    for name, shift, half in (("close", "-0.7", "0.5"), ("loose", "-0.7", "1.5"), ("cold", "-3.5", "0.2")):
        path = twins(folder, f"chain-{name}", carried(shift, half))
        yield case((*JOINT, str(path), *screen, "--out-receipt", saved(name)), prints=("crystal-to-lot",))
        yield from looked_at(name, "false")
    yield case((*JOINT, str(path)), UNRESOLVED)  # the record asks for a screen, and none is given
    yield case((*JOINT, "--screen", str(WATER)), USAGE, exit=1)

    # One thing changes after it was used, and each change must be noticed.
    exact = str(dodecanol())
    yield case(("replay", saved("cold")), claim="NoClaim", prints=('"same":true',), after=lambda: (
        altered("cold", f'"verdict":"{NO}"', f'"verdict":"{YES}"'), altered("screen", exact, str(dodecanol() + 1))))
    yield case(("replay", saved("cold-altered")), DIFFERS, prints=("verdict",))
    yield case((*JOINT, str(path), "--screen", saved("screen-altered")), DIFFERS)
    yield case(("replay", saved("cold")), claim="NoClaim", prints=('"same":true',), after=lambda: path.write_text(
        path.read_text(encoding="utf-8").replace('value = "200"', 'value = "201"'), encoding="utf-8"))
    yield case(("replay", saved("cold")), INCOMPLETE, prints=(path.name,))
