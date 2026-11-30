"""Check data/chemreg/source-register.toml (BD-013.02; plan §33.2).

Usage: python3 -I check_source_register.py <register.toml> [--evidence-dir <dir>] [--quarantine-tracked <n>]
                                           [--log <new.jsonl>] [--git-rev <rev>]

Record check: every source has its fields, a tier from §33.2's four, and resolves to its proposed tier only when its
licence evidence is hashed (else T-QUARANTINE); no hard-reject source is registered for use. With --evidence-dir, each
cached evidence file's BLAKE3 is recomputed with b3sum and must match. --quarantine-tracked takes the line count of
`git ls-files quarantine/`, which must be 0. Planted negatives run through the same functions and must fail.
"""
import datetime
import hashlib
import json
import os
import subprocess
import sys
import time
import tomllib

T0 = time.monotonic()
TIERS = {"T-OPEN", "T-SHAREALIKE", "T-FACTS", "T-QUARANTINE"}
FIELDS = ("id", "name", "locator", "observables", "proposed_tier", "licence", "evidence_url", "evidence_blake3",
          "evidence_says", "date_read")
EVIDENCE_FILES = {  # source id -> cached file under --evidence-dir
    "polymetrix-cgtd": "polymetrix-zenodo.json", "radonpy-pi1070": "radonpy-LICENSE",
    "nist-srd": "nist-srd-terms.html", "nist-non-srd": "nist-license.html",
    "openff-sage": "openff-forcefields-repo.json", "freesolv": "freesolv-repo.json",
    "pubchem-nih": "ncbi-policies.html", "pubchem-depositor": "pubchem-citation.html",
    "fsri-materials": "fsri-repo.json", "neurips-opp-2025": "neurips-opp-2025.html",
    "qm9-mirrors": "qm9-figshare.json", "trappe": "trappe-home.html",
}


def opt(name):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else None


def resolve(src):
    """The proposed tier only with hashed licence evidence; otherwise T-QUARANTINE (INV-DATA-09)."""
    h = src.get("evidence_blake3", "")
    hashed = len(h) == 64 and all(c in "0123456789abcdef" for c in h)
    tier = src.get("proposed_tier")
    return tier if hashed and tier in TIERS else "T-QUARANTINE"


def record_errors(src, rejected):
    errs = [f"missing field {f}" for f in FIELDS if f not in src]
    if src.get("proposed_tier") not in TIERS:
        errs.append(f"tier {src.get('proposed_tier')!r} is not one of §33.2's four")
    text = (src.get("name", "") + " " + src.get("locator", "")).lower()
    hits = [r["name"] for r in rejected if r["name"].lower() in text or r["name"].lower().replace(" ", "") in text]
    if hits:
        errs.append(f"hard-reject source registered for use: {hits}")
    if src.get("tier_basis") == "licence-map":  # survey rows: the tier is the map's for the SPDX id, or quarantine
        want = "T-QUARANTINE" if src.get("quarantine_reason") else map_tier(src.get("licence_spdx", ""))
        if src.get("proposed_tier") != want:
            errs.append(f"proposed {src.get('proposed_tier')} but licence-map gives {want}")
    return errs


MAP = tomllib.load(open(opt("--licence-map") or "data/chemreg/licence-map.toml", "rb"))


def map_tier(key):
    """The licence map's resolved tier for a verbatim key (two curators with rationale), else T-QUARANTINE."""
    for r in MAP["row"]:
        if r["licence"] == key:
            signed = {a["curator"] for a in r.get("attributions", []) if a.get("rationale", "").strip()}
            return r["proposed_tier"] if len(signed) >= 2 else "T-QUARANTINE"
    return "T-QUARANTINE"


def b3file(path):
    return "b3:" + subprocess.run(["b3sum", "--no-names", path], capture_output=True, text=True, check=True,
                                  stdin=subprocess.DEVNULL, timeout=60).stdout.strip()


GIT_REV = opt("--git-rev") or subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True,
                                             stdin=subprocess.DEVNULL, timeout=60).stdout.strip()  # full 40-hex
REGISTER_B3 = b3file(sys.argv[1])
reg = tomllib.load(open(sys.argv[1], "rb"))
sources, rejected = reg.get("source", []), reg.get("rejected", [])
ok = True
if map_tier("CC0-1.0-not-a-key") != "T-QUARANTINE" or map_tier("CC-BY-4.0") != "T-OPEN":
    print("check licence-map lookup: FAIL")
    ok = False

# Planted negatives through the same functions.
good = {f: "x" for f in FIELDS} | {"proposed_tier": "T-OPEN", "evidence_blake3": "a" * 64}
neg = [
    resolve(good | {"evidence_blake3": ""}) == "T-QUARANTINE",  # tier without evidence
    resolve(good | {"evidence_blake3": "zz"}) == "T-QUARANTINE",  # malformed hash
    bool(record_errors(good | {"name": "PoLyInfo polymer database"}, rejected)),  # hard reject
    bool(record_errors(good | {"locator": "https://www.matweb.com/x"}, rejected)),  # hard reject by locator
    bool(record_errors(good | {"proposed_tier": "T-PUBLIC"}, rejected)),  # unknown tier
    bool(record_errors({k: v for k, v in good.items() if k != "licence"}, rejected)),  # missing field
    bool(record_errors(good | {"tier_basis": "licence-map", "licence_spdx": "CC0-1.0"}, rejected)),  # not in map
    bool(record_errors(good | {"tier_basis": "licence-map", "licence_spdx": "CC-BY-4.0",
                               "quarantine_reason": "restricted"}, rejected)),  # quarantine reason ignored
]
pos = resolve(good) == "T-OPEN" and not record_errors(good, rejected)
print(f"check planted: {len(neg)} planted defects caught, honest control passes -> "
      f"{'pass' if all(neg) and pos else 'FAIL'}")
ok &= all(neg) and pos

ids = [s.get("id") for s in sources]
dup = len(ids) != len(set(ids))
print(f"check ids: {len(ids)} sources, unique -> {'FAIL' if dup else 'pass'}")
ok &= not dup
ok &= len(rejected) == 4 and {r["name"] for r in rejected} == {"PoLyInfo", "MatWeb", "CAMPUS", "UL Prospector"}
print(f"check hard-reject list: {[r['name'] for r in rejected]}")

edir = opt("--evidence-dir")
lines = []
for s in sources:
    errs = record_errors(s, rejected)
    tier = resolve(s)
    if edir and s.get("evidence_blake3"):
        path = os.path.join(edir, s.get("evidence_file") or EVIDENCE_FILES.get(s["id"], "?"))
        if not os.path.exists(path):
            errs.append(f"evidence file {path} absent")
        else:
            got = subprocess.run(["b3sum", "--no-names", path], capture_output=True, text=True, check=True,
                                 stdin=subprocess.DEVNULL, timeout=60).stdout.strip()
            if got != s["evidence_blake3"]:
                errs.append(f"evidence BLAKE3 mismatch: {got}")
    status = "FAIL " + "; ".join(errs) if errs else "pass"
    print(f"  {s.get('id')}: proposed {s.get('proposed_tier')} -> resolved {tier} [{status}]")
    if not s.get("evidence_blake3"):
        print(f"    no licence evidence hashed: {s.get('id')} resolves T-QUARANTINE")
    ok &= not errs
    # §56.0 line as BD-018.06 fixes it (docs/delivery/LOG_SCHEMA.md): b3: inputs, a verdict string, policy null.
    ins = {"register": REGISTER_B3}
    if s.get("evidence_blake3"):
        ins["licence_evidence"] = "b3:" + s["evidence_blake3"]
    lines.append({
        "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
        "run": opt("--run") or "check_source_register", "bead": s.get("survey") or "BD-013.02", "journey": None,
        "stage": ("survey/hit/" if s.get("survey") else "source-register/") + s.get("id", "?"), "crate": None,
        "git_rev": GIT_REV, "inputs": ins, "outcome": "FAIL" if errs else "PASS",
        "refusal": None, "colour": None, "grants": [], "policy": None,
        "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
        "elapsed_ms": round((time.monotonic() - T0) * 1000),
        "detail": {"tier": tier, "proposed_tier": s.get("proposed_tier"), "errors": errs},
    })

if opt("--survey-log"):  # BD-013.03 coverage and search-log checks
    log = tomllib.load(open(opt("--survey-log"), "rb"))
    covered = {o for s in sources if s.get("survey") for o in s.get("observables", [])}
    nonefound = {n["observable"] for n in log.get("none_found", [])}
    searched = {s["observable"] for s in log.get("search", [])}
    queries = [q for s in log.get("search", []) for q in s["queries"]]
    gaps = [o for o in log["observables"] if o not in covered and o not in nonefound]
    unsearched = [o for o in log["observables"] if o not in searched]
    badq = [q for q in queries if not (q.get("q") and q.get("where") and "considered" in q)]
    stray = sorted(covered - set(log["observables"]))
    print(f"check survey coverage: {len(log['observables'])} observables, {len(covered)} with candidate rows, "
          f"{len(nonefound)} with a none-found entry -> {'FAIL ' + str(gaps) if gaps else 'pass'}")
    print(f"check search log: {len(queries)} queries over {len(searched)} observables; unsearched {unsearched}; "
          f"incomplete entries {len(badq)}; rows naming an unknown observable {stray} -> "
          f"{'pass' if not (unsearched or badq or stray) else 'FAIL'}")
    ok &= not (gaps or unsearched or badq or stray) and bool(log.get("date"))
    for s in log.get("search", []):
        for q in s["queries"]:
            lines.append({
                "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
                "run": opt("--run") or "check_source_register", "bead": "BD-013.03", "journey": None,
                "stage": "survey/" + s["observable"] + "/query", "crate": None, "git_rev": GIT_REV,
                "inputs": {"survey_log": b3file(opt("--survey-log"))}, "outcome": "PASS",
                "refusal": None, "colour": None, "grants": [], "policy": None,
                "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
                "elapsed_ms": round((time.monotonic() - T0) * 1000),
                "detail": {"query": q["q"], "where": q["where"], "considered": q["considered"]},
            })
    for n in log.get("none_found", []):
        print(f"  none found (direct): {n['observable']}")

qt = opt("--quarantine-tracked")
if qt is not None:
    print(f"check git: files tracked under quarantine/ = {qt} -> {'pass' if qt == '0' else 'FAIL'}")
    ok &= qt == "0"
if opt("--log"):
    with open(opt("--log"), "x", encoding="utf-8") as f:
        f.write("".join(json.dumps(x, ensure_ascii=False, sort_keys=True) + "\n" for x in lines))
    print(f"log: {len(lines)} JSON lines -> {opt('--log')}")
print("ALL CHECKS PASS" if ok else "CHECKS FAILED")
sys.exit(0 if ok else 1)
