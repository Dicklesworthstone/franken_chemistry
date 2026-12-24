#!/usr/bin/env python3
"""Run the whole merge lane as one worker job (BD-027.07, BD-027.14; docs/delivery/CI.md).

    lane_job.py export DIR REV [--site DIR]      here: write commit REV to the new directory DIR
    lane_job.py run --base REV [CI ARGUMENT]...  in DIR on a Linux worker: fetch the pinned clones, then run the lane
    lane_job.py remote REV --base REV --repo DIR --dest DIR [--site DIR]
                                                 here: both of the above as one rch job, for `dsr-qualify --on-worker`
    lane_job.py --test

The lane needs things a source export lacks. `export` adds the history, in a read-only Git directory that nothing can
commit to (`AGENTS.md` allows no second clone), and the built site. `run` fetches each `.deps/` clone at the revision
`upstream.lock` pins, which `check-stack-lock` then compares with the digests recorded there. For `web-gates` it installs
the packages `web/bun.lock` pins and takes the engine from the site, which the gate compares with the reviewed digest. The
gate also bundles the calculators again and compares the bytes, which differ between Bun versions. So `export` notes the
version on its PATH, the one that must have built the site, and `run` fetches that version if the worker has another. A
page names its share image with a digest of the file, and Git ignores those images, so the gate reads the site's own. It
compiles beside the tests, so no check waits in the build queue. The log and the journey receipts come back in `lane-out/`.
The lane prints the last 20 lines of a failed test run, which rarely name the test. So `run` then runs each failed test
target once more and keeps its whole output in `lane-out/failed-tests.txt`. That never changes the lane's result.
`remote` puts them in `ledger/` under `--dest`. The export and `returned/` stand side by side there, because rch refuses to
return results to a folder that contains the source. A full queue refuses at once, so it asks again every minute for up
to 12 hours. Only an explicit refusal before execution permits another submission.

A run with `--only` is PARTIAL and is never a CI verdict.
"""
from __future__ import annotations

import argparse
import concurrent.futures
import contextlib
import io
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time

REMOTE = "https://github.com/Dicklesworthstone/"
# The site travels as `site-input`, because `.rchignore` may leave out every path that ends in `web/out`.
HISTORY, SITE, OUT = "git-input", "site-input", "lane-out"
AGAIN = "failed-tests.txt"
BUN = "site-bun-version"
STARTED = "lane_job: started on the worker"
JOB_LIMIT = 3540  # seconds; the job is stopped then, and what is not written by then is lost
# Build slots to reserve, and as many compile jobs and checks at once. The shared queue starts one-slot jobs much sooner.
JOBS = os.environ.get("FCHEM_LANE_JOBS", "2")
REDIRECTS = ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY")


def clean_env(**more: str) -> dict[str, str]:
    """The environment without anything that points Git at another repository."""
    return {**{k: v for k, v in os.environ.items() if k not in REDIRECTS}, "GIT_TERMINAL_PROMPT": "0", **more}


def git(where: pathlib.Path, *args: str, env: dict[str, str] | None = None, input: bytes | None = None,
        stdout=None, capture_output: bool = False, text: bool = False) -> subprocess.CompletedProcess:
    return subprocess.run(["git", "-C", str(where), *args], check=True, env=env or clean_env(), timeout=900,
                          input=input, stdout=stdout, capture_output=capture_output, text=text)


def bun_version() -> str:
    return subprocess.run(["bun", "--version"], check=True, capture_output=True, text=True, timeout=60).stdout.strip()


def bun_for_site(root: pathlib.Path, into: pathlib.Path) -> str:
    """The PATH with the Bun version that built the site in front. Its package goes to `into`, outside the candidate."""
    want = (root / BUN).read_text().strip()
    if not re.fullmatch(r"\d+\.\d+\.\d+", want):
        raise SystemExit(f"{BUN} does not name a Bun release: {want!r}")
    have = bun_version()
    print(f"lane_job: the site was built with Bun {want}, the worker has {have}", flush=True)
    if want == have:
        return os.environ["PATH"]
    (into / "package.json").write_text('{"private": true}\n')
    subprocess.run(["bun", "add", "--exact", "--ignore-scripts", f"@oven/bun-linux-x64-baseline@{want}"], cwd=into, check=True, timeout=300)
    path = f"{into / 'node_modules/@oven/bun-linux-x64-baseline/bin'}:{os.environ['PATH']}"
    got = subprocess.run(["bun", "--version"], env={**os.environ, "PATH": path}, check=True, capture_output=True, text=True, timeout=60)
    if got.stdout.strip() != want:
        raise SystemExit(f"asked for Bun {want} and got {got.stdout.strip()}")
    return path


def export(repo: pathlib.Path, dest: pathlib.Path, rev: str, site: pathlib.Path | None) -> str:
    rev = git(repo, "rev-parse", "--verify", rev + "^{commit}", capture_output=True, text=True).stdout.strip()
    dest.mkdir(parents=True)
    tree = git(repo, "archive", rev, capture_output=True).stdout
    subprocess.run(["tar", "-x", "-C", str(dest)], input=tree, check=True, timeout=900)
    history = dest / HISTORY
    for sub in ("objects/pack", "info", "refs"):
        (history / sub).mkdir(parents=True)
    objects = git(repo, "rev-list", "--objects", rev, capture_output=True).stdout
    # Git creates a named temporary pack beside the source objects. It cannot rename
    # that file across volumes. Stream into the new export and index it where it lives.
    pack = history / "objects/pack/snapshot.pack"
    with pack.open("xb") as stream:
        git(repo, "pack-objects", "-q", "--threads=1", "--stdout", input=objects, stdout=stream)
    git(dest, "index-pack", "--threads=1", str(pack.resolve()), stdout=subprocess.DEVNULL)
    (history / "HEAD").write_text(rev + "\n")
    (history / "config").write_text("[core]\n\trepositoryformatversion = 0\n\tbare = false\n")
    (history / "info/exclude").write_text(f"/{HISTORY}/\n/{SITE}/\n/{BUN}\n/{OUT}/\n/.rch/\n")
    git(dest, "read-tree", rev, env=clean_env(GIT_DIR=str(history)))
    for folder, _, files in os.walk(history, topdown=False):
        for name in files:
            os.chmod(os.path.join(folder, name), 0o444)
        os.chmod(folder, 0o555)
    (dest / ".rch").mkdir()
    (dest / ".rch/config.toml").write_text("[compilation]\ndisk_headroom_gib = 16\n")
    if site:
        shutil.copytree(site, dest / SITE)
        (dest / BUN).write_text(bun_version() + "\n")
    return rev


def pins(lock: str) -> dict[str, str]:
    """Each clone `upstream.lock` pins, by name."""
    found = {}
    for line in lock.splitlines():
        match line.split("\t"):
            case ["frankensim_rev", rev]:
                found["frankensim"] = rev
            case ["clone", name, _, rev, *_]:
                found[name] = rev
    if "frankensim" not in found or not all(re.fullmatch("[0-9a-f]{40}", r) for r in found.values()):
        raise SystemExit(f"upstream.lock does not pin every clone at a full revision: {found}")
    return found


def fetch(root: pathlib.Path, name: str, rev: str, remote: str = REMOTE) -> None:
    clone = root / ".deps" / name
    clone.mkdir(parents=True)
    git(clone, "init", "-q")
    git(clone, "fetch", "-q", "--depth", "1", remote + name, rev)
    git(clone, "checkout", "-q", "--detach", rev)


def web_inputs(root: pathlib.Path) -> None:
    """Put the site where `web-gates` looks, with the engine it was built with and the packages the gate runs with."""
    site = root / OUT / "web/out"
    if not site.exists():
        shutil.copytree(root / SITE, site)
    engines = list(site.glob("assets/engine-*.wasm"))
    if len(engines) != 1:
        raise SystemExit(f"the site holds {len(engines)} engine modules, and a built site has one")
    (root / "web/wasm/pkg").mkdir(parents=True, exist_ok=True)
    shutil.copyfile(engines[0], root / "web/wasm/pkg/engine.wasm")
    if not (root / "web/bun.lock").is_file():  # bun accepts a missing lockfile, even with --frozen-lockfile
        raise SystemExit("web/bun.lock is missing, so nothing pins the site's packages")
    install = ["bun", "install", "--frozen-lockfile", "--production", "--ignore-scripts"]
    subprocess.run(install, cwd=root / "web", check=True, timeout=300)


def web_env(root: pathlib.Path, tools: pathlib.Path) -> dict[str, str]:
    """What `web-gates` needs to make the site's pages again: the Bun that built them and the images they name."""
    return {"PATH": bun_for_site(root, tools), "MEDIA_DIR": str((root / OUT / "web/out/media").resolve())}


def changes(root: pathlib.Path, env: dict[str, str]) -> bytes:
    # --raw uses a zero object ID for unstaged content. Two different edits can look identical.
    return git(root, "diff", "--binary", "--no-ext-diff", "--no-textconv", "--no-renames", "HEAD",
               env=env, capture_output=True).stdout


def lane_output(lane: list[str], root: pathlib.Path, env: dict[str, str]) -> tuple[int, list[list[str]]]:
    """The lane's exit code, and Cargo's arguments for each test target it reports as failed. The output is passed on."""
    found = []
    with subprocess.Popen(lane, cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as p:
        for raw in p.stdout:
            sys.stdout.buffer.write(raw)
            sys.stdout.flush()
            named = re.search(rb"`(-p [\w-]+ (?:--lib|--(?:test|bin) [\w-]+))`", raw)
            if named and named[1].decode().split() not in found:
                found.append(named[1].decode().split())
    return p.returncode, found


def test_again(root: pathlib.Path, env: dict[str, str], targets: list[list[str]], until: float) -> None:
    """Run each failed target once more, for its output alone. The lane has compiled them already."""
    with (root / OUT / AGAIN).open("xb") as kept:
        for target in targets:
            name, left = " ".join(target), until - time.monotonic()
            if left < 60:
                print(f"lane_job: no time left to run {name} again", flush=True)
                continue
            command = ["cargo", "test", "-j", JOBS, "--locked", *target]
            kept.write(f"$ {' '.join(command)}\n".encode())
            try:
                p = subprocess.run(command, cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=min(left, 900))
                output, end = p.stdout, f"exit {p.returncode}"
            except subprocess.TimeoutExpired as e:
                output, end = e.stdout or b"", "out of time"
            kept.write(output)
            print(f"lane_job: {name} once more: {end}", flush=True)
            for line in re.findall(rb"^test .* FAILED$|^.*panicked at .*$", output, re.M):
                print("   ", line.decode(errors="replace"), flush=True)


def lane_limit(used: float) -> str:
    """The lane's own limit, which leaves it a minute to write its log. Its default, 3600 seconds, is past the job's end."""
    return str(max(1, int(JOB_LIMIT - 60 - used)))


def run(root: pathlib.Path, base: str, more: list[str]) -> int:
    began = time.monotonic()
    print(STARTED, flush=True)
    if not re.fullmatch("[0-9a-f]{40}", base):  # loc, journeys and check-stack-lock would refuse it 20 minutes later
        raise SystemExit(f"--base needs a full commit ID, not {base!r}")
    if any((root / OUT).glob("*")):
        raise SystemExit(f"{OUT}/ holds an earlier run's output")
    rev = (root / HISTORY / "HEAD").read_text().strip()
    missing = {n: r for n, r in pins((root / "upstream.lock").read_text()).items() if not (root / ".deps" / n).exists()}
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        list(pool.map(lambda item: fetch(root, *item), missing.items()))
    env = clean_env(GIT_DIR=HISTORY, GIT_WORK_TREE=".", GIT_OPTIONAL_LOCKS="0", FCHEM_GIT_REV=rev, FCHEM_MERGE_BASE=base)
    lane = ["cargo", "run", "-j", JOBS, "--locked", "-p", "xtask", "--", "ci", "--lane", "merge", "--jobs", JOBS]
    # rch leaves some tracked files behind, so compare with the state before the lane, not with the commit alone.
    before = changes(root, env)
    with tempfile.TemporaryDirectory(prefix="fchem-lane-bun-") as tools:
        if (root / SITE).exists():
            web_inputs(root)
            env.update(web_env(root, pathlib.Path(tools)))
        subprocess.run(["cargo", "build", "-j", JOBS, "--locked", "-p", "xtask"], cwd=root, env=env)  # the lane reports a failure
        limit = lane_limit(time.monotonic() - began)
        code, failed = lane_output([*lane, "--out-root", OUT, "--lane-timeout", limit, *more], root, env)
        if code and failed:
            test_again(root, env, failed, began + 3300)
    if changes(root, env) != before:
        print("lane_job: the lane changed the candidate's files", flush=True)
        return code or 1
    return code


def ended(text: str, pause: float) -> bool:
    """Whether rch confirms that every job `text` names is over. Only then may the lane be sent again."""
    jobs = set(re.findall(r"\brchw-[\w-]*", text))
    for job in sorted(jobs):
        if not re.fullmatch(r"rchw-[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", job):
            return False
        for attempt in range(10):
            try:
                ask = subprocess.run(["rch", "jobs", "recover" if attempt == 1 else "show", job, "--json"],
                                     capture_output=True, text=True, timeout=30)
                if ask.returncode == 0 and json.loads(ask.stdout)["data"]["terminal_acknowledged"] is True:
                    break
            except subprocess.TimeoutExpired:
                return False
            except (ValueError, KeyError, TypeError):
                pass
            time.sleep(pause)
        else:
            print(f"lane_job: rch does not confirm that {job} has ended", flush=True)
            return False
    return True


def refused_before_start(code: int, text: str) -> bool:
    """A missing start marker alone says nothing about a lost worker connection."""
    return code in (103, 120) and STARTED not in text and (any(msg in text for msg in (
        "all workers at capacity", "no admissible workers", "queue full", "queue_timeout",
        "no source or execution grant was issued",
    )) or ("(daemon unavailable)" in text and "Selected worker" not in text))  # a lost daemon, before any worker was chosen


def passed_merge(ledger: pathlib.Path, rev: str) -> bool:
    """xtask ci writes merge.<rev12>.jsonl and ends with the verdict for the whole lane."""
    path = ledger / "ci" / f"merge.{rev[:12]}.jsonl"
    if any(p.is_symlink() for p in (ledger, path.parent, path)) or not path.is_file():
        return False
    verdict = None
    try:
        with path.open(encoding="utf-8") as stream:
            for line in stream:
                row = json.loads(line)
                if not isinstance(row, dict) or verdict is not None:
                    return False
                if row.get("stage") == "ci/lane/merge":
                    verdict = row
    except (OSError, ValueError):
        return False
    return (verdict is not None and verdict.get("git_rev") == rev and verdict.get("outcome") == "PASS"
            and verdict.get("partial") is False and verdict.get("failed") == [] and verdict.get("unavailable") == []
            and isinstance(verdict.get("checks"), list) and bool(verdict["checks"]))


def remote(repo: pathlib.Path, dest: pathlib.Path, rev: str, base: str, site: pathlib.Path | None,
           pause: float = 60, patience: float = 12 * 3600) -> int:
    back, ledger = dest / "returned", dest / "ledger"
    results = back / OUT
    if any(p.exists() or p.is_symlink() for p in (back, ledger)):
        raise SystemExit("lane_job: the destination already contains lane output")
    tree = dest / f"franken_chemistry_lane_{rev[:7]}"
    rev = export(repo, tree, rev, site)
    base = git(repo, "rev-parse", "--verify", base + "^{commit}", capture_output=True, text=True).stdout.strip()
    back.mkdir()
    job = ["rch", "exec", "--job", "--require-remote", "--result-dir", OUT, "--result-dest", str(back), "--", "env",
           "CARGO_BUILD_BUILD_DIR={workspace-root}/target", "CARGO_PROFILE_DEV_DEBUG=0", "CARGO_PROFILE_TEST_DEBUG=0",
           f"FCHEM_LANE_JOBS={JOBS}", "timeout", "-k", "30", str(JOB_LIMIT), "python3", "-I", "docs/delivery/records/lane_job.py", "run", "--base", base, "--emit-log"]
    # A job that reaches the queue limit starts again at the back, so it may wait there as long as this function does.
    env = clean_env(RCH_BUILD_SLOTS=JOBS, RCH_REQUIRE_REMOTE="1", RCH_MAX_REMOTE_ATTEMPTS="1",
                    RCH_SYNC_TIMEOUT_MS="900000", RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS=str(max(1, int(patience))))
    until = time.monotonic() + patience
    while True:
        try:
            # Bound the client wait too. A lost reply cannot establish whether the worker started.
            p = subprocess.run(job, cwd=tree, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                               timeout=max(0, until - time.monotonic()) + 3600)
        except subprocess.TimeoutExpired:
            print("lane_job: worker status unknown after client timeout", flush=True)
            return 1
        text = p.stdout.decode(errors="replace")
        print(text, flush=True)
        if (not refused_before_start(p.returncode, text) or results.exists() or results.is_symlink()
                or not ended(text, pause / 2) or time.monotonic() + pause >= until):
            break
        time.sleep(pause)
    returned = results / "ledger"
    if results.is_symlink() or returned.is_symlink() or ledger.exists() or ledger.is_symlink():
        print("lane_job: the lane did not return a fresh ledger", flush=True)
        return p.returncode or 1
    if returned.is_dir():
        returned.rename(ledger)
    if p.returncode == 0 and not passed_merge(ledger, rev):
        print("lane_job: missing or invalid full merge verdict for the candidate", flush=True)
        return 1
    return p.returncode


# The self-test's `rch`: `plan` names each answer in turn, and each call is logged.
FAKE_RCH = '''#!/usr/bin/env python3
import json, os, pathlib, sys
top = pathlib.Path(__file__).parent
if sys.argv[1] == "jobs":
    sys.exit(print(json.dumps({"data": {"terminal_acknowledged": (top / "ended").read_text() == "yes"}})))
answers = (top / "plan").read_text().split()
(top / "plan").write_text(" ".join(answers[1:]))
with open(top / "calls", "a") as f:
    print(json.dumps([os.getcwd(), [*sys.argv[1:], "slots=" + os.environ["RCH_BUILD_SLOTS"],
                                    "wait=" + os.environ["RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS"]]]), file=f)
answer = answers[0]
to = pathlib.Path(sys.argv[sys.argv.index("--result-dest") + 1])
if not to.is_dir() or pathlib.Path.cwd().is_relative_to(to.resolve()):
    sys.exit(print("[RCH-E001] --result-dest overlaps source") or 1)
if answer == "refuse":
    sys.exit(print("queue full, rchw-00000000-0000-0000-0000-000000000000") or 103)
if answer in ("down", "dropped"):
    print("Selected worker w1" if answer == "dropped" else "waiting")
    sys.exit(print("[RCH] remote required; refusing local fallback (daemon unavailable)") or 103)
if answer == "unknown":
    sys.exit(print("lost contact with worker") or 103)
if answer == "failed":
    sys.exit(7)
print("STARTED")
rev = pathlib.Path("git-input/HEAD").read_text().strip()
log = pathlib.Path(to, "lane-out/ledger/ci", f"merge.{rev[:12]}.jsonl")
if answer != "lost":
    log.parent.mkdir(parents=True)
    summary = {"stage": "ci/lane/merge", "outcome": "FAIL" if answer in ("fail", "bad") else "PASS",
               "git_rev": rev if answer != "wrong" else rev[:12] + "0"*28, "partial": answer == "partial",
               "checks": ["check-substrate"], "failed": [], "unavailable": []}
    log.write_text("" if answer == "empty" else json.dumps(summary))
sys.exit(answer == "fail")
'''.replace("STARTED", STARTED)


# The self-test's `cargo`: `run` is a lane with two failed targets, and `test` is one of them.
FAKE_CARGO = '''#!/bin/sh
if [ "$1" = run ]; then
    echo 'FAIL  arms:one'
    echo '      | error: test failed, to rerun pass `-p one --test bad`' >&2
    echo '      |     `-p one --test bad`'
    echo '      |     `-p two --lib`'
    exit 1
fi
echo 'test bad::x ... FAILED'
echo "thread 'x' panicked at a.rs:1:1:"
echo '  left: 1'
exit 101
'''


def self_test() -> int:
    failed = 0

    def check(name: str, ok: bool) -> None:
        nonlocal failed
        failed += not ok
        print("ok  " if ok else "FAIL", name)

    def refuses(name: str, call, kind) -> None:
        try:
            call()
        except kind:
            return check(name, True)
        check(name, False)

    who = ("-c", "user.name=t", "-c", "user.email=t@example.invalid")
    with tempfile.TemporaryDirectory() as tmp:
        top = pathlib.Path(tmp)
        repo = top / "source"
        repo.mkdir()
        git(repo, "init", "-q", "-b", "main")
        revs = []
        for text in ("one\n", "two\n"):
            (repo / "a.txt").write_text(text)
            git(repo, "add", ".")
            git(repo, *who, "commit", "-q", "-m", text.strip())
            revs.append(git(repo, "rev-parse", "HEAD", capture_output=True, text=True).stdout.strip())
        (repo / "a.txt").write_text("not committed\n")
        baseline = changes(repo, clean_env())
        (repo / "a.txt").write_text("second local edit\n")
        check("another edit to an already changed path is visible", changes(repo, clean_env()) != baseline)
        (top / "site").mkdir()
        (top / "site/index.html").write_text("x")

        dest = top / "export"
        check("the export is the commit asked for", export(repo, dest, "HEAD", top / "site") == revs[1])
        inside = clean_env(GIT_DIR=HISTORY, GIT_WORK_TREE=".", GIT_OPTIONAL_LOCKS="0")
        ask = lambda *a: subprocess.run(["git", *a], cwd=dest, env=inside, capture_output=True, text=True, timeout=30)
        check("its files are the commit's, not the checkout's", (dest / "a.txt").read_text() == "two\n")
        check("Git sees no difference and no stray file", ask("status", "--porcelain").stdout == "")
        check("the earlier commit is there to compare with", ask("show", f"{revs[0]}:a.txt").stdout == "one\n")
        check("the site's Bun version travels with it", (dest / BUN).read_text().strip() == bun_version())
        check("the same Bun needs no download", bun_for_site(dest, top / "absent") == os.environ["PATH"])
        (dest / BUN).write_text("latest\n")
        refuses("a Bun version that is no release is refused", lambda: bun_for_site(dest, top / "absent"), SystemExit)
        check("nothing can commit there", ask(*who, "commit", "--allow-empty", "-m", "no").returncode != 0)
        check("nothing can move its HEAD", ask("update-ref", "HEAD", revs[0]).returncode != 0)
        refuses("a site without its engine is refused", lambda: web_inputs(dest), SystemExit)
        site, module = dest / OUT / "web/out", dest / "web/wasm/pkg/engine.wasm"
        check("the site is where web-gates looks", (site / "index.html").is_file())
        for folder in (site / "assets", dest / "web"):
            folder.mkdir()
        (site / "assets/engine-1.wasm").write_text("engine")
        refuses("packages without a lockfile are refused", lambda: web_inputs(dest), SystemExit)
        check("the engine is the site's", module.read_text() == "engine")
        (site / "media/share").mkdir(parents=True)
        (site / "media/share/home.jpg").write_text("card")
        (dest / BUN).write_text(bun_version() + "\n")
        media = pathlib.Path(web_env(dest, top / "absent")["MEDIA_DIR"])
        check("the images are the site's", media.is_absolute() and (media / "share/home.jpg").read_text() == "card")
        refuses("an existing directory is left alone", lambda: export(repo, dest, "HEAD", None), FileExistsError)
        refuses("an unknown revision is refused", lambda: export(repo, top / "none", "f" * 40, None), subprocess.CalledProcessError)

        fetch(dest, "source", revs[0], remote=f"{top}/")
        clone = dest / ".deps/source"
        head = git(clone, "rev-parse", "HEAD", capture_output=True, text=True).stdout.strip()
        check("a clone is fetched at its pin, not at the latest commit", (head, (clone / "a.txt").read_text()) == (revs[0], "one\n"))
        for folder, _, _ in os.walk(dest / HISTORY):
            os.chmod(folder, 0o755)  # so the temporary directory can be removed

        tools = top / "tools"
        tools.mkdir()
        (tools / "cargo").write_text(FAKE_CARGO)
        (tools / "cargo").chmod(0o755)
        fake = {**os.environ, "PATH": f"{tools}:{os.environ['PATH']}"}
        with contextlib.redirect_stdout(io.TextIOWrapper(io.BytesIO(), write_through=True)) as said:
            code, found = lane_output([str(tools / "cargo"), "run"], dest, fake)
            test_again(dest, fake, found, time.monotonic() + 600)
        said, kept = said.buffer.getvalue().decode(), (dest / OUT / AGAIN).read_text()
        check("the lane's own exit code and output are passed on", code == 1 and "FAIL  arms:one" in said)
        check("each failed target is found once", found == [["-p", "one", "--test", "bad"], ["-p", "two", "--lib"]])
        check("and runs again with its whole output kept", kept.count("thread 'x' panicked at a.rs:1:1:") == 2 and "left: 1" in kept)
        check("the failing test is named", "test bad::x ... FAILED" in said and "--lib once more: exit 101" in said)
        (dest / OUT / AGAIN).unlink()
        with contextlib.redirect_stdout(io.StringIO()) as said:
            test_again(dest, fake, found, time.monotonic())
        check("without time left nothing starts", (dest / OUT / AGAIN).read_text() == "" and said.getvalue().count("no time left") == 2)
        check("a slow lane ends before its job", (lane_limit(200.5), lane_limit(9999)) == ("3279", "1"))
        (tools / "rch").write_text(FAKE_RCH)
        (tools / "rch").chmod(0o755)
        path, os.environ["PATH"] = os.environ["PATH"], f"{tools}:{os.environ['PATH']}"
        for i, (name, plan, over, want, calls) in enumerate([
            ("a full queue is asked again", "refuse refuse pass", True, 0, 3),
            ("a lane that failed is not sent again", "fail pass", True, 1, 1),
            ("a lost connection cannot prove refusal", "unknown pass", True, 103, 1),
            ("an unreachable daemon is asked again", "down pass", True, 0, 2),
            ("but not once a worker was chosen", "dropped pass", True, 103, 1),
            ("a failure with no output is final", "failed pass", True, 7, 1),
            ("a pass without the lane's log is a failure", "lost", True, 1, 1),
            ("an empty log cannot pass", "empty", True, 1, 1),
            ("a partial lane cannot pass", "partial", True, 1, 1),
            ("the whole revision must match", "wrong", True, 1, 1),
            ("the log must agree with the exit code", "bad", True, 1, 1),
            ("nothing is sent while an earlier job may still run", "refuse pass", False, 103, 1),
        ]):
            (tools / "plan").write_text(plan)
            (tools / "calls").write_text("")
            (tools / "ended").write_text("yes" if over else "no")
            to = top / f"job {i}"
            to.mkdir()
            with contextlib.redirect_stdout(io.StringIO()):
                code = remote(repo, to, revs[1], revs[0][:12], top / "site", pause=0)
            asked = [json.loads(line) for line in (tools / "calls").read_text().splitlines()]
            check(name, (code, len(asked)) == (want, calls))
            logged = plan.split()[calls - 1] in ("pass", "fail", "empty", "partial", "wrong", "bad")
            check("  and its log is kept", (to / f"ledger/ci/merge.{revs[1][:12]}.jsonl").is_file() == logged)
            tree = to / f"franken_chemistry_lane_{revs[1][:7]}"
            check("  and its history stays read-only", not ((tree / HISTORY).stat().st_mode & 0o222))
            check("  from the candidate's export", {pathlib.Path(where).resolve() for where, _ in asked} == {tree.resolve()}
                  and (tree / "a.txt").read_text() == "two\n" and all(revs[0] in words for _, words in asked))
            check("  and it reserves the slots it uses",
                  all({f"FCHEM_LANE_JOBS={JOBS}", f"slots={JOBS}"} <= set(words) for _, words in asked))
            check("  and it keeps its queue place for the 12 hours it waits", all("wait=43200" in words for _, words in asked))
        for folder in ("returned", "ledger"):
            stale = top / f"old {folder}"
            (stale / folder).mkdir(parents=True)
            refuses(f"existing {folder} cannot supply the result",
                    lambda: remote(repo, stale, revs[1], revs[0], None, pause=0), SystemExit)
        os.environ["PATH"] = path
        (dest / OUT / "stale").write_text("x")
        refuses("a worker folder with old output is refused", lambda: run(dest, revs[0], []), SystemExit)
        said = io.StringIO()
        try:
            with contextlib.redirect_stdout(said):
                run(top / "absent", revs[0][:12], [])
        except SystemExit as stop:
            said.write(str(stop))
        check("a shortened base is refused before anything else", "full commit ID" in said.getvalue())

    good = f"# c\nfrankensim_rev\t{'a' * 40}\nclone\tasupersync\tb3:0\t{'b' * 40}\twhy\npack\tp\tb3:1\tparity\n"
    check("the pins are read by name", pins(good) == {"frankensim": "a" * 40, "asupersync": "b" * 40})
    refuses("a shortened pin is refused", lambda: pins(good.replace("b" * 40, "b" * 12)), SystemExit)
    refuses("a lock without FrankenSim is refused", lambda: pins(good.replace("frankensim_rev", "other")), SystemExit)
    print("failed" if failed else "all passed")
    return int(failed > 0)


def main() -> int:
    if not re.fullmatch(r"[1-8]", JOBS):
        raise SystemExit(f"FCHEM_LANE_JOBS is {JOBS!r}, not 1 to 8")
    if sys.argv[1:] == ["--test"]:
        return self_test()
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="do", required=True)
    e = sub.add_parser("export")
    e.add_argument("dir", type=pathlib.Path)
    e.add_argument("rev")
    e.add_argument("--site", type=pathlib.Path)
    r = sub.add_parser("run")
    r.add_argument("--base", required=True)
    j = sub.add_parser("remote")
    j.add_argument("rev")
    j.add_argument("--base", required=True)
    for name in ("--repo", "--dest"):
        j.add_argument(name, type=pathlib.Path, required=True)
    j.add_argument("--site", type=pathlib.Path)
    args, more = p.parse_known_args()
    if args.do == "run":
        return run(pathlib.Path.cwd(), args.base, more)
    if more:
        p.error(f"unknown arguments: {more}")
    if args.do == "remote":
        return remote(args.repo.resolve(), args.dest.resolve(), args.rev, args.base, args.site)
    print(export(pathlib.Path(__file__).resolve().parents[3], args.dir.resolve(), args.rev, args.site))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
