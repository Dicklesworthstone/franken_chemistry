"""BD-073.06 close-out: re-check each Done-when clause of BD-073 and write one §56.0 line per item.

Usage: python3 -I closeout_bd_073.py --scratch <new dir> --log <new.jsonl>

Items: both reports filed by month 2 (the filing commit's date against the repository's first commit); every hit
carries a licence and a 64-hex hash and G-DATA-17 cites both reports (check_g_data_17.py, honest record and its
eight controls); packaged as the month-3 branch input (check_branch_input.py and its controls); BD-073.01-.05
closed with a close reason. A failing item prints the child it belongs to, and the script exits non-zero.
"""
import datetime
import json
import os
import subprocess
import sys
import time

T0 = time.monotonic()
FILING = "6f6a4c8dbce124bbd7fe59897b2e5f0c5d288536"
CHILDREN = {f"fc-bd-073-kxo.{i}": f"BD-073.0{i}" for i in range(1, 6)}


def opt(name):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else None


def run(args, env=None):
    p = subprocess.run(args, capture_output=True, stdin=subprocess.DEVNULL, timeout=600, env=env)
    return p.returncode, p.stdout.decode()


def b3(path):
    return "b3:" + run(["b3sum", "--no-names", path])[1].strip()


def months_after(start, end):
    return (end.year - start.year) * 12 + end.month - start.month - (end.day < start.day)


if not opt("--scratch") or not opt("--log"):
    sys.exit(__doc__)
head = run(["git", "rev-parse", "HEAD"])[1].strip()
first = run(["git", "rev-list", "--max-parents=0", "HEAD"])[1].split()[0]
date = lambda c: datetime.date.fromisoformat(run(["git", "log", "-1", "--format=%ad", "--date=short", c])[1].strip())
items = []  # (stage, child, ok, detail)

start, filed = date(first), date(FILING)
m = months_after(start, filed)
items.append(("bd-073/reports-filed-by-month-2", "BD-073.01, BD-073.02", m < 2,
              {"first_commit": first, "start": str(start), "filing_commit": FILING, "filed": str(filed),
               "whole_months_after_start": m}))

args = ["python3", "-I", "planning/tools/check_g_data_17.py", "docs/delivery/G-DATA-17.toml"]
if os.path.isdir("cache/raw/licence-evidence/searches"):  # the Crossref records the hit hashes bind
    args += ["--evidence-dir", "cache/raw/licence-evidence/searches"]
rc, out = run(args)
tail = [ln for ln in out.splitlines() if ln.startswith("check ")]
items.append(("bd-073/licences-hashes-and-g-data-17-citation", "BD-073.03, BD-073.04", rc == 0,
              {"command": " ".join(args), "exit": rc, "lines": tail}))

rc, out = run(["python3", "-I", "planning/tools/check_branch_input.py", "docs/delivery/G-DATA-17_BRANCH_INPUT.toml",
               "--scratch", opt("--scratch")])
items.append(("bd-073/branch-input", "BD-073.05", rc == 0,
              {"exit": rc, "lines": [ln for ln in out.splitlines() if ln.startswith("g-data-17/")]}))

rc, out = run(["br", "list", "--json", "--all", "--lock-timeout", "60000"], env=dict(os.environ, RUST_LOG="error"))
rows = {i["id"]: i for i in (lambda d: d.get("issues", d) if isinstance(d, dict) else d)(json.loads(out))}
state = {ref: (rows.get(bid, {}).get("status"), bool((rows.get(bid, {}).get("close_reason") or "").strip()))
         for bid, ref in CHILDREN.items()}
items.append(("bd-073/children-closed", ", ".join(r for r, (s, why) in state.items() if not (s == "closed" and why))
              or "none", all(s == "closed" and why for s, why in state.values()),
              {ref: {"status": s, "close_reason": why} for ref, (s, why) in state.items()}))

ins = {p: b3(p) for p in ("docs/delivery/BD-014_CROSSLINKED_PU_SERIES.md", "docs/delivery/BD-015_PCM_COMPOSITE_DOIS.md",
                          "docs/delivery/G-DATA-17.toml", "docs/delivery/G-DATA-17_BRANCH_INPUT.toml",
                          "planning/tools/closeout_bd_073.py")}
lines = []
for stage, child, ok, detail in items:
    print(f"{stage}: {'PASS' if ok else 'FAIL (child ' + child + ')'}")
    lines.append({"ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
                  "run": "closeout_bd_073", "bead": "BD-073.06", "journey": None, "stage": stage, "crate": None,
                  "git_rev": head, "inputs": ins, "outcome": "PASS" if ok else "FAIL", "refusal": None,
                  "colour": None, "grants": [], "policy": None, "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
                  "elapsed_ms": round((time.monotonic() - T0) * 1000), "detail": dict(detail, child=child)})
with open(opt("--log"), "x", encoding="utf-8") as f:
    f.write("".join(json.dumps(x, ensure_ascii=False, sort_keys=True) + "\n" for x in lines))
ok = all(i[2] for i in items)
print(f"log: {len(lines)} lines -> {opt('--log')}\n{'ALL ITEMS PASS' if ok else 'ITEMS FAILED'}")
sys.exit(0 if ok else 1)
