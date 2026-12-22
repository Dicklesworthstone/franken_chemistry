"""Audit the diacid appendix transcription against the unchanged FOUR lock. Derived output only."""

import argparse
import html
import json
import re
import subprocess
import sys
from dataclasses import dataclass
from fractions import Fraction
from hashlib import sha256
from itertools import combinations
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import audit
import investigate
import phase
import records
from phase import check

APPENDIX = "ce31344c5ff08bd13d13f6703d6eb652f3e38c02a713eadc1bf8562e55ad617c"
ACID = {"ГдК": "A", "ПдК": "L", "НдК": "N", "ДдК": "T"}
CHAIN = {"3": "L", "4": "A", "7": "N", "8": "T"}
ORDER = ("AL", "AT", "TL", "LN", "TN", "AN", "ANT", "ANT", "ANL", "ANL", "ATL", "ATL", "NTL", "NTL")
SOURCE = "Compare a facsimile of the original tables with the composition basis and the curve captions."


def bounds(token):
    """Closed display interval in percent. Deliberately generous, including at zero."""
    check(
        isinstance(token, str) and re.fullmatch(r"\d{1,3}(?:\.\d{1,3})?", token), "bad percentage", SOURCE
    )
    value = Fraction(token)
    check(value <= 100, "percentage out of range", SOURCE)
    radius = Fraction(1, 2 * 10 ** len(token.partition(".")[2]))
    return max(0, value - radius), min(100, value + radius)


def closes(intervals):
    return sum(lo for lo, _ in intervals) <= 100 <= sum(hi for _, hi in intervals)


def intersects(planes):
    """Find a vertex of a bounded intersection a*x + b*y <= c, including a singleton."""
    for (a, b, c), (d, e, f) in combinations(planes, 2):
        det = a * e - b * d
        if det:
            x, y = Fraction(c * e - f * b, det), Fraction(a * f - d * c, det)
            if all(g * x + h * y <= k for g, h, k in planes):
                return True
    return False


def compatible(key, mass, mole):
    """Test one common set of masses, including closure. No independent component rounding fixes."""
    check(
        len(key) in (2, 3)
        and len(mass) == len(mole) == len(set(key)) == len(key)
        and set(key) <= set(ACID.values()),
        "invalid composition columns",
        SOURCE,
    )
    # Use exact milligrams per mole for the same atomic masses as the forecast.
    scale = [Fraction(1, round(records.molar_mass(k) * 1000)) for k in key]
    planes = []

    def add(coeff, limit):
        # Eliminate the last mass percentage. Pin y=0 for a binary.
        second = coeff[1] - coeff[-1] if len(key) == 3 else 0
        planes.append((coeff[0] - coeff[-1], second, limit - 100 * coeff[-1]))

    if len(key) == 2:
        planes.extend([(0, 1, 0), (0, -1, 0)])
    for i, (w, x) in enumerate(zip(mass, mole, strict=True)):
        unit = [int(i == j) for j in range(len(key))]
        lo, hi = bounds(w)
        add(unit, hi)
        add([-u for u in unit], -lo)
        # Positive total moles permit multiplying both inequalities by the denominator.
        lo, hi = bounds(x)
        add([(100 * u - hi) * s for u, s in zip(unit, scale, strict=True)], 0)
        add([(lo - 100 * u) * s for u, s in zip(unit, scale, strict=True)], 0)
    return intersects(planes)


@dataclass(frozen=True)
class Reading:
    location: str
    order: str
    mass: tuple
    mole: tuple
    events: tuple

    @property
    def common(self):
        return (
            all(Fraction(v) > 0 for v in self.mass)
            and len(self.events) >= 2
            and None not in self.events
            and len(set(self.events)) == 1
        )

    def flags(self):
        problems = []
        for kind, values in (("mass", self.mass), ("mole", self.mole)):
            if not closes([bounds(v) for v in values]):
                problems.append(kind)
        if not problems and not compatible(self.order, self.mass, self.mole):
            problems.append("conversion")
        return problems

    def reference(self):
        check(self.common and sum(map(Fraction, self.mass)) == 100, "no complete coincident row", SOURCE)
        return by_mass(self.order, self.mass, self.events[0])


def by_mass(order, values, temp):
    check(
        len(set(order)) == len(order) == len(values) and set(order) <= set(CHAIN.values()),
        "ambiguous component assignment",
        SOURCE,
    )
    weights = dict(zip(order, map(float, values), strict=True))
    key = "".join(sorted(order))
    return key, audit.reference(key, float(temp), [weights[k] for k in key])


def excerpt(page):
    check(
        "Алёнова Сауле Максотовна, 2018 год" in page and "HOOC-(CH2)n-COOH (n=3, 4, 7, 8)" in page,
        "wrong dissertation",
        SOURCE,
    )
    lines = [" ".join(html.unescape(p).split()) for p in re.findall(r"<p>(.*?)</p>", page, re.DOTALL)]
    start = [i for i, p in enumerate(lines) if p == "Приложение А"]
    end = [i for i, p in enumerate(lines) if p.startswith("Рисунок Б2.10 ")]
    check(len(start) == len(end) == 1 and start[0] < end[0], "ambiguous appendix", SOURCE)
    block = lines[start[0] : end[0] + 1]
    check(sha256("\n".join(block).encode()).hexdigest() == APPENDIX, "changed appendix", SOURCE)
    return block


def tables(block):
    headings = [i for i, p in enumerate(block) if p.startswith("Таблица А1.")]
    check(len(headings) == len(ORDER) and block.count("Приложение Б") == 1, "incomplete appendix", SOURCE)
    rows = []
    for number, (i, end) in enumerate(
        zip(headings, headings[1:] + [block.index("Приложение Б")], strict=True), 1
    ):
        check(block[i].startswith(f"Таблица А1.{number} "), "wrong table order", SOURCE)
        key = ORDER[number - 1]
        n = len(key)
        labels = "".join(ACID.get(k, "?") for k in block[i + 3].split())
        check(labels == key * 2, "unrecognized mass or mole labels", SOURCE)
        expected = 3 if number > 6 and number % 2 else 2
        for j, line in enumerate(block[i + 4 : end], 1):
            data = line.replace(",", ".").split()
            if n == 2 and len(data) == 5 and "0" in [s.split(".")[0] for s in data[:2]]:
                data.insert(4, "-")  # omitted solidus cell at a pure endpoint
            check(len(data) == 2 * n + expected, "unexpected column count", SOURCE)
            rows.append(
                Reading(
                    f"{number}.{j}",
                    key,
                    tuple(data[:n]),
                    tuple(data[n : 2 * n]),
                    tuple(None if v == "-" else Fraction(v) for v in data[2 * n :]),
                )
            )
    return rows


def caption(block, number):
    """Use readable chain indices only. Some OCR formulae have lost a parenthesis or a subscript."""
    matches = [i for i, p in enumerate(block) if p.startswith(f"Рисунок Б2.{number} ")]
    check(len(matches) == 1, "missing or ambiguous curve caption", SOURCE)
    i = matches[0]
    body = block[i] + (" " + block[i + 1] if number in (1, 3, 4, 5, 6) else "")
    fields = re.findall(r"(\d+(?:,\d+)?) мас\.\s*% \(?С[НИ]2\)(.)", body)
    check(len(fields) == body.count("мас.") == (2 if number < 7 else 3), "damaged caption", SOURCE)
    return "".join(CHAIN.get(index, "?") for _, index in fields), tuple(
        v.replace(",", ".") for v, _ in fields
    )


def compare_captions(block, common):
    """The ordinal order of the figures differs from that of the tables."""
    rows = {}
    for i, key in enumerate(("AL", "AT", "LT", "LN", "NT", "AN", "ANT", "ALT", "LNT", "ALN"), 1):
        order, weights = caption(block, i)
        if sorted(order) != list(key):
            rows[key] = {"figure": i, "unresolved_chain": True}
            continue
        a = common[key]
        _, b = by_mass(order, weights, a["C"])
        rows[key] = {"figure": i, "max_dx": audit.compare(a, b)["max_dx"]}
    return rows


def old_sources(work, supplement):
    q = work / "quarantine"
    _, forecast = audit.locks(q, work / "lock")
    paper = audit.verify(
        q / "binary.html", "885ed7260d923b8682b78d502573bccd5fe92148381037914b2d6434127753f5"
    )
    audit.verify(q / "paper4.html", "9311807a6fb6ae1c176f99d615650e716c77a1404ba422718494c34f99e5d2bd")
    pairs = audit.binary(q)
    four, ant, alternate = audit.other(q)
    lnt = audit.saratov(q)
    check(all(lnt[k] == pairs[k] for k in ("LN", "LT", "NT")), "changed binary reading", SOURCE)
    ceiling = re.findall(r"в диапазоне температур от [\d.]+ до ([\d.]+) К", paper.decode())
    check(len(ceiling) == 1, "ambiguous measurement range", SOURCE)
    above = sorted(k for k, item in pairs.items() if item["C"] + 273.15 > float(ceiling[0]))
    return (
        forecast,
        dict(pairs, LNT=lnt["LNT"], ALNT=four, ANT=ant, ALN=investigate.recover(supplement)),
        alternate,
        above,
    )


def an_mass_intervals(obs):
    """Hypotheses only. Read the nominal A number as either mass or mole percent."""
    ma, mn = (records.molar_mass(k) for k in "AN")

    def mass(x):
        return x * ma / (x * ma + (1 - x) * mn)

    value = round(mass(obs["x"][0]), 3)
    check(abs(value - mass(obs["x"][0])) < 1e-12, "unexpected AN precision", SOURCE)
    lo, hi = value - 0.0005, value + 0.0005
    return {"mass": (lo, hi), "mole": (mass(lo), mass(hi))}


def an_gap(early, late):
    pairs = {}
    for left, (alo, ahi) in an_mass_intervals(early).items():
        for right, (blo, bhi) in an_mass_intervals(late).items():
            pairs[left + "/" + right] = 100 * max(alo - bhi, blo - ahi, 0)
    return pairs


def summary(scores):
    return {k: v for k, v in scores.items() if k != "scores"}


def appendix_data(supplement):
    block = excerpt((supplement / "alenova-page.html").read_text(encoding="utf-8"))
    rows = tables(block)
    common = {}
    locations = {}
    flags = {}
    for row in rows:
        if problems := row.flags():
            flags[row.location] = problems
        if row.common:
            key, observation = row.reference()
            check(key not in common, "multiple coincident rows", SOURCE)
            common[key], locations[key] = observation, row.location
    check(set(common) == {"".join(sorted(k)) for k in ORDER}, "incomplete coincident set", SOURCE)
    order, mass = caption(block, 8)
    index = next(i for i, p in enumerate(block) if p.startswith("Рисунок Б2.8 "))
    temps = re.findall(r"(\d+(?:,\d+)?)°", " ".join(block[index - 7 : index]))
    check(len(temps) == 1 and sorted(order) == list("ALT"), "ambiguous ALT heating curve", SOURCE)
    _, curve = by_mass(order, mass, temps[0].replace(",", "."))
    return common, curve, locations, flags, compare_captions(block, common), len(rows)


def run(work, supplement):
    forecast, originals, alternate, above = old_sources(work, supplement)
    original = investigate.summarize(forecast, originals)
    check(original["unscored"] == ["ALT"], "unexpected comparison set", SOURCE)
    common, curve, locations, flags, captions, count = appendix_data(supplement)
    readings = {k: audit.compare(common[k], originals[k]) for k in common if k in originals}
    readings["AN_2015"] = audit.compare(common["AN"], alternate)
    changes = {}
    for k in common.keys() & originals.keys():
        old = original["scores"][k]["path"]
        new = audit.compare(forecast[k]["path"], common[k])
        if (old["temperature_hit"], old["composition_hit"]) != (
            new["temperature_hit"],
            new["composition_hit"],
        ):
            changes[k] = {"prior": old, "table": new}
    scenarios = {}
    for name, reading in (("A1.12", common["ALT"]), ("B2.8", curve)):
        alt = investigate.summarize(forecast, dict(originals, ALT=reading))
        scenarios[name] = {"ALT": alt["scores"]["ALT"], "if_included": summary(alt)}
    return phase.report(
        exposed=True,
        independent_custody=False,
        source_kind="unverified_transcription",
        appendix_sha256=APPENDIX,
        tables=len(ORDER),
        rows=count,
        inconsistent=flags,
        common_rows=locations,
        table_minus_prior=readings,
        caption_comparison=captions,
        changed_screens=changes,
        above_stated_range=above,
        AN_mass_gap_pp=an_gap(alternate, originals["AN"]),
        original=summary(original),
        provisional=scenarios,
        unscored_heats=["ALT", "ALNT"],
        fix="Recover legible source tables and calibrated thermograms. Repeat on matched lots with phase assays.",
    )


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("work", type=Path, help="original directory with lock and quarantine")
    cli.add_argument(
        "supplement", type=Path, help="external quarantine with aln.html and alenova-page.html"
    )
    args = cli.parse_args()
    try:
        result = run(args.work, args.supplement)
        print(json.dumps(result, allow_nan=False, sort_keys=True, indent=2))
    except audit.DomainError as error:
        print(json.dumps(error.detail), file=sys.stderr)
        return 2
    except (OSError, ValueError, LookupError, subprocess.SubprocessError):
        print(
            json.dumps(
                phase.report(
                    refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
                    cause="incomplete source replay",
                    fix="Check the original locks, quarantined papers, appendix and Poppler.",
                )
            ),
            file=sys.stderr,
        )
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
