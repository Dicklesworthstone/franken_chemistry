"""Record check for the G-DATA-17 gate_evidence record (BD-073.04; plan §34.1, §50.0, §50.1).

Usage: python3 -I check_g_data_17.py <record.toml> [--evidence-dir <dir>] [--log <new.jsonl>]

Reads both search reports at the record's commit (git show), so the digests bind to that revision. Checks: every
digest resolves; both reports exist; every hit has a 64-hex licence-evidence hash, equal to the source register's
where the hit's DOI is registered; every hit's tier is the one licence-map.toml gives its licence string, an
unmapped string being T-QUARANTINE; the record carries value, artefact, commit, date and the on-failure text, and its
execution-input digest covers both reports, the licence map and the source register at that commit. Eight
scratch-copy controls must each fail; the honest record must pass. The filed reports are never altered.
"""
import copy
import datetime
import json
import re
import subprocess
import sys
import time
import tomllib

T0 = time.monotonic()
ON_FAILURE = "Input to the month-3 branch (D-003); zero found and no lab → freeze branch"
HEX64 = re.compile(r"^[0-9a-f]{64}$")


def opt(name):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else None


def run(args, data=None):
    p = subprocess.run(args, input=data, capture_output=True, stdin=None if data is not None else subprocess.DEVNULL,
                       timeout=120)
    return p.returncode, p.stdout


def at_commit(commit, path):
    """Bytes of path at commit, or None."""
    rc, out = run(["git", "show", f"{commit}:{path}"])
    return out if rc == 0 else None


def blake3(data):
    return run(["b3sum", "--no-names"], data)[1].decode().strip()


def input_digest(digests):
    """BLAKE3 over 'path<TAB>blake3' lines in path order (the record's execution-input digest)."""
    return blake3("".join(f"{p}\t{d}\n" for p, d in sorted(digests.items())).encode())


def hits(report_text):
    """Rows of the report's hit table, keyed by header."""
    rows = [ln for ln in report_text.splitlines() if ln.startswith("| ")]
    head = next((r for r in rows if r.startswith("| DOI |")), None)
    if head is None:
        return []
    cols = [c.strip() for c in head.strip().strip("|").split("|")]
    out = []
    for r in rows:
        cells = [c.strip() for c in r.strip().strip("|").split("|")]
        if cells and cells[0].startswith("10."):
            out.append(dict(zip(cols, cells)))
    return out


def map_tier(licmap, key):
    for r in licmap["row"]:
        if r["licence"] == key:
            signed = {a["curator"] for a in r.get("attributions", []) if a.get("rationale", "").strip()}
            return r["proposed_tier"] if len(signed) >= 2 else "T-QUARANTINE"
    return "T-QUARANTINE"


def check(rec, reports, files_at, licmap, register):
    """Errors for a record and its reports. files_at(path) gives the bytes at the record's commit."""
    errs = []
    for f in ("gate", "date", "commit", "value", "artefact", "on_failure", "execution_input_digest"):
        if not rec.get(f):
            errs.append(f"record lacks {f}")
    if rec.get("on_failure") and rec["on_failure"] != ON_FAILURE:
        errs.append("on_failure text differs from §50.1")
    searches = {a.get("search") for a in rec.get("artefact", [])}
    if searches != {"a", "b"}:
        errs.append(f"artefacts cover searches {sorted(s for s in searches if s)}, need a and b")
    digests = {}
    for a in rec.get("artefact", []):
        body = reports.get(a.get("search"))
        if body is None:
            errs.append(f"report for search {a.get('search')} missing")
            continue
        if not rec.get("commit"):
            continue
        got = files_at(a["path"])
        if got is None:
            errs.append(f"{a['path']} absent at {rec['commit']}")
            continue
        digests[a["path"]] = blake3(got)
        if digests[a["path"]] != a.get("blake3"):
            errs.append(f"{a['path']} digest {a.get('blake3')} does not resolve at {rec['commit']}")
        if got.decode() != body:
            errs.append(f"{a['path']} read for the hit walk differs from the bytes at {rec['commit']}")
    for p in ("data/chemreg/licence-map.toml", "data/chemreg/source-register.toml"):
        got = files_at(p) if rec.get("commit") else None
        if got is not None:
            digests[p] = blake3(got)
    if rec.get("commit") and len(digests) == 4 and input_digest(digests) != rec.get("execution_input_digest"):
        errs.append("execution-input digest does not match the four inputs at the commit (stale or other revision)")
    registered = {}
    for s in register.get("source", []):
        for key in ("doi", "locator"):
            m = re.search(r"10\.\d{4,9}/\S+", s.get(key, "") or "")
            if m and s.get("evidence_blake3"):
                registered[m.group(0).rstrip('"')] = s["evidence_blake3"]
    for search, body in reports.items():
        rows = hits(body)
        if not rows and "none" not in body.lower():
            errs.append(f"report {search} has no hit table and does not say none")
        for h in rows:
            doi = h["DOI"]
            hcell = next((v for k, v in h.items() if k.startswith("Evidence BLAKE3")), "").strip("`")
            lic = next((v for k, v in h.items() if k.startswith("Licence")), "")
            if not HEX64.match(hcell):
                errs.append(f"{search}/{doi}: licence-evidence hash missing or malformed")
            if doi in registered and registered[doi] != hcell:
                errs.append(f"{search}/{doi}: hash differs from the source register's")
            want = map_tier(licmap, lic)
            if h.get("Tier") != want:
                errs.append(f"{search}/{doi}: tier {h.get('Tier')} but licence-map gives {want} for {lic!r}")
    return errs, digests


rec = tomllib.load(open(sys.argv[1], "rb"))
licmap = tomllib.loads(at_commit(rec["commit"], "data/chemreg/licence-map.toml").decode())
register = tomllib.loads(at_commit(rec["commit"], "data/chemreg/source-register.toml").decode())
reports = {a["search"]: at_commit(rec["commit"], a["path"]).decode() for a in rec["artefact"]}


def files(commit):
    return lambda p: at_commit(commit, p)


ok = True
errs, digests = check(rec, reports, files(rec["commit"]), licmap, register)
print(f"check honest record: {'pass' if not errs else 'FAIL ' + '; '.join(errs)}")
ok &= not errs

# Scratch-copy controls (in memory; the filed reports are never altered). Each must fail.
first_hash = next(v for k, v in hits(reports["a"])[0].items() if k.startswith("Evidence BLAKE3"))
reg_doi, reg_hash = next((m.group(0).rstrip('"'), s["evidence_blake3"]) for s in register["source"]
                         for m in [re.search(r"10\.\d{4,9}/\S+", s.get("doi", "") or "")] if m and s.get("evidence_blake3"))
fake_row = (f"| {reg_doi} | 1 | x | yes | yes | no | CC-BY-4.0 | T-OPEN | `{'0' * 64}` | planted |")


def scratch(search, new_text):
    """A self-consistent scratch copy: one report's text replaced, its digest and the execution-input digest
    recomputed, so only the rule under test can fail (not the digest binding)."""
    r = copy.deepcopy(rec)
    art = next(a for a in r["artefact"] if a["search"] == search)
    real = files(rec["commit"])
    fa = (lambda p: new_text.encode() if p == art["path"] else real(p))
    art["blake3"] = blake3(new_text.encode())
    r["execution_input_digest"] = input_digest({p: blake3(fa(p)) for p in [a["path"] for a in r["artefact"]] +
                                                ["data/chemreg/licence-map.toml", "data/chemreg/source-register.toml"]})
    return r, dict(reports, **{search: new_text}), fa


real_files = files(rec["commit"])
# name -> (record, reports, files_at, substring the error must contain: the rule under test)
controls = {
    "one hit's hash removed": (*scratch("a", reports["a"].replace(first_hash, "", 1)), "hash missing or malformed"),
    "one digest altered": (dict(rec, artefact=[dict(rec["artefact"][0], blake3="f" * 64), rec["artefact"][1]]),
                           reports, real_files, "does not resolve"),
    "one report removed": (dict(rec, artefact=[rec["artefact"][0]]), {"a": reports["a"]}, real_files,
                           "need a and b"),
    "unmapped licence tiered T-OPEN": (*scratch("a", reports["a"].replace("| none | T-QUARANTINE |",
                                                                          "| none | T-OPEN |", 1)), "licence-map gives"),
    "tier differs from the map's": (*scratch("b", reports["b"].replace("| CC-BY-4.0 | T-OPEN |",
                                                                       "| CC-BY-4.0 | T-FACTS |", 1)), "licence-map gives"),
    "registered hit with another hash": (*scratch("a", reports["a"].rstrip("\n") + "\n" + fake_row + "\n"),
                                         "differs from the source register"),
    "record without its commit": ({k: v for k, v in rec.items() if k != "commit"}, reports, real_files,
                                  "lacks commit"),
    "record bound to another revision": (dict(rec, commit=rec["stale_probe_commit"]), reports,
                                         files(rec["stale_probe_commit"]), "does not resolve"),
}
caught, control_log = 0, []
for name, (r, reps, fa, rule) in controls.items():
    e, _ = check(copy.deepcopy(r), reps, fa, licmap, register)
    hit = [x for x in e if rule in x]
    caught += bool(hit)
    control_log.append({"control": name, "rule": rule, "caught": bool(hit), "errors": e})
    print(f"  control {name}: {'caught by its rule' if hit else 'MISSED'} "
          f"({hit[0] if hit else (e[0] if e else 'no error')}; {len(e)} error(s) in all)")
print(f"check controls: {caught}/{len(controls)} caught -> {'pass' if caught == len(controls) else 'FAIL'}")
ok &= caught == len(controls)

edir = opt("--evidence-dir")
if edir:  # every hit's hash equals the cached Crossref record's BLAKE3
    bad = []
    for search, body in reports.items():
        for h in hits(body):
            hv = next(v for k, v in h.items() if k.startswith("Evidence BLAKE3")).strip("`")
            path = f"{edir}/crossref-{h['DOI'].replace('/', '_')}.json"
            try:
                got = blake3(open(path, "rb").read())
            except OSError:
                got = "absent"
            if got != hv:
                bad.append(h["DOI"])
    print(f"check evidence cache: {'pass' if not bad else 'FAIL ' + str(bad)}")
    ok &= not bad

if opt("--log"):  # one §56.0 line for the honest record and one per control
    # §56.0 line as fixed by BD-018.06 (docs/delivery/LOG_SCHEMA.md): outcome is a verdict string, inputs are named
    # b3: digests, policy is null (no admission decision); per-case detail rides in the extra `detail` field.
    ins = {p: "b3:" + d for p, d in sorted(digests.items())}
    ins["planning/tools/check_g_data_17.py"] = "b3:" + blake3(open(__file__, "rb").read())

    def line(stage, verdict, detail):
        return {"ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
                "run": "check_g_data_17", "bead": "BD-073.04", "journey": None, "stage": stage,
                "crate": None, "git_rev": rec["commit"], "inputs": ins, "outcome": verdict,
                "refusal": None, "colour": None, "grants": [], "policy": None,
                "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
                "elapsed_ms": round((time.monotonic() - T0) * 1000), "detail": detail}
    lines = [line("g-data-17/record-check/honest", "PASS" if not errs else "FAIL", {"errors": errs})]
    lines += [line("g-data-17/record-check/control", "PASS" if c["caught"] else "FAIL", c) for c in control_log]
    with open(opt("--log"), "x", encoding="utf-8") as f:
        f.write("".join(json.dumps(x, ensure_ascii=False, sort_keys=True) + "\n" for x in lines))
    print(f"log: {len(lines)} JSON lines -> {opt('--log')}")
print("ALL CHECKS PASS" if ok else "CHECKS FAILED")
sys.exit(0 if ok else 1)
