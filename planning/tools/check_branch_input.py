"""Branch-input record check (BD-073.05; plan §34.2 D-003, §34.4).

Usage: python3 -I check_branch_input.py <record.toml> --scratch <new dir> [--log <new.jsonl>]

Record check: the record cites the G-DATA-17 record and both search reports by BLAKE3, each resolving at the cited
commit; each report digest equals the G-DATA-17 artefact's; its counts equal the G-DATA-17 values; its candidate
counts and licence tallies equal the reports' hit tables; its scope says the outcomes are not admitted data.
No-branch rule: no key names a branch, choice, proposal, recommendation or decision, and no string value names a
§34.2 state. No-admission rule: the git tree of data/chemdb is the same at the record's baseline commit and at the
BD-073 close-out commit (absent at both is the same). Controls: two planted branch-naming copies of the record (one by key, one
by value) must fail the no-branch rule; a planted commit writing a hit into data/chemdb, made with plumbing in a
shared no-checkout clone under --scratch, must fail the no-admission rule. The honest cases must pass. The filed
record, reports and repository are never altered; the clone is left in place.
"""
import collections
import copy
import datetime
import json
import os
import re
import subprocess
import sys
import time
import tomllib

T0 = time.monotonic()
# The search must have admitted no hits. Later, independently reviewed corpus
# commits (BD-056, FW-50) are outside this interval. Refuse a different filing.
SEARCH_END = "f67a6f608109e3fa15793bffb06ba1d1a06312d5"
FILING = "docs/delivery/G-DATA-17_BRANCH_INPUT.toml"
STATE_PHRASES = ("series found", "lab funded", "no lab", "freeze", "slip")
BRANCH_KEY = re.compile(r"branch|choice|chosen|choose|propos|recommend|decision", re.I)
COUNTS = (("pu_series", "a", "series_meeting_target"), ("pcm_composites", "b", "cc_by_meeting_all"))


def opt(name):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else None


def run(args, env=None, data=None):
    p = subprocess.run(args, input=data, capture_output=True, timeout=120, env=env,
                       stdin=None if data is not None else subprocess.DEVNULL)
    return p.returncode, p.stdout


def git(repo, *args, env=None, data=None):
    return run(["git", "-C", repo, *args], env=env, data=data)


def at_commit(commit, path, repo="."):
    rc, out = git(repo, "show", f"{commit}:{path}")
    return out if rc == 0 else None


def blake3(data):
    return run(["b3sum", "--no-names"], data=data)[1].decode().strip()


def hits(text):
    """Rows of a report's hit table, keyed by header (same parser as check_g_data_17.py)."""
    rows = [ln for ln in text.splitlines() if ln.startswith("| ")]
    head = next((r for r in rows if r.startswith("| DOI |")), None)
    if head is None:
        return []
    cols = [c.strip() for c in head.strip().strip("|").split("|")]
    return [dict(zip(cols, [c.strip() for c in r.strip().strip("|").split("|")])) for r in rows
            if r[2:].startswith("10.")]


def tally(text):
    return dict(sorted(collections.Counter(next(v for k, v in h.items() if k.startswith("Licence"))
                                           for h in hits(text)).items()))


def walk(obj, path=""):
    if isinstance(obj, dict):
        for k, v in obj.items():
            yield f"{path}{k}", k, v
            yield from walk(v, f"{path}{k}.")
    elif isinstance(obj, list):
        for i, v in enumerate(obj):
            yield from walk(v, f"{path}{i}.")


def no_branch(rec):
    errs = []
    for where, key, value in walk(rec):
        if BRANCH_KEY.search(key):
            errs.append(f"names a branch: key {where}")
        if isinstance(value, str) and any(p in value.lower() for p in STATE_PHRASES):
            errs.append(f"names a §34.2 state: {where} = {value!r}")
    return errs


def chemdb_tree(repo, commit):
    rc, out = git(repo, "ls-tree", "-z", commit, "--", "data/chemdb")
    if rc:
        sys.exit(f"cannot read data/chemdb tree at {commit}")
    return out.split()[2].decode() if out else "absent"


def no_admission(repo, first, last):
    if git(repo, "merge-base", "--is-ancestor", first, last)[0]:
        sys.exit(f"invalid search interval {first}..{last}")
    a, b = chemdb_tree(repo, first), chemdb_tree(repo, last)
    return [] if a == b else [f"data/chemdb tree changed: {a} at {first[:10]} -> {b} at {last[:10]}"]


def check_record(rec):
    errs = [f"record lacks {k}" for k in ("schema", "bead", "for_bead", "date", "scope", "admission_baseline_commit",
                                          "gate_record", "pu_series", "pcm_composites") if k not in rec]
    if errs:
        return errs, {}
    if "not admitted" not in rec["scope"]:
        errs.append("scope does not say the outcomes are not admitted data")
    gate, digests, g = rec["gate_record"], {}, None
    gtext = at_commit(gate["commit"], gate["path"])
    if gtext is None or blake3(gtext) != gate["blake3"]:
        errs.append("gate record digest does not resolve")
    else:
        digests[gate["path"]] = gate["blake3"]
        g = tomllib.loads(gtext.decode())
    for sec, search, count_key in COUNTS:
        s = rec[sec]
        rep = s.get("report", {})
        text = at_commit(gate["commit"], rep.get("path", ""))
        if text is None or blake3(text) != rep.get("blake3"):
            errs.append(f"{sec}: report digest does not resolve")
            continue
        digests[rep["path"]] = rep["blake3"]
        text = text.decode()
        if g is not None:
            art = next((a for a in g["artefact"] if a["search"] == search), {})
            if art.get("blake3") != rep["blake3"]:
                errs.append(f"{sec}: report digest differs from the G-DATA-17 artefact's")
            if s.get(count_key) != g["value"][search].get(count_key):
                errs.append(f"{sec}: {count_key} {s.get(count_key)} differs from G-DATA-17's "
                            f"{g['value'][search].get(count_key)}")
        if s.get("candidates") != len(hits(text)):
            errs.append(f"{sec}: candidates {s.get('candidates')} differs from the report's {len(hits(text))} hits")
        if s.get("licences") != tally(text):
            errs.append(f"{sec}: licence tally {s.get('licences')} differs from the report's {tally(text)}")
    return errs + no_branch(rec), digests


def plant_chemdb_commit(scratch, repo):
    """A shared no-checkout clone and one child of the search endpoint that adds data/chemdb/planted-hit.toml.
    Objects go to the clone's own store; the source repository is read only."""
    os.makedirs(scratch, exist_ok=False)
    clone = os.path.join(scratch, "clone")
    rc, _ = run(["git", "clone", "-q", "--shared", "--no-checkout", repo, clone])
    if rc:
        sys.exit("cannot make the scratch clone")
    env = dict(os.environ, GIT_INDEX_FILE=os.path.join(scratch, "index"), GIT_AUTHOR_NAME="planted control",
               GIT_AUTHOR_EMAIL="planted@invalid", GIT_COMMITTER_NAME="planted control",
               GIT_COMMITTER_EMAIL="planted@invalid")
    blob = git(clone, "hash-object", "-w", "--stdin", env=env,
               data=b'doi = "10.3390/polym11050825"  # planted: a search hit written as data\n')[1].decode().strip()
    if git(clone, "read-tree", SEARCH_END, env=env)[0]:
        sys.exit("cannot seed the planted control from BD-073")
    if git(clone, "update-index", "--add", "--cacheinfo", f"100644,{blob},data/chemdb/planted-hit.toml", env=env)[0]:
        sys.exit("cannot plant the search hit")
    tree = git(clone, "write-tree", env=env)[1].decode().strip()
    commit = git(clone, "commit-tree", tree, "-p", SEARCH_END, "-m", "planted: hit into data/chemdb", env=env)[1]
    planted = commit.decode().strip()
    if not planted or not blob or git(clone, "rev-parse", f"{planted}:data/chemdb/planted-hit.toml")[1].decode().strip() != blob:
        sys.exit("cannot verify planted search hit")
    return clone, planted


if len(sys.argv) < 2 or not opt("--scratch"):
    sys.exit(__doc__)
path = sys.argv[1]
raw = open(path, "rb").read()
rec = tomllib.loads(raw.decode())
head = git(".", "rev-parse", "HEAD")[1].decode().strip()
cases = []  # (stage, expected, observed, errors)

errs, digests = check_record(rec)
if git(".", "merge-base", "--is-ancestor", SEARCH_END, head)[0] or raw != at_commit(SEARCH_END, FILING):
    errs.append(f"expected the original {FILING} at BD-073 close-out {SEARCH_END} in this history")
cases.append(("g-data-17/branch-input", "pass", "pass" if not errs else "fail", errs))

plant_key = copy.deepcopy(rec)
plant_key["pu_series"]["recommended_state"] = "see BD-123"
plant_value = copy.deepcopy(rec)
plant_value["pu_series"]["note"] = "zero series found and no lab funded, so freeze the network rows"
for tag, planted in (("key", plant_key), ("value", plant_value)):
    e = no_branch(planted)
    cases.append((f"g-data-17/branch-input/no-branch/planted-{tag}", "fail", "fail" if e else "pass", e))
e = no_branch(rec)
cases.append(("g-data-17/branch-input/no-branch/honest", "pass", "fail" if e else "pass", e))

clone, planted_commit = plant_chemdb_commit(opt("--scratch"), os.path.abspath("."))
e = no_admission(clone, rec["admission_baseline_commit"], planted_commit)
cases.append(("g-data-17/branch-input/no-admission/planted", "fail", "fail" if e else "pass", e))
e = no_admission(".", rec["admission_baseline_commit"], SEARCH_END)
cases.append(("g-data-17/branch-input/no-admission/honest", "pass", "fail" if e else "pass", e))

ins = {p: "b3:" + d for p, d in sorted(digests.items())}
ins[path] = "b3:" + blake3(raw)
ins["search_end"] = "b3:" + blake3(SEARCH_END.encode())
ins["planning/tools/check_branch_input.py"] = "b3:" + blake3(open(__file__, "rb").read())
ok = True
for stage, want, got, e in cases:
    good = want == got
    ok &= good
    print(f"{stage}: expected {want}, observed {got} -> {'ok' if good else 'WRONG'}"
          + (f" ({e[0]}; {len(e)} error(s))" if e else ""))
    if not good:
        print(f"  inputs: {json.dumps(ins, sort_keys=True)}")
print(f"record digest: {ins[path]}")

if opt("--log"):  # §56.0 lines (docs/delivery/LOG_SCHEMA.md); policy null: no §7.2 A10 admission decision
    def line(stage, verdict, detail):
        return {"ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
                "run": "check_branch_input", "bead": "BD-073.05", "journey": None, "stage": stage, "crate": None,
                "git_rev": head, "inputs": ins, "outcome": verdict, "refusal": None, "colour": None, "grants": [],
                "policy": None, "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
                "elapsed_ms": round((time.monotonic() - T0) * 1000), "detail": detail}
    lines = [line(s, "PASS" if w == g else "FAIL", {"expected": w, "observed": g, "errors": e})
             for s, w, g, e in cases]
    with open(opt("--log"), "x", encoding="utf-8") as f:
        f.write("".join(json.dumps(x, ensure_ascii=False, sort_keys=True) + "\n" for x in lines))
    print(f"log: {len(lines)} JSON lines -> {opt('--log')}")
print("ALL CHECKS PASS" if ok else "CHECKS FAILED")
sys.exit(0 if ok else 1)
