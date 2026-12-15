"""Append a local notebook check to the §56.0 log. No scientific admissions."""
from datetime import datetime, timezone
import json
from pathlib import Path
from subprocess import check_output
from time import monotonic

ROOT = Path(__file__).resolve().parents[2]
LOG = ROOT/"docs/delivery/FW-61/log.jsonl"


def record_check(script, bead, name, start, status, files, **counts):
    files = set(files) | {Path(script).resolve(), Path(__file__).resolve()}
    paths = sorted(str(p.relative_to(ROOT)) for p in files if p.exists())
    raw = check_output(["b3sum", "--num-threads", "1", "--no-names", *paths], cwd=ROOT, text=True, timeout=15)
    ts = datetime.now(timezone.utc).isoformat(timespec="seconds").replace("+00:00","Z")
    record = dict(ts=ts, run=name+"-"+ts, bead="BD-554", journey=None,
                  stage=bead+"/"+name, crate=None,
                  git_rev=check_output(["git","rev-parse","HEAD"], cwd=ROOT, text=True, timeout=5).strip(),
                  inputs={p:"b3:"+d for p,d in zip(paths,raw.splitlines(),strict=True)},
                  outcome="FAIL" if status else "PASS", refusal=None, colour=None, grants=[], policy=None,
                  budget=dict(cores=1, wall_s=60, rss_mib=512), elapsed_ms=int((monotonic()-start)*1000),
                  detail=dict(fw_bead=bead, command="python3 -IB "+str(Path(script).resolve().relative_to(ROOT)),
                              exit_code=status, **counts))
    LOG.parent.mkdir(exist_ok=True)
    with LOG.open("a") as out:
        out.write(json.dumps(record, sort_keys=True)+"\n")
