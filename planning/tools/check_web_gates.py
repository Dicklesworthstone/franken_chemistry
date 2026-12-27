"""Exercise the final site check on the real output and four independently altered copies (FW-68.01)."""
import argparse
import errno
import os
import re
import shutil
import subprocess
import sys
from contextlib import redirect_stdout
from pathlib import Path
from tempfile import gettempdir, mkdtemp
from time import monotonic

sys.path.insert(0, str(Path(__file__).resolve().parent))
from notebook_log import ROOT, record_check

GATES = {
    "claims": "error: Review changed claims: /#fig-hero",
    "language": "error: Unregistered strong language or missing passage in public.",
    "priority": "website: unreviewed priority wording or missing passages.",
    "module": "AssertionError: The downloadable module differs from the checked module",
}


def replace_once(source, marker, replacement):
    if source.count(marker) != 1:
        raise ValueError(f"expected one occurrence of {marker!r}")
    return source.replace(marker, replacement)


def variants(site):
    home = (site / "index.html").read_bytes()
    error = (site / "404.html").read_bytes()
    engine = re.findall(rb'<meta name="fchem-engine" content="/(assets/engine-[a-f0-9]+\.wasm)">', home)
    if len(engine) != 1:
        raise ValueError("expected one engine download")
    module = engine[0].decode("ascii")
    return {
        "claims": ("index.html", replace_once(home, b"Try the Rust calculators in your browser.",
                                            b"Try the Rust calculators on this page.")),
        "language": ("404.html", replace_once(error, b"</main>", b"<p>Guaranteed cooling performance.</p></main>")),
        "priority": ("404.html", replace_once(error, b"</main>",
                                             b"<p>We claim priority for this cooling material.</p></main>")),
        "module": (module, (site / module).read_bytes() + b"\0"),
    }


def run_check(command, env, diagnostic):
    # Bun's piped stderr has ended at byte 512, partway through the rejection.
    # Keep a fresh regular file per process, outside the site being checked.
    with diagnostic.open("x+", encoding="utf-8") as log:
        try:
            result = subprocess.run(command, cwd=ROOT / "web", env=env, stdout=subprocess.PIPE,
                                    stderr=log, text=True, timeout=30, check=False)
        except subprocess.TimeoutExpired as error:
            raise ValueError(f"{diagnostic.stem} site check exceeded {error.timeout} s. "
                             f"Diagnostic file: {diagnostic}") from error
        log.seek(0)
        result.stderr = log.read()
        return result


def check(site, diagnostic):
    env = dict(os.environ, OUT_DIR=str(site), NO_COLOR="1")
    env.pop("FW69_LOG", None)  # Altered pages must never earn a page-check receipt.
    return run_check(["bun", "src/check.ts"], env, diagnostic)


def require_rejection(name, result):
    if result.returncode == 0:
        raise ValueError(f"{name}: check accepted the planted violation")
    # Bun also prints source excerpts. Match the diagnostic line itself.
    if result.returncode != 1 or not any(line.startswith(GATES[name]) for line in result.stderr.splitlines()):
        raise ValueError(f"{name}: unexpected failure ({result.returncode})\n{result.stderr[-1500:]}")


def validate_cases(site, cases):
    if cases.keys() != GATES.keys():
        raise ValueError("incomplete web gate fixtures")
    for name, (target, altered) in cases.items():
        if altered == (site / target).read_bytes():
            raise ValueError(f"{name}: fixture made no change")


def exercise(site, results):
    volume = os.getenv("BUILD_SSD")
    scratch = (Path(volume) / "scratch" if volume else Path(gettempdir())).resolve()
    if scratch.resolve().is_relative_to(site):
        raise ValueError("scratch must be outside the site")
    scratch.mkdir(parents=True, exist_ok=True)
    work = Path(mkdtemp(prefix="fchem-web-gates-", dir=scratch))
    baseline = check(site, work / "baseline.stderr")
    if baseline.returncode or "internal references and the exact Markdown download." not in baseline.stdout:
        raise ValueError(f"clean site check did not finish successfully\n{baseline.stderr[-1500:]}")
    results["baseline"] = baseline.returncode
    cases = variants(site)
    validate_cases(site, cases)
    copies = {}
    for name, (target, altered) in cases.items():
        def copy(source, dest, *, target=target, altered=altered):
            # The changed file always gets a fresh inode. Never edit a shared link.
            if Path(source) == site / target:
                with open(dest, "xb") as out:
                    out.write(altered)
                return
            try:
                os.link(copies.get(source, source), dest)
            except OSError as exc:
                if exc.errno != errno.EXDEV:
                    raise
                shutil.copyfile(source, dest)
                copies[source] = dest

        preview = shutil.copytree(site, work / name, copy_function=copy)
        result = check(preview, work / f"{name}.stderr")
        require_rejection(name, result)
        results[name] = result.returncode
        print(f"{name}: caught {target} change")


def site_digest(site):
    paths = []
    for path in sorted(site.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"expected self-contained site, found symlink {path.relative_to(site)}")
        if path.is_file():
            paths.append(path)
    if not paths:
        raise ValueError("empty site")
    manifest = subprocess.check_output(["b3sum", "--num-threads", "1", "--no-names", *paths], timeout=15)
    names = [str(p.relative_to(site)).encode() for p in paths]
    listing = b"".join(d + b" " + n + b"\0" for n, d in zip(names, manifest.splitlines(), strict=True))
    return "b3:" + subprocess.check_output(["b3sum", "--no-names"], input=listing, timeout=15).decode().strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--site", type=Path, required=True)
    parser.add_argument("--emit-log", action="store_true",
                        help="send the single JSON record to CI instead of appending to the source tree")
    args = parser.parse_args()
    start = monotonic()
    results = {}
    digest = None
    status = 1
    try:
        site = args.site.resolve(strict=True)
        digest = site_digest(site)
        with redirect_stdout(sys.stderr if args.emit_log else sys.stdout):
            exercise(site, results)
        if results != {"baseline": 0, "claims": 1, "language": 1, "priority": 1, "module": 1}:
            raise ValueError("incomplete site gate results")
        if digest != site_digest(site):
            raise ValueError("site changed during checks")
        status = 0
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(error, file=sys.stderr)
    sources = [ROOT / path for path in ("web/package.json", "web/src/check.ts", "web/src/claims.ts",
               "web/src/readme-status.ts", "README.md", "fchem-claims.json", "docs/delivery/G-WEDGE-00.md",
               "web/src/claim-language.ts", "web/src/claim-review.json", "web/src/claim-language.json",
               "planning/tools/check_novelty.py", "docs/lab-notebook/NOVELTY_LOG.md")]
    record_check(__file__, "FW-68.01", "web-gates", start, status, sources, arguments=sys.argv[1:],
                 default_log=ROOT / "docs/delivery/FW-68/log.jsonl", plan_bead="BD-001",
                 revision=os.getenv("FCHEM_GIT_REV"), emit_log=args.emit_log,
                 exit_codes=results, caught=len(results.keys() & GATES.keys()),
                 expected=len(GATES), site_digest=digest)
    if not args.emit_log and status == 0:
        print(f"FW-68.01 checked site {digest}")
    return status


if __name__ == "__main__":
    raise SystemExit(main())
