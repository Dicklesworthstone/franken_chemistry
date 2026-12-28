#!/usr/bin/env python3
"""Run the M0 gates at one revision and write the receipts `check-gates` reuses (BD-063.11; plan §49.3 rule 2).

    activate_gates.py run --out DIR [--gate ID]...     on a Linux worker, with FCHEM_GIT_REV set
    activate_gates.py record DIR/activation.json...    in a checkout that contains that revision; add --apply to write
    activate_gates.py --test

`run` takes each gate's planted and honest tests from the registry `fchem-liveness` prints, runs exactly those tests
under strace, and lets `fchem-liveness` judge the captures. Split the gates over several runs to stay under an hour.
It also stores the SHA-256 of every file a gate declares, because the tree it is given can hold uncommitted edits.
It times every `cargo test` (FW-75.01): each finished command adds a line to `DIR/timing.jsonl` at once, so a run that is
cut off still leaves its times. Set FCHEM_SUBMITTED_AT (RFC 3339, UTC) when submitting the job; a run on a worker cannot
see how long it queued. `gate_wall_s` includes compiling, so the first gate of a crate carries most of the build.
`record` writes `docs/delivery/BD-063/receipts/<gate>.json` and the gate's `gate_evidence` row, but only for a gate
whose every arm is live, whose traces are complete, and which read nothing outside its entry in
`registries/gate_inputs.toml`. The declared files must have been the revision's own, byte for byte. Digests come from
an export of the revision, so other edits in the checkout do not matter. Every other gate is listed with the reason and
keeps its old row.

A claim row needs receipts issued under its own key, so `record` also writes `receipts/<qoi>/<gate>.json` for each
implemented row and stores it `green`, but only when its whole battery earned receipts here and the two tests the row
cites for each gate ran and exercise that row's subject (plan §49.5: evidence about another subject is a proxy).
`check-chem-claims` then derives the state itself and fails if it differs.

What a receipt does NOT prove: that the plan's planted defects are the right ones, that the tests read nothing through
a call strace was not asked to report, or anything about another ISA or host class.
"""
from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RECEIPTS = "docs/delivery/BD-063/receipts"
CLAIMS = "fchem-claims.json"
BUNDLE = "G-RUNG-01"
SCHEMA = "fchem-gate-activation-v2"  # v2 adds times to v1; `record` reads both
READABLE = {"fchem-gate-activation-v1", SCHEMA}
# What a test in a crate that tests other crates exercises. A test elsewhere exercises its own crate.
SHARED = {
    "fchem-admit/tests/g_id_92.rs::g_id_92_no_batch_value_planted_renderings_fail": "formulation",
    "fchem-admit/tests/g_id_92.rs::g_id_92_no_batch_value_honest_conditional_renderings_pass": "formulation",
    "fchem-vv/tests/cgo_03.rs::cgo_03_planted_self_signed_ciaaw_record_or_misread_weight_fails": "elements",
    "fchem-vv/tests/cgo_03.rs::cgo_03_honest_ciaaw_pack_matches_a_second_transcription": "elements",
    "fchem-vv/tests/g_vv_103.rs::cg5_01_map_planted_a_crate_level_single_class_is_rejected": "elements",
    "fchem-vv/tests/g_vv_103.rs::cg5_01_map_honest_per_operation_rows_pass": "elements",
    "fchem-vv/tests/g_vv_103.rs::cg5_01_map_planted_one_class_for_formulation_is_rejected": "formulation",
    "fchem-vv/tests/g_vv_103.rs::cg5_01_map_honest_formulation_rows_pass": "formulation",
    "fchem-vv/tests/g_vv_103.rs::cg5_01_map_planted_one_class_for_molgraph_is_rejected": "molgraph",
    "fchem-vv/tests/g_vv_103.rs::cg5_01_map_honest_molgraph_rows_pass": "molgraph",
}
SPELLED = {"FAIL": "failed", "PASS": "passed"}  # `check-gates` reads the first form, `check-chem-claims` the second
FEATURES = {"fchem-vv": ["--features", "gauntlet"]}
RUNNER = "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER"
# The calls `xtask dsr-qualify` traces (TRACED_CALLS in xtask/src/dsr/qualify.rs), and those that start a process.
CALLS = "trace=openat,openat2,open,stat,lstat,newfstatat,readlinkat,readlink,chdir,fchdir,execve,?execveat,?statx,?clone,?clone3,?fork,?vfork"
SYSTEM = ("/usr/", "/lib/", "/lib64/", "/etc/", "/proc/", "/dev/", "/sys/", "/bin/", "/sbin/", "/run/", "/var/", "/tmp/")

LINE = re.compile(r"^(\d+)\s+(.*)$")
CALL = re.compile(r"^(\w+)\((.*)\)\s+=\s+(-?\d+)(?:<(.*?)>)?(?:\s+([A-Z]+)\b.*)?$")
STARTS = re.compile(r"^(\d+)\s+(?:<\.\.\. )?(?:clone3?|v?fork)\b.*\s=\s(\d+)$")
PATH_ARG = re.compile(r'^(?:(AT_FDCWD|\d+)(?:<(.*?)>)?,\s*)?"((?:[^"\\]|\\.)*)"')


class TraceError(Exception):
    """The trace cannot show what the test read."""


# Compile jobs of every cargo command. A worker job that reserves one build slot sets 1.
JOBS = os.environ.get("FCHEM_GATE_JOBS", "2")


def parse_trace(text: str, exe: str, cwd: str) -> dict[str, set[str]]:
    """Absolute paths by how they were used: `file` read, `dir` listed, `stat` inspected, `absent` looked for.

    Refuses a trace that does not start the test binary, or in which some process has no recorded end: what is missing
    from such a trace shows nothing.
    """
    used: dict[str, set[str]] = {"file": set(), "dir": set(), "stat": set(), "absent": set()}
    begun: dict[str, str] = {}
    where: dict[str, str] = {}
    pids, ended, started = set(), set(), False
    parent = {m[2]: m[1] for m in map(STARTS.match, text.splitlines()) if m}
    for raw in text.splitlines():
        m = LINE.match(raw)
        if not m:
            raise TraceError(f"unreadable line: {raw[:120]}")
        pid, rest = m.groups()
        if not pids:
            where[pid] = cwd
        elif pid not in pids and where.get(parent.get(pid)):
            where[pid] = where[parent[pid]]  # a new process starts in its parent's directory
        pids.add(pid)
        if rest.startswith("+++ "):
            ended.add(pid)
            continue
        if rest.startswith("--- "):
            continue
        if rest.endswith("<unfinished ...>"):
            begun[pid] = rest[: -len("<unfinished ...>")].rstrip()
            continue
        r = re.match(r"^<\.\.\. \w+ resumed>(.*)$", rest)
        if r:
            if pid not in begun:
                raise TraceError(f"a call resumed that never began: {raw[:120]}")
            rest = begun.pop(pid) + r[1]
        c = CALL.match(rest)
        if not c:
            if rest.endswith("= ?"):  # the process ended inside the call
                continue
            raise TraceError(f"unreadable call: {raw[:160]}")
        name, args, ret, fd_path, errno = c.groups()
        if name == "fchdir":
            to = re.match(r"^\d+<(.*)>$", args)
            if to and ret == "0":
                where[pid] = to[1]
            continue
        a = PATH_ARG.match(args)
        if not a:
            continue  # a call on an open descriptor or a null path names nothing new
        base, base_path, path = a.groups()
        if base == "AT_FDCWD" and base_path:
            where[pid] = base_path  # strace names the process's directory; a later `readlink("x")` does not
        path = re.sub(r"\\([0-7]{1,3})", lambda o: chr(int(o[1], 8)), path).replace('\\"', '"').replace("\\\\", "\\")
        if path == "" and base_path:
            continue  # AT_EMPTY_PATH: the descriptor itself, already recorded when it was opened
        if not path.startswith("/"):
            start = where.get(pid) if base in (None, "AT_FDCWD") else base_path
            if not start:
                raise TraceError(f"a relative path with no known directory: {raw[:160]}")
            path = f"{start}/{path}"
        path = os.path.normpath(path)
        ok = not ret.startswith("-")
        if name == "chdir":
            if ok:
                where[pid] = path
            continue
        if name in ("execve", "execveat") and ok and os.path.basename(path) == os.path.basename(exe):
            started = True
        if not ok:
            if errno in ("ENOENT", "ENOTDIR"):
                used["absent"].add(path)
            continue
        if name.startswith("open"):
            kind = "dir" if "O_DIRECTORY" in args else "file"
            # `/proc/self/fd/N` can lead to a pipe, which strace names `pipe:[inode]`: a channel, not a file.
            to_pipe = fd_path and re.fullmatch(r"pipe:\[\d+\]", fd_path)
            used[kind].update({path, path if to_pipe else fd_path or path})
        elif name in ("execve", "execveat"):
            used["file"].add(path)
        else:
            used["stat"].add(path)
    if not started:
        raise TraceError(f"the trace never starts {os.path.basename(exe)}")
    if pids - ended:
        raise TraceError(f"no recorded end for {len(pids - ended)} of {len(pids)} processes")
    return used


def compiled_from(dep_info: str, root: str) -> set[str]:
    """The sources rustc read to build a test binary, from the dependency file it writes beside the binary.

    A gate that only computes opens no file while it runs; these are then its whole observed input.
    """
    names = (line[:-1].replace("\\ ", " ") for line in dep_info.splitlines() if line.endswith(":") and line[0] not in "# ")
    found = {os.path.normpath(os.path.join(root, n)) for n in names}
    if not found:
        raise TraceError("the compiler's dependency file names no source")
    return found


def classify(used: dict[str, set[str]], root: str, built: set[str], homes: list[str]) -> dict[str, list[str]]:
    """Repository paths (a directory ends in `/`), and paths outside it that are neither system, tool nor build output.

    A `stat` of a directory is dropped: every canonicalized path inspects its own ancestors. So is a search for an
    enclosing Git repository that finds none: `.git` and `HEAD` both looked for, and both absent, in one directory.
    `built` is where Cargo writes: its target directory and, where a worker sets `build.build-dir`, its build directory.
    """
    no_repo = {os.path.dirname(p) for p in used["absent"] if os.path.basename(p) == ".git"}
    no_repo &= {os.path.dirname(p) for p in used["absent"] if os.path.basename(p) == "HEAD"}
    searched = {f"{d}/{name}" for d in no_repo for name in (".git", "HEAD")}
    inside, outside = set(), set()
    for kind, paths in used.items():
        for p in paths:
            if any((p + "/").startswith(b + "/") for b in built) or (kind == "absent" and p in searched):
                continue
            if p == root or p.startswith(root + "/"):
                is_dir = kind == "dir" or os.path.isdir(p)
                if kind == "stat" and is_dir:
                    continue
                inside.add((os.path.relpath(p, root) + ("/" if is_dir else "")))
            elif not (p + "/").startswith(SYSTEM + tuple(h.rstrip("/") + "/" for h in homes)):
                if kind in ("file", "dir"):
                    outside.add(p)
    return {"reads": sorted(inside), "outside": sorted(outside)}


def registry(lines: list[str]) -> dict[str, list[dict]]:
    """Each gate's arms, from the listing `fchem-liveness` prints."""
    arms: dict[str, list[dict]] = {}
    for r in map(json.loads, lines):
        if r["stage"] == "registry/list":
            tests = [t for t in (r["planted_test"], r["honest_test"]) if t]
            arms.setdefault(r["gate"], []).append({"arm": r["arm"], "planted": r["planted_test"], "tests": tests})
    return arms


def split_test(locator: str) -> tuple[str, str, str]:
    """`crate/tests/x.rs::a::b` → (crate, cargo target flag, libtest name)."""
    file, name = locator.split("::", 1)
    crate, rel = file.split("/", 1)
    return crate, ("--lib" if rel.startswith("src/") else f"--test={pathlib.PurePath(rel).stem}"), name


def liveness(captures: list[pathlib.Path]) -> list[str]:
    cmd = ["cargo", "run", "--quiet", "--locked", "-j", JOBS, "-p", "fchem-vv", *FEATURES["fchem-vv"],
           "--bin", "fchem-liveness", "--", *map(str, captures)]
    p = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    if p.returncode not in (0, 1, 3):  # 1 and 3 report gates that are red or did not run, M1 gates included
        sys.exit(f"fchem-liveness exited {p.returncode}: {p.stderr[-2000:]}")
    return [line for line in p.stdout.splitlines() if line.startswith("{")]


def test_env(env: dict[str, str]) -> dict[str, str]:
    """The environment of one test binary: an empty home, so it cannot read the worker's own Git or shell settings.

    Cargo itself keeps the real home, because a worker's `cargo` can be a wrapper that runs `$HOME/.cargo/bin/cargo`.
    A test that starts `cargo` would meet the same wrapper, so the toolchain Cargo reports in `CARGO` comes first on PATH.
    """
    env = dict(env)
    home, tools = env.pop("FCHEM_TEST_HOME"), str(pathlib.PurePath(env["CARGO"]).parent)
    return {**env, "HOME": home, "PATH": f"{tools}:{env['PATH']}"}


def trace_one(argv: list[str]) -> None:
    """Cargo's test runner: start one test binary under strace."""
    out = pathlib.Path(os.environ["FCHEM_TRACE_DIR"]) / f"{pathlib.Path(argv[0]).name}.trace"
    note = {"exe": argv[0], "cwd": os.getcwd()}
    out.with_suffix(".json").write_text(json.dumps(note), encoding="utf-8")
    os.execvpe("strace", ["strace", "-f", "-y", "-o", str(out), "-e", CALLS, "--", *argv], test_env(dict(os.environ)))


def declared(text: str) -> set[str]:
    """The paths in the text of `registries/gate_inputs.toml`. A worker's Python may be too old to have `tomllib`."""
    return set(re.findall(r'^\s*"[a-z]+:([^"]+)",?\s*$', text, re.M))


def declared_files(root: pathlib.Path) -> dict[str, str]:
    """The SHA-256 of every file that some gate declares, by path."""
    files: set[pathlib.Path] = set()
    for rel in declared((root / "registries/gate_inputs.toml").read_text(encoding="utf-8")):
        files.update((root / rel).rglob("*") if rel.endswith("/") else [root / rel])
    return {f.relative_to(root).as_posix(): hashlib.sha256(f.read_bytes()).hexdigest() for f in files if f.is_file()}


def other_bytes(seen: dict[str, str], own: dict[str, str], covers) -> list[str]:
    """The declared files that a run saw with other bytes than the revision's own, or that only one of them has."""
    return sorted(p for p in seen.keys() | own.keys() if covers(p) and seen.get(p) != own.get(p))


def utc_now() -> str:
    return datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def timed(cmd: list[str], cwd: pathlib.Path = ROOT, env: dict | None = None) -> tuple[subprocess.CompletedProcess, dict]:
    """Run a cargo command and time it. `build_s` is what cargo itself reports for compiling, or None."""
    started, t0 = utc_now(), time.monotonic()
    p = subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    wall = round(time.monotonic() - t0, 3)
    built = re.search(r"^\s*Finished .* in (?:(\d+)m )?([\d.]+)s$", p.stdout, re.M)
    return p, {"started_at": started, "ended_at": utc_now(), "wall_s": wall, "exit": p.returncode,
               "build_s": round(int(built[1] or 0) * 60 + float(built[2]), 3) if built else None,
               "argv_sha256": hashlib.sha256("\0".join(cmd).encode()).hexdigest()}


def queue_wait(submitted: str | None, started: str) -> dict:
    """Seconds from submitting the job to the start of the run on the worker, which includes copying the tree."""
    if not submitted:
        return {"queue_wait_s": None, "queue_wait_reason": "FCHEM_SUBMITTED_AT was not set"}
    at = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00"))
    wait = round((at(started) - at(submitted)).total_seconds(), 3)
    if wait < 0:
        return {"queue_wait_s": None, "queue_wait_reason": f"the clocks disagree by at least {-wait} s"}
    return {"queue_wait_s": wait, "queue_wait_reason": None}


def refresh_time(gates: dict[str, dict]) -> dict:
    """p, the time to run these gates: one after another, and at best with every gate on its own worker."""
    walls = [g["gate_wall_s"] for g in gates.values()]
    return {"p_serial_s": round(sum(walls), 3), "p_parallel_lower_s": max(walls, default=0.0)}


def bad_times(gates: dict[str, dict], timing: dict, node: str) -> list[str]:
    """What is wrong with the times. A worker's name must not appear in them."""
    bad = []
    for gate, g in gates.items():
        for t in g["commands"]:
            if not t["wall_s"] >= 0 or (t["build_s"] is not None and not t["build_s"] >= 0):
                bad.append(f"{gate}: a negative time")
        if g["gate_wall_s"] != round(sum(t["wall_s"] for t in g["commands"]), 3):
            bad.append(f"{gate}: gate_wall_s is not the sum of its commands")
    if timing["p_parallel_lower_s"] > timing["p_serial_s"]:
        bad.append("p_parallel_lower_s exceeds p_serial_s")
    text = json.dumps([timing, [g["commands"] for g in gates.values()]])
    if re.search(r'"\w*(?:host|node|worker)\w*":', text) or (node and re.search(rf"\b{re.escape(node)}\b", text)):
        bad.append("a worker is named")
    return bad


def timing_line(gate: str, crate: str, rev: str, run_id: str, t: dict) -> str:
    """One log line of plan section 56.0 for one timed command."""
    return json.dumps({
        "ts": t["started_at"], "run": run_id, "bead": "BD-063.11", "journey": None, "stage": f"FW-75.01/timing/{gate}",
        "crate": crate, "git_rev": rev, "inputs": [], "outcome": "FAIL" if t["exit"] else "PASS", "refusal": None,
        "colour": None, "grants": [], "policy": None, "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 2},
        "elapsed_ms": round(t["wall_s"] * 1000), "detail": {"fw_bead": "FW-75.01", **t},
    }) + "\n"


def run(out: pathlib.Path, only: list[str]) -> int:
    began = utc_now()
    rev = os.environ.get("FCHEM_GIT_REV", "")
    if not re.fullmatch(r"[0-9a-f]{40}", rev) or sys.platform != "linux":
        sys.exit("run needs FCHEM_GIT_REV (40 lowercase hex) and a Linux host")
    if not re.fullmatch(r"[1-8]", JOBS):
        sys.exit(f"FCHEM_GATE_JOBS is {JOBS!r}, not 1 to 8")
    print(f"compile jobs: {JOBS}", flush=True)
    claims = json.loads((ROOT / CLAIMS).read_text(encoding="utf-8"))
    batteries = [r["gate_battery"] for r in claims["rows"] if r["implementation_status"] == "implemented"]
    # G-WEDGE-00 is the exit: its entry holds measured rows and no arms.
    wanted = set(only) or (set(claims["gate_evidence"]) - {"G-WEDGE-00"}).union(*batteries)
    arms = registry(liveness([]))
    if wanted - set(arms):
        sys.exit(f"no registered arms for {sorted(wanted - set(arms))}")
    meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--no-deps", "--format-version=1"], cwd=ROOT))
    target = meta["target_directory"]
    built = {target, meta.get("build_directory", target)}
    scratch = pathlib.Path(target) / "gate-traces" / rev[:12]
    out.mkdir(parents=True, exist_ok=True)
    home = os.path.expanduser("~")
    homes = [os.environ.get("CARGO_HOME", f"{home}/.cargo"), os.environ.get("RUSTUP_HOME", f"{home}/.rustup")]
    empty_home = scratch / "home"
    empty_home.mkdir(parents=True, exist_ok=True)
    if any(empty_home.iterdir()):
        sys.exit(f"{empty_home} is not empty")
    gates, captures, before = {}, [], declared_files(ROOT)
    run_id = f"gate-refresh-{rev[:12]}-{began}"
    for gate in sorted(wanted):
        by_crate: dict[str, tuple[set[str], set[str]]] = {}
        for t in {t for a in arms[gate] for t in a["tests"]}:
            crate, flag, name = split_test(t)
            flags, names = by_crate.setdefault(crate, (set(), set()))
            flags.add(flag)
            names.add(name)
        reads, outside, problems, commands = set(), set(), [], []
        for crate, (flags, names) in sorted(by_crate.items()):
            traces = scratch / gate / crate
            traces.mkdir(parents=True, exist_ok=True)
            for old in traces.iterdir():
                old.rename(old.with_name(old.name + ".old"))  # a stale trace must not stand in for a missing one
            # `--lib` always runs: its header is what ties the integration-test sections to this crate.
            cmd = ["cargo", "test", "--locked", "-j", JOBS, "--no-fail-fast", "-p", crate, *FEATURES.get(crate, []),
                   *sorted(flags | {"--lib"}), "--", "--exact", *sorted(names)]
            env = {**os.environ, "FCHEM_TEST_HOME": str(empty_home), "CARGO_HOME": homes[0], "RUSTUP_HOME": homes[1],
                   "FCHEM_TRACE_DIR": str(traces),
                   RUNNER: f"{sys.executable} -I {pathlib.Path(__file__).resolve()} trace-one"}
            p, times = timed(cmd, cwd=ROOT, env=env)
            commands.append({"crate": crate, **times})
            with open(out / "timing.jsonl", "a", encoding="utf-8") as f:
                f.write(timing_line(gate, crate, rev, run_id, times))
            capture = out / f"{gate}.{crate}.txt"
            capture.write_text(p.stdout, encoding="utf-8")
            captures.append(capture)
            if p.returncode:
                problems.append(f"{crate}: cargo test exited {p.returncode}")
            if left := sorted(f.name for f in empty_home.iterdir()):  # the trace skips the build tree, this home included
                problems.append(f"{crate}: the tests' home is no longer empty: {left[:5]}")
            notes = sorted(traces.glob("*.json"))
            if len(notes) != len(flags | {"--lib"}):
                problems.append(f"{crate}: {len(notes)} traced binaries, expected {len(flags | {'--lib'})}")
            for note in notes:
                n = json.loads(note.read_text(encoding="utf-8"))
                try:
                    used = parse_trace(note.with_suffix(".trace").read_text(encoding="utf-8", errors="replace"), n["exe"], n["cwd"])
                    used["file"] |= compiled_from(pathlib.Path(n["exe"] + ".d").read_text(encoding="utf-8"), str(ROOT))
                    found = classify(used, str(ROOT), built, homes)
                except (OSError, TraceError) as e:
                    problems.append(f"{crate}: {note.stem}: {e}")
                    continue
                reads.update(found["reads"])
                outside.update(found["outside"])
        gates[gate] = {"arms": arms[gate], "reads": sorted(reads), "outside": sorted(outside), "problems": problems,
                       "commands": commands, "gate_wall_s": round(sum(t["wall_s"] for t in commands), 3)}
        print(f"{gate}: {len(reads)} repository paths read, {len(outside)} outside, {problems or 'no problems'}, "
              f"{gates[gate]['gate_wall_s']:.0f} s", flush=True)
    log = liveness(captures)
    (out / "liveness.jsonl").write_text("\n".join(log) + "\n", encoding="utf-8")
    for r in map(json.loads, log):
        kind, _, rest = r["stage"].partition("/")
        if kind == "liveness" and rest.startswith("gate/") and rest[5:] in gates:
            gates[rest[5:]]["state"] = r["state"]
    env = {"isa": os.uname().machine, "host_class": "rch-linux"}
    after = declared_files(ROOT)
    files = {p: before[p] if before.get(p) == after.get(p) else "changed during the run" for p in before.keys() | after.keys()}
    timing = {**refresh_time(gates), **queue_wait(os.environ.get("FCHEM_SUBMITTED_AT"), began)}
    if bad := bad_times(gates, timing, os.uname().nodename):  # the evidence stays valid without its times
        timing = {"not_recorded": bad}
        for g in gates.values():
            del g["commands"], g["gate_wall_s"]
    doc = {"schema": SCHEMA, "revision": rev, "date": datetime.date.today().isoformat(), "env": env, "files": files,
           "gates": gates, "timing": timing}
    (out / "activation.json").write_text(json.dumps(doc, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    live = sum(g.get("state") == "live" for g in gates.values())
    print(f"times: {json.dumps(timing)}")
    print(f"{live} of {len(gates)} gates live at {rev}")
    return 0 if live == len(gates) else 1


def why_not(gate: dict, covers) -> str | None:
    """The reason a gate gets no receipt, or None."""
    if gate.get("state") != "live":
        return f"not live: {gate.get('state')}"
    if gate["problems"]:
        return "; ".join(gate["problems"])
    if not gate["reads"]:
        return "the trace shows no repository read"
    if gate["outside"]:
        return "reads outside the repository: " + ", ".join(gate["outside"][:5])
    undeclared = [r for r in gate["reads"] if not covers(r)]
    if undeclared:
        return f"{len(undeclared)} undeclared: " + ", ".join(undeclared[:8])
    return None


def merge(docs: list[dict]) -> dict:
    """One activation from several `run --gate` parts: same revision and environment, no gate in two of them."""
    if docs[0]["schema"] not in READABLE:
        sys.exit(f"cannot read an activation of schema {docs[0]['schema']}")
    for d in docs[1:]:
        if any(d[k] != docs[0][k] for k in ("schema", "revision", "env")):
            sys.exit("the activations differ in schema, revision or environment")
    gates = [g for d in docs for g in d["gates"]]
    if len(gates) != len(set(gates)):
        sys.exit(f"in more than one activation: {sorted({g for g in gates if gates.count(g) > 1})}")
    return {**docs[0], "gates": {g: {**v, "date": d["date"], "files": d["files"]} for d in docs for g, v in d["gates"].items()}}


def tested_subject(locator: str) -> str | None:
    crate = locator.split("/", 1)[0]
    return SHARED.get(locator) if crate in ("fchem-admit", "fchem-vv") else crate.removeprefix("fchem-")


def row_receipts(
    text: str,
    bodies: dict[str, str],
    ran: dict[str, set[str]],
    *,
    ref_for=None,
) -> tuple[str, dict[str, str], dict[str, list[str]]]:
    """The claims text with each fully covered implemented row `green`, its receipts, and what the other rows lack."""
    written, lacking = {}, {}
    make_ref = ref_for or (lambda path, _body: f"receipt:{path}")
    for row in json.loads(text)["rows"]:
        if row["implementation_status"] != "implemented":
            continue
        qoi = row["qoi"]
        family, lacks = row["subject_family"], []
        for gate in sorted(row["gate_battery"]):
            cited = [row["gate_evidence"][gate][arm] for arm in ("planted", "honest")]
            if gate not in bodies:
                lacks.append(f"no receipt for {gate}")
            elif not set(cited) <= ran[gate]:
                lacks.append(f"{gate} did not run the tests it cites")
            elif {tested_subject(t) for t in cited} != {family}:
                lacks.append(f"{gate}'s tests do not exercise {family}")
        if lacks:
            lacking[qoi] = lacks
            continue
        for gate in row["gate_battery"]:
            path = f"{RECEIPTS}/{qoi}/{gate}.json"
            key = "/".join(row[k] for k in ("subject_family", "numerical_image", "qoi"))
            receipt = json.loads(bodies[gate])
            outcomes = {arm: SPELLED[o] for arm, o in receipt["outcomes"].items()}
            subject = {"tested_subject": family, "target_subject": family}
            body = json.dumps({**receipt, "row": key, "outcomes": outcomes, **subject}, indent=1) + "\n"
            written[path] = body
            row["gate_evidence"][gate]["last_run"] = make_ref(path, body)
        start = text.index(f'      "qoi": {json.dumps(qoi)},\n')
        end = text.index("\n    }", start)
        block = text[start:end]
        for field, value in (("gate_evidence", row["gate_evidence"]), ("gate", "green")):
            line = f'      "{field}": {json.dumps(value, ensure_ascii=False)},'
            block, n = re.subn(rf'^      "{field}": .*$', lambda _: line, block, flags=re.M)
            if n != 1:
                sys.exit(f"{CLAIMS}: row {qoi} is not in its usual form; not rewriting it")
        text = text[:start] + block + text[end:]
    return text, written, lacking


def prepare_record(
    tree: pathlib.Path,
    claims_text: str,
    doc: dict,
    rev: str,
    vi,
    *,
    ref_mode: str = "receipt",
) -> dict:
    """Pure preparation of candidate gate & claim-row receipts against `tree` (no checkout reads or writes).

    `ref_mode` is `"receipt"` (in-tree `receipt:docs/delivery/BD-063/receipts/...`) or
    `"ledger"` (content-addressed `ledger:b3:<64-hex>`).
    """
    if ref_mode not in ("receipt", "ledger"):
        raise ValueError(f"unsupported ref_mode: {ref_mode!r}")
    decls, cache, own = vi.parse_gate_inputs(tree / vi.GATE_INPUTS_PATH), {}, declared_files(tree)
    tree_claims_bytes = (tree / CLAIMS).read_bytes()
    if vi.project_bytes(CLAIMS, claims_text.encode()) != vi.project_bytes(CLAIMS, tree_claims_bytes):
        raise ValueError(f"{CLAIMS}: a field that every gate reads has changed since {rev}")
    claims = json.loads(claims_text)
    tail = claims_text.rsplit('\n  "gate_evidence": ', 1)[1]
    one_line = lambda m: "[" + " ".join(m[1].split()) + "]"  # the file keeps a list of strings on one line
    render = lambda e: re.sub(r"\[([^\]]*)\]", one_line, json.dumps(e, indent=2, sort_keys=True)).replace("\n", "\n  ") + "\n}\n"
    if render(claims["gate_evidence"]) != tail:
        raise ValueError(f"{CLAIMS}: gate_evidence is not in its usual form; not rewriting it")
    written, held, bodies, bodies_by_hex, selected_gates = {}, {}, {}, {}, {}
    for gate, g in sorted(doc["gates"].items()):
        decl = decls.get(gate)
        why = why_not(g, lambda r: vi._covers(decl, r)) if decl else "declares no inputs"
        if not why and (other := other_bytes(g["files"], own, lambda r: vi._covers(decl, r))):
            why = f"{len(other)} inputs were not this revision's: " + ", ".join(other[:5])
        if not why and (missing := vi.undeclared_build_inputs(tree, decl)):
            why = "compiles undeclared inputs: " + ", ".join(sorted(missing)[:5])
        if not why and any(doc["env"].get(k) != v for k, v in decl["env"].items()):
            why = f"ran on {doc['env']}, declared {decl['env']}"
        if why:
            held[gate] = why
            continue
        body = json.dumps({
            "schema": vi.RECEIPT_SCHEMA, "gate": gate, "row": gate, "revision": rev, "digest_version": vi.DIGEST_VERSION,
            "digests": vi.compute_exec_digests(tree, decl, cache), "observed_reads": g["reads"], "env": doc["env"],
            "outcomes": {"planted": "FAIL", "honest": "PASS"}, "tested_subject": None, "target_subject": None,
            "oc_envelope": None,
        }, indent=1) + "\n"
        digest = vi.b3_bytes(body.encode())
        hex64 = digest.removeprefix("b3:")
        bodies[gate] = body
        bodies_by_hex[hex64] = body
        if gate not in claims["gate_evidence"]:
            selected_gates[gate] = {
                "gate": gate, "row": gate, "scope": "claim_only", "b3": digest, "ref": f"ledger:{digest}",
            }
            continue  # not an M0 table gate: it serves claim rows only
        rel = f"{RECEIPTS}/{gate}.json"
        ref = f"ledger:{digest}" if ref_mode == "ledger" else f"receipt:{rel}"
        written[rel] = body
        fresh = {"commit": rev, "date": g["date"], "artefact_digest": digest,
                 "last_run": ref, "planted_outcome": "FAIL", "honest_outcome": "PASS",
                 "outcome": "PASS", "method": "measured"}
        row = claims["gate_evidence"][gate]
        row.update(fresh)
        if gate == BUNDLE:
            row["round_trip"].update(fresh)
        selected_gates[gate] = {
            "gate": gate, "row": gate, "scope": "m0_bundle" if gate == BUNDLE else "m0_gate",
            "b3": digest, "ref": ref, "rel": rel,
        }
    ran = {gate: {t for a in g["arms"] for t in a["tests"]} for gate, g in doc["gates"].items()}
    row_ref_for = (lambda _path, b: f"ledger:{vi.b3_bytes(b.encode())}") if ref_mode == "ledger" else None
    updated_text, for_rows, lacking = row_receipts(claims_text, bodies, ran, ref_for=row_ref_for)
    selected_rows = {}
    for rel, body in sorted(for_rows.items()):
        digest = vi.b3_bytes(body.encode())
        hex64 = digest.removeprefix("b3:")
        bodies_by_hex[hex64] = body
        rc = json.loads(body)
        qoi_gate = rel.removeprefix(f"{RECEIPTS}/").removesuffix(".json")
        selected_rows[qoi_gate] = {
            "gate": rc["gate"], "row": rc["row"], "scope": "claim_row",
            "b3": digest, "ref": f"ledger:{digest}" if ref_mode == "ledger" else f"receipt:{rel}", "rel": rel,
        }
    head = updated_text.rsplit('\n  "gate_evidence": ', 1)[0]
    rendered_claims = head + '\n  "gate_evidence": ' + render(claims["gate_evidence"])
    if vi.project_bytes(CLAIMS, rendered_claims.encode()) != vi.project_bytes(CLAIMS, tree_claims_bytes):
        raise ValueError(f"{CLAIMS}: evidence update unexpectedly altered projected non-evidence fields")
    written |= for_rows
    return {
        "revision": rev,
        "claims_text": rendered_claims,
        "written": written,
        "bodies_by_hex": bodies_by_hex,
        "selected_gates": selected_gates,
        "selected_rows": selected_rows,
        "held": held,
        "lacking": lacking,
        "gate_bodies": bodies,
        "ran": ran,
    }


def record(paths: list[pathlib.Path], apply: bool) -> int:
    sys.path.insert(0, str(HERE))
    import verify_index as vi

    doc = merge([json.loads(p.read_text(encoding="utf-8")) for p in paths])
    rev = doc["revision"]
    if subprocess.run(["git", "merge-base", "--is-ancestor", rev, "HEAD"], cwd=ROOT).returncode:
        sys.exit(f"{rev} is not in the history of this checkout")
    show = lambda p: subprocess.check_output(["git", "show", f"{rev}:{p}"], cwd=ROOT, text=True)
    members = vi.tomllib.loads(show("Cargo.toml"))["workspace"]["members"]
    needed = {"Cargo.toml", CLAIMS, vi.GATE_INPUTS_PATH, *members, *declared(show(vi.GATE_INPUTS_PATH))}
    with tempfile.TemporaryDirectory() as tmp:
        archive = subprocess.check_output(["git", "archive", rev, "--", *sorted(needed)], cwd=ROOT)
        subprocess.run(["tar", "-x", "-C", tmp], input=archive, check=True)
        return record_from(pathlib.Path(tmp), doc, rev, vi, apply)


def record_from(tree: pathlib.Path, doc: dict, rev: str, vi, apply: bool) -> int:
    """Record against `tree`, the files of `rev`. Only the claims file and the receipts of this checkout are written."""
    text = (ROOT / CLAIMS).read_text(encoding="utf-8")
    try:
        prep = prepare_record(tree, text, doc, rev, vi, ref_mode="receipt")
    except ValueError as exc:
        sys.exit(str(exc))
    written, held, lacking = prep["written"], prep["held"], prep["lacking"]
    for gate, why in held.items():
        print(f"no receipt: {gate}: {why}")
    for qoi, lacks in lacking.items():
        print(f"row {qoi} keeps its state: {'; '.join(lacks)}")
    print(f"{len(written)} receipts, {len(held)} held back, at {rev}{'' if apply else ' (dry run; --apply writes them)'}")
    if apply:
        for rel, body in written.items():
            (ROOT / rel).parent.mkdir(parents=True, exist_ok=True)
            (ROOT / rel).write_text(body, encoding="utf-8")
        (ROOT / CLAIMS).write_text(prep["claims_text"], encoding="utf-8")
    return 1 if held else 0


def self_test() -> int:
    exe, cwd = "/w/target/debug/deps/t-0abc", "/w/crates/a"
    first = f'10 execve("{exe}", ["t"], 0x7f /* 9 vars */) = 0\n'
    end = "10 +++ exited with 0 +++\n"
    honest = first + (
        '10 openat(AT_FDCWD</w/crates/a>, "../../data/x.toml", O_RDONLY|O_CLOEXEC) = 3</w/data/x.toml>\n'
        '10 openat(AT_FDCWD</w/crates/a>, "/w/registries", O_RDONLY|O_CLOEXEC|O_DIRECTORY) = 3</w/registries>\n'
        '10 newfstatat(3</w/registries>, "", {st_mode=S_IFDIR|0755, st_size=4096, ...}, AT_EMPTY_PATH) = 0\n'
        '10 statx(AT_FDCWD</w/crates/a>, "/w/gone.toml", AT_STATX_SYNC_AS_STAT, STATX_ALL, 0x7ffc) = -1 ENOENT (No such file or directory)\n'
        '10 openat(AT_FDCWD</w/crates/a>, "/w/target/tmp/o", O_WRONLY|O_CREAT|O_CLOEXEC, 0666) = 4</w/target/tmp/o>\n'
        '10 openat(AT_FDCWD</w/crates/a>, "/usr/lib/libc.so.6", O_RDONLY|O_CLOEXEC) = 3</usr/lib/libc.so.6>\n'
        '10 --- SIGCHLD {si_signo=SIGCHLD, si_code=CLD_EXITED} ---\n'
        '11 openat(AT_FDCWD</w>, "a b", O_RDONLY <unfinished ...>\n'
        '10 readlink("/w/link", 0x7ffd, 4095) = -1 EINVAL (Invalid argument)\n'
        '11 <... openat resumed>) = 3</w/a b>\n'
        '11 +++ exited with 0 +++\n') + end
    gone = "-1 ENOENT (No such file or directory)"
    see = lambda t: classify(parse_trace(t, exe, cwd), "/w", {"/w/target", "/b/55/38"}, ["/h/.cargo"])
    failures = []

    def check(name, got, want):
        if got != want:
            failures.append(f"{name}: got {got!r}, want {want!r}")

    def refuses(name, text, needle):
        try:
            got = see(text)
        except TraceError as e:
            got = str(e)
        if not (isinstance(got, str) and needle in got):
            failures.append(f"{name}: got {got!r}, want a refusal naming {needle!r}")

    check("reads", see(honest), {"reads": ["a b", "data/x.toml", "gone.toml", "registries/"], "outside": []})
    refuses("empty trace", "", "never starts")
    refuses("another binary", honest.replace("t-0abc", "u-0abc"), "never starts")
    refuses("cut short", honest[: -len(end)], "no recorded end")
    refuses("child still running", honest.replace("11 +++ exited with 0 +++\n", ""), "no recorded end")
    refuses("unknown directory", honest.replace("AT_FDCWD</w>", "AT_FDCWD"), "no known directory")
    child = lambda *calls: honest.replace("11 +++", "".join(calls) + "11 +++")
    check("a child's directory", set(see(child('11 openat(AT_FDCWD</w/sub>, "/etc/ld.so.cache", O_RDONLY) = 3</etc/ld.so.cache>\n',
                                               '11 readlink("c", 0x7ffd, 256) = -1 ENOENT (No such file or directory)\n'))["reads"])
          - set(see(honest)["reads"]), {"sub/c"})
    started = lambda how: honest.replace("11 openat", f'11 readlink("c", 0x7ffd, 256) = {gone}\n{how}11 openat')
    for how in ("10 vfork() = 11\n", "10 clone3({flags=CLONE_VM|CLONE_FS}, 88) = 11\n", "10 <... clone resumed>, child_tidptr=0x7f) = 11\n"):
        begun = started(how).replace("11 readlink", "10 clone(child_stack=NULL <unfinished ...>\n11 readlink") if "resumed" in how else started(how)
        check(f"a child that starts by {how.split()[1]}", set(see(begun)["reads"]) - set(see(honest)["reads"]), {"crates/a/c"})
    refuses("a child in an unknown directory", honest.replace(end, '12 readlink("c", 0x7ffd, 256) = -1 ENOENT (No such file or directory)\n12 +++ exited with 0 +++\n' + end),
            "no known directory")
    refuses("garbled", honest.replace("= 3</w/data/x.toml>", ""), "unreadable call")
    check("outside", see(honest.replace("/usr/lib/libc.so.6", "/w2/secret"))["outside"], ["/w2/secret"])
    check("Cargo's build directory", see(honest.replace("/usr/lib/libc.so.6", "/b/55/38/tmp/o"))["outside"], [])
    check("beside the build directory", see(honest.replace("/usr/lib/libc.so.6", "/b/55/380/o"))["outside"], ["/b/55/380/o"])

    opened = lambda to: honest.replace(end, f'10 openat(AT_FDCWD</w>, "/proc/self/fd/9", O_RDWR|O_CLOEXEC) = 9<{to}>\n' + end)
    check("a pipe", see(opened("pipe:[77]"))["outside"], [])
    check("a socket", see(opened("socket:[77]"))["outside"], ["socket:[77]"])
    check("a descriptor of a file", see(opened("/w2/secret"))["outside"], ["/w2/secret"])
    look = lambda name, ret: f'10 openat(AT_FDCWD</w>, "/w/{name}", O_RDONLY) = {ret}\n'
    added = lambda *calls: sorted(set(see(honest.replace(end, "".join(calls) + end))["reads"]) - set(see(honest)["reads"]))
    check("no repository around", added(look(".git", gone), look("HEAD", gone)), [])
    check("HEAD alone", added(look("HEAD", gone)), ["HEAD"])
    check(".git alone", added(look(".git", gone)), [".git"])
    check("a HEAD that is read", added(look(".git", gone), look("HEAD", "5</w/HEAD>")), [".git", "HEAD"])
    check("HEAD elsewhere", added(look(".git", gone), look("a/HEAD", gone)), [".git", "a/HEAD"])

    dep_info = "/w/target/debug/deps/t-0abc: crates/a/src/lib.rs a\\ b\n\ncrates/a/src/lib.rs:\na\\ b:\n\n# env-dep:X=y:\n"
    check("compiled sources", compiled_from(dep_info, "/w"), {"/w/crates/a/src/lib.rs", "/w/a b"})
    try:
        failures.append(f"an empty dependency file: got {compiled_from('', '/w')!r}")
    except TraceError:
        pass
    part = lambda gate, **kw: {"schema": "fchem-gate-activation-v1", "revision": "r", "env": {}, "date": "d", "files": {}, "gates": {gate: {"state": "live"}}, **kw}
    check("two parts", sorted(merge([part("A"), part("B", date="e", files={"x": "1"})])["gates"].items()),
          [("A", {"state": "live", "date": "d", "files": {}}), ("B", {"state": "live", "date": "e", "files": {"x": "1"}})])
    for name, second in [("the same gate twice", part("A")), ("two revisions", part("B", revision="q")), ("two hosts", part("B", env={"isa": "x"})),
                         ("two schemas", part("B", schema=SCHEMA))]:
        try:
            failures.append(f"{name}: merged into {merge([part('A'), second])!r}")
        except SystemExit:
            pass
    check("a part with times", list(merge([part("A", schema=SCHEMA)])["gates"]), ["A"])
    try:
        failures.append(f"an unknown schema: read as {merge([part('A', schema='fchem-gate-activation-v3')])!r}")
    except SystemExit:
        pass

    # Times: real commands first, then each planted defect.
    ok, quick = timed(["sh", "-c", "echo '    Finished `test` profile [unoptimized] target(s) in 1m 02s'"])
    _, slow = timed(["sh", "-c", "sleep 0.2; exit 3"])
    check("a timed command", (ok.returncode, quick["exit"], quick["build_s"], slow["exit"], slow["build_s"]), (0, 0, 62.0, 3, None))
    check("the slower command took longer", 0 <= quick["wall_s"] and 0.2 <= slow["wall_s"], True)
    check("the clock runs forward", slow["started_at"] <= slow["ended_at"], True)
    gate = lambda *ts: {"commands": [dict(t) for t in ts], "gate_wall_s": round(sum(t["wall_s"] for t in ts), 3)}
    two = {"G-1": gate(quick, slow), "G-2": gate(slow)}
    p = refresh_time(two)
    check("honest times", bad_times(two, p, "w7"), [])
    check("p is the sum, and at least the longest gate",
          (p["p_serial_s"], p["p_parallel_lower_s"]), (round(quick["wall_s"] + 2 * slow["wall_s"], 3), two["G-1"]["gate_wall_s"]))
    check("no gates", bad_times({}, refresh_time({}), "w7"), [])
    for name, wrong, needle in [
        ("a negative time", {"G-1": gate({**quick, "wall_s": -1.0})}, "negative"),
        ("a time that is not a number", {"G-1": gate({**quick, "wall_s": float("nan")})}, "negative"),
        ("a wrong sum", {"G-1": {**gate(quick), "gate_wall_s": 9.0}}, "not the sum"),
        ("a hostname field", {"G-1": gate({**quick, "hostname": "x"})}, "a worker is named"),
        ("a hostname in a value", {"G-1": gate({**quick, "crate": "ran on w7"})}, "a worker is named"),
    ]:
        if not any(needle in b for b in bad_times(wrong, refresh_time(wrong), "w7")):
            failures.append(f"{name}: accepted")
    check("longest above the sum", bad_times({}, {"p_serial_s": 1.0, "p_parallel_lower_s": 2.0}, ""), ["p_parallel_lower_s exceeds p_serial_s"])
    check("a queue wait", queue_wait("2026-12-22T07:00:00Z", "2026-12-22T07:10:00.500Z"), {"queue_wait_s": 600.5, "queue_wait_reason": None})
    check("no submit time", queue_wait(None, "2026-12-22T07:00:00Z")["queue_wait_s"], None)
    check("clocks that disagree", queue_wait("2026-12-22T07:00:09Z", "2026-12-22T07:00:00Z")["queue_wait_s"], None)
    line = json.loads(timing_line("G-1", "fchem-a", "0" * 40, "r", slow))
    check("a log line", (line["outcome"], line["elapsed_ms"], line["stage"]), ("FAIL", round(slow["wall_s"] * 1000), "FW-75.01/timing/G-1"))

    # The shared checkout holds other people's edits, and hooks write into its crate directories.
    with tempfile.TemporaryDirectory() as tmp:
        d = pathlib.Path(tmp)
        for rel, body in [("registries/gate_inputs.toml", 'inputs = [\n  "source:crates/a/",\n  "scope:x.toml",\n]\n'),
                          ("crates/a/src/l.rs", "a"), ("crates/b/l.rs", "b"), ("x.toml", "x"), ("README.md", "r")]:
            (d / rel).parent.mkdir(parents=True, exist_ok=True)
            (d / rel).write_text(body, encoding="utf-8")
        own = declared_files(d)
        check("declared files", sorted(own), ["crates/a/src/l.rs", "x.toml"])
        both = lambda r: r.startswith("crates/a/") or r == "x.toml"
        for name, rel, want in [("an edit elsewhere", "README.md", []), ("an edited input", "crates/a/src/l.rs", ["crates/a/src/l.rs"]),
                                ("a file a hook left", "crates/a/.ee/s.json", ["crates/a/.ee/s.json", "crates/a/src/l.rs"])]:
            (d / rel).parent.mkdir(exist_ok=True)
            (d / rel).write_text("edited", encoding="utf-8")
            check(name, other_bytes(declared_files(d), own, both), want)
        check("an input the run lacked", other_bytes({"x.toml": own["x.toml"]}, own, both), ["crates/a/src/l.rs"])
        check("another gate's input", other_bytes(declared_files(d), own, lambda r: r == "x.toml"), [])

    # A worker's `cargo` can be a wrapper that needs the real home; a test must reach the toolchain's own `cargo`.
    with tempfile.TemporaryDirectory() as tmp:
        d = pathlib.Path(tmp)
        for name, body in [("wrapper", 'exec "$HOME/.cargo/bin/cargo"'), ("toolchain", 'echo "ran with $HOME"')]:
            (d / name).mkdir()
            (d / name / "cargo").write_text(f"#!/bin/sh\n{body}\n", encoding="utf-8")
            (d / name / "cargo").chmod(0o755)
        (d / "home").mkdir()
        env = {"HOME": "/real", "PATH": f"{d}/wrapper:/usr/bin:/bin", "CARGO": f"{d}/toolchain/cargo", "FCHEM_TEST_HOME": f"{d}/home"}
        start = lambda e: subprocess.run(["sh", "-c", "cargo"], env=e, capture_output=True, text=True)
        check("a test that starts cargo", start(test_env(env)).stdout, f"ran with {d}/home\n")
        check("the wrapper in an empty home", start({**env, "HOME": env["FCHEM_TEST_HOME"]}).returncode != 0, True)

    covers = lambda r: r.startswith(("data/", "registries/"))
    good = {"state": "live", "problems": [], "reads": ["data/x.toml", "registries/"], "outside": []}
    check("a good gate", why_not(good, covers), None)
    for name, change, needle in [
        ("a red gate", {"state": "red(planted-failed)"}, "not live"), ("a gate that did not run", {"state": None}, "not live"),
        ("a failed run", {"problems": ["a: cargo test exited 101"]}, "exited 101"), ("no reads", {"reads": []}, "no repository read"),
        ("an undeclared read", {"reads": ["data/x.toml", "crates/b/src/lib.rs"]}, "crates/b/src/lib.rs"),
        ("a read elsewhere", {"outside": ["/w2/secret"]}, "/w2/secret"),
    ]:
        if needle not in str(why_not({**good, **change}, covers)):
            failures.append(f"{name}: accepted or misreported: {why_not({**good, **change}, covers)!r}")

    rows = lambda **kw: "\n".join(  # two rows that share both gates, in the file's own layout
        ['{', '  "rows": ['] + [f'''    {{
      "subject_family": "f",
      "numerical_image": "n",
      "qoi": "{q}",
      "implementation_status": "{kw.get(q, "implemented")}",
      "gate": "ungated",
      "gate_battery": ["G-1", "G-2"],
      "gate_evidence": {{"G-1": {{"planted": "fchem-f/a.rs::ü", "honest": "fchem-f/a.rs::h", "last_run": null}}, "G-2": {{"planted": "fchem-f/a.rs::p", "honest": "fchem-f/a.rs::h", "last_run": null}}}},
      "notes": ""
    }}{"," if q == "a" else ""}''' for q in ("a", "b")] + ["  ]", "}"])
    one = {g: json.dumps({"gate": g, "row": g, "outcomes": {"planted": "FAIL", "honest": "PASS"}}) for g in ("G-1", "G-2")}
    ran = {g: {f"fchem-f/a.rs::{t}" for t in "üph"} for g in one}
    text, files, lacking = row_receipts(rows(b="unimplemented"), one, ran)
    a, b = json.loads(text)["rows"]
    check("a covered row", (a["gate"], a["gate_evidence"]["G-2"]["last_run"]), ("green", f"receipt:{RECEIPTS}/a/G-2.json"))
    check("its receipt names the row", json.loads(files[f"{RECEIPTS}/a/G-1.json"]),
          {"gate": "G-1", "row": "f/n/a", "outcomes": {"planted": "failed", "honest": "passed"},
           "tested_subject": "f", "target_subject": "f"})
    check("an unimplemented row", (b["gate"], len(files), lacking), ("ungated", 2, {}))
    check("only those two lines change", sum(x != y for x, y in zip(text.split("\n"), rows(b="unimplemented").split("\n"), strict=True)), 2)
    nothing = lambda why: (rows(), {}, {"a": [why], "b": [why]})
    check("one gate missing", row_receipts(rows(), {"G-1": one["G-1"]}, ran), nothing("no receipt for G-2"))
    check("a cited test that did not run", row_receipts(rows(), one, {**ran, "G-2": {"fchem-f/a.rs::p"}}),
          nothing("G-2 did not run the tests it cites"))
    for other in ("fchem-g/a.rs::p", "fchem-vv/a.rs::p"):  # another crate's test, and an unlisted one in a shared crate
        swapped = rows().replace("fchem-f/a.rs::p", other)
        check(f"evidence from {other}", row_receipts(swapped, one, {**ran, "G-2": {other, "fchem-f/a.rs::h"}}),
              (swapped, {}, {q: ["G-2's tests do not exercise f"] for q in "ab"}))
    check("a unit test", split_test("a/src/p.rs::p::t::x"), ("a", "--lib", "p::t::x"))
    check("an integration test", split_test("a/tests/g.rs::x"), ("a", "--test=g", "x"))
    print("\n".join(failures) or "activate_gates: all self-tests pass")
    return 1 if failures else 0


def main() -> int:
    if sys.argv[1:2] == ["trace-one"]:
        trace_one(sys.argv[2:])
    if sys.argv[1:] == ["--test"]:
        return self_test()
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--out", type=pathlib.Path, required=True)
    r.add_argument("--gate", action="append", default=[])
    c = sub.add_parser("record")
    c.add_argument("activation", type=pathlib.Path, nargs="+")
    c.add_argument("--apply", action="store_true")
    args = ap.parse_args()
    return run(args.out.resolve(), args.gate) if args.cmd == "run" else record(args.activation, args.apply)


if __name__ == "__main__":
    sys.exit(main())
