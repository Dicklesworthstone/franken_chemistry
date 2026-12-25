#!/usr/bin/env python3
"""Independent check of `fchem compare index`, `gel`, `latent` and `sol`.

It shares no code with fchem. It reads two recipe files with the standard TOML parser, computes the index, the squared
Flory-Stockmayer gel conversion or the heat the capsules store per gram from its definition, and searches the declared
ranges by brute force: every corner, and points inside. It then checks the corner answers fchem gives:

    python3 docs/delivery/FW-51/compare_oracle.py A.toml B.toml [--shared SLOT]... < envelope.json

A `--capsule-heat` or `--core-heat` option, written as for fchem, selects latent heat, and `--functionality` selects gel
conversion, with water as a two-group linker. With `--conversion` as well, the question is the sol fraction, and the
search is a sample: it can refute fchem's bounds, not prove them. `--expect` prints this script's own answer and reads no envelope.
`--self-test` runs the worked cases by hand figures. `--batch` reads one
`{"a", "b", "shared", "heats", "groups", "envelope"}` object per line instead.
"""

import argparse
import itertools
import json
import random
import re
import sys
import tomllib
from fractions import Fraction as F
from pathlib import Path

# Plan section 31.2, PU-CONV-1.
M_KOH, M_NCO, EW_WATER = F("56.105") * 1000, F("42.017") * 100, F("18.015") / 2


def plain(text):
    """Adapt the recipe subset of TOML 1.1 for readers that require single-line inline tables.

    Keep strings intact. Fold comments and whitespace at entry boundaries only.
    Leave malformed delimiters and unsupported string forms for the parser.
    """
    if re.search(r"[\x00-\x08\x0b-\x1f\x7f]", text) or '"""' in text or "'''" in text:
        return text
    tokens = re.findall(r""" "(?:[^"\\\n]|\\.)*" | '[^'\n]*' | (?:[ \t\n]|\#[^\n]*)+ | [^"'\#] """,
                        text, re.VERBOSE)
    if "".join(tokens) != text:
        return text
    out, depth, last = [], 0, 0
    for i, token in enumerate(tokens):
        if token[0] in " \t\n#":
            if depth and (tokens[last] in ("{", ",") or i + 1 < len(tokens) and tokens[i + 1] in (",", "}")):
                token = " "
            out.append(token)
            continue
        if token == "{":
            depth += 1
        elif token == "}":
            if not depth:
                return text
            depth -= 1
            if tokens[last] == ",":
                out[last] = ""
        elif depth and token == "," and tokens[last] in ("{", ","):
            return text
        last = i
        out.append(token)
    return text if depth else "".join(out)


def recipe(path):
    """The datasheet ranges and masses of one file. Raw text keeps decimals exact."""
    data = tomllib.loads(plain(Path(path).read_text(encoding="utf-8")), parse_float=F)
    out = {"active": {}, "water": F(0), "nco": None, "capsules": {}, "total": F(0)}
    acids = data.get("target_index", {}).get("count_acids", False)
    demand = F(0)
    for slot in data["slot"]:
        name, role = slot["name"], slot["role"]
        grams = None if slot["amount"] == "from_index" else F(slot["amount"])
        if "eq_weight_nominal" in slot and not isinstance(slot.get("eq_weight"), list):
            sys.exit(f"{name}: eq_weight_nominal needs a range")
        if role == "water":
            out["water"] += grams / EW_WATER
        elif role == "isocyanate":
            out["nco"] = [name, grams, [F(v) for v in slot["nco_pct"]], F(slot.get("nominal", 0))]
        elif role == "pcm_capsule":
            capsule = data["subassembly"][slot["subassembly"]]
            out["capsules"][name] = (grams, [F(v) for v in capsule["core_mass_fraction"]])
        else:
            spans, nominal = {}, {}
            if "oh_number" in slot:
                spans["OH number"] = [F(v) for v in slot["oh_number"]]
                nominal["OH number"] = F(slot.get("nominal", slot.get("oh_number_nominal", 0)))
            if "acid_number" in slot and acids:
                spans["acid number"] = [F(v) for v in slot["acid_number"]]
                nominal["acid number"] = F(slot.get("acid_number_nominal", 0))
            if isinstance(slot.get("eq_weight"), str):
                exact = F(*map(F, slot["eq_weight"].split("/")))
                spans["equivalent weight"], nominal["equivalent weight"] = [exact, exact], exact
            elif "eq_weight" in slot:
                lo, hi = spans["equivalent weight"] = [F(v) for v in slot["eq_weight"]]
                if "eq_weight_nominal" in slot:
                    value = slot["eq_weight_nominal"]
                    if type(value) not in (int, F) or not lo <= value <= hi:
                        sys.exit(f"{name}: expected a numeric eq_weight_nominal inside the range")
                    nominal["equivalent weight"] = F(value)
                elif "target_index" in data:
                    sys.exit(f"{name}: the index needs a labelled eq_weight_nominal")
            if spans:
                out["active"][name] = (grams, spans)
                demand += sum(equivalents(kind, grams, v) for kind, v in nominal.items())
        out["total"] += grams or 0
    out["dosed"] = bool(out["nco"]) and out["nco"][1] is None
    if out["dosed"]:
        out["nco"][1] = F(data["target_index"]["value"]) / 100 * (out["water"] + demand) * M_NCO / out["nco"][3]
        out["total"] += out["nco"][1]
    return out


def equivalents(kind, grams, value):
    """Active hydrogens, in mol, from one datasheet value."""
    return grams / value if kind == "equivalent weight" else grams * value / M_KOH


def balance(r, value):
    """Isocyanate groups, and the active hydrogens of each slot, in mol."""
    name, grams, *_ = r["nco"]
    hydrogens = {s: sum(equivalents(k, g, value[f"{s} {k}"]) for k in kinds) for s, (g, kinds) in r["active"].items()}
    return grams * value[f"{name} NCO content"] / M_NCO, hydrogens


def index(r, value):
    """100 times NCO equivalents over active-hydrogen equivalents."""
    supply, hydrogens = balance(r, value)
    return 100 * supply / (r["water"] + sum(hydrogens.values()))


def branching(r, value):
    """r (fA - 1)(fB - 1). r is hydrogens per isocyanate group. fA and fB are group-weighted mean functionalities.

    Water is a two-group linker.
    """
    supply, hydrogens = balance(r, value)
    total = r["water"] + sum(hydrogens.values())
    mean = (2 * r["water"] + sum(n * r["groups"][s] for s, n in hydrogens.items())) / total
    return total / supply * (mean - 1) * (r["groups"][r["nco"][0]] - 1)


def gel(r, value):
    """The squared conversion of active hydrogens at the gel point: p^2 r (fA - 1)(fB - 1) = 1."""
    return 1 / branching(r, value)


def gelled(r, value):
    """Whether the gel point lies below full conversion of both kinds of group."""
    supply, hydrogens = balance(r, value)
    total = r["water"] + sum(hydrogens.values())
    branches = r["water"] + sum(n * (r["groups"][s] - 1) for s, n in hydrogens.items())
    return branches * (r["groups"][r["nco"][0]] - 1) > 0 and gel(r, value) < min(1, (supply / total) ** 2)


def cure(r, value):
    """p^2 r (fA - 1)(fB - 1) at the stated conversion of the groups that run out first. Above 1 it has gelled."""
    supply, hydrogens = balance(r, value)
    return (value["conversion"] * min(1, supply / (r["water"] + sum(hydrogens.values())))) ** 2 * branching(r, value)


def latent(r, value):
    """Heat taken up when every core melts, per gram of everything dosed."""
    heat = F(0)
    for slot, (grams, _) in r["capsules"].items():
        if f"{slot} capsule heat" in value:
            heat += grams * value[f"{slot} capsule heat"]
        else:
            heat += grams * value[f"{slot} core fraction"] * value[f"{slot} core heat"]
    return heat / r["total"]


def sol(r, value):
    """The share of the reactive mass that belongs to finite molecules, by the Miller-Macosko recursion.

    x is the chance that a path looking out of an active hydrogen is finite, y the same for an isocyanate group. As a
    function of x, the right side is convex. So Newton steps from zero rise to the smallest solution and never pass it.
    """
    supply, hydrogens = balance(r, value)
    a = [(float(n), r["groups"][s], float(r["active"][s][0])) for s, n in hydrogens.items()]
    if r["water"]:
        a.append((float(r["water"]), 2, float(r["water"] * EW_WATER)))
    b = [(float(supply), r["groups"][r["nco"][0]], float(r["nco"][1]))]
    na, nb = (sum(n for n, *_ in side) for side in (a, b))
    c = float(value["conversion"])
    pa, pb = c * min(1, nb / na), c * min(1, na / nb)
    if cure(r, value) <= 1:
        return 1.0  # decided in fractions, because the steps below lose digits next to the gel point
    x = 0.0
    for _ in range(200):
        y = 1 - pb + pb * sum(n * x ** (f - 1) for n, f, _ in a) / na
        slope = pb * sum(n * (f - 1) * x ** (f - 2) for n, f, _ in a if f > 1) / na
        slope *= pa * sum(n * (f - 1) * y ** (f - 2) for n, f, _ in b if f > 1) / nb
        step = 1 - pa + pa * sum(n * y ** (f - 1) for n, f, _ in b) / nb - x
        if step < 1e-16 or slope >= 1:
            break
        x = min(1.0, x + step / (1 - slope))
    y = 1 - pb + pb * sum(n * x ** (f - 1) for n, f, _ in a) / na
    return (sum(m * x**f for _, f, m in a) + sum(m * y**f for _, f, m in b)) / sum(m for *_, m in a + b)


def assays(r):
    own = {f"{s} {kind}": span for s, (_, spans) in r["active"].items() for kind, span in spans.items()}
    return {**own, f"{r['nco'][0]} NCO content": r["nco"][2]}


def functionalities(side, groups):
    """`groups` holds "[A:|B:]SLOT=F" texts."""
    out = {}
    for text in groups:
        name, f = text.split("=")
        only, slot = name.split(":") if ":" in name else (side, name)
        if only == side:
            out[slot] = int(f)
    return out


def conversions(side, texts):
    """`texts` holds "[A:|B:]LO,HI"."""
    for text in texts:
        only, ends = text.split(":") if ":" in text else (side, text)
        if only == side:
            return {"conversion": [F(v) for v in ends.split(",")]}
    raise ValueError(f"no conversion for {side}")


def capsule_inputs(r, side, heats):
    """`heats` holds [kind, "[A:|B:]SLOT=LO,HI"] pairs."""
    out = {}
    for kind, text in heats:
        name, ends = text.split("=")
        only, slot = name.split(":") if ":" in name else (side, name)
        if only == side and slot in r["capsules"]:
            out[f"{slot} {kind} heat"] = [F(v) for v in ends.split(",")]
            if kind == "core":
                out[f"{slot} core fraction"] = r["capsules"][slot][1]
    return out


class Pair:
    def __init__(self, a, b, shared, heats=(), groups=(), conversion=(), same=False):
        self.again = lambda more: Pair(a, b, {*shared, *more}, heats, groups, conversion, same)
        self.r, self.spans, self.score = [a, b], {}, latent if heats else gel if groups else index
        if groups:
            self.r = [{**r, "groups": functionalities(side, groups)} for side, r in zip("AB", self.r)]
        sides = [capsule_inputs(r, side, heats) if heats else assays(r) for side, r in zip("AB", self.r)]
        if conversion:
            self.score, shared = sol, set(shared) | ({"conversion"} if same else set())
            sides = [{**own, **conversions(side, conversion)} for side, own in zip("AB", sides)]
        self.keys = [{i: ("A+B:" if i.rsplit(" ", 2)[0] in shared else side + ":") + i for i in own}
                     for side, own in zip("AB", sides)]
        for keys, own in zip(self.keys, sides):
            for name, (lo, hi) in own.items():
                old = self.spans.get(keys[name], (lo, hi))
                self.spans[keys[name]] = (max(lo, old[0]), min(hi, old[1]))

    def at(self, point, score=None):
        return [(score or self.score)(r, {i: point[k] for i, k in keys.items()}) for r, keys in zip(self.r, self.keys)]

    def gap(self, point):
        a, b = self.at(point)
        return a - b

    def one_recipe(self):
        """Whether both are the same recipe with the same lots and conversion, in batches of any size."""
        a, b = self.r
        size = a["nco"][1] / b["nco"][1]
        grams = [{s: g for s, (g, _) in r["active"].items()} for r in self.r]
        return (self.keys[0] == self.keys[1] and a["groups"] == b["groups"] and a["water"] == size * b["water"]
                and grams[0] == {s: size * g for s, g in grams[1].items()})

    def corners(self, fixed=None):
        free = [k for k in self.spans if k not in (fixed or {})]
        for ends in itertools.product(*(sorted(set(self.spans[k])) for k in free)):
            yield {**(fixed or {}), **dict(zip(free, ends))}

    def ratios(self, fixed=None):
        found = [a / b for a, b in (self.at(p) for p in self.corners(fixed))]
        return min(found), max(found)

    def random(self, rng):
        return {k: lo + (hi - lo) * F(rng.randrange(1001), 1000) for k, (lo, hi) in self.spans.items()}


def along(pair, score, point, key):
    """The best (score, point) that changing one input finds."""
    lo, hi = pair.spans[key]
    step = (hi - lo) / 8
    if not step:
        return score(point), point
    best, value = max((score({**point, key: lo + i * step}), lo + i * step) for i in range(9))
    while step > (hi - lo) / 10_000:
        step /= 2
        near = (v for v in (value - step, value + step) if lo <= v <= hi)
        best, value = max((best, value), *((score({**point, key: v}), v) for v in near))
    return best, {**point, key: value}


def extreme(pair, score, starts):
    """The greatest `score` that a search over the inputs finds.

    The sol fraction has a fold where the index is 100. A search that changes one input at a time stops there. The best
    point of a fold often lies on an edge of the box, so this first looks along the edges from the 8 best starts. Then it
    changes one input at a time from the three best points.
    """
    firsts = [along(pair, score, p, key) for p in sorted(starts, key=score)[-8:] for key in pair.spans]
    found = []
    for best, point in sorted(firsts, key=lambda f: f[0])[-3:]:
        for _ in range(6):
            before = best
            for key in pair.spans:
                best, point = max((best, point), along(pair, score, point, key), key=lambda f: f[0])
            if best - before < 1e-6:
                break
        found.append(best)
    return max(found)


ANSWERS = {
    "A_higher": "Recipe A has the higher ",
    "B_higher": "Recipe B has the higher ",
    "equal": "The two recipes have the same ",
    "not_separated": "The files do not settle which recipe has the higher ",
    "undecided": "Not decided: ",
}


def verdict(lo, hi):
    if lo > 1:
        return "A_higher"
    if hi < 1:
        return "B_higher"
    return "equal" if lo == hi else "not_separated"


ROUNDED = "The exact fractions of these recipes are too long to calculate with."


def is_rounded(payload):
    """fchem says so when it rounded its sums outwards. Only then may its bounds differ from the exact ones."""
    return any(line.startswith(ROUNDED) for line in payload["assumptions"])


def holds(said, true, loose, most=F(1, 10**9)):
    """Whether two bounds are the exact ones. Rounded ones must enclose them, no wider than one part in 10^9 of the larger."""
    if not loose:
        return list(said) == list(true)
    room = most * max(map(abs, true))
    return true[0] - room <= said[0] <= true[0] <= true[1] <= said[1] <= true[1] + room


def exact_reading(text):
    """The CLI prints i128 values as an integer or a fraction, never a rounded or exponential decimal."""
    if not isinstance(text, str) or not re.fullmatch(r"-?[0-9]{1,39}(?:/[1-9][0-9]{0,38})?", text):
        raise ValueError("expected an integer or a fraction with a positive denominator")
    return F(text)


def witness_ratio(pair, witness, loose=False):
    """Check membership before arithmetic. A correct ratio can be made from two impossible readings."""
    if not isinstance(witness, dict) or not isinstance(witness.get("at"), list):
        raise ValueError("missing readings")
    point = {}
    for row in witness["at"]:
        key = row.get("assay") if isinstance(row, dict) else None
        if not isinstance(key, str) or key not in pair.spans:
            raise ValueError(f"unknown assay {key!r}")
        if key in point:
            raise ValueError(f"repeated assay {key}")
        v = exact_reading(row.get("value"))
        lo, hi = pair.spans[key]
        if not lo <= v <= hi:
            raise ValueError(f"{key} = {v} outside [{lo}, {hi}]")
        if key.endswith(" equivalent weight") and row.get("unit") != "g/eq":
            raise ValueError(f"{key} needs g/eq")
        point[key] = v
    for key, (lo, hi) in pair.spans.items():
        if key not in point:
            if lo != hi:
                raise ValueError(f"missing assay {key}")
            point[key] = lo
    ratio = exact_reading(witness.get("exact_ratio"))
    a, b = pair.at(point)
    if not b or (abs(a - ratio * b) > a / 10**9 if loose else a != ratio * b):
        raise ValueError(f"ratio {ratio} does not reproduce the comparison")
    return ratio


def check_words(entry, part):
    """The words for a settled part must name limits inside it, the lower one first."""
    lo, hi = (F(part["range"][k]) for k in ("exact_lo", "exact_hi"))
    said = re.fullmatch(r"(?:from|between) (\S+) (?:to|and) (\S+)|above (\S+)|(\S+) or more|below (\S+)|(\S+) or less"
                        r"|anywhere in its range", part["result"])
    if not said:
        return [f"{entry['assay']}: unknown words {part['result']!r}"]
    lower = next((F(v) for v in said.group(1, 3, 4) if v), lo)
    upper = next((F(v) for v in said.group(2, 5, 6) if v), hi)
    return [] if lo <= lower < upper <= hi else [f"{entry['assay']}: {part['result']!r} is not inside {lo} to {hi}"]


def rounded(part):
    """Every pair of printed ends in an answer, with the exact ends beside them."""
    if isinstance(part, list):
        for item in part:
            yield from rounded(item)
    elif isinstance(part, dict):
        for end in ("", "_squared"):
            if "lo" in part and f"exact_lo{end}" in part:
                power = 2 if end else 1
                yield [F(part[k]) ** power for k in ("lo", "hi")], [F(part[f"exact_{k}{end}"]) for k in ("lo", "hi")]
        for item in part.values():
            yield from rounded(item)


def check_text(pair, payload):
    """The sentences and rounded numbers that people read, against the fields that the other checks judge."""
    wrong, said, advice = [], payload["verdict"], payload["advice"]
    if not payload["answer"].startswith(ANSWERS[said]):
        wrong.append(f"the answer to {said} reads {payload['answer']!r}")
    useful = [x["assay"] for x in payload["assays"] if x.get("settles_when")]
    if any(x["could_settle"] != bool(x["settles_when"]) for x in payload["assays"] if "could_settle" in x):
        wrong.append("could_settle disagrees with the parts that settle it")
    if [line.split(": ")[0] for line in payload["next_measurements"]] != useful:
        wrong.append(f"the next measurements are not those of {useful}")
    start = ("No single ", "No one or two of these assays ")
    if said != "not_separated":
        start = "Nothing more needs measuring"
    if useful:
        start = f"Measure {payload['next_measurements'][0]}."
    if said != "undecided" and not advice.startswith(start):
        wrong.append(f"the advice does not start with {start!r}: {advice!r}")
    # A dose taken from the index changes with the file, so advice to measure something must say which dose it means.
    doses = [f"g of {r['nco'][0]} in recipe {side}" for side, r in zip("AB", pair.r) if r.get("dosed")]
    if pair.score is latent or not (useful or "together." in advice):
        doses = []
    if any(dose not in advice for dose in doses) or ("only while the dose stays" in advice) != bool(doses):
        wrong.append(f"the advice should name these doses: {doses}")
    one = payload["if_one_lot_each"] or {}
    other = one.get("verdict", said)
    if other != said and f"add {one['options']}: {ANSWERS[other]}" not in advice:
        wrong.append("the advice leaves out what one lot of each would change")
    if other == said and "If both batches use one lot" in advice:
        wrong.append("the advice says that one lot of each changes the verdict")
    for (lo, hi), (least, most) in rounded(payload):
        near = F(1, 1000) * max(1, abs(lo), abs(hi))
        if not least - near <= lo <= least <= most <= hi <= most + near:
            wrong.append(f"{float(lo)} to {float(hi)} is printed for {float(least)} to {float(most)}")
    return wrong


def check_one_lot(pair, payload):
    """What fchem says about one lot of each common ingredient, against the same question asked with those lots."""
    said = payload["if_one_lot_each"]
    names = re.findall(r"--shared (\S+)", said["options"]) if said else []
    if not names or any("=" in name for name in names):  # `Pair` knows only lots with one name in both files
        return []
    other = pair.again(names)
    empty = any(lo > hi for lo, hi in other.spans.values())
    stated = [{tuple(i.split(" ", 1)) for i in own if i.split(" ", 1)[0] in names} for own in pair.keys]
    kinds = stated[0] != stated[1]
    if "refused" in said:
        differ = kinds or "groups" in pair.r[0] and any(len({r["groups"].get(n) for r in pair.r}) > 1 for n in names)
        return [] if empty or differ or pair.score is gel else [f"one lot each is refused: {said['refused']}"]
    if empty or kinds:
        return ["one lot each has a verdict, but the two files state no common value for some lot"]
    if pair.score is not sol:
        ends = other.ratios()
        if not holds([F(said["ratio"][k]) for k in ("exact_lo", "exact_hi")], ends, is_rounded(payload)):
            return [f"with one lot each the ratio is {ends}"]
        now = verdict(*ends)
        return [] if said["verdict"] == now else [f"with one lot each the verdict is {now}, not {said['verdict']}"]
    rng = random.Random(5111)
    points = [*itertools.islice(other.corners(), 40), *(other.random(rng) for _ in range(20))]
    gaps = [a - b for a, b in map(other.at, points)]
    return [f"with one lot each: {problem}" for problem in check_order(other, said["verdict"], points, gaps)]


def check_order(pair, said, points, gaps, slack=1e-9, clear=1e-6):
    """What contradicts a verdict on the sol fraction at the samples, or where a search moves on from the best ones."""
    wrong = []
    if said != "equal" and pair.one_recipe():
        wrong.append(f"{said}, but both files hold one recipe with the same lots")
    if said == "equal":
        return wrong + (["equal, but a sampled difference is not zero"] if max(map(abs, gaps)) > slack else [])

    def least(sign):
        """The least of A - B (for sign 1) or B - A."""
        return -extreme(pair, lambda p: -sign * pair.gap(p), points)

    if said.endswith("_higher"):
        sign = 1 if said == "A_higher" else -1
        if (worst := least(sign)) < -slack:
            wrong.append(f"{said}, but the difference can be {sign * worst}")
        # Where neither gels, all of both is sol.
        elif any(min(pair.at(p)) > 1 - slack for p in points):
            wrong.append(f"{said}, but at some values neither has gelled")
        return wrong
    cured = lambda side: lambda p: pair.at(p, cure)[side]
    if not any(max(pair.at(p, cure)) >= F(999, 1000) for p in points) and all(
            extreme(pair, cured(side), points) < F(999, 1000) for side in (0, 1)):
        return [*wrong, f"{said}, but neither recipe gels anywhere, so both are all sol"]
    lowest, highest = min(gaps), max(gaps)
    if lowest < -1e-4 and highest > 1e-4 and said == "not_separated":
        return wrong  # The samples show both orders, so a search has nothing to add.
    lowest, highest = least(1), -least(-1)
    if said == "not_separated" and (lowest > clear or highest < -clear):
        wrong.append(f"not_separated, but a search finds only differences from {lowest} to {highest}")
    # The samples must show both orders clearly, or a search one order clearly, before "undecided" is called wrong.
    if said == "undecided" and (min(gaps) < -1e-4 and max(gaps) > 1e-4 or lowest > 1e-4 or highest < -1e-4):
        wrong.append(f"undecided, but a search finds differences from {lowest} to {highest}")
    return wrong


def check_attained(pair, name, stated, points, found, score):
    """`attained` must be true exactly if values of the inputs come within 0.0002 of both ends."""
    left = []
    for sign, end in ((-1, "lo"), (1, "hi")):
        far = sign * float(stated[end]) - max(sign * v for v in found)
        if far > 3e-4 and stated["attained"]:
            far = sign * float(stated[end]) - extreme(pair, lambda p: sign * score(p), points)
        left.append(far)
    if stated["attained"] and max(left) > 3e-4:
        return [f"{name}: said to be attained, but a search stays {max(left)} away from an end"]
    if not stated["attained"] and max(left) < 1e-4:
        return [f"{name}: said not to be attained, but samples reach both ends"]
    return []


def check_sol(pair, payload, trials=60):
    """Every sampled value that fchem's bounds, verdict, witnesses or advice on the sol fraction exclude."""
    wrong, rng, slack = [], random.Random(5110), 1e-9
    corners = list(pair.corners())
    points = rng.sample(corners, min(trials, len(corners))) + [pair.random(rng) for _ in range(trials)]
    seen = [pair.at(p) for p in points]
    gaps = [a - b for a, b in seen]

    def outside(found, bounds):
        return min(found) < float(bounds["lo"]) - slack or max(found) > float(bounds["hi"]) + slack

    for side, name in enumerate("AB"):
        if outside([s[side] for s in seen], payload["ranges"][name]):
            wrong.append(f"a sampled sol fraction leaves the range of {name}")
    if outside(gaps, payload["difference"]["bounds"]):
        wrong.append("a sampled difference leaves its bounds")
    said = payload["verdict"]
    wrong += check_order(pair, said, points, gaps)
    for side, name in enumerate("AB"):
        own = [s[side] for s in seen]
        wrong += check_attained(pair, name, payload["ranges"][name], points, own, lambda p, i=side: pair.at(p)[i])
    wrong += check_attained(pair, "A - B", payload["difference"]["bounds"], points, gaps, pair.gap)
    wrong += check_one_lot(pair, payload)
    overlap, own = payload["ranges_overlap"], [[f(s[side] for s in seen) for f in (min, max)] for side in (0, 1)]
    common = min(own[0][1], own[1][1]) - max(own[0][0], own[1][0])
    if overlap is False and common > slack:
        wrong.append("sampled values of both recipes overlap, but the ranges are said not to")
    if overlap is None and common > 1e-4:
        wrong.append(f"sampled values of both recipes overlap by {common}, but that is said to be unknown")
    if overlap is True and said.endswith("_higher") and not set(pair.keys[0].values()) & set(pair.keys[1].values()):
        wrong.append("the order is settled without a shared input, so the ranges cannot overlap")
    if sorted(x["assay"] for x in payload["assays"]) != sorted(k for k, (lo, hi) in pair.spans.items() if lo != hi):
        wrong.append("the inputs listed are not those with a range")
    shown = []
    for w in payload["witnesses"]:
        point = {k: lo for k, (lo, hi) in pair.spans.items() if lo == hi}
        point |= {row["assay"]: exact_reading(row["value"]) for row in w["at"]}
        if point.keys() != pair.spans.keys() or any(not lo <= point[k] <= hi for k, (lo, hi) in pair.spans.items()):
            wrong.append("a witness lies outside the stated ranges")
            continue
        own = pair.at(point)
        if any(outside([v], w[name]) for v, name in zip(own, "AB")):
            wrong.append(f"a witness gives {own}, not what is printed")
        shown.append(own[0] - own[1])
    if said != "not_separated":
        return wrong + (["a settled question has witnesses"] if shown else [])
    if len(shown) != 2 or shown[0] > slack or shown[1] < -slack:
        wrong.append(f"the witnesses do not show both outcomes: {shown}")
    shares = [F(entry["settling_share_of_range"]) for entry in payload["assays"]]
    if shares != sorted(shares, reverse=True):
        wrong.append("the most useful measurement is not listed first")
    for entry in payload["assays"]:
        key, (lo, hi) = entry["assay"], pair.spans[entry["assay"]]
        settled = sum(F(w["range"]["exact_hi"]) - F(w["range"]["exact_lo"]) for w in entry["settles_when"]) / (hi - lo)
        if abs(settled - F(entry["settling_share_of_range"])) > F(1, 10_000):
            wrong.append(f"{key}: the settled parts are {float(settled)} of the range")
        if settled + F(entry["open_share_of_range"]) > F(10_001, 10_000):
            wrong.append(f"{key}: the shares add up to more than the range")
        for w in entry["settles_when"]:
            wrong += check_words(entry, w)
            ends = [F(w["range"][k]) for k in ("exact_lo", "exact_hi")]
            sign = {"A": 1, "B": -1, "neither": 0}[w["higher"]]
            for value in (*ends, sum(ends) / 2):
                others = [*pair.corners({key: value}), *({**p, key: value} for p in points[::12])]
                here = [a - b for a, b in map(pair.at, others)]
                worst = min(sign * d for d in here) if sign else -max(map(abs, here))
                if not lo <= value <= hi or worst < -slack:
                    wrong.append(f"{key} = {value} does not settle it for {w['higher']}")
        # A measurement said to settle nothing must leave both orders possible, whatever it shows.
        if not entry["could_settle"] and F(entry["open_share_of_range"]) == 0:
            for value in (lo, (lo + hi) / 2, hi):
                others = [*pair.corners({key: value}), *({**p, key: value} for p in points[::12])]
                here = [a - b for a, b in map(pair.at, others)]
                if min(here) > slack or max(here) < -slack or max(map(abs, here)) <= slack:
                    wrong.append(f"{key} = {value} does settle it")
    return wrong


def check(pair, payload, trials=300):
    """Every disagreement between fchem's payload and the brute-force search."""
    if pair.score is sol:
        return check_sol(pair, payload) + check_text(pair, payload)
    wrong = []
    if pair.score is gel:
        # fchem compares gel points only for recipes that gel at every stated value, and otherwise prints no payload.
        always = all(all(pair.at(p, gelled)) for p in pair.corners())
        if always != (payload is not None):
            wrong.append("refused, but it always gels" if always else "answered, but it does not always gel")
        if payload is None or not always:
            return wrong
    wrong += check_text(pair, payload)
    loose = is_rounded(payload)
    lo, hi = pair.ratios()
    said = [F(payload["ratio"][k]) for k in ("exact_lo", "exact_hi")]
    if not holds(said, [lo, hi], loose):
        wrong.append(f"ratio {said} is not {[lo, hi]}")
    if payload["verdict"] != verdict(lo, hi):
        wrong.append(f"verdict {payload['verdict']} is not {verdict(lo, hi)}")
    # Gel conversions are square roots, so fchem gives their exact squares and no difference.
    end = "_squared" if pair.score is gel else ""
    ranges = [[F(payload["ranges"][s][k + end]) for k in ("exact_lo", "exact_hi")] for s in "AB"]
    rng = random.Random(5110)
    seen = [pair.at(p) for p in itertools.chain(pair.corners(), (pair.random(rng) for _ in range(trials)))]
    gaps = [a - b for a, b in seen]
    if min(a / b for a, b in seen) < lo or max(a / b for a, b in seen) > hi:
        wrong.append("a point inside the ranges beats the corners")
    if (payload["difference"] is None) != (pair.score is gel):
        wrong.append("only a gel comparison goes without a difference")
    elif payload["difference"]:
        bounds = [F(payload["difference"]["bounds"][k]) for k in ("exact_lo", "exact_hi")]
        if min(gaps) < bounds[0] or max(gaps) > bounds[1]:
            wrong.append("the difference leaves its bounds")
        if payload["difference"]["attained"] and [min(gaps), max(gaps)] != bounds:
            wrong.append(f"the difference bounds {bounds} are not attained")
        # Without a shared lot the corners hold both extremes. Rounded bounds must then come close to them.
        near = max(abs(s) for pair_of in seen for s in pair_of) / 10**8
        apart = not set(pair.keys[0].values()) & set(pair.keys[1].values())
        if loose and apart and max(min(gaps) - bounds[0], bounds[1] - max(gaps)) > near:
            wrong.append(f"the rounded difference bounds {bounds} are far from {[min(gaps), max(gaps)]}")
    for side in (0, 1):
        own = [s[side] for s in seen]
        if not holds(ranges[side], [min(own), max(own)], loose):
            wrong.append(f"range {'AB'[side]} is not {[min(own), max(own)]}")
    for x in payload["assays"]:
        if x["assay"].endswith(" equivalent weight") and x.get("unit") != "g/eq":
            wrong.append(f"{x['assay']} needs g/eq")
    shown = []
    for w in payload["witnesses"]:
        try:
            shown.append(witness_ratio(pair, w, loose))
        except ValueError as error:
            wrong.append(f"invalid witness: {error}")
    listed = sorted(x["assay"] for x in payload["assays"])
    if listed != sorted(k for k, (lo, hi) in pair.spans.items() if lo != hi):
        wrong.append(f"the assays listed are {listed}")
    wrong += check_one_lot(pair, payload)
    if payload["verdict"] == "not_separated":
        if not shown or not min(shown) <= 1 <= max(shown) or min(shown) == max(shown):
            wrong.append("no pair of witnesses shows both outcomes")
        wrong += check_assays(pair, payload["assays"], loose)
    return wrong


def check_assays(pair, listed, loose=False):
    """Each stated region must be exactly the values of one assay that settle the question.

    A rounded limit must lie inside the exact region, where the least favourable corner is a tie to within 10^-8.
    """
    wrong = []
    for entry in listed:
        key = entry["assay"]
        if key not in pair.spans:
            wrong.append(f"{key} is not an assay of these lots")
            continue
        span = pair.spans[key]
        regions = []
        for w in entry["settles_when"]:
            wrong += check_words(entry, w)
            regions.append((w["higher"], *(F(w["range"][k]) for k in ("exact_lo", "exact_hi")), w["excluded_ends"]))
        edges = [v for _, lo, hi, _ in regions for v in (lo, hi)]
        steps = {span[0] + (span[1] - span[0]) * F(step, 20) for step in range(21)}
        if loose:
            steps = {v for v in steps if v in span or all(abs(v - edge) > (span[1] - span[0]) / 10**6 for edge in edges)}
        for value in steps if loose else steps | set(edges):
            truth = verdict(*pair.ratios({key: value}))
            inside = {h for h, lo, hi, out in regions
                      if lo < value < hi or value == lo and "lo" not in out or value == hi and "hi" not in out}
            if inside != {"A_higher": {"A"}, "B_higher": {"B"}}.get(truth, set()):
                wrong.append(f"{key} = {value}: truth {truth}, claimed {inside or 'nothing'}")
        for higher, lo, hi, out in regions:
            # A region ends at the end of the stated range, or exactly where the least favourable corner is a tie.
            for name, edge, stated in (("lo", lo, span[0]), ("hi", hi, span[1])):
                worst = pair.ratios({key: edge})["AB".index(higher)]
                beyond = worst - 1 if higher == "A" else 1 - worst
                tie = 0 <= beyond < F(1, 10**8) if loose else worst == 1
                if name in out and not tie or name not in out and edge != stated:
                    wrong.append(f"{key}: {edge} is not the limit of the region for {higher}")
    return wrong


def self_test():
    """42 g and 41 g of one isocyanate at 21.5 to 22.1 % NCO, over the same exactly known polyol."""
    spread = """slot = [
  { name = "a, }", # a comment, }
    range = ["1",
      "2"], },
  { name = 'b # {', in = { c = 1, }, }, # and one outside
]
"""
    assert tomllib.loads(plain(spread)) == {
        "slot": [{"name": "a, }", "range": ["1", "2"]}, {"name": "b # {", "in": {"c": 1}}]}
    for invalid in ("}", "x = {,}", "x = {a = {,}}", "x = {a = 1,,}", "x = {a = 1,\u00a0}",
                    "x = {a =\n1}", "x = {a = 2026-04-30\n01:02:03}", "x = {a = 1, #\x01\n}"):
        try:
            tomllib.loads(plain(invalid))
        except tomllib.TOMLDecodeError:
            continue
        raise AssertionError(f"inline table conversion accepted {invalid!r}")
    side = {"active": {"polyol": (F(100), {"OH number": [F(112), F(112)]})}, "water": F(0)}
    a = {**side, "nco": ("iso", F(42), [F("21.5"), F("22.1")])}
    b = {**side, "nco": ("iso", F(41), [F("21.5"), F("22.1")])}
    apart, together = Pair(a, b, set()), Pair(a, b, {"iso"})
    assert apart.ratios() == (F("903.0") / F("906.1"), F("928.2") / F("881.5"))
    assert verdict(*apart.ratios()) == "not_separated"
    assert together.ratios() == (F(42, 41), F(42, 41))
    # Scaling both measurements leaves the ratio unchanged but violates the input ranges.
    left = {"assay": "A:iso NCO content", "value": "43/2"}
    right = {"assay": "B:iso NCO content", "value": "221/10"}
    r = apart.ratios()[0]
    witness = {"at": [left, right], "exact_ratio": str(r)}
    assert witness_ratio(apart, witness) == r
    for bad in [
        {**witness, "at": [{**left, "value": "43"}, {**right, "value": "221/5"}]},
        {**witness, "at": [left, left, right]},
        {**witness, "at": [left, right, {"assay": "A:polyol OH number", "value": "113"}]},
        {**witness, "at": [left, {**right, "value": "0"}]},
        {**witness, "at": [left]},
        {**witness, "exact_ratio": "1/0"},
    ]:
        try:
            witness_ratio(apart, bad)
        except ValueError:
            continue
        raise AssertionError(f"invalid witness accepted: {bad}")
    # 30 g of capsules, 4/5 core, in 100 g: 250 J/g of core is 200 J/g of capsules, and 60 J/g of batch.
    pad = {"capsules": {"pcm": (F(30), [F(4, 5), F(4, 5)])}, "total": F(100)}
    heat = Pair(pad, pad, set(), [["core", "A:pcm=250,250"], ["capsule", "B:pcm=190,210"]])
    assert [min(side) for side in zip(*map(heat.at, heat.corners()))] == [60, 57]
    assert heat.ratios() == (F(60, 63), F(60, 57))
    # A diol and a triisocyanate at balance gel at p^2 = 1 / ((2 - 1)(3 - 1)), and 100 g at OH 112 needs 4201.7 / 21.5
    # times 11200 / 56105 grams of a 21.5 % isocyanate. A tenth of the hydrogens as water changes nothing: also f = 2.
    grams = F("4201.7") / F("21.5") * F(11200, 56105)
    level = {**side, "nco": ("iso", grams, [F("21.5"), F("21.5")])}
    wet = {**level, "water": F(11200, 56105) / 9, "nco": ("iso", grams * 10 / 9, level["nco"][2])}
    linked = Pair(level, wet, set(), groups=["polyol=2", "iso=3"])
    assert [set(side) for side in zip(*map(linked.at, linked.corners()))] == [{F(1, 2)}, {F(1, 2)}]
    # With a diisocyanate, a triol gels from half to twice the isocyanate for balance. 38.4 g is about balance.
    for iso, gels in (("38.4", True), ("19", False), ("78", False)):
        triol = {**side, "nco": ("iso", F(iso), [F("21.5"), F("22.1")])}
        alike = Pair(triol, triol, {"polyol", "iso"}, groups=["polyol=3", "iso=2"])
        assert check(alike, None) == (["refused, but it always gels"] if gels else [])
        assert gels or check(alike, {}) == ["answered, but it does not always gel"]
    # At balance and conversion p, a triol with a diisocyanate has the finite chance (1 - p^2)/p^2 looking out of the triol.
    even = {"active": {"triol": (F(50), {"OH number": [F(112), F(112)]})}, "water": F(0),
            "nco": ("iso", F(50), [F(112) * M_NCO / M_KOH] * 2)}
    cured = Pair(even, even, set(), groups=["triol=3", "iso=2"], conversion=["A:0.9,0.9", "B:0.6,0.6"])
    (partly, never), = map(cured.at, cured.corners())
    x = (1 - 0.81) / 0.81
    assert abs(partly - (x**3 + (0.1 + 0.9 * x * x) ** 2) / 2) < 1e-12 and abs(never - 1) < 1e-9
    # A rounded range must enclose the exact one closely. An exact answer gets no room.
    true, wider = [F(9, 10), F(11, 10)], [F(9, 10) - F(1, 10**12), F(11, 10) + F(1, 10**12)]
    assert holds(true, true, False) and holds(true, true, True) and holds(wider, true, True)
    assert not holds(wider, true, False) and not holds([wider[0], F(12, 10)], true, True)
    assert not holds([true[0] + F(1, 10**12), true[1]], true, True)
    print("ok: separate lots 903.0/906.1 to 928.2/881.5, one lot 42/41, capsules 60 J/g against 57 to 63, gel 1/2, sol", round(partly, 6))


def batch(lines):
    count = failed = 0
    for line in lines:
        case = json.loads(line)
        files = recipe(case["a"]), recipe(case["b"])
        pair = Pair(*files, set(case["shared"]), case.get("heats", ()), case.get("groups", ()),
                    case.get("conversion", ()), case.get("same_conversion", False))
        count += 1
        for problem in check(pair, case["envelope"]["payload"]):
            failed = 1
            print(f"{case['a']}: {problem}")
    if not failed and count:
        print(f"ok: {count} comparisons")
    return failed or not count


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("files", nargs="*")
    parser.add_argument("--shared", action="append", default=[])
    parser.add_argument("--capsule-heat", action="append", default=[])
    parser.add_argument("--core-heat", action="append", default=[])
    parser.add_argument("--functionality", action="append", default=[])
    parser.add_argument("--conversion", action="append", default=[])
    parser.add_argument("--same-conversion", action="store_true")
    parser.add_argument("--expect", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--batch", action="store_true")
    options = parser.parse_args()
    if options.self_test:
        return self_test()
    if options.batch:
        return batch(sys.stdin)
    if len(options.files) != 2:
        parser.error("two recipe files are needed")
    heats = [["capsule", h] for h in options.capsule_heat] + [["core", h] for h in options.core_heat]
    pair = Pair(*(recipe(f) for f in options.files), set(options.shared), heats, options.functionality,
                options.conversion, options.same_conversion)
    if options.expect:
        lo, hi = pair.ratios()
        ends = [[f(i[s] for i in map(pair.at, pair.corners())) for f in (min, max)] for s in (0, 1)]
        print(verdict(lo, hi), f"ratio {float(lo):.6f} to {float(hi):.6f}")
        print(*(f"{n}: {float(x[0]):.4f} to {float(x[1]):.4f}" for n, x in zip("AB", ends)), sep="\n")
        return None
    envelope = json.load(sys.stdin)
    wrong = check(pair, envelope["payload"])
    print("\n".join(wrong) or "ok")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
