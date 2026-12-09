#!/usr/bin/env python3
"""BD-139.12 silence & authority verifier (§53.0 rules 2 & 4; CGR-06).

Parses `docs/delivery/BD-139/month6_open_own_register.md`, `plan/spec/adrs.toml`, and
`plan/spec/open_items.toml` directly (zero hardcoded authority injection).
"""
import json
import pathlib
import re
import subprocess
import sys
import time
import tomllib
from datetime import datetime, timezone

ROOT = pathlib.Path(__file__).resolve().parents[2]
REG_MD = ROOT / "docs/delivery/BD-139/month6_open_own_register.md"
ADRS_TOML = ROOT / "plan/spec/adrs.toml"
OPEN_TOML = ROOT / "plan/spec/open_items.toml"
OUT_LOG = ROOT / "docs/delivery/BD-139/bd139_12.jsonl"
ADR_RE = re.compile(r"\b(ADR-\d{3})\b")
EXPECTED_MONTH6_IDS = {
    "OPEN-OWN-04", "OPEN-OWN-05", "OPEN-OWN-08", "OPEN-OWN-10",
    "OPEN-OWN-11", "OPEN-OWN-12", "OPEN-OWN-13(b)", "OPEN-OWN-14", "OPEN-OWN-100",
}
EXPECTED_STILL_OPEN = {"OPEN-OWN-40", "OPEN-OWN-41", "OPEN-OWN-42", "OPEN-OWN-43"}


def b3(path: pathlib.Path) -> str:
    return "b3:" + subprocess.check_output(["b3sum", "--no-names", str(path)], text=True).strip()


def b3_str(text: str) -> str:
    return "b3:" + subprocess.check_output(["b3sum", "--no-names", "-"], input=text, text=True).strip()


def git_rev() -> str:
    return subprocess.check_output(["git", "-C", str(ROOT), "rev-parse", "HEAD"], text=True).strip()


def validate_entry(entry: dict, known_adrs: set[str]) -> tuple[bool, str | None, str]:
    status = entry.get("status", "")
    adr_m = ADR_RE.search(entry.get("adr", ""))
    adr_id = adr_m.group(1) if adr_m else None
    authority = entry.get("authority", "")
    owner_quote = entry.get("owner_quote", "").strip()
    past_deadline = bool(entry.get("past_deadline", False))
    escalation = entry.get("escalation", "").strip()

    if not adr_id or adr_id not in known_adrs:
        return False, "FCHEM-CLM-POLICY-MISMATCH", f"missing or unregistered ADR reference ({entry.get('adr')!r}; §53.0 rule 4)"
    if status == "decided":
        if authority == "agent-unilateral" or (authority == "agent-delegated" and not owner_quote):
            return False, "FCHEM-GYM-CAPABILITY", "agent cannot unilaterally decide OPEN-OWN-* without written owner text (§53.0 rule 2)"
        if authority not in {"owner-written", "agent-delegated"}:
            return False, "FCHEM-GYM-CAPABILITY", f"unrecognized authority {authority!r}"
        return True, None, "valid decided entry with registered ADR and written owner authority"
    if status == "default_governs":
        if not escalation:
            return False, "FCHEM-CLM-POLICY-MISMATCH", "default_governs entry lacks phase-review escalation (§53.0 rule 4)"
        if not past_deadline and (authority not in {"owner-written", "agent-delegated"} or not owner_quote):
            return False, "FCHEM-GYM-CAPABILITY", "pre-deadline default_governs ratification lacks parsed owner authorization (§53.0 rule 2)"
        return True, None, "valid default_governs entry with registered ADR, authority/deadline, and escalation"
    return False, "FCHEM-CLM-POLICY-MISMATCH", f"unknown status {status!r}"


def parse_live_register(md_text: str) -> list[dict]:
    # Parse header authority & verbatim owner quote directly from the markdown file!
    q_match = re.search(r'`"([^"]+)"`', md_text)
    parsed_quote = q_match.group(1).strip() if q_match else ""
    has_coop = "`custody: cooperative`" in md_text and "Rule-0 delegation" in md_text
    authority = "agent-delegated" if (has_coop and parsed_quote) else "agent-unilateral"

    rows = []
    for line in md_text.splitlines():
        if not line.startswith("| `OPEN-OWN-"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 7:
            raise ValueError(f"malformed register row ({len(cells)} cols): {line}")
        open_id, _bead, status_cell, adr_cell, _desc, _gates, esc_cell = cells[:7]
        rows.append(
            {
                "id": open_id.strip("`"),
                "status": "default_governs" if "default governs" in status_cell else "decided",
                "adr": adr_cell,
                "authority": authority,
                "owner_quote": parsed_quote,
                "past_deadline": False,
                "escalation": esc_cell,
            }
        )
    return rows


def main() -> int:
    rev = git_rev()
    known_adrs = {a["id"] for a in tomllib.loads(ADRS_TOML.read_text(encoding="utf-8"))["adr"]}
    open_items = {o["id"]: o for o in tomllib.loads(OPEN_TOML.read_text(encoding="utf-8"))["open_item"]}

    reg_text = REG_MD.read_text(encoding="utf-8")
    reg_b3 = b3(REG_MD)
    self_b3 = b3(pathlib.Path(__file__))
    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    run_id = "bd-139-12-2026-12-09"
    lines = []

    fixtures = [
        ("silent-decided", False, {"id": "OPEN-OWN-05", "status": "decided", "adr": "", "authority": "owner-written", "owner_quote": "", "escalation": ""}),
        ("agent-approval", False, {"id": "OPEN-OWN-10", "status": "decided", "adr": "ADR-126", "authority": "agent-unilateral", "owner_quote": "", "escalation": ""}),
        ("unregistered-adr", False, {"id": "OPEN-OWN-10", "status": "default_governs", "adr": "ADR-999", "authority": "owner-written", "owner_quote": "ok", "past_deadline": True, "escalation": "M2"}),
        ("default-governs-with-escalation", True, {"id": "OPEN-OWN-05", "status": "default_governs", "adr": "ADR-126", "authority": "owner-written", "owner_quote": "", "past_deadline": True, "escalation": "Confirm or override at M1/M2 exit review"}),
    ]

    for name, expect_ok, fix in fixtures:
        t0 = time.perf_counter()
        ok, code, msg = validate_entry(fix, known_adrs)
        ms = max(1, int((time.perf_counter() - t0) * 1000))
        if ok != expect_ok:
            print(f"{'planted defect not detected (CGR-06)' if not expect_ok else 'honest control failed'}: fixture={name}", file=sys.stderr)
            return 1
        lines.append(json.dumps({
            "ts": ts, "run": run_id, "bead": "BD-139.12", "journey": None, "stage": name,
            "crate": None, "git_rev": rev,
            "inputs": {"fixture": b3_str(json.dumps(fix, sort_keys=True)), "planning/tools/verify_bd_139_12.py": self_b3},
            "outcome": "PASS" if ok else "FAIL", "refusal": code, "colour": None, "grants": [], "policy": None,
            "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 1}, "elapsed_ms": ms,
            "detail": {"expected_pass": expect_ok, "reason": msg},
        }, sort_keys=True))
        print(f"BD-139.12 {name}: outcome={'PASS' if ok else 'FAIL'} refusal={code}")

    # Also prove stripping the owner quote from the real markdown causes live validation to FAIL!
    mutated_reg = re.sub(r'`"[^"]+"`', '`""`', reg_text)
    mut_rows = parse_live_register(mutated_reg)
    if validate_entry(mut_rows[0], known_adrs)[0]:
        print("planted defect not detected (CGR-06): quote-stripped live register passed!", file=sys.stderr)
        return 1

    # Validate the live register against plan/spec/adrs.toml & open_items.toml!
    t0 = time.perf_counter()
    live_rows = parse_live_register(reg_text)
    seen_ids = [r["id"] for r in live_rows]
    assert len(seen_ids) == len(set(seen_ids)) and set(seen_ids) == EXPECTED_MONTH6_IDS, (
        f"register IDs mismatch: got {set(seen_ids)}, expected {EXPECTED_MONTH6_IDS}"
    )
    for row in live_rows:
        ok, code, msg = validate_entry(row, known_adrs)
        if not ok:
            print(f"live register row {row['id']} failed: {code} {msg}", file=sys.stderr)
            return 1
        spec_key = "OPEN-OWN-13" if row["id"] == "OPEN-OWN-13(b)" else row["id"]
        assert "closed_by: ADR-126" in open_items[spec_key]["deadline"], f"{spec_key} missing closed_by: ADR-126 in open_items.toml"
    assert "remains open" in open_items["OPEN-OWN-13"]["deadline"], "OPEN-OWN-13(a) must remain open!"
    for still_open in EXPECTED_STILL_OPEN:
        assert "closed_by" not in open_items[still_open]["deadline"], f"{still_open} unexpectedly closed!"

    ms = max(1, int((time.perf_counter() - t0) * 1000))
    lines.append(json.dumps({
        "ts": ts, "run": run_id, "bead": "BD-139.12", "journey": None, "stage": "live-register-adr-required",
        "crate": None, "git_rev": rev,
        "inputs": {
            "docs/delivery/BD-139/month6_open_own_register.md": reg_b3,
            "plan/spec/adrs.toml": b3(ADRS_TOML),
            "plan/spec/open_items.toml": b3(OPEN_TOML),
            "planning/tools/verify_bd_139_12.py": self_b3,
        },
        "outcome": "PASS", "refusal": None, "colour": None, "grants": [], "policy": None,
        "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 1}, "elapsed_ms": ms,
        "detail": {"rows_verified": len(live_rows), "ids": sorted(seen_ids), "quote_stripped_planted_caught": True},
    }, sort_keys=True))
    OUT_LOG.parent.mkdir(parents=True, exist_ok=True)
    OUT_LOG.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"BD-139.12 live-register-adr-required: PASS ({len(live_rows)} exact unique rows, quote-stripped planted caught) -> {b3(OUT_LOG)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
