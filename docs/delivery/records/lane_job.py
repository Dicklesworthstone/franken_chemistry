#!/usr/bin/env python3
"""Run the whole merge lane as one worker job (BD-027.07, BD-027.14; docs/delivery/CI.md).

    lane_job.py export DIR REV [--site DIR]      here: write commit REV to the new directory DIR
    lane_job.py run --base REV [CI ARGUMENT]...  in DIR on a Linux worker: fetch the pinned clones, then run the lane
    lane_job.py --test

The lane needs things a source export lacks. `export` adds the history, in a read-only Git directory that nothing can
commit to (`AGENTS.md` allows no second clone), and the built site. `run` fetches each `.deps/` clone at the revision
`upstream.lock` pins, which `check-stack-lock` then compares with the digests recorded there. For `web-gates` it installs
the packages `web/bun.lock` pins and takes the engine from the site, which the gate compares with the reviewed digest. It
compiles beside the tests, so no check waits in the build queue. The log and the journey receipts come back in `lane-out/`.

A run with `--only` is PARTIAL and is never a CI verdict.
"""
from __future__ import annotations

import argparse
import concurrent.futures
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

REMOTE = "https://github.com/Dicklesworthstone/"
# The site travels as `site-input`, because `.rchignore` may leave out every path that ends in `web/out`.
HISTORY, SITE, OUT = "git-input", "site-input", "lane-out"
REDIRECTS = ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY")


def clean_env(**more: str) -> dict[str, str]:
    """The environment without anything that points Git at another repository."""
    return {**{k: v for k, v in os.environ.items() if k not in REDIRECTS}, "GIT_TERMINAL_PROMPT": "0", **more}


def git(where: pathlib.Path, *args: str, env: dict[str, str] | None = None, input: bytes | None = None,
        stdout=None, capture_output: bool = False, text: bool = False) -> subprocess.CompletedProcess:
    return subprocess.run(["git", "-C", str(where), *args], check=True, env=env or clean_env(), timeout=900,
                          input=input, stdout=stdout, capture_output=capture_output, text=text)


def export(repo: pathlib.Path, dest: pathlib.Path, rev: str, site: pathlib.Path | None) -> str:
    rev = git(repo, "rev-parse", "--verify", rev + "^{commit}", capture_output=True, text=True).stdout.strip()
    dest.mkdir(parents=True)
    tree = git(repo, "archive", rev, capture_output=True).stdout
    subprocess.run(["tar", "-x", "-C", str(dest)], input=tree, check=True)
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
    (history / "info/exclude").write_text(f"/{HISTORY}/\n/{SITE}/\n/{OUT}/\n/.rch/\n")
    git(dest, "read-tree", rev, env=clean_env(GIT_DIR=str(history)))
    for folder, _, files in os.walk(history, topdown=False):
        for name in files:
            os.chmod(os.path.join(folder, name), 0o444)
        os.chmod(folder, 0o555)
    (dest / ".rch").mkdir()
    (dest / ".rch/config.toml").write_text("[compilation]\ndisk_headroom_gib = 16\n")
    if site:
        shutil.copytree(site, dest / SITE)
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


def run(root: pathlib.Path, base: str, more: list[str]) -> int:
    rev = (root / HISTORY / "HEAD").read_text().strip()
    missing = {n: r for n, r in pins((root / "upstream.lock").read_text()).items() if not (root / ".deps" / n).exists()}
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        list(pool.map(lambda item: fetch(root, *item), missing.items()))
    if (root / SITE).exists():
        web_inputs(root)
    env = clean_env(GIT_DIR=HISTORY, GIT_WORK_TREE=".", GIT_OPTIONAL_LOCKS="0", FCHEM_GIT_REV=rev, FCHEM_MERGE_BASE=base)
    lane = ["cargo", "run", "-j", "2", "--locked", "-p", "xtask", "--", "ci", "--lane", "merge", "--jobs", "2"]
    return subprocess.run([*lane, "--out-root", OUT, *more], cwd=root, env=env).returncode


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
        (top / "site").mkdir()
        (top / "site/index.html").write_text("x")

        dest = top / "export"
        check("the export is the commit asked for", export(repo, dest, "HEAD", top / "site") == revs[1])
        inside = clean_env(GIT_DIR=HISTORY, GIT_WORK_TREE=".", GIT_OPTIONAL_LOCKS="0")
        ask = lambda *a: subprocess.run(["git", *a], cwd=dest, env=inside, capture_output=True, text=True)
        check("its files are the commit's, not the checkout's", (dest / "a.txt").read_text() == "two\n")
        check("Git sees no difference and no stray file", ask("status", "--porcelain").stdout == "")
        check("the earlier commit is there to compare with", ask("show", f"{revs[0]}:a.txt").stdout == "one\n")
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
        refuses("an existing directory is left alone", lambda: export(repo, dest, "HEAD", None), FileExistsError)
        refuses("an unknown revision is refused", lambda: export(repo, top / "none", "f" * 40, None), subprocess.CalledProcessError)

        fetch(dest, "source", revs[0], remote=f"{top}/")
        clone = dest / ".deps/source"
        head = git(clone, "rev-parse", "HEAD", capture_output=True, text=True).stdout.strip()
        check("a clone is fetched at its pin, not at the latest commit", (head, (clone / "a.txt").read_text()) == (revs[0], "one\n"))
        for folder, _, _ in os.walk(dest / HISTORY):
            os.chmod(folder, 0o755)  # so the temporary directory can be removed

    good = f"# c\nfrankensim_rev\t{'a' * 40}\nclone\tasupersync\tb3:0\t{'b' * 40}\twhy\npack\tp\tb3:1\tparity\n"
    check("the pins are read by name", pins(good) == {"frankensim": "a" * 40, "asupersync": "b" * 40})
    refuses("a shortened pin is refused", lambda: pins(good.replace("b" * 40, "b" * 12)), SystemExit)
    refuses("a lock without FrankenSim is refused", lambda: pins(good.replace("frankensim_rev", "other")), SystemExit)
    print("failed" if failed else "all passed")
    return int(failed > 0)


def main() -> int:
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
    args, more = p.parse_known_args()
    if args.do == "run":
        return run(pathlib.Path.cwd(), args.base, more)
    if more:
        p.error(f"unknown arguments: {more}")
    print(export(pathlib.Path(__file__).resolve().parents[3], args.dir.resolve(), args.rev, args.site))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
