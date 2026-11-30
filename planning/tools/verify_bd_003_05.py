"""BD-003.05: verify the bead import script and graph at their committed hashes, run the §56.1 check and its plants.

Usage: python3 -I verify_bd_003_05.py --scratch <new dir> --out <new dir>

Steps: (1) the import script, bead map, exported graph and DAG checker are byte-equal to HEAD, and `import_beads.py
verify` prints VERIFY OK; (2) the §56.1 check prints ALL OK on the plan, and every negative control it names reports
`refused`; (3) a scratch plan copy with WP-41 added to WP-03's §55.1 "Draws on" cell fails `draws-on drift` (§55.2
row 3); (4) `import_beads.py import` on that copy, against an empty scratch workspace, refuses before writing. The
plan, `.beads/` and `docs/delivery/` are never written. --out receives each script's full stdout and log.jsonl (one
§56.0 line per check and per control, each naming the stdout digest it came from).
"""
import datetime
import json
import os
import re
import subprocess
import sys
import time

T0 = time.monotonic()
PLAN = "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
FILES = ["docs/delivery/import_beads.py", "docs/delivery/bead_map.tsv", "docs/delivery/beads_graph.json",
         "planning/tools/check_beads_dag.py"]
DRIFT_OLD = "| G-ID-01, G-ID-06 | WP-02, WP-05, WP-08 |"
DRIFT_NEW = "| G-ID-01, G-ID-06 | WP-02, WP-05, WP-08, WP-41 |"


def opt(name):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else None


def run(args, data=None):
    p = subprocess.run(args, input=data, capture_output=True, timeout=900,
                       stdin=None if data is not None else subprocess.DEVNULL)
    return p.returncode, p.stdout + p.stderr


def b3(data):
    return "b3:" + run(["b3sum", "--no-names"], data=data)[1].decode().strip()


if not opt("--scratch") or not opt("--out"):
    sys.exit(__doc__)
scratch, out = opt("--scratch"), opt("--out")
os.makedirs(scratch, exist_ok=False)
os.makedirs(out, exist_ok=False)
head = run(["git", "rev-parse", "HEAD"])[1].decode().strip()
cases = []  # (stage, ok, detail, stdout name)
outputs = {}


def keep(name, rc, data):
    with open(os.path.join(out, name), "xb") as f:
        f.write(data)
    outputs[name] = b3(data)
    return rc, data.decode(errors="replace")


# (1) committed hashes and import_beads.py verify
for path in FILES:
    work = open(path, "rb").read()
    rc, at_head = run(["git", "show", f"HEAD:{path}"])
    last = run(["git", "log", "-1", "--format=%H", "--", path])[1].decode().strip()
    cases.append((f"dag/hash/{path}", rc == 0 and work == at_head,
                  {"blake3": b3(work), "equals_head": rc == 0 and work == at_head, "last_commit": last}, None))
rc, text = keep("import_beads_verify.out", *run(["python3", "-I", FILES[0], "verify", PLAN]))
cases.append(("dag/import-verify", rc == 0 and "VERIFY OK" in text,
              {"exit": rc, "line": next((l for l in text.splitlines() if l.startswith("VERIFY")), None)},
              "import_beads_verify.out"))

# (2) §56.1 check and its named negative controls
rc, text = keep("check_beads_dag.out", *run(["python3", "-I", FILES[3], PLAN]))
cases.append(("dag/check", rc == 0 and text.rstrip().endswith("ALL OK"), {"exit": rc}, "check_beads_dag.out"))
section, controls = None, 0
for line in text.splitlines():
    m = re.match(r"^(R[0-9 and R]+) negative controls:$", line)
    if m:
        section = m.group(1).replace(" and ", "").replace(" ", "")
        continue
    if section and line.startswith("  "):
        name = re.split(r": |\s->\s", line.strip(), maxsplit=1)[0]
        controls += 1
        cases.append((f"dag/{section}/{name}", line.rstrip().endswith("-> refused"), {"line": line.strip()[:300]},
                      "check_beads_dag.out"))
    elif section and not line.startswith("  "):
        section = None
cases.append(("dag/controls-found", controls >= 33, {"controls": controls}, "check_beads_dag.out"))

# (3) planted draws-on drift on a scratch copy of the plan
plan = open(PLAN, encoding="utf-8").read()
drift = os.path.join(scratch, "plan_drift.md")
with open(drift, "x", encoding="utf-8") as f:
    f.write(plan.replace(DRIFT_OLD, DRIFT_NEW) if plan.count(DRIFT_OLD) == 1 else "")
rc, text = keep("check_beads_dag_drift.out", *run(["python3", "-I", FILES[3], drift]))
cases.append(("dag/draws-on-drift/planted", plan.count(DRIFT_OLD) == 1 and rc != 0 and "FAIL draws-on drift" in text,
              {"exit": rc, "planted": "WP-03 Draws on + WP-41"}, "check_beads_dag_drift.out"))
cases.append(("dag/draws-on-drift/honest", "draws-on mismatches" in open(os.path.join(out, "check_beads_dag.out"))
              .read() and "FAIL draws-on drift" not in open(os.path.join(out, "check_beads_dag.out")).read(),
              {"source": "check_beads_dag.out"}, "check_beads_dag.out"))

# (4) import refuses on a failing graph check, against an empty scratch workspace
ws = os.path.join(scratch, "ws")
os.makedirs(ws)
rc, text = keep("import_refusal.out", *run(["python3", "-I", FILES[0], "import", drift, "--workspace", ws]))
cases.append(("dag/import-refuses-failing-graph", rc != 0 and text.startswith("refusing to import") and
              not os.listdir(ws), {"exit": rc, "workspace_untouched": not os.listdir(ws)}, "import_refusal.out"))

ins = {p: b3(open(p, "rb").read()) for p in FILES + [PLAN, "planning/tools/verify_bd_003_05.py"]}
lines, ok = [], True
for stage, good, detail, src in cases:
    ok &= good
    if not good:
        print(f"FAIL {stage}: {detail}")
    lines.append({"ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
                  "run": "verify_bd_003_05", "bead": "BD-003.05", "journey": None, "stage": stage, "crate": None,
                  "git_rev": head, "inputs": dict(ins, **({f"stdout:{src}": outputs[src]} if src else {})),
                  "outcome": "PASS" if good else "FAIL", "refusal": None, "colour": None, "grants": [],
                  "policy": None, "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
                  "elapsed_ms": round((time.monotonic() - T0) * 1000), "detail": detail})
with open(os.path.join(out, "log.jsonl"), "x", encoding="utf-8") as f:
    f.write("".join(json.dumps(x, ensure_ascii=False, sort_keys=True) + "\n" for x in lines))
print(f"{sum(1 for c in cases if c[1])}/{len(cases)} PASS ({controls} named controls); log -> {out}/log.jsonl")
print("ALL CHECKS PASS" if ok else "CHECKS FAILED")
sys.exit(0 if ok else 1)
