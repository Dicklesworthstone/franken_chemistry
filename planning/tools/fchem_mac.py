#!/usr/bin/env python3
"""FW-76.12. Build fchem for this Apple silicon Mac from one commit, and compare its answers with the recorded ones.

`cargo` can be set up to send every build to Linux workers, and what they build does not run on a Mac. Here a worker
compiles for aarch64-apple-darwin and packs the inputs of the last link. Apple's cc links them on the Mac. Nothing is
compiled on the Mac. The worker gets the Mac standard library from the pinned toolchain of this checkout.

  fchem_mac.py [--rev REV] [--out FILE]   build REV (default HEAD), write FILE, by default the place where
                                          cargo would put it: annex/target/release/fchem
  fchem_mac.py --check FILE               ask FILE every recorded question and compare the answers byte for byte
"""
import argparse
import concurrent.futures as futures
import io
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
TARGET = "aarch64-apple-darwin"
STD = "mac-std.tar.gz"
PACK = "fchem-mac.tgz"
# The worker's cargo calls this script as the linker while this variable is set.
LINKING = "FCHEM_MAC_LINK_PACK"
# Compile jobs, and the build slots reserved for them. With a full queue, builds that ask for two hardly ever start.
JOBS = "1"
# Log lines inside an answer say when and by which build they were made, as in tests/golden.rs.
VARIES = ("ts", "git_rev", "elapsed_ms")
# What rch says when it could not hand the job to a worker.
NO_WORKER = ("all workers at capacity", "all workers unreachable", "no admissible workers", "queue_timeout",
             "daemon unavailable", "daemon socket refused")


def pack(args, dest):
    """Take the place of the linker: save its inputs, and its arguments with the names they have in the pack."""
    words = []
    for arg in args:
        if arg.startswith("@"):  # rustc writes a long command line to a file, one argument per line
            text = Path(arg[1:]).read_text(encoding="utf-8")
            words += [re.sub(r"\\(.)", r"\1", line) for line in text.splitlines()]
        else:
            words.append(arg)
    names = {}

    def packed(path):
        return "{HERE}/" + names.setdefault(path, f"{len(names):04d}-{Path(path).name}")

    shown, out, before = [], None, ""
    for word in words:
        if before == "-o":
            out = word
            shown.append("{OUT}")
        elif word.startswith("-Wl,"):
            shown.append(",".join(packed(part) if os.path.isfile(part) else part for part in word.split(",")))
        elif before != "-isysroot" and os.path.isfile(word):
            shown.append(packed(word))
        else:
            shown.append(word)
        before = word
    if out is None:
        raise ValueError("the linker was called without -o")
    with tarfile.open(dest, "w:gz", compresslevel=6) as tar:
        for path, name in names.items():
            tar.add(path, name)
        text = json.dumps(shown).encode()
        entry = tarfile.TarInfo("args.json")
        entry.size = len(text)
        tar.addfile(entry, io.BytesIO(text))
    Path(out).write_text("To be linked on a Mac.\n", encoding="utf-8")
    os.chmod(out, 0o755)


def link_arguments(shown, here, out):
    """The arguments for this Mac. cc finds the SDK by itself, and the worker had none. The libraries of the worker's folders are
    in the pack. If one were missing, cc would say so."""
    args, skip = [], False
    for word in shown:
        if skip or word in ("-isysroot", "-L"):
            skip = not skip
        elif word.startswith("/") and not word.startswith("/dev/"):
            raise ValueError(f"the link needs {word!r} from the worker")
        elif not word.startswith("-L"):
            args.append(word.replace("{HERE}", str(here)).replace("{OUT}", str(out)))
    return args


def link(archive, here, out):
    with tarfile.open(archive) as tar:
        tar.extractall(here, filter="data")
    shown = json.loads((here / "args.json").read_text(encoding="utf-8"))
    subprocess.run(["cc", *link_arguments(shown, here, out)], check=True)


def compile_for_mac(out, revision):
    """On the worker: build with a sysroot that also holds the Mac standard library. The toolchain stays as it is."""
    out.mkdir(parents=True, exist_ok=True)
    host = Path(subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip())
    sysroot = Path("mac_sysroot").resolve()
    (sysroot / "lib/rustlib" / TARGET).mkdir(parents=True)
    for folder in ("lib", "lib/rustlib"):
        for item in (host / folder).iterdir():
            if not (sysroot / folder / item.name).exists():
                (sysroot / folder / item.name).symlink_to(item)
    with tarfile.open(STD) as tar:
        tar.extractall(sysroot / "lib/rustlib" / TARGET, filter="data")
    sdk = Path("mac_no_sdk").resolve()
    sdk.mkdir()
    linker = Path(__file__).resolve()
    linker.chmod(0o755)
    env = {key: value for key, value in os.environ.items() if key not in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS")}
    env |= {"CARGO_BUILD_BUILD_DIR": "{workspace-root}/target", "FCHEM_GIT_REV": revision, "SDKROOT": str(sdk),
            LINKING: str((out / PACK).resolve())}
    return subprocess.run([
        "cargo", "build", "-j", JOBS, "--release", "--locked", "--manifest-path", "annex/Cargo.toml", "-p", "fchem-cli",
        "--target", TARGET, "--config", f'target.{TARGET}.linker="{linker}"',
        "--config", f'target.{TARGET}.rustflags=["--sysroot={sysroot}"]',
        "--config", 'profile.release.strip="none"',  # the worker has no strip for Mac programs
    ], env=env, check=False).returncode


def masked(text):
    return re.sub(rf'"({"|".join(VARIES)})":[^,}}]*', r'"\1":"varies"', text)


def difference(recorded, line):
    """What is wrong with the answer `line` to a recorded question, or None."""
    asked, wanted = recorded.rstrip("\n").split("\n", 1)
    try:
        claim = json.loads(line)["claim_class"]
        head, tail = line.rstrip("\n").rsplit(',"provenance":', 1)
        payload = head.split(',"payload":', 1)[1]
        refusal = tail.split(',"refusal":', 1)[1].rsplit(',"replay_handle":', 1)[0]
    except (KeyError, IndexError, TypeError, ValueError):
        return f"no envelope: {line[:200]!r}"
    if claim != json.loads(asked)["claim_class"]:
        return f"claim class {claim}"
    got, wanted = masked(f'{{"payload":{payload},"refusal":{refusal}}}'), masked(wanted)
    if got == wanted:
        return None
    at = next((i for i, (a, b) in enumerate(zip(got, wanted)) if a != b), min(len(got), len(wanted)))
    return f"{got[max(0, at - 30):at + 60]!r}, recorded {wanted[max(0, at - 30):at + 60]!r}"


def check(program, tree):
    """Ask every recorded question of `tree`. The number of answers that differ from the recorded ones."""
    questions = sorted((tree / "annex/fchem-cli/tests/golden").glob("*.json"))
    if not questions:
        raise ValueError(f"{tree} holds no recorded answers")

    def ask(path):
        recorded = path.read_text(encoding="utf-8")
        args = json.loads(recorded.split("\n", 1)[0])["args"]
        ran = subprocess.run([program, *args, "--format", "json"], cwd=tree, capture_output=True, text=True, timeout=300,
                             stdin=subprocess.DEVNULL, check=False)
        return path.name, difference(recorded, ran.stdout)

    with futures.ThreadPoolExecutor(4) as pool:
        wrong = [(name, why) for name, why in pool.map(ask, questions) if why]
    for name, why in wrong:
        print(f"DIFFERS {name}: {why}")
    print(f"{len(questions) - len(wrong)} of {len(questions)} recorded answers are the same", flush=True)
    return len(wrong)


def never_started(log):
    return "Selected worker" not in log and any(words in log for words in NO_WORKER)


def refused_unstarted(log):
    """A worker can take the job and still refuse to start it, for want of cores or disk. rch's own record settles whether
    anything ran."""
    ids = set(re.findall(r"rchw-[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", log))
    if '"started":false' not in log or len(ids) != 1:
        return False
    ran = subprocess.run(["rch", "--json", "jobs", "recover", *ids, "--timeout-secs", "60"], capture_output=True, text=True,
                         check=False)
    try:
        job = json.loads(ran.stdout)["data"]
        return job["terminal_acknowledged"] is True and job["command_started"] is False
    except (KeyError, TypeError, ValueError):
        return False


def why_it_ended(log):
    """A worker that is too slow is stopped after an hour. That says nothing about the code, and neither does a cancelled job."""
    if "cancelled before remote admission" in log and "Selected worker" not in log:
        return "the job was cancelled before a worker took it"
    if "completion is unconfirmed" in log and not re.search(r"^error(\[|:)", log, re.MULTILINE):
        return ("the worker stopped before the build was complete, and shows no error of the compiler. A run may take one hour, "
                "and a busy worker needs longer. Try again later")
    return "the build failed"


def on_a_worker(tree, results, revision, log, pause=120, tries=600):
    """Let a worker compile `tree`. Ask again while no worker takes it, and never after one has started."""
    env = os.environ | {"RCH_REQUIRE_REMOTE": "1", "RCH_BUILD_SLOTS": JOBS, "RCH_SYNC_TIMEOUT_MS": "400000",
                        # rch ends a waiting job after 24 hours. If this gave up long before, the job would stay unsettled.
                        "RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS": "82800"}
    told = False
    for left in reversed(range(tries)):
        with log.open("wb") as file:
            code = subprocess.run(
                ["rch", "exec", "--job", "--require-remote", "--result-dir", "mac_out", "--result-dest", str(results), "--",
                 "python3", "-I", "planning/tools/fchem_mac.py", "--compile", "mac_out", revision],
                cwd=tree, env=env, stdout=file, stderr=subprocess.STDOUT, check=False).returncode
        if code == 0:
            return
        said = log.read_text(encoding="utf-8", errors="replace")
        if not left or not (never_started(said) or refused_unstarted(said)):
            raise ValueError(f"{why_it_ended(said)}, see {log}:\n{said[-1500:]}")
        if not told:
            print(f"No worker has room for this now. This asks again every {pause} s, for up to "
                  f"{tries * pause // 3600} hours.", flush=True)
            told = True
        time.sleep(pause)


def build(rev, out):
    if (platform.system(), platform.machine()) != ("Darwin", "arm64"):
        raise ValueError("this links for the machine it runs on, and that has to be an Apple silicon Mac")
    for tool in ("rch", "cc"):
        if shutil.which(tool) is None:
            raise ValueError(f"{tool} is not on the PATH")

    def output(*command):
        return subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()

    revision = output("git", "rev-parse", "--verify", f"{rev}^{{commit}}")
    parent = os.environ.get("BIG_SCRATCH") or os.environ.get("TMPDIR")
    work = Path(tempfile.mkdtemp(prefix="fchem-mac-", dir=parent)).resolve()
    print(f"Building {revision} in {work}. Once a worker is free, it can need up to an hour. "
          "With a long queue that can take many hours. Keep this running, or its place in the queue is lost.", flush=True)
    tree, results, here = work / "tree", work / "results", work / "link"
    for folder in (tree, results, here):
        folder.mkdir()
    subprocess.run(["git", "archive", "-o", str(work / "tree.tar"), revision], cwd=ROOT, check=True)
    with tarfile.open(work / "tree.tar") as tar:
        tar.extractall(tree, filter="data")
    # The worker has to use the slots that are reserved here, whatever version of this script REV holds.
    shutil.copy2(__file__, tree / "planning/tools" / Path(__file__).name)
    std = Path(output("rustc", "--print", "sysroot")) / "lib/rustlib" / TARGET / "lib"
    with tarfile.open(tree / STD, "w:gz", compresslevel=1) as tar:
        tar.add(std, "lib")
    on_a_worker(tree, results, revision, work / "rch.log")
    archives = list(results.rglob(PACK))
    if len(archives) != 1:
        raise ValueError(f"the worker returned {len(archives)} packs in {results}")
    made = work / "fchem"
    link(archives[0], here, made)
    if check(made, tree):
        raise ValueError(f"{made} answers differently, so it was not installed")
    out.parent.mkdir(parents=True, exist_ok=True)
    beside = out.with_name(f"{out.name}.{os.getpid()}")
    shutil.copy2(made, beside)
    os.replace(beside, out)
    print(f"{out} is fchem of {revision}")


def main():
    if LINKING in os.environ:
        pack(sys.argv[1:], os.environ[LINKING])
        return 0
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--rev", default="HEAD")
    target = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "annex/target")
    parser.add_argument("--out", type=Path, default=target / "release/fchem")
    parser.add_argument("--check", type=Path, metavar="FILE")
    parser.add_argument("--compile", nargs=2, metavar=("OUT", "REVISION"), help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.compile:
        return compile_for_mac(Path(args.compile[0]), args.compile[1])
    if args.check:
        return 1 if check(args.check.resolve(), ROOT) else 0
    build(args.rev, args.out.absolute())
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, subprocess.SubprocessError, tarfile.TarError) as error:
        sys.exit(f"fchem_mac: {error}")
