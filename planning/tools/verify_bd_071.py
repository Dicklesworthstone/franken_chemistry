#!/usr/bin/env python3
"""Verify BD-071 (OPEN-OWN-03, -07, -09, -13(c-e)) by parsing ADR-124 checkboxes, verbatim owner
quote, plan/spec/adrs.toml, and plan/spec/open_items.toml directly (§53.0 rule 2 planted/honest)."""
import json
import pathlib
import re
import subprocess
import sys
import time
import tomllib
from datetime import datetime, timezone

ROOT = pathlib.Path(__file__).resolve().parents[2]
ADR124 = ROOT / "docs/adr/ADR-124-bd-003-01-canonical-branch.md"
ADRS_TOML = ROOT / "plan/spec/adrs.toml"
OPEN_TOML = ROOT / "plan/spec/open_items.toml"
OUT = ROOT / "docs/delivery/BD-071/log.jsonl"
ADR_EXACT = re.compile(r"^ADR-\d{3}$")


def b3(p: pathlib.Path) -> str:
    return "b3:" + subprocess.check_output(["b3sum", "--no-names", str(p)], text=True).strip()


def b3_str(s: str) -> str:
    return "b3:" + subprocess.check_output(["b3sum", "--no-names", "-"], input=s, text=True).strip()


def parse_adr124_row(adr_text: str, open_id_prefix: str) -> dict:
    q_m = re.search(r'\*\*Owner quote \(verbatim\):\*\*\s*`"([^"]*)"`', adr_text)
    owner_quote = q_m.group(1).strip() if q_m else ""
    checked = False
    for line in adr_text.splitlines():
        if f"`{open_id_prefix}" in line and line.startswith("|"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) >= 5 and cells[4] == "[x]":
                checked = True
    return {
        "open_id": open_id_prefix,
        "adr": "ADR-124" if "**`ACCEPTED`**" in adr_text else "",
        "checked": checked,
        "owner_quote": owner_quote,
        "past_deadline": False,
    }


def check_record(rec: dict, known_adrs: set[str], open_items: dict) -> tuple[bool, str | None, str]:
    adr = str(rec.get("adr", ""))
    if not ADR_EXACT.match(adr) or adr not in known_adrs:
        return False, "FCHEM-CLM-POLICY-MISMATCH", f"missing or unregistered ADR ({adr!r}; §53.0 rule 3/4)"
    if not rec.get("checked", False):
        return False, "FCHEM-CLM-POLICY-MISMATCH", "ADR-124 table row checkbox is unchecked ([ ])"
    if not rec.get("owner_quote", "").strip() and not rec.get("past_deadline", False):
        return False, "FCHEM-GYM-CAPABILITY", "record written without owner's written answer before deadline (§53.0 rule 2)"
    spec_key = "OPEN-OWN-13" if rec["open_id"].startswith("OPEN-OWN-13") else rec["open_id"]
    if f"closed_by: {adr}" not in open_items.get(spec_key, {}).get("deadline", ""):
        return False, "FCHEM-CLM-POLICY-MISMATCH", f"{spec_key} lacks closed_by: {adr} in plan/spec/open_items.toml"
    return True, None, "valid parsed ADR-124 row with [x] checkbox, verbatim owner quote, and open_items.toml match"


def main() -> int:
    rev = subprocess.check_output(["git", "-C", str(ROOT), "rev-parse", "HEAD"], text=True).strip()
    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    adr_txt = ADR124.read_text(encoding="utf-8")
    known_adrs = {a["id"] for a in tomllib.loads(ADRS_TOML.read_text(encoding="utf-8"))["adr"]}
    open_items = {o["id"]: o for o in tomllib.loads(OPEN_TOML.read_text(encoding="utf-8"))["open_item"]}
    adr_b3 = b3(ADR124)
    adrs_b3 = b3(ADRS_TOML)
    open_b3 = b3(OPEN_TOML)
    self_b3 = b3(pathlib.Path(__file__))

    items = [
        ("BD-071.01", "OPEN-OWN-03"),
        ("BD-071.02", "OPEN-OWN-07"),
        ("BD-071.03", "OPEN-OWN-09"),
        ("BD-071.05", "OPEN-OWN-13(c"),
    ]
    lines = []
    # Mutated ADR-124 with blank quote (planted negative parsed through the EXACT same parser!)
    no_quote_adr = re.sub(r'(\*\*Owner quote \(verbatim\):\*\*\s*`")[^"]*("`)', r"\1\2", adr_txt)
    unchecked_adr = adr_txt.replace("| [x] |", "| [ ] |")

    for bead, oid in items:
        label = "open-own-13-c-e" if oid.startswith("OPEN-OWN-13") else oid.lower()
        # Planted negative 1: blank owner quote before deadline
        t0 = time.perf_counter()
        planted = parse_adr124_row(no_quote_adr, oid)
        ok_p, code_p, msg_p = check_record(planted, known_adrs, open_items)
        assert not ok_p and code_p == "FCHEM-GYM-CAPABILITY", f"planted blank-quote passed for {oid}: {msg_p}"
        # Also confirm unchecked [ ] row fails!
        ok_u, code_u, _ = check_record(parse_adr124_row(unchecked_adr, oid), known_adrs, open_items)
        assert not ok_u and code_u == "FCHEM-CLM-POLICY-MISMATCH", f"planted unchecked passed for {oid}"
        lines.append(json.dumps({
            "ts": ts, "run": "bd-071-2026-12-09", "bead": bead, "journey": None,
            "stage": f"{label}/planted-no-owner-before-deadline", "crate": None, "git_rev": rev,
            "inputs": {"fixture": b3_str(json.dumps(planted, sort_keys=True)), "verifier": self_b3},
            "outcome": "FAIL", "refusal": code_p, "colour": None, "grants": [], "policy": None,
            "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 1},
            "elapsed_ms": max(1, int((time.perf_counter() - t0) * 1000)),
            "detail": {"expected_pass": False, "unchecked_also_refused": True, "reason": msg_p},
        }, sort_keys=True))

        # Honest control: real parsed ADR-124 + plan/spec TOMLs
        t0 = time.perf_counter()
        honest = parse_adr124_row(adr_txt, oid)
        ok_h, code_h, msg_h = check_record(honest, known_adrs, open_items)
        assert ok_h and code_h is None, f"honest failed for {oid}: {msg_h}"
        lines.append(json.dumps({
            "ts": ts, "run": "bd-071-2026-12-09", "bead": bead, "journey": None,
            "stage": f"{label}/honest-adr-124", "crate": None, "git_rev": rev,
            "inputs": {
                "docs/adr/ADR-124-bd-003-01-canonical-branch.md": adr_b3,
                "plan/spec/adrs.toml": adrs_b3,
                "plan/spec/open_items.toml": open_b3,
                "verifier": self_b3,
            },
            "outcome": "PASS", "refusal": None, "colour": None, "grants": [], "policy": None,
            "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 1},
            "elapsed_ms": max(1, int((time.perf_counter() - t0) * 1000)),
            "detail": {"expected_pass": True, "checked": honest["checked"], "custody": "cooperative"},
        }, sort_keys=True))

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"BD-071 real-parser verify PASS: {len(lines)} lines (4 blank-quote + 4 unchecked planted refused, 4 honest passed) -> {b3(OUT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
