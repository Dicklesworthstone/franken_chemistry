#!/usr/bin/env python3
"""Inventory ID definitions across plan parts.

A definition is:
  (a) an ID in the first cell of a table row (not header, not separator);
  (b) a bold label introducing an item: **ID...** at line/list-item start, or a run-in
      bold label (**ID.** / **ID (...)** / **ID:**) after a sentence end;
  (c) a bold ID marked "(new)";
  (d) entries of a "Part ... ID index" table (P7 style: "INV-SUB-07 meaning · -08 meaning");
  (e) planted defects PD-nn introduced inside P8 §48 gate rows.
Fenced code blocks (incl. DRAFTER NOTES) are skipped.

Usage: inventory.py [--json out.json] [--collisions] [--all]
"""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

BASE = Path(__file__).resolve().parent.parent
PARTS = ["P0_I", "P2", "P3", "P4", "P5", "P6", "P7", "P8"]

ID_CORE = r"""(?:
    TASK-J-[ABC]-\d{2}-\d{2}
  | NONGOAL-\d+ | GOAL-\d+ | NS-\d+ | BET-\d+ | NL-\d+ | FD-\d+ | BD-\d+ | RISK-\d+ | UA-\d+
  | ADR-\d+(?:\.\d+)? | AN-\d+ | PD-\d+ | GF-\d+[a-z]?
  | INV-[A-Z]+-\d+
  | G-VV-CG[0-9A-Z]-\d+ | G-[A-Z]+-\d+
  | KILL-[A-Z]+-\d+
  | OPEN-[A-Z]+-(?:\d+|LAB|RIDER)
  | J-[ABC]-\d{2}
  | PROT-[A-Z]+-\d+
  | SRM-[A-Z]+ | SR1a | SR1b | SR0 | SR2 | SR3
  | MVC-\d | NULL-[012R]
  | ER-(?:N|E0|E1|V)
  | DUR[0-4]
  | W[1-7]
  | FCHEM-[A-Z]+-[A-Z0-9]+(?:-[A-Z0-9]+)*
)"""
ID_RE = re.compile(r"(?<![A-Za-z0-9_-])(" + ID_CORE + r")(?![A-Za-z0-9])", re.X)
BARE_CG_RE = re.compile(r"^(CG[0-5XRO]-\d{2})$")
RANGE_RE = re.compile(r"(?<![A-Za-z0-9_-])(" + ID_CORE + r")\s*(?:…|\.\.|–|—)\s*-?(\d{2,3})(?![0-9])", re.X)
SLASH_RE = re.compile(r"(?<![A-Za-z0-9_-])(" + ID_CORE + r")((?:\s*[/,]\s*-\d{2,3}(?![0-9]))+)", re.X)
HEAD_RE = re.compile(r"^(#{1,4})\s+(?:PART\s+(0)\b|§?(\d+(?:\.\d+)*)\.?\s)")
INDEX_FLAG = {}


def section_of(line, cur):
    m = HEAD_RE.match(line)
    if not m:
        return cur
    if m.group(2) is not None:
        return "0"
    return m.group(3)


def expand(cell):
    ids = []
    for m in RANGE_RE.finditer(cell):
        base, end = m.group(1), m.group(2)
        mm = re.match(r"(.*?)(\d+)$", base)
        if not mm:
            continue
        pre, start = mm.group(1), mm.group(2)
        s, e = int(start), int(end)
        if e > s and e - s < 80:
            w = len(start)
            ids += [f"{pre}{i:0{w}d}" for i in range(s, e + 1)]
    for m in SLASH_RE.finditer(cell):
        base, rest = m.group(1), m.group(2)
        mm = re.match(r"(.*?)(\d+)$", base)
        if not mm:
            continue
        pre, start = mm.group(1), mm.group(2)
        w = len(start)
        ids.append(base)
        for n in re.findall(r"\d+", rest):
            ids.append(f"{pre}{int(n):0{w}d}")
    for m in ID_RE.finditer(cell):
        ids.append(m.group(1))
    out = []
    for i in ids:
        if i not in out:
            out.append(i)
    return out


def clean(s, n=220):
    s = re.sub(r"\s+", " ", s).strip()
    return s[:n]


def parse_index_cell(text):
    out = []
    for group in re.split(r";\s+(?=[A-Z])", text):
        g = group.strip()
        m = ID_RE.match(g)
        if not m:
            continue
        base = m.group(1)
        pre = re.match(r"(.*?)(\d+)$", base)
        items = re.split(r"\s+·\s+", g)
        for k, it in enumerate(items):
            it = it.strip()
            if k == 0:
                idd, rest = base, it[len(base):]
            else:
                mm = re.match(r"-(\d+)\s*(.*)", it)
                if not mm or not pre:
                    continue
                idd, rest = pre.group(1) + mm.group(1), mm.group(2)
            rr = re.match(r"…\s*(?:[A-Z-]*?)(\d+)\s*(.*)", rest.strip())
            if rr and pre:
                s0 = int(re.search(r"(\d+)$", idd).group(1))
                for n in range(s0, int(rr.group(1)) + 1):
                    out.append((f"{pre.group(1)}{n:02d}", clean(rr.group(2) or rest)))
                continue
            out.append((idd, clean(rest)))
    return out


def scan(part):
    path = BASE / f"{part}.md"
    lines = path.read_text().splitlines()
    defs = []
    sec = "0" if part == "P0_I" else ""
    in_fence = False
    prev_is_table = False
    for ln, line in enumerate(lines, 1):
        if line.strip().startswith("```"):
            in_fence = not in_fence
            prev_is_table = False
            continue
        if in_fence:
            continue
        sec = section_of(line, sec)
        if line.startswith("#"):
            INDEX_FLAG[part] = "on" if "ID index" in line else ""
        st = line.strip()
        if st.startswith("|"):
            if re.match(r"^\|\s*:?-{2,}", st):
                prev_is_table = True
                continue
            if not prev_is_table:
                prev_is_table = True
                continue
            cells = [c.strip() for c in st.strip("|").split("|")]
            first = cells[0] if cells else ""
            fc = first.replace("**", "").replace("`", "").strip()
            rest_text = " | ".join(cells[1:])
            if INDEX_FLAG.get(part) == "on":
                for i, mean in parse_index_cell(rest_text):
                    defs.append(dict(id=i, part=part, sec=sec, line=ln, kind="index", cell=clean(first, 40), meaning=mean))
                continue
            if part == "P8" and sec.startswith("48"):
                for mpd in re.finditer(r"(PD-\d{2})\s*†?\s*([^;|]{0,140})", rest_text):
                    txt = mpd.group(2).strip()
                    if len(txt) > 8 and not re.match(r"[(,)]", txt):
                        defs.append(dict(id=mpd.group(1), part=part, sec=sec, line=ln, kind="pd", cell=fc[:20], meaning=clean(txt)))
            if part == "P4" and sec.startswith("23.3") and len(cells) > 1:
                for mp in re.finditer(r"(PROT-[A-Z]+-\d+)\s*([^;·|]{0,90})", cells[1]):
                    defs.append(dict(id=mp.group(1), part=part, sec=sec, line=ln, kind="card", cell=clean(fc, 40),
                                     meaning=clean(fc + ": " + mp.group(2))))
            fc_ids = expand(fc)
            toks = fc.split()
            bm = BARE_CG_RE.match(toks[0]) if toks else None
            if not fc_ids and bm:
                fc_ids = ["G-VV-" + bm.group(1)]
            if fc_ids and (ID_RE.match(fc) or bm):
                for i in fc_ids:
                    defs.append(dict(id=i, part=part, sec=sec, line=ln, kind="row", cell=clean(first, 80), meaning=clean(rest_text)))
            # bold "(new)" labels inside other cells
            for m in re.finditer(r"\*\*([^*]{2,90})\*\*", rest_text):
                inner = m.group(1)
                aft = rest_text[m.end():m.end() + 6]
                if ("(new)" in inner or aft.startswith(" (new") or aft.startswith(", new")
                        or re.fullmatch(r"(?:" + ID_CORE + r")\.", inner.strip(), re.X)) and ID_RE.search(inner):
                    for i in expand(inner.replace("(new)", "")):
                        defs.append(dict(id=i, part=part, sec=sec, line=ln, kind="new", cell=clean(inner, 80), meaning=clean(rest_text)))
            continue
        prev_is_table = False
        for m in re.finditer(r"\*\*([^*]{2,90})\*\*", line):
            inner = m.group(1).strip()
            mm = ID_RE.match(inner)
            if not mm:
                continue
            prefix = line[:m.start()]
            after = line[m.end():m.end() + 6]
            if "(new)" in inner or after.startswith(" (new") or after.startswith(", new"):
                for i in expand(inner.replace("`", "").replace("(new)", "")):
                    defs.append(dict(id=i, part=part, sec=sec, line=ln, kind="new", cell=clean(inner, 80), meaning=clean(line)))
                continue
            at_start = re.fullmatch(r"\s*(?:[-*]|\d+\.)?\s*", prefix) is not None
            runin = inner.endswith(".") or inner.endswith(":") or after.startswith(".") or after.startswith(":") \
                or after.startswith(" (") or after.startswith(" —") or after.startswith(" –") or "(" in inner
            prev_sentence_end = re.search(r"(?:[.;:]\s*|\*\*\s*)$", prefix) is not None
            if not (at_start or (runin and prev_sentence_end)):
                continue
            rest = line[m.end():]
            nxt = re.search(r"\*\*(?:" + ID_CORE + r")", rest, re.X)
            body = rest[: nxt.start()] if nxt else rest
            if len(body.strip()) < 40 and ln < len(lines):
                body += " " + lines[ln]
            for i in expand(inner.replace("`", "")):
                defs.append(dict(id=i, part=part, sec=sec, line=ln, kind="bold", cell=clean(inner, 80), meaning=clean(body)))
    return defs


def main():
    alld = []
    for p in PARTS:
        alld += scan(p)
    args = sys.argv[1:]
    if "--json" in args:
        Path(args[args.index("--json") + 1]).write_text(json.dumps(alld, indent=1, ensure_ascii=False))
    by = defaultdict(list)
    for d in alld:
        by[d["id"]].append(d)
    multi = {k: v for k, v in by.items() if len({d["part"] for d in v}) > 1}
    print(f"definitions: {len(alld)}  distinct IDs: {len(by)}  IDs defined in >1 part: {len(multi)}")
    pref = defaultdict(int)
    for k in by:
        pref[re.sub(r"-?\d+(\.\d+)?[a-z]?$", "", k) if not k.startswith("FCHEM-") else "FCHEM"] += 1
    print("per-prefix distinct:", dict(sorted(pref.items())))
    if "--collisions" in args or "--all" in args:
        keys = sorted(by) if "--all" in args else sorted(multi)
        for k in keys:
            print("=" * 6, k)
            for d in by[k]:
                print(f"  {d['part']:5} §{d['sec']:7} L{d['line']:<5} [{d['kind']}] {d['cell'][:40]} :: {d['meaning'][:170]}")


if __name__ == "__main__":
    main()
