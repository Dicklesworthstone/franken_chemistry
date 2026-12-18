"""Build the FW-59.04 blind-review packet: Lean definitions and theorem statements with every comment, docstring and
proof removed, plus the FW-56.01 statement entries and the two plan rows they cite. No narrative from formal/."""
import re
import sys
from pathlib import Path

repo = Path(__file__).resolve().parents[1]
out = Path(sys.argv[1])
files = ["Weighing", "WeighingElim", "WeighingSite", "Interval", "MolarMassSite", "Binary64", "Simplex", "Order"]
headline = {
    "Weighing": None,  # all three
    "WeighingSite": None,
    "WeighingElim": {"checkConflict_sound", "matchCommand_certificate", "matchCommand_complete", "matchCommand_exact",
                     "matchCommand_sound", "matchCommand_readings", "certificate_exists", "checkConflict_cited_alone"},
    "Interval": {"mem_add", "mem_sub", "mem_mul", "add_tight", "nsmul_tight", "mem_enclosureSum", "mem_molarMass",
                 "molarMass_eq", "molar_mass_enclosure", "mem_toKgPerMol", "toKgPerMol_eq",
                 "molarMass_endpoints_attained", "no_single_point_suffices"},
    "MolarMassSite": {"water_matches_kver"},
    "Binary64": None,
    "Simplex": {"fractions_sum_one", "fraction_mem_unit", "fractions_scale"},
    "Order": {"lt_of_disjoint", "forall_lt_iff", "overlap_both_orders", "disjointOrder_sound",
              "disjointOrder_complete"},
}


def strip_comments(text: str) -> str:
    text = re.sub(r"/-.*?-/", "", text, flags=re.S)  # docstrings, module docs and block comments
    return re.sub(r"--[^\n]*", "", text)


def top_level_assign(b: str) -> int:
    """Find the proof delimiter, skipping bracketed defaults and indented let bindings."""
    depth = 0
    for i, ch in enumerate(b):
        if ch in "([{⟨":
            depth += 1
        elif ch in ")]}⟩":
            depth -= 1
        elif depth == 0 and b.startswith(":=", i):
            if b[b.rfind("\n", 0, i) + 1:i].lstrip().startswith("let "):
                continue
            return i
    raise ValueError(b[:80])


parts = ["# FW-59.04 statement audit packet", "",
         "Lean 4 definitions and theorem statements (proofs, comments and docstrings removed), then the statement",
         "entries they are meant to match.", ""]
for name in files:
    text = strip_comments((repo / f"formal/FChem/{name}.lean").read_text(encoding="utf-8"))
    blocks = re.split(r"\n(?=(?:theorem|def|structure|inductive|abbrev|namespace|end|open|lemma|@\[)\b)", text)
    kept = []
    for b in blocks:
        b = b.strip()
        if not b or b.startswith("import"):
            if b.startswith("import"):
                b = "\n".join(l for l in b.splitlines() if not l.startswith("import")).strip()
                if not b:
                    continue
            else:
                continue
        m = re.match(r"(theorem|lemma)\s+(\S+)", b)
        if m:
            if headline[name] is not None and m.group(2) not in headline[name]:
                continue
            b = b[: top_level_assign(b)].rstrip() + " := (proof omitted)"
        kept.append(b)
    parts += [f"## formal/FChem/{name}.lean", "", "```lean", "\n\n".join(kept), "```", ""]

guide = (repo / "docs/rigor/STATEMENTS.md").read_text(encoding="utf-8")
for key in ("composition-closure", "molar-mass-enclosure", "weighing-command-match"):
    start = guide.index(f"`{key}`")
    head = guide.rindex("\n## ", 0, start)
    end = guide.find("\n## ", start)
    section = guide[head:end if end > 0 else None].strip()
    section = "\n".join(l for l in section.splitlines() if not l.startswith("Proved in Lean"))
    parts += [f"## FW-56.01 entry `{key}` (docs/rigor/STATEMENTS.md)", "", section, ""]
plan = (repo / "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md").read_text(encoding="utf-8").splitlines()
for rid in ("IR-2", "G-DATA-90"):
    row = next(l for l in plan if l.startswith(f"| {rid} |"))
    row = re.sub(r"; FACT: proved over ℚ[^)]*FW-59\.05", "", row)
    row = re.sub(r"\. FACT: proved over ℚ[^|]*\|", ". |", row)
    parts += [f"## Plan rule {rid} (its defining table row)", "", row, ""]
out.write_text("\n".join(parts), encoding="utf-8")
print(out, len(parts))
