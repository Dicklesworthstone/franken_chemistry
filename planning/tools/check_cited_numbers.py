"""FW-67.03: find every number a data pack ships, and every listed table value typed into code, in the paper it cites.

For each value the check goes to the paper's own table, takes the specimen's row and the quantity's column, converts the
printed number with exact decimals and compares the value and its uncertainty. The packs converted units in f64, so a
difference of one unit in the last binary place passes and is listed. Values typed into code are read from a list of
`{ id: "...", field: number }` blocks or from one quoted piece of code; a number there that is computed or assumed must be
declared with its reason. `numbers.toml` names the table and column of each quantity; `numbers.json` records each cell's
text with the BLAKE3 of the article.

The articles stay out of git (`cache/raw/epmc/`). With an article present its tables are read again. Without it the
values are compared with the recorded cells, and the article is reported as not here.

A located number shows faithful transcription, not that the paper is right.

usage: check_cited_numbers.py [--write] [--log] [--root DIR]
exit: 0 every value located, 1 a value or a hash differs, 2 bad input
"""
import argparse
import json
import math
import re
import subprocess
import sys
import tomllib
import xml.etree.ElementTree as ET
from decimal import Decimal
from pathlib import Path
from time import monotonic

MAP = "docs/rigor/citations/numbers.toml"
RECORD = "docs/rigor/citations/numbers.json"
UNREPORTED = {"", "-", "/", "N/A", "n.d."}
NUMBER = re.compile(
    r"(?P<value>-?\d[\d,]*(?:\.\d+)?)"
    r"(?: ?[×·] ?10\^(?P<power>-?\d+))?"
    r"(?: ?± ?(?P<plus>\d+(?:\.\d+)?)| ?\((?P<paren>\d+(?:\.\d+)?)\))?"
)
FIELD = re.compile(r"\s*(\w+): (?:Some\()?(-?\d[\d_.]*(?:e-?\d+)?)\)?,")
LITERAL = re.compile(r"(?<![\w.-])-?\d[\d_]*(?:\.\d[\d_]*)?")


def text(element):
    """An element's text with superscripts written as ^, so 10^8 cannot read as 108."""
    out = [element.text or ""]
    for child in element:
        inner = text(child)
        out.append("^" + inner if child.tag == "sup" and inner.strip() else inner)
        out.append(child.tail or "")
    return " ".join("".join(out).replace("\u2212", "-").split())


def grid(table):
    """The table's rows with every merged cell repeated in each place it covers, and the number of header rows."""
    rows, open_cells, head = [], {}, len(table.findall("./thead/tr"))
    for tr in table.iter("tr"):
        row, cells = [], [e for e in tr if e.tag in ("td", "th")]
        while cells or len(row) in open_cells:
            at = len(row)
            if at in open_cells:
                left, value = open_cells.pop(at)
                if left > 1:
                    open_cells[at] = (left - 1, value)
                row.append(value)
                continue
            cell = cells.pop(0)
            value = text(cell)
            for _ in range(int(cell.get("colspan") or 1)):
                if int(cell.get("rowspan") or 1) > 1:
                    open_cells[len(row)] = (int(cell.get("rowspan")) - 1, value)
                row.append(value)
        rows.append(row)
    return rows, head


def article(path):
    """Every table of a JATS article as {label: (rows, header rows)}, and the article's running text."""
    root = ET.parse(path).getroot()
    tables = {}
    for wrap in root.iter("table-wrap"):
        label, table = wrap.find("label"), next(wrap.iter("table"), None)
        if label is not None and table is not None:
            tables[text(label)] = grid(table)
    return tables, " ".join(text(p) for p in root.iter("p"))


def column_of(rows, head, name):
    """The one column whose header cells, joined top to bottom without repeats, are `name`."""
    found = []
    for at in range(len(rows[0])):
        path = []
        for row in rows[:head]:
            if at < len(row) and row[at] and (not path or path[-1] != row[at]):
                path.append(row[at])
        if " / ".join(path) == name:
            found.append(at)
    if len(found) != 1:
        raise ValueError(f"{len(found)} columns are headed {name!r}")
    return found[0]


def cells_of(source, rule):
    """{specimen: cell text} for one quantity."""
    tables, running = source
    if "quote" in rule:
        cells = {}
        for specimen, quote in rule["quote"].items():
            if running.count(quote) != 1:
                raise ValueError(f"the text holds {running.count(quote)} copies of {quote!r}")
            cells[specimen] = quote
        return cells
    rows, head = tables[rule["table"]]
    if "row" in rule:  # specimens across the top
        picked = [r for r in rows[head:] if r[0] == rule["row"]]
        if len(picked) != 1:
            raise ValueError(f"{len(picked)} rows are named {rule['row']!r}")
        return dict(zip(rows[head - 1][1:], picked[0][1:], strict=True))
    at = column_of(rows, head, rule["column"])
    names = [r[0].replace(" ", "-") for r in rows[head:]]
    if len(set(names)) != len(names):
        raise ValueError(f"{rule['table']} repeats a specimen")
    return {name: r[at] for name, r in zip(names, rows[head:], strict=True)}


def printed(cell, rule):
    """(value, uncertainty or None) in our unit, exactly, or None for a cell that reports nothing."""
    if cell in UNREPORTED:
        return None
    found = re.search(rule["number"], cell) if "number" in rule else None
    match = NUMBER.fullmatch(found.group(1) if found else cell)
    if not match:
        raise ValueError(f"cannot read a number from {cell!r}")
    scale = Decimal(str(rule.get("scale", "1"))) * Decimal(10) ** int(match["power"] or 0)
    spread = match["plus"] or match["paren"]
    value = Decimal(match["value"].replace(",", "")) * scale + Decimal(str(rule.get("offset", "0")))
    spread = Decimal(spread) * scale if spread else None
    if "part" not in rule:
        return value, spread
    # Code holds the value and its uncertainty as two separate numbers.
    chosen = value if rule["part"] == "value" else spread
    return None if chosen is None else (chosen, None)


def shipped(path):
    """Every value of a pack: (claim, specimen, quantity, value, uncertainty or None)."""
    specimen, spread, rows = {}, {}, []
    for line in path.read_text().splitlines():
        f = line.split("\t")
        if f[0] == "observation":
            specimen[f[1]] = f[2]
        elif f[0] == "uncertainty":
            spread[f[1]] = None if f[2] == "unstated" else Decimal(f[3])
        elif f[0] == "scalar":
            rows.append(f)
    return [(f[1], specimen[f[2]], f[3], Decimal(f[4]), spread[f[1]]) for f in rows]


def typed(path, entry):
    """Every number typed at one place in the code, less those declared as not from the source."""
    body, rows = path.read_text(), []
    if "const" in entry:  # const NAME: &[T] = &[ T { id: "...", field: number, ... }, ... ];
        start = body.index(f"const {entry['const']}:")
        specimen = None
        for line in body[start : body.index("\n];", start)].splitlines():
            if name := re.match(r'\s*id: "([^"]+)"', line):
                specimen = name[1]
            elif field := FIELD.match(line):
                rows.append((specimen, field[1], field[2]))
    else:
        if body.count(entry["text"]) != 1:
            raise ValueError(f"{path.name} holds {body.count(entry['text'])} copies of {entry['text']!r}")
        numbers = LITERAL.findall(entry["text"])
        if len(numbers) != len(entry["value"]):
            raise ValueError(f"{len(numbers)} numbers in {entry['text']!r}, {len(entry['value'])} places given")
        rows = [(entry["specimen"], v["quantity"], n) for v, n in zip(entry["value"], numbers, strict=True)]
    other = {(o["specimen"], f) for o in entry.get("not_from_source", []) for f in o["fields"] if o["why"]}
    if gone := other - {(s, f) for s, f, _ in rows}:
        raise ValueError(f"declared as not from the source, but not in {path.name}: {sorted(gone)}")
    names = entry.get("names", {})
    return [("typed", names.get(s, s), f, Decimal(n.replace("_", "")), None) for s, f, n in rows if (s, f) not in other]


def b3(path):
    return subprocess.run(["b3sum", "--no-names", str(path)], capture_output=True, text=True, check=True).stdout.strip()


def off_by(ours, source):
    """0 when equal, 1 when the last binary place differs (the packs converted units in f64), None when they differ."""
    if ours == source:
        return 0
    if ours is None or source is None:
        return None
    return 1 if abs(ours - source) <= Decimal(math.ulp(float(source))) else None


def compare(pack, values, cells, rules):
    """Errors for one entry, its located values, the table numbers it does not hold, and its last-place roundings."""
    errors, located, used, rounded = [], [], set(), []
    for claim, specimen, quantity, value, spread in values:
        where = f"{pack} {claim} {specimen} {quantity}"
        cell = cells.get(quantity, {}).get(specimen)
        if quantity not in rules or cell is None:
            errors.append(f"{where}: {value} is not found in the source")
            continue
        used.add((quantity, specimen))
        source = printed(cell, rules[quantity])
        if source is None:
            errors.append(f"{where}: holds {value} where the source reports nothing ({cell!r})")
        elif None in (steps := (off_by(value, source[0]), off_by(spread, source[1]))):
            errors.append(f"{where}: holds {value} ± {spread}, the source cell {cell!r} gives {source[0]} ± {source[1]}")
        else:
            if any(steps):
                rounded.append(f"{claim} {specimen} {quantity}")
            located.append([claim, specimen, quantity, str(value), None if spread is None else str(spread), cell])
    left = [
        f"{pack} {specimen} {quantity}: {cell}"
        for quantity, by in cells.items()
        for specimen, cell in by.items()
        if (quantity, specimen) not in used and cell not in UNREPORTED
    ]
    return errors, located, left, rounded


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--write", action="store_true", help="record the located cells; needs every article")
    ap.add_argument("--log", action="store_true", help="append a run row to docs/delivery/FW-67/log.jsonl")
    ap.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    args, start = ap.parse_args(), monotonic()
    listed = tomllib.loads((args.root / MAP).read_text())
    entries, read = [*listed["pack"], *listed.get("code", [])], {}
    if len({e["id"] for e in entries}) != len(entries):
        raise json.JSONDecodeError("an id is repeated in numbers.toml", "", 0)
    recorded = json.loads((args.root / RECORD).read_text())["entries"] if (args.root / RECORD).exists() else {}
    on_disk = {p.parent.name for p in (args.root / "data/chemdb").glob("*/properties.tsv")}
    errors = [f"{name}: a data pack that {MAP} does not list" for name in sorted(on_disk - {p["id"] for p in listed["pack"]})]
    record, total, absent = {}, 0, []
    for entry in entries:
        name, path, code = entry["id"], args.root / entry["article"], entry.get("file")
        rules = {r["quantity"]: {"part": "value", **r} if code else r for r in entry["value"]}
        try:
            if path.exists():
                if path not in read:
                    read[path] = b3(path), article(path)
                digest, source = read[path]
                if digest != entry["article_b3"]:
                    errors.append(f"{name}: {entry['article']} is not the article whose hash is recorded")
                    continue
                cells = {q: cells_of(source, r) for q, r in rules.items()}
            elif args.write or name not in recorded:
                errors.append(f"{name}: {entry['article']} is not here and no cells are recorded")
                continue
            else:
                absent.append(name)
                cells = {}
                for _, specimen, quantity, _, _, cell in recorded[name]["values"]:
                    cells.setdefault(quantity, {})[specimen] = cell
            if code:
                values = typed(args.root / code, entry)
            else:
                values = shipped(args.root / "data/chemdb" / name / "properties.tsv")
            bad, located, left, rounded = compare(name, values, cells, rules)
        except (ValueError, KeyError) as error:
            errors.append(f"{name}: {error}")
            continue
        if code:  # nothing converted these, so they must match exactly
            bad += [f"{name} {r}: differs from the source in the last binary place" for r in rounded]
        errors += bad
        total += len(located)
        places = {q: r.get("table", "text") + " / " + r.get("column", r.get("row", "quoted")) for q, r in rules.items()}
        record[name] = {"doi": entry["doi"], "article": entry["article"], "article_b3": entry["article_b3"],
                        **({"file": code} if code else {}), "places": places, "values": located}
        note = f"{name}: {len(located)} of {len(values)} values located"
        if not code:
            record[name] |= {"last_binary_place_differs": rounded, "in_the_source_but_not_shipped": left}
            note += f", {len(rounded)} off in the last binary place"
            note += f", {len(left)} table numbers not shipped" if path.exists() else ", from the recorded cells"
        if path.exists() and not args.write and not bad and recorded.get(name) != record[name]:
            errors.append(f"{name}: {RECORD} is out of date; run with --write")
        print(note)
    for error in errors:
        print("FAIL", error)
    if absent:
        print("articles not here, compared with the recorded cells:", ", ".join(absent))
    if not errors and args.write:
        body = {"generated_by": "planning/tools/check_cited_numbers.py --write", "entries": record}
        (args.root / RECORD).write_text(json.dumps(body, indent=1, ensure_ascii=False) + "\n")
    if args.log:
        sys.path.insert(0, str(Path(__file__).resolve().parent))
        from notebook_log import ROOT, record_check
        files = [ROOT / MAP, ROOT / RECORD, *(ROOT / e["article"] for e in entries),
                 *(ROOT / e.get("file", f"data/chemdb/{e['id']}/properties.tsv") for e in entries)]
        record_check(__file__, "FW-67.03", "cited-numbers", start, 1 if errors else 0, files, plan_bead="BD-001",
                     default_log=ROOT / "docs/delivery/FW-67/log.jsonl", arguments=sys.argv[1:],
                     values=total, problems=len(errors), articles_absent=len(absent))
    print(f"{total} values located in {len(entries)} places, {len(errors)} problems")
    return 1 if errors else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, subprocess.CalledProcessError, tomllib.TOMLDecodeError, json.JSONDecodeError) as error:
        print("bad input:", error)
        sys.exit(2)
