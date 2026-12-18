#!/usr/bin/env python3
"""FW-59.01 gate for formal/: no sorry, admit or declared axiom; standard axioms only; a statement id per theorem.

Usage: python3 -IB formal/check.py [--source] [--planted FILE ...] [--log FILE]

Three layers, each reported on its own:
- source: the Lean sources (formal/FChem.lean, formal/FChem/**/*.lean, and any --planted file), with comments and
  string literals removed, must contain no `sorry` or `admit` token and no `axiom` declaration.
- audit: `lake build FChem FChemCheck`, then `lake env lean` on a file holding `import FChem`, `import FChemCheck`,
  the planted files' text and `#fchem_audit` (formal/FChemCheck/Audit.lean). The audit fails on a declared axiom
  or on any axiom beyond propext, Classical.choice and Quot.sound, which catches `sorryAx` however it is written.
  It must see at least one theorem.
  With --source, check both libraries together from source on stdin and run the same audit.
  This checks the proofs without establishing that each module builds in isolation.
- statement: each audited theorem's docstring must name a statement id from docs/rigor/STATEMENTS.md (FW-56.01),
  or a rule the plan defines in the first cell of a table row, such as IR-2 or G-DATA-90. Work-item ids (BD-, WP-,
  FW-) do not count.

A planted file holds declarations only, with no imports: it is elaborated after `import FChem`. Exit 0 only when
every layer is clean.

With --log, one §56.0 JSON line is appended (inputs with BLAKE3 from `b3sum`, exit code and counts). It checks with
`cargo xtask check-log`.

What green does NOT show: that a theorem states what its statement means (that needs review and the comparison
with the Rust code in FW-59.02 and FW-59.03), or anything about code outside formal/.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

FORMAL = Path(__file__).resolve().parent
REPO = FORMAL.parent
STATEMENTS = REPO / "docs" / "rigor" / "STATEMENTS.md"
AUDIT_DIR = FORMAL / ".lake" / "fchem-audit"
TIMEOUT_S = 3600

TOKEN = re.compile(r"(?<![\w.'])(sorry|admit)(?![\w'])")
AXIOM_DECL = re.compile(
    r"(?m)^[ \t]*(?:@\[[^\]]*\][ \t]*)?(?:(?:private|protected|noncomputable|unsafe|partial)[ \t]+)*axiom\b"
)
STATEMENT_ID = re.compile(r" · `([a-z0-9-]+)`\s*$")
PLAN = REPO / "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
# A plan rule is defined where it heads a table row: `| IR-2 | ...` or `| G-CLM-70† | ...`.
PLAN_ID = re.compile(r"^\| ([A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+)†? \|")
WORK_ITEM = ("BD-", "WP-", "FW-")


def strip_comments(text: str) -> str:
    """Blank out Lean comments (nested `/- -/` blocks and `--` lines) and string literals, keeping newlines."""
    out: list[str] = []
    i, n, depth = 0, len(text), 0
    while i < n:
        two = text[i : i + 2]
        if depth:
            if two == "/-":
                depth, i = depth + 1, i + 2
            elif two == "-/":
                depth, i = depth - 1, i + 2
            else:
                out.append("\n" if text[i] == "\n" else " ")
                i += 1
        elif two == "/-":
            depth, i = 1, i + 2
        elif two == "--":
            end = text.find("\n", i)
            i = n if end < 0 else end
        elif text[i] == '"':
            i += 1
            while i < n and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
            i += 1
            out.append('""')
        else:
            out.append(text[i])
            i += 1
    return "".join(out)


def source_findings(paths: list[Path]) -> list[str]:
    findings = []
    for path in paths:
        code = strip_comments(path.read_text(encoding="utf-8"))
        for m in TOKEN.finditer(code):
            line = code.count("\n", 0, m.start()) + 1
            findings.append(f"{rel(path)}:{line}: `{m.group(1)}`")
        for m in AXIOM_DECL.finditer(code):
            line = code.count("\n", 0, m.start()) + 1
            findings.append(f"{rel(path)}:{line}: axiom declaration")
    return findings


def statement_ids() -> set[str]:
    ids = set()
    for line in STATEMENTS.read_text(encoding="utf-8").splitlines():
        m = STATEMENT_ID.search(line)
        if m:
            ids.add(m.group(1))
    if not ids:
        raise SystemExit(f"check: no statement ids found in {rel(STATEMENTS)}")
    return ids


def plan_ids() -> set[str]:
    ids = set()
    for line in PLAN.read_text(encoding="utf-8").splitlines():
        m = PLAN_ID.match(line)
        if m and not m.group(1).startswith(WORK_ITEM):
            ids.add(m.group(1))
    if not ids:
        raise SystemExit(f"check: no rule ids found in {rel(PLAN)}")
    return ids


def rel(path: Path) -> str:
    try:
        return str(path.resolve().relative_to(REPO))
    except ValueError:
        return str(path)


def run(cmd: list[str], stdin: str | None = None) -> tuple[int, str]:
    try:
        p = subprocess.run(cmd, cwd=FORMAL, input=stdin, capture_output=True, text=True, timeout=TIMEOUT_S)
    except subprocess.TimeoutExpired:
        return 124, f"timed out after {TIMEOUT_S} s"
    return p.returncode, p.stdout + p.stderr


def source_program() -> str:
    """Read both plain Lean libraries in import order, including the audit command itself."""
    modules = {p.relative_to(FORMAL).with_suffix("").as_posix().replace("/", "."): p
               for p in (*FORMAL.glob("FChem*.lean"), *FORMAL.glob("FChem*/**/*.lean"))}
    imports: set[str] = set()
    bodies: dict[str, str] = {}

    def visit(name: str, stack: tuple[str, ...]) -> None:
        if name in bodies:
            return
        if name not in modules or name in stack:
            raise ValueError(f"missing or cyclic Lean import: {name}")
        lines = modules[name].read_text(encoding="utf-8").splitlines()
        for i, line in enumerate(lines):
            if not line.lstrip().startswith("import "):
                continue
            match = re.fullmatch(r"import ([\w.]+)", line)
            if not match:
                raise ValueError(f"unsupported import in {name}: {line}")
            dep = match[1]
            if dep.startswith("FChem"):
                visit(dep, (*stack, name))
            else:
                imports.add(line)
            lines[i] = ""
        bodies[name] = "\n".join(lines)

    visit("FChemCheck", ())
    visit("FChem", ())
    missing = sorted(modules.keys() - bodies.keys())
    if missing:
        raise ValueError(f"unreachable Lean modules: {missing}")
    return "\n".join([*sorted(imports), *bodies.values()])


def audit(planted: list[Path], source: bool = False) -> tuple[list[str], dict[str, list[str]], dict[str, str], int]:
    """Elaborate the audit and parse its AXIOMS/DOC/THEOREMS lines."""
    findings: list[str] = []
    body = "".join(f"\n-- {rel(p)}\n{p.read_text(encoding='utf-8')}" for p in planted)
    if source:
        try:
            program = source_program()
        except ValueError as error:
            return [str(error)], {}, {}, 0
        code, out = run(["lake", "env", "lean", "-j2", "-M6144", "-DautoImplicit=false",
                         "-DrelaxedAutoImplicit=false", "--stdin"], f"{program}\n{body}\n#fchem_audit\n")
    else:
        code, out = run(["lake", "build", "FChem", "FChemCheck"])
        if code != 0:
            return [f"lake build exited {code}: {out.strip()[-2000:]}"], {}, {}, 0
        AUDIT_DIR.mkdir(parents=True, exist_ok=True)
        audit_file = AUDIT_DIR / ("Planted.lean" if planted else "Honest.lean")
        audit_file.write_text(f"import FChem\nimport FChemCheck\n{body}\n#fchem_audit\n", encoding="utf-8")
        code, out = run(["lake", "env", "lean", str(audit_file)])
    axioms: dict[str, list[str]] = {}
    docs: dict[str, str] = {}
    theorems = -1
    for line in out.splitlines():
        if line.startswith("AXIOMS "):
            name, _, rest = line[7:].partition(" ")
            axioms[name] = [a.strip() for a in rest.strip("[] ").split(",") if a.strip()]
        elif line.startswith("DOC "):
            name, _, rest = line[4:].partition(" ")
            docs[name] = rest
        elif line.startswith("THEOREMS "):
            theorems = int(line[9:])
        elif line.startswith("BAD "):
            findings.append(line[4:])
        elif ": error" in line and "fchem audit:" not in line:
            findings.append(line.strip())
    if code != 0 and not findings:
        findings.append(f"lake env lean exited {code}: {out.strip()[-2000:]}")
    if theorems < 1:
        findings.append("the audit saw no theorem, so it showed nothing")
    return findings, axioms, docs, theorems


def statement_findings(docs: dict[str, str], ids: set[str]) -> list[str]:
    findings = []
    for name, doc in sorted(docs.items()):
        named = [i for i in ids if re.search(rf"(?<![A-Za-z0-9-]){re.escape(i)}(?![A-Za-z0-9-])", doc)]
        if not named:
            findings.append(f"{name}: the docstring names no statement id from {rel(STATEMENTS)} or plan rule")
    return findings


def b3(path: Path) -> str:
    out = subprocess.run(["b3sum", "--no-names", str(path)], capture_output=True, text=True, check=True).stdout
    return "b3:" + out.strip()


def append_log(log: Path, planted: list[Path], code: int, elapsed_ms: int, detail: dict) -> None:
    sources = sorted(FORMAL.glob("FChem*.lean")) + sorted(FORMAL.glob("FChem*/**/*.lean"))
    pinned = [FORMAL / n for n in ("check.py", "lakefile.lean", "lake-manifest.json", "lean-toolchain")]
    pinned += [STATEMENTS, PLAN]
    inputs = {rel(p): b3(p) for p in sorted(set(sources + pinned + planted))}
    rev = subprocess.run(["git", "rev-parse", "HEAD"], cwd=REPO, capture_output=True, text=True).stdout.strip()
    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    stage = "FW-59.01/formal-check" + ("/planted" if planted else "")
    row = {
        "ts": ts,
        "run": f"formal-check-{ts}",
        "bead": "BD-001",
        "journey": None,
        "stage": stage,
        "crate": None,
        "git_rev": rev or None,
        "inputs": inputs,
        "outcome": "PASS" if code == 0 else "FAIL",
        "refusal": None,
        "colour": None,
        "grants": [],
        "policy": None,
        "budget": {"wall_s": TIMEOUT_S, "rss_mib": 16384, "cores": 8},
        "elapsed_ms": elapsed_ms,
        "detail": detail,
    }
    with log.open("a", encoding="utf-8") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--planted", nargs="*", default=[], type=Path, help="declaration-only Lean files to add")
    ap.add_argument("--log", type=Path, help="append a §56.0 JSON line here")
    ap.add_argument("--source", action="store_true", help="typecheck all proof sources together without a Lake build")
    args = ap.parse_args(argv)
    started = time.monotonic()
    planted = [p.resolve() for p in args.planted]
    sources = sorted(FORMAL.glob("FChem*.lean")) + sorted(FORMAL.glob("FChem/**/*.lean")) + planted
    layers = {"source": source_findings(sources)}
    audit_findings, axioms, docs, theorems = audit(planted, args.source)
    layers["audit"] = audit_findings
    layers["statement"] = statement_findings(docs, statement_ids() | plan_ids())
    code = 1 if any(layers.values()) else 0
    for layer, findings in layers.items():
        print(f"{layer}: {'FAIL' if findings else 'PASS'} ({len(findings)} findings)")
        for f in findings:
            print(f"  {f}")
    for name in sorted(axioms):
        print(f"axioms {name}: {', '.join(axioms[name])}")
    print(f"check: {'FAIL' if code else 'PASS'} theorems={theorems} planted={len(planted)}")
    if args.log:
        detail = {
            "command": "python3 -IB formal/check.py" + (" --source" if args.source else "")
                       + "".join(f" --planted {rel(p)}" for p in planted),
            "exit_code": code,
            "theorems": theorems,
            "findings": {k: len(v) for k, v in layers.items()},
            "axioms": axioms,
        }
        append_log(args.log, planted, code, int((time.monotonic() - started) * 1000), detail)
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
