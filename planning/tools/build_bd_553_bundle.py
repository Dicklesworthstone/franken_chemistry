#!/usr/bin/env python3
"""Deterministic builder and scanner for Portable Evidence Bundle v1 (BD-553.01, BD-553.02; §0.6, G-DATA-94).

Reads ONLY committed git objects at the pinned commit via `git cat-file` / `git ls-tree`
(never HEAD, never working-tree files, never author $HOME). Emits:
  - planning/evidence-bundle/v1/INDEX.toml
  - planning/evidence-bundle/v1/entries/<ID>.toml  (43 E###/C### items + 4 G-DATA-94 cases)
  - planning/evidence-bundle/v1/raw/<ID>.txt       (verbatim raw outputs / provenance records)
  - docs/delivery/BD-553/bd_553_01_index.jsonl     (§56.0 log for BD-553.01)
  - docs/delivery/BD-553/bd_553_02_entries.jsonl   (§56.0 log for BD-553.02)
"""

from __future__ import annotations

import argparse
import datetime as dt
import decimal
import fractions
import json
import pathlib
import re
import subprocess
import sys
import time
import tomllib

DEFAULT_COMMIT = "873b852aecaa9ffc0681062273282cce7cf90062"
REPO_URL = "https://github.com/Dicklesworthstone/franken_chemistry.git"
FRANKENSIM_URL = "https://github.com/Dicklesworthstone/frankensim.git"
RETRIEVAL_DATE = "2026-12-05"
REVIEWER_NOTE = (
    "Reviewer agreement across model families is process provenance only, "
    "never empirical replication (§0.6)."
)

# C### items whose primary claim is a direct observation of unbundled local-only FrankenSim commits.
UNAVAILABLE_C_REASONS: dict[str, tuple[str, str]] = {
    "C005": (
        "frankensim",
        "Primary empirical object is FrankenSim workspace closure (local-only commit 6383b27a / fc82b4ab2e) "
        "absent from GitHub origin; BD-004.01 authorized git bundle is not yet materialized (blocked on BD-003.01 -> BD-004). "
        "Never silently substituted from HEAD or author $HOME.",
    ),
    "C010": (
        "frankensim",
        "Primary empirical object is FrankenSim Cargo.lock / asupersync dual-link check (local-only commit 6383b27a) "
        "absent from GitHub origin; BD-004.01 authorized git bundle is not yet materialized. "
        "Never silently substituted from HEAD or author $HOME.",
    ),
    "C025": (
        "frankensim",
        "Primary empirical object is FrankenSim data/matdb/seed-v1 uncertainty census (local-only commit 6383b27a / fc82b4ab2e) "
        "absent from GitHub origin; BD-004.01 authorized git bundle is not yet materialized. "
        "Never silently substituted from HEAD or author $HOME.",
    ),
    "C057": (
        "frankensim",
        "Primary empirical object is FrankenSim Tier-A external-consumer closure check (local-only commit 6383b27a) "
        "absent from GitHub origin; BD-004.01 authorized git bundle is not yet materialized. "
        "Never silently substituted from HEAD or author $HOME.",
    ),
    "C096": (
        "frankensim",
        "Primary empirical object is FrankenSim AGENTS.md RULE 1.1 at local-only commit 6383b27a "
        "absent from GitHub origin; BD-004.01 authorized git bundle is not yet materialized. "
        "Never silently substituted from HEAD or author $HOME.",
    ),
    "C145": (
        "frankensim",
        "Primary empirical object is FrankenSim fs-vvreg source at local-only commit 6383b27a / fc82b4ab2e "
        "absent from GitHub origin; BD-004.01 authorized git bundle is not yet materialized. "
        "Never silently substituted from HEAD or author $HOME.",
    ),
}

# Literature / external-copyright C### items where third-party text excerpts are forbidden (§33.7).
NO_EXCERPT_C_ITEMS: set[str] = {"C086", "C122", "C140"}

# E### items whose primary artifact lives outside this repo.
EXTERNAL_E_INFO: dict[str, tuple[str, str]] = {
    "E005": ("frankensim", "frankensim/COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md (§0.1) at local-only commit 6383b27a"),
    "E007": ("frankensim", "frankensim/docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1447-1465 at local-only commit 6383b27a"),
    "E008": ("frankensim", "frankensim/docs/MATURITY_LEVELS.md and capability-maturity.json at local-only commit 6383b27a"),
    "E013": ("frankensim", "frankensim/data/matdb/seed-v1/ (874 packs at 6383b27a; 873 at fc82b4ab2e)"),
    "E014": ("frankensim", "frankensim/data/matdb/seed-v1/ directory composition at local-only commit 6383b27a"),
    "E016": ("frankensim", "frankensim/data/matdb/kitchen-v1/ (118 packs) at local-only commit 6383b27a"),
    "E017": ("frankensim", "frankensim/crates/fs-matdb/CONTRACT.md at local-only commit 6383b27a"),
    "E018": ("frankensim", "frankensim/xtask/src/matdb_pack/{catalog,constitutive}.rs at local-only commit 6383b27a"),
    "E019": ("frankensim", "frankensim/crates/fs-material/ contracts and modules at local-only commit 6383b27a"),
    "E020": ("frankensim", "frankensim/crates/fs-thermochem/CONTRACT.md and src/ at local-only commit 6383b27a"),
    "E021": ("frankensim", "frankensim/crates/fs-qty/CONTRACT.md:292 and src/{chemistry,semantic}.rs at local-only commit 6383b27a"),
    "E022": ("frankensim", "frankensim/crates/fs-evidence/ at local-only commit 6383b27a"),
    "E026": ("suite-repos", "cross-repo ripgrep across sibling franken* and asupersync workspaces (local developer tree)"),
    "E027": ("frankensim", "frankensim/crates/ listing (fs-opt, fs-bo, fs-voi, fs-surrogate, fs-uq) at local-only commit 6383b27a"),
    "E028": ("frankensim", "frankensim/COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md at local-only commit 6383b27a"),
    "E029": ("frankensim", "frankensim/COMPREHENSIVE_PLAN_FOR_INDISTINGUISHABLE_INSTRUMENTS.md at local-only commit 6383b27a"),
    "E033": ("franken_robotics", "franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md §23-§24 (sibling repository not bundled)"),
    "E034": ("asupersync", "asupersync/README.md and asupersync_plan_v4.md (sibling repository not yet pinned under .deps/ by BD-004)"),
    "E035": ("suite-repos", "suite repository READMEs (frankenscipy, frankensqlite, franken_networkx, franken_numpy, frankentorch)"),
    "E039": ("external-literature", "Gibson & Ashby, Cellular Solids (2nd ed., 1997) — copyrighted external book not retrieved"),
    "E046": ("frankensim", "ripgrep across frankensim/*.md and frankensim/docs at local-only commit 6383b27a"),
}


def b3_hex(data: bytes) -> str:
    res = subprocess.run(
        ["b3sum", "--no-names"],
        input=data,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=True,
    )
    return "b3:" + res.stdout.decode("ascii").strip()


def split_lines_lf(data: bytes) -> list[bytes]:
    """Exact equivalent of Rust `data.split_inclusive(|&b| b == b'\\n')`."""
    if not data:
        return []
    parts = data.split(b"\n")
    out = [p + b"\n" for p in parts[:-1]]
    if parts[-1]:
        out.append(parts[-1])
    return out


def span_bytes(blob: bytes, line_start: int, line_end: int) -> bytes:
    if line_start == 0 and line_end == 0:
        return blob
    lines = split_lines_lf(blob)
    if line_start < 1 or line_end < line_start or line_end > len(lines):
        raise ValueError(f"line span {line_start}..={line_end} out of bounds (len={len(lines)})")
    return b"".join(lines[line_start - 1 : line_end])


def git_commit_tree(repo_root: pathlib.Path, commit: str) -> str:
    out = subprocess.check_output(
        ["git", "-C", str(repo_root), "cat-file", "-p", commit],
        text=True,
    )
    for line in out.splitlines():
        if line.startswith("tree "):
            tree = line.split()[1].strip()
            if len(tree) == 40:
                return tree
    raise RuntimeError(f"no tree header in commit {commit}")


def git_tree_blob(repo_root: pathlib.Path, tree: str, path: str) -> tuple[str, bytes]:
    ls = subprocess.check_output(
        ["git", "-C", str(repo_root), "ls-tree", tree, "--", path],
        text=True,
    ).strip()
    if not ls:
        raise RuntimeError(f"path `{path}` missing from tree {tree}")
    parts = ls.split()
    if len(parts) < 4 or parts[1] != "blob":
        raise RuntimeError(f"unexpected ls-tree output for `{path}`: {ls}")
    blob_id = parts[2]
    data = subprocess.check_output(
        ["git", "-C", str(repo_root), "cat-file", "blob", blob_id]
    )
    return blob_id, data


def toml_str(s: str) -> str:
    """Format a single-line TOML basic string compatible with xtask::registry_toml."""
    out = ['"']
    for ch in s:
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ord(ch) < 0x20 or ord(ch) == 0x7F:
            out.append(f"\\u{ord(ch):04X}")
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def toml_str_list(items: list[str]) -> str:
    return "[" + ", ".join(toml_str(x) for x in items) + "]"


def scan_plan_items(plan_text: str) -> dict[str, list[str]]:
    lines = plan_text.splitlines()
    s1_start = next(i for i, l in enumerate(lines) if l.startswith("## 1. "))
    s2_start = next(i for i, l in enumerate(lines) if l.startswith("## 2. "))
    ai_start = next(i for i, l in enumerate(lines) if l.startswith("## Appendix I"))
    aj_start = next(i for i, l in enumerate(lines) if l.startswith("## Appendix J"))

    pat_range = re.compile(r"\b([EC])(\d{3})[\u2013\u2014-](\1)?(\d{3})\b")
    pat_single = re.compile(r"\b([EC])(\d{3})\b")

    found_map: dict[str, list[str]] = {}
    for section, start, end in [("§1", s1_start, s2_start), ("Appendix I", ai_start, aj_start)]:
        for idx in range(start, end):
            line = lines[idx]
            line_items: set[str] = set()
            for m in pat_range.finditer(line):
                prefix, a, b = m.group(1), int(m.group(2)), int(m.group(4))
                for n in range(a, b + 1):
                    line_items.add(f"{prefix}{n:03d}")
            for m in pat_single.finditer(line):
                line_items.add(f"{m.group(1)}{m.group(2)}")
            for item in sorted(line_items):
                found_map.setdefault(item, []).append(f"{section}:L{idx + 1}")
    return dict(sorted(found_map.items()))


def compute_butanediol_from_ciaaw(ciaaw_text: str) -> tuple[str, dict[str, tuple[str, str]]]:
    weights: dict[str, tuple[str, str]] = {}
    for line in ciaaw_text.splitlines():
        if not line.startswith("weight\t"):
            continue
        parts = line.split("\t")
        sym = parts[2]
        val = parts[3]
        if sym in {"C", "H", "O"} and val.startswith("[") and val.endswith("]"):
            lo_s, hi_s = [x.strip() for x in val[1:-1].split(",")]
            weights[sym] = (lo_s, hi_s)
    if set(weights.keys()) != {"C", "H", "O"}:
        raise RuntimeError(f"missing C/H/O intervals in ciaaw-2024.tsv: {weights}")
    lo = (
        4 * fractions.Fraction(weights["C"][0])
        + 10 * fractions.Fraction(weights["H"][0])
        + 2 * fractions.Fraction(weights["O"][0])
    )
    hi = (
        4 * fractions.Fraction(weights["C"][1])
        + 10 * fractions.Fraction(weights["H"][1])
        + 2 * fractions.Fraction(weights["O"][1])
    )
    def frac_to_dec(f: fractions.Fraction, places: int) -> str:
        with decimal.localcontext() as ctx:
            ctx.prec = 50
            d = decimal.Decimal(f.numerator) / decimal.Decimal(f.denominator)
            q = decimal.Decimal(10) ** (-places)
            return str(d.quantize(q, rounding=decimal.ROUND_HALF_EVEN))

    lo_dec = frac_to_dec(lo, 5)
    hi_dec = frac_to_dec(hi, 5)
    if lo_dec != "90.11486" or hi_dec != "90.12704":
        raise RuntimeError(f"unexpected butanediol enclosure: [{lo_dec}, {hi_dec}]")
    text = (
        "case: case-01-butanediol-enclosure (§6.8; G-DATA-94 case 1)\n"
        "formula: C4H10O2 (1,4-butanediol)\n"
        "source: crates/fchem-elements/data/ciaaw-2024.tsv\n"
        "predicate: NormalTerrestrial\n"
        f"C: [{weights['C'][0]}, {weights['C'][1]}] * 4\n"
        f"H: [{weights['H'][0]}, {weights['H'][1]}] * 10\n"
        f"O: [{weights['O'][0]}, {weights['O'][1]}] * 2\n"
        f"exact_rational_da: [{lo.numerator}/{lo.denominator}, {hi.numerator}/{hi.denominator}]\n"
        f"enclosure_g_per_mol_mu1: [{lo_dec}, {hi_dec}]\n"
        "claim_status: Verified (model-free enclosure conditional on CIAAW 2024 normal-material predicate)\n"
    )
    return text, weights


def compute_power_08_10() -> str:
    val = fractions.Fraction(4, 5) ** 10
    with decimal.localcontext() as ctx:
        ctx.prec = 50
        d = decimal.Decimal(val.numerator) / decimal.Decimal(val.denominator)
        exact_dec = str(d.quantize(decimal.Decimal("0.0000000001")))
        rounded = str(d.quantize(decimal.Decimal("0.000001"), rounding=decimal.ROUND_HALF_EVEN))
    if rounded != "0.107374":
        raise RuntimeError(f"unexpected 0.8^10: {rounded}")
    return (
        "case: case-03-power-08-10 (§34.3; G-DATA-94 case 3)\n"
        "expression: (4/5)^10 = 0.8^10\n"
        f"exact_fraction: {val.numerator}/{val.denominator}\n"
        f"exact_decimal: {exact_dec}\n"
        f"rounded_6dp: {rounded}\n"
        "alpha: 0.05\n"
        "exceeds_alpha: true\n"
    )


def summarize_licence_map(lmap_text: str) -> tuple[int, int, str]:
    parsed = tomllib.loads(lmap_text)
    rows = parsed.get("row", [])
    distinct = len({r["licence"] for r in rows})
    total_packs = sum(int(r["packs"]) for r in rows)
    text = (
        "case: case-04-licence-census-28 (§33.3; G-DATA-94 case 4)\n"
        "upstream_status: Unavailable (FrankenSim local-only commits fc82b4ab2e and 93cb0d8678 are absent "
        "from GitHub origin and BD-004.01's authorized git bundle has not been materialized yet)\n"
        "in_repo_crosscheck_path: data/chemreg/licence-map.toml\n"
        f"in_repo_crosscheck_distinct_strings: {distinct}\n"
        f"in_repo_crosscheck_sum_packs: {total_packs}\n"
        "epistemic_note: Counting curated rows in data/chemreg/licence-map.toml is an internal consistency check "
        "only and NEVER substitutes for scanning raw upstream FrankenSim seed-v1 manifests.\n"
    )
    return distinct, total_packs, text


def classify_c_disposition(obj: dict) -> tuple[str, str]:
    status = str(obj.get("status", ""))
    ctype = str(obj.get("claim_type", ""))
    if ctype in {"design_option", "recommendation", "question"}:
        return "DESIGN", f"MOR_CLAIMS.jsonl claim_type={ctype}, status={status} (design/policy/open-question decision, not empirical FACT)"
    if status == "VERIFIED" and ctype in {"observation", "deductive"}:
        return "FACT", f"MOR_CLAIMS.jsonl status=VERIFIED, claim_type={ctype}"
    return "HYPOTHESIS", f"MOR_CLAIMS.jsonl status={status}, claim_type={ctype} (not promoted to FACT)"


def render_entry_toml(entry: dict) -> str:
    lines = [
        f"# Portable Evidence Bundle v1 entry for {entry['id']} (BD-553.02; §0.6, G-DATA-94).",
        f"schema = {toml_str('fchem.evidence-bundle.entry.v1')}",
        f"id = {toml_str(entry['id'])}",
        f"kind = {toml_str(entry['kind'])}",
        f"status = {toml_str(entry['status'])}",
        f"disposition = {toml_str(entry['disposition'])}",
        f"disposition_basis = {toml_str(entry['disposition_basis'])}",
        f"citations = {toml_str_list(entry['citations'])}",
        f"unavailable_reason = {toml_str(entry['unavailable_reason'])}",
        f"reviewer_agreement_note = {toml_str(REVIEWER_NOTE)}",
        "",
        "[rights]",
        f"rights_record = {toml_str(entry['rights_record'])}",
        f"excerpt_permitted = {'true' if entry['excerpt_permitted'] else 'false'}",
        "quarantine_bytes_included = false",
        "",
        "[locator]",
        f"repository = {toml_str(entry['repository'])}",
        f"url = {toml_str(entry['url'])}",
        f"retrieval_date = {toml_str(RETRIEVAL_DATE)}",
        f"commit = {toml_str(entry['commit'])}",
        f"tree = {toml_str(entry['tree'])}",
        f"blob = {toml_str(entry['blob'])}",
        f"path = {toml_str(entry['path'])}",
        f"line_start = {entry['line_start']}",
        f"line_end = {entry['line_end']}",
        f"git_bundle = {toml_str(entry.get('git_bundle', ''))}",
        f"git_bundle_blake3 = {toml_str(entry.get('git_bundle_blake3', ''))}",
        f"dirty_patch = {toml_str(entry.get('dirty_patch', ''))}",
        f"dirty_patch_blake3 = {toml_str(entry.get('dirty_patch_blake3', ''))}",
        f"resolved_blake3 = {toml_str(entry['resolved_blake3'])}",
        "",
        "[execution]",
        f"command = {toml_str(entry['command'])}",
        f"script = {toml_str(entry['script'])}",
        f"toolchain = {toml_str(entry['toolchain'])}",
        f"os = {toml_str(entry['os'])}",
        f"env_vars = {toml_str_list(entry['env_vars'])}",
        f"limits = {toml_str(entry['limits'])}",
        "",
        "[output]",
        f"raw_output_path = {toml_str(entry['raw_output_path'])}",
        f"raw_output_blake3 = {toml_str(entry['raw_output_blake3'])}",
        f"recorded_summary = {toml_str(entry['recorded_summary'])}",
        "",
    ]
    return "\n".join(lines)


def make_log_line(
    *,
    run_id: str,
    bead: str,
    stage: str,
    git_rev: str,
    inputs: dict[str, str],
    outcome: str,
    elapsed_ms: int,
    extra: dict | None = None,
) -> str:
    row = {
        "ts": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "run": run_id,
        "bead": bead,
        "journey": None,
        "stage": stage,
        "crate": "xtask",
        "git_rev": git_rev,
        "inputs": inputs,
        "outcome": outcome,
        "refusal": None,
        "colour": None,
        "grants": [],
        "policy": None,
        "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
        "elapsed_ms": elapsed_ms,
    }
    if extra:
        row.update(extra)
    return json.dumps(row, separators=(",", ":"))


def main() -> int:
    ap = argparse.ArgumentParser(description="Build or scan Portable Evidence Bundle v1 (BD-553).")
    ap.add_argument("--repo-root", type=pathlib.Path, default=pathlib.Path("."))
    ap.add_argument("--commit", default=DEFAULT_COMMIT)
    ap.add_argument("--scan-only", action="store_true")
    args = ap.parse_args()

    repo_root = args.repo_root.resolve()
    commit = args.commit
    if len(commit) != 40 or not all(c in "0123456789abcdef" for c in commit):
        print(f"error: commit must be 40-char lowercase hex SHA-1, got `{commit}`", file=sys.stderr)
        return 2

    tree = git_commit_tree(repo_root, commit)
    plan_blob_id, plan_bytes = git_tree_blob(repo_root, tree, "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md")
    plan_b3 = b3_hex(plan_bytes)
    items = scan_plan_items(plan_bytes.decode("utf-8"))

    if args.scan_only:
        print(
            json.dumps(
                {
                    "commit": commit,
                    "tree": tree,
                    "plan_blob": plan_blob_id,
                    "plan_blake3": plan_b3,
                    "items_count": len(items),
                    "items": items,
                },
                indent=2,
            )
        )
        return 0

    # Verify scan reproducibility (BD-553.01 property).
    items_second = scan_plan_items(plan_bytes.decode("utf-8"))
    if items != items_second:
        print("error: non-deterministic scan", file=sys.stderr)
        return 1

    mor_claims_blob_id, mor_claims_bytes = git_tree_blob(repo_root, tree, "MOR_CLAIMS.jsonl")
    mor_case_blob_id, mor_case_bytes = git_tree_blob(repo_root, tree, "MOR_CASE.md")
    ciaaw_blob_id, ciaaw_bytes = git_tree_blob(repo_root, tree, "crates/fchem-elements/data/ciaaw-2024.tsv")
    lmap_blob_id, lmap_bytes = git_tree_blob(repo_root, tree, "data/chemreg/licence-map.toml")

    claims_by_id: dict[str, tuple[int, dict]] = {}
    for lineno, raw_line in enumerate(split_lines_lf(mor_claims_bytes), 1):
        txt = raw_line.decode("utf-8").strip()
        if not txt:
            continue
        obj = json.loads(txt)
        claims_by_id[obj["claim_id"]] = (lineno, obj)

    e_rows_by_id: dict[str, tuple[int, str]] = {}
    for lineno, raw_line in enumerate(split_lines_lf(mor_case_bytes), 1):
        txt = raw_line.decode("utf-8")
        m = re.match(r"^\|\s*(E\d{3})\s*\|", txt)
        if m:
            e_rows_by_id[m.group(1)] = (lineno, txt.rstrip("\r\n"))

    bundle_dir = repo_root / "planning/evidence-bundle/v1"
    entries_dir = bundle_dir / "entries"
    raw_dir = bundle_dir / "raw"
    logs_dir = repo_root / "docs/delivery/BD-553"
    entries_dir.mkdir(parents=True, exist_ok=True)
    raw_dir.mkdir(parents=True, exist_ok=True)
    logs_dir.mkdir(parents=True, exist_ok=True)

    run_id = f"bd-553-build-{int(time.time())}"
    t0 = time.monotonic()

    cases_meta = [
        {
            "id": "case-01-butanediol-enclosure",
            "case_number": 1,
            "plan_ref": "§6.8:L1287",
            "title": "1,4-butanediol (C4H10O2) standard atomic-weight molar-mass enclosure [90.11486, 90.12704] g/mol",
        },
        {
            "id": "case-02-xtask-closure-probe",
            "case_number": 2,
            "plan_ref": "§32.5:L7259-L7260",
            "title": "FrankenSim xtask in-repo closure probe (12 crates, commit 93cb0d8678)",
        },
        {
            "id": "case-03-power-08-10",
            "case_number": 3,
            "plan_ref": "§34.3:L7721-L7723",
            "title": "Exact binomial zero-failure tail 0.8^10 = 1048576/9765625 = 0.1073741824 (0.107374)",
        },
        {
            "id": "case-04-licence-census-28",
            "case_number": 4,
            "plan_ref": "§33.3:L7542-L7544",
            "title": "Census of 28 distinct licence strings over 873 seed-v1 manifests (FrankenSim fc82b4ab2e/93cb0d8678)",
        },
    ]

    c_count = sum(1 for k in items if k.startswith("C"))
    e_count = sum(1 for k in items if k.startswith("E"))
    scan_cmd = f"python3 -I planning/tools/build_bd_553_bundle.py --scan-only --commit {commit}"

    index_lines = [
        "# Portable Evidence Bundle v1 index (BD-553.01; §0.6, §50.1 G-DATA-94, ADR-098).",
        f"schema = {toml_str('fchem.evidence-bundle.index.v1')}",
        f"bead = {toml_str('BD-553.01')}",
        f"plan_path = {toml_str('COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md')}",
        f"plan_commit = {toml_str(commit)}",
        f"plan_tree = {toml_str(tree)}",
        f"plan_blob = {toml_str(plan_blob_id)}",
        f"plan_blake3 = {toml_str(plan_b3)}",
        f"scan_command = {toml_str(scan_cmd)}",
        f"scope = {toml_str('All E###/C### items cited by §1 and Appendix I of the frozen plan (excluding items cited only elsewhere) plus the four named G-DATA-94 acceptance cases (§0.6, §50.1).')}",
        f"items_count = {len(items)}",
        f"c_items_count = {c_count}",
        f"e_items_count = {e_count}",
        f"cases_count = {len(cases_meta)}",
        "",
    ]

    index_log_lines: list[str] = []
    entry_log_lines: list[str] = []

    for item_id, cites in items.items():
        kind = "claim" if item_id.startswith("C") else "evidence"
        index_lines.extend(
            [
                "[[item]]",
                f"id = {toml_str(item_id)}",
                f"kind = {toml_str(kind)}",
                f"entry = {toml_str(f'entries/{item_id}.toml')}",
                f"citations = {toml_str_list(cites)}",
                "",
            ]
        )
        index_log_lines.append(
            make_log_line(
                run_id=run_id,
                bead="BD-553.01",
                stage=f"evidence-bundle/index/{item_id}",
                git_rev=commit,
                inputs={"plan": plan_b3},
                outcome="PASS",
                elapsed_ms=int((time.monotonic() - t0) * 1000),
            )
        )

    for case in cases_meta:
        cid = case["id"]
        index_lines.extend(
            [
                "[[g_data_94_case]]",
                f"id = {toml_str(cid)}",
                f"case_number = {case['case_number']}",
                f"plan_ref = {toml_str(case['plan_ref'])}",
                f"title = {toml_str(case['title'])}",
                f"entry = {toml_str(f'entries/{cid}.toml')}",
                "",
            ]
        )
        index_log_lines.append(
            make_log_line(
                run_id=run_id,
                bead="BD-553.01",
                stage=f"evidence-bundle/index/{cid}",
                git_rev=commit,
                inputs={"plan": plan_b3},
                outcome="PASS",
                elapsed_ms=int((time.monotonic() - t0) * 1000),
            )
        )

    index_text = "\n".join(index_lines)
    tomllib.loads(index_text)  # validate TOML
    (bundle_dir / "INDEX.toml").write_text(index_text, encoding="utf-8")

    # Build all 43 E/C entries.
    resolved_count = 0
    unavailable_count = 0

    for item_id, cites in items.items():
        raw_rel = f"raw/{item_id}.txt"
        raw_path = bundle_dir / raw_rel

        if item_id.startswith("C"):
            lineno, obj = claims_by_id[item_id]
            disp, disp_basis = classify_c_disposition(obj)
            stmt = str(obj.get("statement", "")).strip()
            ev_refs = obj.get("evidence_refs", [])
            line_bytes = span_bytes(mor_claims_bytes, lineno, lineno)
            line_b3 = b3_hex(line_bytes)

            if item_id in UNAVAILABLE_C_REASONS:
                repo_name, reason = UNAVAILABLE_C_REASONS[item_id]
                raw_text = (
                    f"id: {item_id}\n"
                    f"status: Unavailable\n"
                    f"disposition: {disp}\n"
                    f"unavailable_reason: {reason}\n"
                    f"secondary_mor_record: MOR_CLAIMS.jsonl:L{lineno} (blob {mor_claims_blob_id}, line_b3={line_b3})\n"
                    f"evidence_refs: {', '.join(ev_refs)}\n"
                    f"statement_summary: {stmt[:240]}\n"
                )
                raw_bytes = raw_text.encode("utf-8")
                raw_path.write_bytes(raw_bytes)
                raw_b3 = b3_hex(raw_bytes)
                entry = {
                    "id": item_id,
                    "kind": "claim",
                    "status": "Unavailable",
                    "disposition": disp,
                    "disposition_basis": disp_basis,
                    "citations": cites,
                    "unavailable_reason": reason,
                    "rights_record": "project-owned:franken_chemistry (secondary MOR_CLAIMS.jsonl metadata only; upstream FrankenSim source not excerpted)",
                    "excerpt_permitted": False,
                    "repository": repo_name,
                    "url": FRANKENSIM_URL,
                    "commit": "",
                    "tree": "",
                    "blob": "",
                    "path": "",
                    "line_start": 0,
                    "line_end": 0,
                    "resolved_blake3": "",
                    "command": "Awaiting BD-004.01 authorized git bundle for local-only FrankenSim commit; never resolved against HEAD.",
                    "script": "planning/tools/build_bd_553_bundle.py",
                    "toolchain": "git + cargo xtask bundle-check",
                    "os": "platform-independent (clean-clone reproducible once BD-004.01 lands)",
                    "env_vars": [f"FCHEM_GIT_REV={commit}", "LC_ALL=C"],
                    "limits": "RULE 1.1 (<=16 GiB, <=8 cores, <=3600 s); upstream FrankenSim object absent from origin and BD-004.01 bundle.",
                    "raw_output_path": raw_rel,
                    "raw_output_blake3": raw_b3,
                    "recorded_summary": f"Unavailable upstream FrankenSim object for {item_id}; MOR record hashed at {line_b3}.",
                }
                unavailable_count += 1
            else:
                excerpt_ok = item_id not in NO_EXCERPT_C_ITEMS
                if excerpt_ok:
                    rights_rec = "project-owned:franken_chemistry (LICENSE; T-OPEN repository-authored MOR_CLAIMS.jsonl record)"
                    raw_text = (
                        f"id: {item_id}\n"
                        f"status: Resolved\n"
                        f"disposition: {disp}\n"
                        f"source: MOR_CLAIMS.jsonl:L{lineno} (commit {commit}, blob {mor_claims_blob_id})\n"
                        f"resolved_blake3: {line_b3}\n"
                        f"claim_type: {obj.get('claim_type')}\n"
                        f"mor_status: {obj.get('status')}\n"
                        f"evidence_refs: {', '.join(ev_refs)}\n"
                        f"statement: {stmt}\n"
                    )
                else:
                    rights_rec = "project-owned:franken_chemistry (MOR_CLAIMS.jsonl metadata digest & locator only; external copyrighted publication text NOT excerpted per §33.7)"
                    raw_text = (
                        f"id: {item_id}\n"
                        f"status: Resolved\n"
                        f"disposition: {disp}\n"
                        f"source: MOR_CLAIMS.jsonl:L{lineno} (commit {commit}, blob {mor_claims_blob_id})\n"
                        f"resolved_blake3: {line_b3}\n"
                        f"claim_type: {obj.get('claim_type')}\n"
                        f"mor_status: {obj.get('status')}\n"
                        f"evidence_refs: {', '.join(ev_refs)}\n"
                        "excerpt: OMITTED (digest and locator only per §33.7 for externally published literature)\n"
                    )
                raw_bytes = raw_text.encode("utf-8")
                raw_path.write_bytes(raw_bytes)
                raw_b3 = b3_hex(raw_bytes)
                entry = {
                    "id": item_id,
                    "kind": "claim",
                    "status": "Resolved",
                    "disposition": disp,
                    "disposition_basis": disp_basis,
                    "citations": cites,
                    "unavailable_reason": "",
                    "rights_record": rights_rec,
                    "excerpt_permitted": excerpt_ok,
                    "repository": "franken_chemistry",
                    "url": REPO_URL,
                    "commit": commit,
                    "tree": tree,
                    "blob": mor_claims_blob_id,
                    "path": "MOR_CLAIMS.jsonl",
                    "line_start": lineno,
                    "line_end": lineno,
                    "resolved_blake3": line_b3,
                    "command": f"git cat-file blob {mor_claims_blob_id} | sed -n '{lineno}p' | b3sum --no-names",
                    "script": "planning/tools/build_bd_553_bundle.py",
                    "toolchain": "git + b3sum / cargo xtask bundle-check",
                    "os": "platform-independent (clean-clone reproducible without author HOME)",
                    "env_vars": [f"FCHEM_GIT_REV={commit}", "LC_ALL=C"],
                    "limits": "RULE 1.1 (<=16 GiB, <=8 cores, <=3600 s); resolves committed MOR_CLAIMS.jsonl record at pinned commit/tree/blob only.",
                    "raw_output_path": raw_rel,
                    "raw_output_blake3": raw_b3,
                    "recorded_summary": f"Resolved MOR_CLAIMS.jsonl:L{lineno} ({disp}, {line_b3}).",
                }
                resolved_count += 1

        else:
            # E### item
            lineno, row_txt = e_rows_by_id[item_id]
            line_bytes = span_bytes(mor_case_bytes, lineno, lineno)
            line_b3 = b3_hex(line_bytes)

            if item_id == "E002":
                # Repository-authored owner session fact recorded directly in MOR_CASE.md.
                raw_text = (
                    f"id: {item_id}\n"
                    "status: Resolved\n"
                    "disposition: FACT\n"
                    f"source: MOR_CASE.md:L{lineno} (commit {commit}, blob {mor_case_blob_id})\n"
                    f"resolved_blake3: {line_b3}\n"
                    f"record: {row_txt}\n"
                )
                raw_bytes = raw_text.encode("utf-8")
                raw_path.write_bytes(raw_bytes)
                raw_b3 = b3_hex(raw_bytes)
                entry = {
                    "id": item_id,
                    "kind": "evidence",
                    "status": "Resolved",
                    "disposition": "FACT",
                    "disposition_basis": "MOR_CASE.md OWNER_FACT recorded directly in this repository.",
                    "citations": cites,
                    "unavailable_reason": "",
                    "rights_record": "project-owned:franken_chemistry (LICENSE; T-OPEN repository-authored MOR_CASE.md owner record)",
                    "excerpt_permitted": True,
                    "repository": "franken_chemistry",
                    "url": REPO_URL,
                    "commit": commit,
                    "tree": tree,
                    "blob": mor_case_blob_id,
                    "path": "MOR_CASE.md",
                    "line_start": lineno,
                    "line_end": lineno,
                    "resolved_blake3": line_b3,
                    "command": f"git cat-file blob {mor_case_blob_id} | sed -n '{lineno}p' | b3sum --no-names",
                    "script": "planning/tools/build_bd_553_bundle.py",
                    "toolchain": "git + b3sum / cargo xtask bundle-check",
                    "os": "platform-independent (clean-clone reproducible without author HOME)",
                    "env_vars": [f"FCHEM_GIT_REV={commit}", "LC_ALL=C"],
                    "limits": "RULE 1.1 (<=16 GiB, <=8 cores, <=3600 s); resolves committed MOR_CASE.md owner record.",
                    "raw_output_path": raw_rel,
                    "raw_output_blake3": raw_b3,
                    "recorded_summary": f"Resolved MOR_CASE.md:L{lineno} OWNER_FACT ({line_b3}).",
                }
                resolved_count += 1
            else:
                ext_repo, ext_desc = EXTERNAL_E_INFO[item_id]
                is_lit = item_id == "E039"
                disp = "HYPOTHESIS" if is_lit else "FACT"
                disp_basis = (
                    "MOR_CASE.md marks E039 EXTERNAL-UNVERIFIED (copyrighted external book not retrieved)."
                    if is_lit
                    else f"MOR_CASE.md empirical artifact observation of {ext_repo}; upstream object not yet bundled for clean-clone replay."
                )
                reason = (
                    "External copyrighted textbook (Gibson & Ashby, Cellular Solids, 2nd ed., 1997) was not retrieved "
                    "and cannot be excerpted into git (§33.7); MOR_CASE.md marks E039 EXTERNAL-UNVERIFIED."
                    if is_lit
                    else f"Primary upstream object ({ext_desc}) is absent from this repository and from GitHub origin; "
                    "BD-004.01 authorized git bundle / sibling pin is not yet materialized (blocked on BD-003.01 -> BD-004). "
                    "Never silently substituted from HEAD or author $HOME."
                )
                raw_text = (
                    f"id: {item_id}\n"
                    "status: Unavailable\n"
                    f"disposition: {disp}\n"
                    f"upstream_target: {ext_desc}\n"
                    f"unavailable_reason: {reason}\n"
                    f"secondary_mor_record: MOR_CASE.md:L{lineno} (blob {mor_case_blob_id}, line_b3={line_b3})\n"
                )
                raw_bytes = raw_text.encode("utf-8")
                raw_path.write_bytes(raw_bytes)
                raw_b3 = b3_hex(raw_bytes)
                url = FRANKENSIM_URL if ext_repo == "frankensim" else REPO_URL
                entry = {
                    "id": item_id,
                    "kind": "evidence",
                    "status": "Unavailable",
                    "disposition": disp,
                    "disposition_basis": disp_basis,
                    "citations": cites,
                    "unavailable_reason": reason,
                    "rights_record": (
                        "external-copyright:digest-and-locator-only (§33.7; no copyrighted excerpt permitted)"
                        if is_lit
                        else "project-owned:franken_chemistry (secondary MOR_CASE.md digest & locator only; upstream object absent)"
                    ),
                    "excerpt_permitted": False,
                    "repository": ext_repo,
                    "url": url,
                    "commit": "",
                    "tree": "",
                    "blob": "",
                    "path": "",
                    "line_start": 0,
                    "line_end": 0,
                    "resolved_blake3": "",
                    "command": "Awaiting authorized upstream bundle/pin (BD-004.01) or permitted source retrieval; never resolved against HEAD.",
                    "script": "planning/tools/build_bd_553_bundle.py",
                    "toolchain": "git + cargo xtask bundle-check",
                    "os": "platform-independent (clean-clone safe; no author HOME access)",
                    "env_vars": [f"FCHEM_GIT_REV={commit}", "LC_ALL=C"],
                    "limits": "RULE 1.1 (<=16 GiB, <=8 cores, <=3600 s); upstream source object unavailable in clean clone.",
                    "raw_output_path": raw_rel,
                    "raw_output_blake3": raw_b3,
                    "recorded_summary": f"Unavailable upstream object ({ext_desc}); MOR row hashed at {line_b3}.",
                }
                unavailable_count += 1

        entry_toml = render_entry_toml(entry)
        tomllib.loads(entry_toml)
        (entries_dir / f"{item_id}.toml").write_text(entry_toml, encoding="utf-8")
        entry_log_lines.append(
            make_log_line(
                run_id=run_id,
                bead="BD-553.02",
                stage=f"evidence-bundle/entry/{item_id}",
                git_rev=commit,
                inputs={
                    "raw_output": entry["raw_output_blake3"],
                    **({"resolved": entry["resolved_blake3"]} if entry["resolved_blake3"] else {}),
                },
                outcome="PASS" if entry["status"] == "Resolved" else "Unavailable",
                elapsed_ms=int((time.monotonic() - t0) * 1000),
            )
        )

    # Build the 4 named G-DATA-94 cases.
    # Case 1: 1,4-butanediol enclosure [90.11486, 90.12704] g/mol
    c1_raw_text, _ = compute_butanediol_from_ciaaw(ciaaw_bytes.decode("utf-8"))
    c1_raw_bytes = c1_raw_text.encode("utf-8")
    (raw_dir / "case-01-butanediol-enclosure.txt").write_bytes(c1_raw_bytes)
    c1_span = span_bytes(ciaaw_bytes, 34, 41)
    c1_entry = {
        "id": "case-01-butanediol-enclosure",
        "kind": "g-data-94-case",
        "status": "Resolved",
        "disposition": "FACT",
        "disposition_basis": "Model-free exact rational enclosure computed directly from pinned CIAAW 2024 standard atomic weights (§6.8).",
        "citations": ["§0.6:L320-L321", "§6.8:L1287", "§50.1:G-DATA-94"],
        "unavailable_reason": "",
        "rights_record": "evaluated-reference:ciaaw-2024 (attributed numerical facts only; no copyrighted source text or layout per §33.2/§33.7)",
        "excerpt_permitted": False,
        "repository": "franken_chemistry",
        "url": REPO_URL,
        "commit": commit,
        "tree": tree,
        "blob": ciaaw_blob_id,
        "path": "crates/fchem-elements/data/ciaaw-2024.tsv",
        "line_start": 34,
        "line_end": 41,
        "resolved_blake3": b3_hex(c1_span),
        "command": "python3 -I planning/tools/verify_bd_553_clean_clone.py --case case-01-butanediol-enclosure",
        "script": "planning/tools/verify_bd_553_clean_clone.py",
        "toolchain": "python3 -I (exact fractions.Fraction) + rustc / fchem-elements CIAAW-2024 table",
        "os": "platform-independent (clean-clone reproducible without author HOME)",
        "env_vars": [f"FCHEM_GIT_REV={commit}", "LC_ALL=C"],
        "limits": "RULE 1.1 (<=16 GiB, <=8 cores, <=3600 s); conditional on CIAAW 2024 NormalTerrestrial predicate (M_u = 1 g/mol relative molecular mass).",
        "raw_output_path": "raw/case-01-butanediol-enclosure.txt",
        "raw_output_blake3": b3_hex(c1_raw_bytes),
        "recorded_summary": "C4H10O2 exact enclosure [4505743/50000, 2253176/25000] = [90.11486, 90.12704] g/mol.",
    }
    resolved_count += 1

    # Case 2: FrankenSim xtask in-repo closure probe (§32.5, commit 93cb0d8678)
    c2_reason = (
        "FrankenSim local-only commit 93cb0d8678 (12-crate xtask closure probe, §32.5) is absent from GitHub origin "
        "and BD-004.01's authorized git bundle has not been materialized yet (blocked on BD-003.01 -> BD-004). "
        "Never silently substituted from HEAD or author $HOME."
    )
    c2_raw_text = (
        "case: case-02-xtask-closure-probe (§32.5; G-DATA-94 case 2)\n"
        "status: Unavailable\n"
        "expected_upstream_commit: 93cb0d8678 (frankensim)\n"
        "expected_closure_crates: xtask, fs-blake3, fs-evidence, fs-govern, fs-ivl, fs-matdb, fs-math, fs-obs, fs-qty, fs-tropical, fs-vvreg, fs-wedge (12 crates)\n"
        f"unavailable_reason: {c2_reason}\n"
    )
    c2_raw_bytes = c2_raw_text.encode("utf-8")
    (raw_dir / "case-02-xtask-closure-probe.txt").write_bytes(c2_raw_bytes)
    c2_entry = {
        "id": "case-02-xtask-closure-probe",
        "kind": "g-data-94-case",
        "status": "Unavailable",
        "disposition": "FACT",
        "disposition_basis": "Empirical cargo-manifest closure probe of FrankenSim 93cb0d8678 (§32.5); awaits BD-004.01 authorized git bundle for clean-clone replay.",
        "citations": ["§0.6:L321", "§32.5:L7259-L7260", "§50.1:G-DATA-94"],
        "unavailable_reason": c2_reason,
        "rights_record": "project-owned:franken_chemistry (status note only; upstream FrankenSim source absent)",
        "excerpt_permitted": False,
        "repository": "frankensim",
        "url": FRANKENSIM_URL,
        "commit": "",
        "tree": "",
        "blob": "",
        "path": "",
        "line_start": 0,
        "line_end": 0,
        "resolved_blake3": "",
        "command": "Awaiting BD-004.01 authorized git bundle containing FrankenSim commit 93cb0d8678; never resolved from HEAD or author $HOME.",
        "script": "planning/tools/verify_bd_553_clean_clone.py",
        "toolchain": "git + python3 -I + cargo xtask bundle-check",
        "os": "platform-independent (clean-clone safe; no author HOME access)",
        "env_vars": [f"FCHEM_GIT_REV={commit}", "LC_ALL=C"],
        "limits": "RULE 1.1 (<=16 GiB, <=8 cores, <=3600 s); FrankenSim 93cb0d8678 unavailable until BD-004.01 lands.",
        "raw_output_path": "raw/case-02-xtask-closure-probe.txt",
        "raw_output_blake3": b3_hex(c2_raw_bytes),
        "recorded_summary": "Unavailable pending BD-004.01 authorized git bundle for FrankenSim 93cb0d8678.",
    }
    unavailable_count += 1

    # Case 3: 0.8^10 = 0.107374 (§34.3)
    c3_raw_text = compute_power_08_10()
    c3_raw_bytes = c3_raw_text.encode("utf-8")
    (raw_dir / "case-03-power-08-10.txt").write_bytes(c3_raw_bytes)
    c3_span = span_bytes(plan_bytes, 7717, 7725)
    c3_entry = {
        "id": "case-03-power-08-10",
        "kind": "g-data-94-case",
        "status": "Resolved",
        "disposition": "FACT",
        "disposition_basis": "Exact rational arithmetic calculation (4/5)^10 = 1048576/9765625 = 0.1073741824 (0.107374) (§34.3).",
        "citations": ["§0.6:L321-L322", "§34.3:L7721-L7723", "§50.1:G-DATA-94"],
        "unavailable_reason": "",
        "rights_record": "project-owned:franken_chemistry (LICENSE; T-OPEN repository-authored plan specification & exact arithmetic)",
        "excerpt_permitted": True,
        "repository": "franken_chemistry",
        "url": REPO_URL,
        "commit": commit,
        "tree": tree,
        "blob": plan_blob_id,
        "path": "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md",
        "line_start": 7717,
        "line_end": 7725,
        "resolved_blake3": b3_hex(c3_span),
        "command": "python3 -I planning/tools/verify_bd_553_clean_clone.py --case case-03-power-08-10",
        "script": "planning/tools/verify_bd_553_clean_clone.py",
        "toolchain": "python3 -I (exact fractions.Fraction)",
        "os": "platform-independent (clean-clone reproducible without author HOME)",
        "env_vars": [f"FCHEM_GIT_REV={commit}", "LC_ALL=C"],
        "limits": "RULE 1.1 (<=16 GiB, <=8 cores, <=3600 s); exact arithmetic over independent clusters (p0 = 4/5, n = 10).",
        "raw_output_path": "raw/case-03-power-08-10.txt",
        "raw_output_blake3": b3_hex(c3_raw_bytes),
        "recorded_summary": "0.8^10 = 1048576/9765625 = 0.1073741824 (rounded 0.107374 > 0.05).",
    }
    resolved_count += 1

    # Case 4: Census of 28 licence strings over 873 seed-v1 manifests (§33.3)
    distinct_cnt, total_packs, c4_raw_text = summarize_licence_map(lmap_bytes.decode("utf-8"))
    if distinct_cnt != 28 or total_packs != 873:
        raise RuntimeError(f"unexpected licence-map.toml counts: distinct={distinct_cnt}, packs={total_packs}")
    c4_raw_bytes = c4_raw_text.encode("utf-8")
    (raw_dir / "case-04-licence-census-28.txt").write_bytes(c4_raw_bytes)
    c4_reason = (
        "Upstream raw 873 seed-v1 manifests at FrankenSim local-only commits fc82b4ab2e and 93cb0d8678 are absent "
        "from GitHub origin and BD-004.01's authorized git bundle has not been materialized yet (blocked on BD-003.01 -> BD-004). "
        f"In-repo curated table data/chemreg/licence-map.toml (blob {lmap_blob_id}) cross-checks 28 distinct strings summing to 873 packs, "
        "but never substitutes for scanning raw upstream manifests."
    )
    c4_entry = {
        "id": "case-04-licence-census-28",
        "kind": "g-data-94-case",
        "status": "Unavailable",
        "disposition": "FACT",
        "disposition_basis": "Empirical census of 28 distinct licence strings across 873 upstream FrankenSim seed-v1 manifests (§33.3); awaits BD-004.01 authorized git bundle for raw upstream replay.",
        "citations": ["§0.6:L322", "§33.3:L7542-L7544", "§50.1:G-DATA-94"],
        "unavailable_reason": c4_reason,
        "rights_record": "project-owned:franken_chemistry (in-repo curated licence-map.toml metadata cross-check only; upstream manifests absent)",
        "excerpt_permitted": False,
        "repository": "frankensim",
        "url": FRANKENSIM_URL,
        "commit": "",
        "tree": "",
        "blob": "",
        "path": "",
        "line_start": 0,
        "line_end": 0,
        "resolved_blake3": "",
        "command": "Awaiting BD-004.01 authorized git bundle for FrankenSim fc82b4ab2e/93cb0d8678; in-repo licence-map.toml cross-check runs in verify_bd_553_clean_clone.py.",
        "script": "planning/tools/verify_bd_553_clean_clone.py",
        "toolchain": "git + python3 -I + cargo xtask bundle-check",
        "os": "platform-independent (clean-clone safe; no author HOME access)",
        "env_vars": [f"FCHEM_GIT_REV={commit}", "LC_ALL=C"],
        "limits": "RULE 1.1 (<=16 GiB, <=8 cores, <=3600 s); raw upstream seed-v1 manifests unavailable until BD-004.01 lands.",
        "raw_output_path": "raw/case-04-licence-census-28.txt",
        "raw_output_blake3": b3_hex(c4_raw_bytes),
        "recorded_summary": f"Unavailable upstream seed-v1 manifests pending BD-004.01; in-repo licence-map.toml cross-checked ({distinct_cnt} strings, {total_packs} packs).",
    }
    unavailable_count += 1

    for case_entry in [c1_entry, c2_entry, c3_entry, c4_entry]:
        cid = case_entry["id"]
        entry_toml = render_entry_toml(case_entry)
        tomllib.loads(entry_toml)
        (entries_dir / f"{cid}.toml").write_text(entry_toml, encoding="utf-8")
        entry_log_lines.append(
            make_log_line(
                run_id=run_id,
                bead="BD-553.02",
                stage=f"evidence-bundle/entry/{cid}",
                git_rev=commit,
                inputs={
                    "raw_output": case_entry["raw_output_blake3"],
                    **({"resolved": case_entry["resolved_blake3"]} if case_entry["resolved_blake3"] else {}),
                },
                outcome="PASS" if case_entry["status"] == "Resolved" else "Unavailable",
                elapsed_ms=int((time.monotonic() - t0) * 1000),
            )
        )

    (logs_dir / "bd_553_01_index.jsonl").write_text("\n".join(index_log_lines) + "\n", encoding="utf-8")
    (logs_dir / "bd_553_02_entries.jsonl").write_text("\n".join(entry_log_lines) + "\n", encoding="utf-8")

    # Safety audit: verify zero local developer home paths leaked into bundle files.
    for p in sorted(bundle_dir.rglob("*")):
        if p.is_file():
            txt = p.read_text(encoding="utf-8")
            if "/Users/" in txt or "/home/" in txt:
                print(f"error: local home path leaked into {p}", file=sys.stderr)
                return 1

    print(
        f"OK built planning/evidence-bundle/v1/: items={len(items)} (C={c_count}, E={e_count}), "
        f"cases={len(cases_meta)}, resolved={resolved_count}, unavailable={unavailable_count}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
