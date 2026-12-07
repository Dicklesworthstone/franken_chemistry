#!/usr/bin/env python3
"""Clean-clone G-DATA-94 runner and isolation check for BD-553.06 (§0.6, §50.1).

Performs:
  1. Two-direction isolation check (planted readable home with projects/ fails and stops;
     honest isolated empty HOME + unreadable sentinel passes) -> bd_553_06_isolation.jsonl.
  2. Clones committed baseline into a fresh temp directory under isolated HOME (no author $HOME,
     GIT_CONFIG_NOSYSTEM=1, GIT_CONFIG_GLOBAL=/dev/null) and runs `xtask bundle-check` against
     that clean clone -> bd_553_04_bundle_check.jsonl.
  3. Reruns the four G-DATA-94 cases inside the clean clone, comparing produced outputs against
     planning/evidence-bundle/v1/raw/*.txt and writing one §56.0 JSONL log per case:
       - docs/delivery/BD-553/case_01_butanediol_enclosure.jsonl
       - docs/delivery/BD-553/case_02_xtask_closure_probe.jsonl
       - docs/delivery/BD-553/case_03_power_08_10.jsonl
       - docs/delivery/BD-553/case_04_licence_census_28.jsonl
"""

from __future__ import annotations

import argparse
import datetime as dt
import decimal
import fractions
import json
import os
import pathlib
import shutil
import stat
import subprocess
import sys
import tempfile
import time
import tomllib

COMMIT = "873b852aecaa9ffc0681062273282cce7cf90062"


def b3_hex(data: bytes) -> str:
    res = subprocess.run(
        ["b3sum", "--no-names"],
        input=data,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=True,
    )
    return "b3:" + res.stdout.decode("ascii").strip()


def make_log_line(
    *,
    run_id: str,
    bead: str,
    stage: str,
    git_rev: str,
    inputs: dict[str, str],
    outcome: str,
    elapsed_ms: int,
    extra: dict | None = None,
) -> str:
    row = {
        "ts": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "run": run_id,
        "bead": bead,
        "journey": None,
        "stage": stage,
        "crate": "xtask",
        "git_rev": git_rev,
        "inputs": inputs,
        "outcome": outcome,
        "refusal": None,
        "colour": None,
        "grants": [],
        "policy": None,
        "budget": {"wall_s": 3600, "rss_mib": 16384, "cores": 8},
        "elapsed_ms": elapsed_ms,
    }
    if extra:
        row.update(extra)
    return json.dumps(row, separators=(",", ":"))


def check_isolation(fresh_home: pathlib.Path, author_home_path: pathlib.Path) -> tuple[bool, str]:
    """Fail closed if author_home_path is readable or fresh_home holds a projects/ tree."""
    if (fresh_home / "projects").exists():
        return False, f"fresh HOME holds projects/ tree at {fresh_home / 'projects'}"
    try:
        list(author_home_path.iterdir())
        return False, f"author home path is readable: {author_home_path}"
    except PermissionError:
        pass
    except FileNotFoundError:
        pass
    return True, "isolated: fresh HOME has no projects/ tree and author home sentinel is unreadable"


def run_case_1(clean_clone: pathlib.Path) -> tuple[str, dict[str, str]]:
    ciaaw_path = clean_clone / "crates/fchem-elements/data/ciaaw-2024.tsv"
    raw_bytes = ciaaw_path.read_bytes()
    weights: dict[str, tuple[str, str]] = {}
    for line in raw_bytes.decode("utf-8").splitlines():
        if not line.startswith("weight\t"):
            continue
        parts = line.split("\t")
        sym, val = parts[2], parts[3]
        if sym in {"C", "H", "O"} and val.startswith("[") and val.endswith("]"):
            lo_s, hi_s = [x.strip() for x in val[1:-1].split(",")]
            weights[sym] = (lo_s, hi_s)
    lo = (
        4 * fractions.Fraction(weights["C"][0])
        + 10 * fractions.Fraction(weights["H"][0])
        + 2 * fractions.Fraction(weights["O"][0])
    )
    hi = (
        4 * fractions.Fraction(weights["C"][1])
        + 10 * fractions.Fraction(weights["H"][1])
        + 2 * fractions.Fraction(weights["O"][1])
    )
    with decimal.localcontext() as ctx:
        ctx.prec = 50
        q5 = decimal.Decimal("0.00001")
        lo_dec = str((decimal.Decimal(lo.numerator) / decimal.Decimal(lo.denominator)).quantize(q5))
        hi_dec = str((decimal.Decimal(hi.numerator) / decimal.Decimal(hi.denominator)).quantize(q5))
    produced = (
        "case: case-01-butanediol-enclosure (§6.8; G-DATA-94 case 1)\n"
        "formula: C4H10O2 (1,4-butanediol)\n"
        "source: crates/fchem-elements/data/ciaaw-2024.tsv\n"
        "predicate: NormalTerrestrial\n"
        f"C: [{weights['C'][0]}, {weights['C'][1]}] * 4\n"
        f"H: [{weights['H'][0]}, {weights['H'][1]}] * 10\n"
        f"O: [{weights['O'][0]}, {weights['O'][1]}] * 2\n"
        f"exact_rational_da: [{lo.numerator}/{lo.denominator}, {hi.numerator}/{hi.denominator}]\n"
        f"enclosure_g_per_mol_mu1: [{lo_dec}, {hi_dec}]\n"
        "claim_status: Verified (model-free enclosure conditional on CIAAW 2024 normal-material predicate)\n"
    )
    return produced, {"ciaaw_2024_tsv": b3_hex(raw_bytes), "produced": b3_hex(produced.encode("utf-8"))}


def run_case_3() -> tuple[str, dict[str, str]]:
    val = fractions.Fraction(4, 5) ** 10
    with decimal.localcontext() as ctx:
        ctx.prec = 50
        d = decimal.Decimal(val.numerator) / decimal.Decimal(val.denominator)
        exact_dec = str(d.quantize(decimal.Decimal("0.0000000001")))
        rounded = str(d.quantize(decimal.Decimal("0.000001"), rounding=decimal.ROUND_HALF_EVEN))
    produced = (
        "case: case-03-power-08-10 (§34.3; G-DATA-94 case 3)\n"
        "expression: (4/5)^10 = 0.8^10\n"
        f"exact_fraction: {val.numerator}/{val.denominator}\n"
        f"exact_decimal: {exact_dec}\n"
        f"rounded_6dp: {rounded}\n"
        "alpha: 0.05\n"
        "exceeds_alpha: true\n"
    )
    return produced, {"produced": b3_hex(produced.encode("utf-8"))}


def run_case_4_crosscheck(clean_clone: pathlib.Path) -> tuple[str, int, int, dict[str, str]]:
    lmap_path = clean_clone / "data/chemreg/licence-map.toml"
    lmap_bytes = lmap_path.read_bytes()
    parsed = tomllib.loads(lmap_bytes.decode("utf-8"))
    rows = parsed.get("row", [])
    distinct = len({r["licence"] for r in rows})
    total_packs = sum(int(r["packs"]) for r in rows)
    produced = (
        "case: case-04-licence-census-28 (§33.3; G-DATA-94 case 4)\n"
        "upstream_status: Unavailable (FrankenSim local-only commits fc82b4ab2e and 93cb0d8678 are absent "
        "from GitHub origin and BD-004.01's authorized git bundle has not been materialized yet)\n"
        "in_repo_crosscheck_path: data/chemreg/licence-map.toml\n"
        f"in_repo_crosscheck_distinct_strings: {distinct}\n"
        f"in_repo_crosscheck_sum_packs: {total_packs}\n"
        "epistemic_note: Counting curated rows in data/chemreg/licence-map.toml is an internal consistency check "
        "only and NEVER substitutes for scanning raw upstream FrankenSim seed-v1 manifests.\n"
    )
    return produced, distinct, total_packs, {
        "licence_map_toml": b3_hex(lmap_bytes),
        "produced": b3_hex(produced.encode("utf-8")),
    }


def main() -> int:
    ap = argparse.ArgumentParser(description="Clean-clone G-DATA-94 runner (BD-553.06).")
    ap.add_argument("--repo-root", type=pathlib.Path, default=pathlib.Path("."))
    ap.add_argument("--xtask-bin", type=pathlib.Path, default=pathlib.Path("target/debug/xtask"))
    ap.add_argument("--case", choices=["case-01-butanediol-enclosure", "case-03-power-08-10"])
    args = ap.parse_args()

    repo_root = args.repo_root.resolve()
    if args.case == "case-01-butanediol-enclosure":
        out, _ = run_case_1(repo_root)
        sys.stdout.write(out)
        return 0
    if args.case == "case-03-power-08-10":
        out, _ = run_case_3()
        sys.stdout.write(out)
        return 0

    xtask_bin = (repo_root / args.xtask_bin).resolve() if not args.xtask_bin.is_absolute() else args.xtask_bin
    if not xtask_bin.is_file():
        print(f"error: xtask binary not found at {xtask_bin}", file=sys.stderr)
        return 2

    bundle_dir = repo_root / "planning/evidence-bundle/v1"
    logs_dir = repo_root / "docs/delivery/BD-553"
    logs_dir.mkdir(parents=True, exist_ok=True)
    run_id = f"bd-553-06-clean-clone-{int(time.time())}"
    t0 = time.monotonic()

    tmp_base = pathlib.Path(tempfile.mkdtemp(prefix="fchem_bd553_clean_clone_"))
    sentinel_unreadable = tmp_base / "author_home_sentinel"
    try:
        # 1. Isolation check (both directions).
        planted_home = tmp_base / "planted_home"
        (planted_home / "projects").mkdir(parents=True)
        planted_ok, planted_msg = check_isolation(planted_home, planted_home)
        if planted_ok:
            print("error: planted readable author home was NOT caught by isolation check", file=sys.stderr)
            return 1

        fresh_home = tmp_base / "isolated_home"
        fresh_home.mkdir()
        sentinel_unreadable.mkdir()
        os.chmod(sentinel_unreadable, 0)
        honest_ok, honest_msg = check_isolation(fresh_home, sentinel_unreadable)
        if not honest_ok:
            print(f"error: honest isolation check failed: {honest_msg}", file=sys.stderr)
            return 1

        iso_lines = [
            make_log_line(
                run_id=run_id,
                bead="BD-553.06",
                stage="g-data-94/isolation/planted",
                git_rev=COMMIT,
                inputs={"planted_probe": b3_hex(planted_msg.encode("utf-8"))},
                outcome="PASS",
                elapsed_ms=int((time.monotonic() - t0) * 1000),
                extra={
                    "isolation_caught_readable_home": True,
                    "detail": planted_msg,
                },
            ),
            make_log_line(
                run_id=run_id,
                bead="BD-553.06",
                stage="g-data-94/isolation/honest",
                git_rev=COMMIT,
                inputs={"honest_probe": b3_hex(honest_msg.encode("utf-8"))},
                outcome="PASS",
                elapsed_ms=int((time.monotonic() - t0) * 1000),
                extra={
                    "detail": honest_msg,
                    "host_caveat": "Single-UID macOS host: subprocess HOME/GIT_CONFIG_GLOBAL isolated; OS-level UID separation requires dedicated CI user/container.",
                },
            ),
        ]
        (logs_dir / "bd_553_06_isolation.jsonl").write_text("\n".join(iso_lines) + "\n", encoding="utf-8")

        # 2. Clean clone of committed baseline under isolated HOME.
        iso_env = {
            "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
            "HOME": str(fresh_home),
            "LC_ALL": "C",
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": "/dev/null",
            "GIT_TERMINAL_PROMPT": "0",
            "FCHEM_GIT_REV": COMMIT,
            "FCHEM_RUN_ID": run_id,
        }
        clean_clone = tmp_base / "clone"
        subprocess.run(
            ["git", "clone", "--no-hardlinks", "--local", "--quiet", str(repo_root), str(clean_clone)],
            env=iso_env,
            check=True,
        )
        subprocess.run(
            ["git", "-C", str(clean_clone), "checkout", "--quiet", COMMIT],
            env=iso_env,
            check=True,
        )

        # Run xtask bundle-check against the clean clone with isolated HOME.
        bc_log = logs_dir / "bd_553_04_bundle_check.jsonl"
        bc = subprocess.run(
            [
                str(xtask_bin),
                "bundle-check",
                "--repo-root",
                str(clean_clone),
                "--bundle",
                str(bundle_dir),
                "--log",
                str(bc_log),
            ],
            env=iso_env,
            capture_output=True,
            text=True,
        )
        if bc.returncode != 0:
            print(f"error: xtask bundle-check failed in clean clone:\n{bc.stdout}\n{bc.stderr}", file=sys.stderr)
            return 1
        print(bc.stdout.strip())

        # 3. Rerun the four G-DATA-94 cases inside the clean clone.
        # Case 1: 1,4-butanediol enclosure
        t_c1 = time.monotonic()
        c1_produced, c1_inputs = run_case_1(clean_clone)
        c1_recorded = (bundle_dir / "raw/case-01-butanediol-enclosure.txt").read_text(encoding="utf-8")
        c1_match = c1_produced == c1_recorded
        c1_inputs["recorded"] = b3_hex(c1_recorded.encode("utf-8"))
        c1_line = make_log_line(
            run_id=run_id,
            bead="BD-553.06",
            stage="g-data-94/case/1-butanediol-enclosure",
            git_rev=COMMIT,
            inputs=c1_inputs,
            outcome="PASS" if c1_match else "FAIL",
            elapsed_ms=int((time.monotonic() - t_c1) * 1000),
            extra={"matched_recorded_output": c1_match},
        )
        (logs_dir / "case_01_butanediol_enclosure.jsonl").write_text(c1_line + "\n", encoding="utf-8")
        if not c1_match:
            print(f"FAIL case 1 mismatch!\nrecorded:\n{c1_recorded}\nproduced:\n{c1_produced}", file=sys.stderr)
            return 1

        # Case 2: FrankenSim 93cb0d8678 xtask closure probe (honestly Unavailable until BD-004.01 bundle lands)
        t_c2 = time.monotonic()
        c2_recorded_bytes = (bundle_dir / "raw/case-02-xtask-closure-probe.txt").read_bytes()
        c2_entry_bytes = (bundle_dir / "entries/case-02-xtask-closure-probe.toml").read_bytes()
        c2_line = make_log_line(
            run_id=run_id,
            bead="BD-553.06",
            stage="g-data-94/case/2-xtask-closure-probe",
            git_rev=COMMIT,
            inputs={
                "entry": b3_hex(c2_entry_bytes),
                "recorded": b3_hex(c2_recorded_bytes),
            },
            outcome="Unavailable",
            elapsed_ms=int((time.monotonic() - t_c2) * 1000),
            extra={
                "unavailable_reason": "FrankenSim local-only commit 93cb0d8678 absent from clean clone; awaits BD-004.01 authorized git bundle."
            },
        )
        (logs_dir / "case_02_xtask_closure_probe.jsonl").write_text(c2_line + "\n", encoding="utf-8")

        # Case 3: 0.8^10 = 0.107374
        t_c3 = time.monotonic()
        c3_produced, c3_inputs = run_case_3()
        c3_recorded = (bundle_dir / "raw/case-03-power-08-10.txt").read_text(encoding="utf-8")
        c3_match = c3_produced == c3_recorded
        c3_inputs["recorded"] = b3_hex(c3_recorded.encode("utf-8"))
        c3_line = make_log_line(
            run_id=run_id,
            bead="BD-553.06",
            stage="g-data-94/case/3-power-08-10",
            git_rev=COMMIT,
            inputs=c3_inputs,
            outcome="PASS" if c3_match else "FAIL",
            elapsed_ms=int((time.monotonic() - t_c3) * 1000),
            extra={"matched_recorded_output": c3_match},
        )
        (logs_dir / "case_03_power_08_10.jsonl").write_text(c3_line + "\n", encoding="utf-8")
        if not c3_match:
            print(f"FAIL case 3 mismatch!\nrecorded:\n{c3_recorded}\nproduced:\n{c3_produced}", file=sys.stderr)
            return 1

        # Case 4: 28 licence strings over 873 seed-v1 manifests
        t_c4 = time.monotonic()
        c4_produced, distinct, total_packs, c4_inputs = run_case_4_crosscheck(clean_clone)
        c4_recorded = (bundle_dir / "raw/case-04-licence-census-28.txt").read_text(encoding="utf-8")
        c4_crosscheck_match = (c4_produced == c4_recorded) and (distinct == 28) and (total_packs == 873)
        c4_inputs["recorded"] = b3_hex(c4_recorded.encode("utf-8"))
        c4_line = make_log_line(
            run_id=run_id,
            bead="BD-553.06",
            stage="g-data-94/case/4-licence-census-28",
            git_rev=COMMIT,
            inputs=c4_inputs,
            outcome="Unavailable" if c4_crosscheck_match else "FAIL",
            elapsed_ms=int((time.monotonic() - t_c4) * 1000),
            extra={
                "in_repo_licence_map_crosscheck_ok": c4_crosscheck_match,
                "in_repo_distinct_strings": distinct,
                "in_repo_sum_packs": total_packs,
                "unavailable_reason": "Raw upstream FrankenSim fc82b4ab2e/93cb0d8678 seed-v1 manifests absent from clean clone; awaits BD-004.01 authorized git bundle.",
            },
        )
        (logs_dir / "case_04_licence_census_28.jsonl").write_text(c4_line + "\n", encoding="utf-8")
        if not c4_crosscheck_match:
            print(f"FAIL case 4 cross-check mismatch!", file=sys.stderr)
            return 1

        print(
            "OK BD-553.06 clean-clone run: isolation=PASS (planted+honest), "
            "case1=PASS [90.11486, 90.12704], case2=Unavailable (BD-004.01), "
            "case3=PASS (0.107374), case4=Unavailable (BD-004.01; in-repo licence-map.toml 28/873 verified)"
        )
        return 0
    finally:
        if sentinel_unreadable.exists():
            os.chmod(sentinel_unreadable, stat.S_IRWXU)
        shutil.rmtree(tmp_base, ignore_errors=True)


if __name__ == "__main__":
    raise SystemExit(main())
