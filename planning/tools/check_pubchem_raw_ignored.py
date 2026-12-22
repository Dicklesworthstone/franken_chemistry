"""Local-only git check for the BD-039.04 PubChem raw retrieval (plan §32.4; beads D1; BD-039.04 step 3).

Usage: python3 -I planning/tools/check_pubchem_raw_ignored.py [--scratch <dir>]

Why not a cargo test: rch workers have no .git and tests never call git. Run this locally before the fixture is
staged. On the workspace repository it checks that `git check-ignore` reports the raw retrieval ignored by a rule in
a tracked .gitignore (not only by .git/info/exclude or core.excludesFile, which do not travel with the repository),
that `git ls-files cache/raw` is empty, and that the three committed fixture files are not ignored. Three planted
controls, each in a throwaway repository this script creates under --scratch (default: a new temporary directory,
left in place; this script deletes nothing), must fail the same checks: a .gitignore without the /cache/ rule, a file
under cache/raw/ entered in the index, and the /cache/ rule only in .git/info/exclude. The script never stages,
commits or changes anything in the workspace repository; the throwaway repositories are separate `git init`
directories.
"""
import os
import pathlib
import re
import subprocess
import sys
import tempfile

RAW = "cache/raw/pubchem/pug_rest_20cids_property.csv"
FIXTURES = [
    "crates/fchem-molgraph/tests/fixtures/pubchem_nih_smoke.tsv",
    "crates/fchem-molgraph/tests/fixtures/pubchem_nih_smoke.tier.toml",
    "crates/fchem-molgraph/tests/fixtures/pubchem_nih_smoke.expected.tsv",
]
WORKSPACE = pathlib.Path(__file__).resolve().parents[2]


GIT_REDIRECTS = ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY")


def git(repo, *args, data=None):
    # A throwaway repository ignores git's redirect variables: with an absolute GIT_DIR in the environment, its
    # init, update-index and add would write to that repository. The workspace keeps them (an export names
    # its history through GIT_DIR).
    env = None if pathlib.Path(repo) == WORKSPACE else {k: v for k, v in os.environ.items() if k not in GIT_REDIRECTS}
    return subprocess.run(["git", "-C", str(repo), *args], input=data, capture_output=True, text=True, timeout=60,
                          env=env)


def ignore_source(repo, path):
    """The file whose rule ignores `path` (`git check-ignore -v`: `<source>:<line>:<pattern>\t<path>`), or None."""
    p = git(repo, "check-ignore", "-v", path)
    match = re.match(r"(.*?):(\d+):[^\t]*\t", p.stdout) if p.returncode == 0 else None
    return match.group(1) if match else None


def findings(repo, raw=RAW, fixtures=FIXTURES):
    """Every way `repo` breaks the rule: raw path ignored by a tracked .gitignore, nothing under cache/raw tracked,
    fixtures not ignored."""
    out = []
    # Index-aware: a tracked path is reported as not ignored even when a rule matches it.
    p = git(repo, "check-ignore", "-q", raw)
    if p.returncode == 1:
        out.append(f"{raw} is not ignored")
    elif p.returncode != 0:
        out.append(f"git check-ignore failed on {raw}: {p.stderr.strip()}")
    else:
        # The rule must travel with the repository: .git/info/exclude and core.excludesFile are per clone or per
        # machine, so a raw path ignored only by them is committed from any other clone.
        source = ignore_source(repo, raw)
        tracked = source is not None and git(repo, "ls-files", "--error-unmatch", "--", source).returncode == 0
        if source is None or pathlib.PurePosixPath(source).name != ".gitignore" or not tracked:
            out.append(f"{raw} is ignored only by {source!r}, not by a tracked .gitignore")
    p = git(repo, "ls-files", "cache/raw")
    if p.returncode != 0:
        out.append(f"git ls-files failed: {p.stderr.strip()}")
    elif p.stdout.strip():
        out.append("tracked under cache/raw/: " + ", ".join(p.stdout.split()))
    for fixture in fixtures:
        p = git(repo, "check-ignore", "-q", fixture)
        if p.returncode == 0:
            out.append(f"{fixture} is ignored and could not be staged")
        elif p.returncode != 1:
            out.append(f"git check-ignore failed on {fixture}: {p.stderr.strip()}")
    return out


def throwaway(scratch, name, gitignore):
    repo = pathlib.Path(scratch) / name
    repo.mkdir(parents=True, exist_ok=False)
    p = git(repo, "init", "-q")
    if p.returncode != 0:
        sys.exit(f"FAIL git init {repo}: {p.stderr.strip()}")
    (repo / ".gitignore").write_text(gitignore)
    return repo


def main():
    scratch = sys.argv[sys.argv.index("--scratch") + 1] if "--scratch" in sys.argv else None
    scratch = tempfile.mkdtemp(prefix="bd039-04-git-check-", dir=scratch)
    gitignore = (WORKSPACE / ".gitignore").read_text()
    failed = False

    honest = findings(WORKSPACE)
    print(("PASS" if not honest else "FAIL") + f" workspace: {honest or 'raw path ignored, cache/raw untracked, fixtures stageable'}")
    failed |= bool(honest)

    # Planted 1: the /cache/ rule removed, so the raw path is not ignored.
    no_rule = throwaway(scratch, "no-cache-rule", "".join(
        line for line in gitignore.splitlines(keepends=True) if line.strip() != "/cache/"))
    got = findings(no_rule)
    caught = any("is not ignored" in f for f in got)
    print(("PASS" if caught else "FAIL") + f" planted no /cache/ rule: {got}")
    failed |= not caught

    # Planted 2: a file under cache/raw/ entered in the throwaway repository's index.
    tracked = throwaway(scratch, "tracked-raw", gitignore)
    planted = tracked / "cache/raw/pubchem/planted.csv"
    planted.parent.mkdir(parents=True)
    planted.write_text("CID,SMILES\n241,C1=CC=CC=C1\n")
    blob = git(tracked, "hash-object", "-w", "cache/raw/pubchem/planted.csv")
    index = git(tracked, "update-index", "--add", "--cacheinfo", f"100644,{blob.stdout.strip()},cache/raw/pubchem/planted.csv")
    if blob.returncode or index.returncode:
        sys.exit(f"FAIL could not plant the tracked file: {blob.stderr.strip()} {index.stderr.strip()}")
    got = findings(tracked, raw="cache/raw/pubchem/planted.csv")
    caught = any(f.startswith("tracked under cache/raw/") for f in got) and any("is not ignored" in f for f in got)
    print(("PASS" if caught else "FAIL") + f" planted tracked file: {got}")
    failed |= not caught

    # Planted 3: the /cache/ rule only in .git/info/exclude (per clone), the tracked .gitignore without it.
    local = throwaway(scratch, "info-exclude-only", "".join(
        line for line in gitignore.splitlines(keepends=True) if line.strip() != "/cache/"))
    add = git(local, "add", ".gitignore")
    if add.returncode:
        sys.exit(f"FAIL could not track the throwaway .gitignore: {add.stderr.strip()}")
    with open(local / ".git" / "info" / "exclude", "a") as exclude:
        exclude.write("/cache/\n")
    got = findings(local)
    caught = any("not by a tracked .gitignore" in f for f in got)
    print(("PASS" if caught else "FAIL") + f" planted rule only in .git/info/exclude: {got}")
    failed |= not caught

    print(f"throwaway repositories left in place under {scratch}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    os.environ.setdefault("GIT_CONFIG_NOSYSTEM", "1")
    main()
