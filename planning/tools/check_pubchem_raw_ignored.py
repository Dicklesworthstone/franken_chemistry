"""Local-only git check for the BD-039.04 PubChem raw retrieval (plan §32.4; beads D1; BD-039.04 step 3).

Usage: python3 -I planning/tools/check_pubchem_raw_ignored.py [--scratch <dir>]

Why not a cargo test: rch workers have no .git and tests never call git. Run this locally before the fixture is
staged. On the workspace repository it checks that `git check-ignore` reports the raw retrieval ignored, that
`git ls-files cache/raw` is empty, and that the three committed fixture files are not ignored. Two planted controls,
each in a throwaway repository this script creates under --scratch (default: a new temporary directory, left in
place; this script deletes nothing), must fail the same checks: a .gitignore without the /cache/ rule, and a file
under cache/raw/ entered in the index. The script never stages, commits or changes anything in the workspace
repository; the throwaway repositories are separate `git init` directories.
"""
import os
import pathlib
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


def git(repo, *args, data=None):
    return subprocess.run(["git", "-C", str(repo), *args], input=data, capture_output=True, text=True, timeout=60)


def findings(repo, raw=RAW, fixtures=FIXTURES):
    """Every way `repo` breaks the rule: raw path ignored, nothing under cache/raw tracked, fixtures not ignored."""
    out = []
    # Index-aware: a tracked path is reported as not ignored even when a rule matches it.
    p = git(repo, "check-ignore", "-q", raw)
    if p.returncode == 1:
        out.append(f"{raw} is not ignored")
    elif p.returncode != 0:
        out.append(f"git check-ignore failed on {raw}: {p.stderr.strip()}")
    p = git(repo, "ls-files", "cache/raw")
    if p.returncode != 0:
        out.append(f"git ls-files failed: {p.stderr.strip()}")
    elif p.stdout.strip():
        out.append("tracked under cache/raw/: " + ", ".join(p.stdout.split()))
    for fixture in fixtures:
        p = git(repo, "check-ignore", "-q", fixture)
        if p.returncode == 0:
            out.append(f"{fixture} is ignored and could not be staged")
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

    print(f"throwaway repositories left in place under {scratch}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    os.environ.setdefault("GIT_CONFIG_NOSYSTEM", "1")
    main()
