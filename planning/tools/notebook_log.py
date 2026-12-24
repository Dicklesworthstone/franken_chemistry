"""Append a local notebook check to the §56.0 log. No scientific admissions."""
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
from shlex import join
from subprocess import check_output
from time import monotonic

ROOT = Path(__file__).resolve().parents[2]
LOG = ROOT/"docs/delivery/FW-61/log.jsonl"
_HEX40 = re.compile(r"^[0-9a-f]{40}$")


def _resolve_git_rev(revision=None):
    if revision:
        return revision
    env_rev = os.getenv("FCHEM_GIT_REV")
    if env_rev is not None:
        if not _HEX40.fullmatch(env_rev):
            raise ValueError(f"FCHEM_GIT_REV must be a 40-hex commit SHA, got {env_rev!r}")
        return env_rev
    return check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True, timeout=5).strip()


def record_check(script, bead, name, start, status, files, *, log=None, arguments=(), revision=None,
                 default_log=LOG, plan_bead="BD-554", emit_log=False, **counts):
    files = set(files) | {Path(script).resolve(), Path(__file__).resolve()}
    paths = sorted(str(p.relative_to(ROOT)) for p in files if p.exists())
    raw = check_output(["b3sum", "--num-threads", "1", "--no-names", *paths], cwd=ROOT, text=True, timeout=15)
    ts = datetime.now(timezone.utc).isoformat(timespec="seconds").replace("+00:00","Z")
    record = dict(ts=ts, run=name+"-"+ts, bead=plan_bead, journey=None,
                  stage=bead+"/"+name, crate=None,
                  git_rev=_resolve_git_rev(revision),
                  inputs={p:"b3:"+d for p,d in zip(paths,raw.splitlines(),strict=True)},
                  outcome="FAIL" if status else "PASS", refusal=None, colour=None, grants=[], policy=None,
                  budget=dict(cores=1, wall_s=60, rss_mib=512), elapsed_ms=int((monotonic()-start)*1000),
                  detail=dict(fw_bead=bead, command=join(["python3", "-IB", str(Path(script).resolve().relative_to(ROOT)), *arguments]),
                              exit_code=status, **counts))
    if emit_log:
        print(json.dumps(record, sort_keys=True))
        return
    if log is None:
        default_log.parent.mkdir(exist_ok=True)
    with (default_log if log is None else log).open("a" if log is None else "x", encoding="utf-8") as out:
        out.write(json.dumps(record, sort_keys=True)+"\n")
