#!/usr/bin/env python3
"""Bind the gate records of docs/delivery/records to one commit, from test logs of that commit (BD-074.01, §50.0).

    renew_records.py plan REV                        print one `cargo test` command per crate
    renew_records.py renew REV CRATE=LOG... [--apply]  rewrite the evidence files, their records and INDEX.md
    renew_records.py bind REV ID VALUE [--apply]     the same for one record whose artefact another tool wrote
    renew_records.py --test                          the same rules on planted mistakes

Run each `plan` command in a plain export of REV, one log per run. A crate may have several logs, for example those
of a full test run split into parts. `renew` covers every record that says PASS and
whose artefact is a `fchem.gate-arm-record.v1` file, and the files in ALSO. It refuses unless every test binary those files name ran in its
crate's log, ran at least one test, and had none failed or ignored. Each such binary holds both arms of its gate, so a
green binary means that the honest input passed and the planted defect was caught.

What it does NOT prove: that a log came from REV. It only refuses a log that never mentions REV's first seven digits,
which the folder name of an export holds.
"""
from __future__ import annotations

import collections
import datetime
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import tomllib

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
import cargo_log  # noqa: E402
import verify_index as vi  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[3]
INDEX = "docs/delivery/records/INDEX.md"
# Evidence that the M0 exit record reads (BD-075.06) and no record here points to.
ALSO = [f"docs/delivery/BD-{b}/gate_evidence.json" for b in ("047", "048", "052", "605")]


def git(root: pathlib.Path, *args: str) -> bytes:
    return subprocess.run(["git", "-C", str(root), *args], capture_output=True, check=True).stdout


def test_files(gate: dict) -> list[str]:
    """The test files a gate row names: one `test`, or an honest and a planted arm with an optional ::function."""
    return sorted({gate[k].split("::")[0] for k in ("test", "honest_arm", "planted_arm") if k in gate})


def binary(path: str) -> tuple[str, str]:
    """(crate, test binary) of tests/<name>.rs or tests/<name>/main.rs."""
    p = pathlib.PurePosixPath(path)
    crate = p.parts[1] if p.parts[0] == "crates" else p.parts[0]
    if p.parts[-2] == "tests":
        return crate, p.stem
    if p.name == "main.rs" and p.parts[-3] == "tests":
        return crate, p.parts[-2]
    raise ValueError(f"{path} is not a test binary")


def evidence(root: pathlib.Path) -> dict[str, tuple[dict, pathlib.Path | None]]:
    """Evidence file -> its content and the record that cites it, for what a `cargo test` run renews."""
    out = {p: (json.loads((root / p).read_text(encoding="utf-8")), None) for p in ALSO if (root / p).is_file()}
    for record in sorted((root / INDEX).parent.glob("*.md")):
        fields = vi.parse_record_fields(record.read_text(encoding="utf-8"))
        artefact = root / fields.get("artefact", "")
        if fields.get("outcome") == "PASS" and artefact.name == "gate_evidence.json":
            doc = json.loads(artefact.read_text(encoding="utf-8"))
            if doc.get("schema") == "fchem.gate-arm-record.v1":
                out[fields["artefact"]] = doc, record
    return out


def wanted(docs: dict[str, tuple[dict, pathlib.Path | None]]) -> dict[str, set[str]]:
    out = collections.defaultdict(set)
    for path, (doc, _) in docs.items():
        for gate in doc["gates"]:
            if not test_files(gate):
                raise ValueError(f"{path}: {gate['gate_id']} names no test")
            for crate, name in map(binary, test_files(gate)):
                out[crate].add(name)
    return out


def ran(logs: list[str]) -> dict[str, tuple[str, int, int, int]]:
    """Test binary -> its result word and its passed, failed and ignored counts. A result that is not green stays."""
    out: dict[str, tuple[str, int, int, int]] = {}
    for name, report in (r for log in logs for r in cargo_log.runs(log)):
        if name not in out or green(out[name]):
            out[name] = cargo_log.counts(report)
    return out


def green(r: tuple[str, int, int, int]) -> bool:
    return r[0] == "ok" and r[1] > 0 and r[2] == r[3] == 0


def problems(need: dict[str, set[str]], logs: dict[str, list[str]], rev: str) -> list[str]:
    out = [f"{c}: a log never mentions {rev[:7]}" for c, texts in sorted(logs.items()) if any(rev[:7] not in t for t in texts)]
    for crate in sorted(need):
        try:
            got = ran(logs.get(crate, []))
        except ValueError as e:
            out.append(f"{crate}: {e}")
            continue
        for name in sorted(need[crate]):
            r = got.get(name)
            if not r or not green(r):
                out.append(f"{crate} --test {name}: " + (f"{r[0]}, {r[1]} passed, {r[2]} failed, {r[3]} ignored" if r else "no result"))
    return out


def rebound(record: str, rev: str, date: str, value: str, digest: str) -> str:
    for name, new in (("Value", value), ("Artefact Digest", digest), ("Commit", rev), ("Date", date)):
        record, n = re.subn(rf"^(- \*\*{name}:\*\*) `[^`]*`$", lambda m, new=new: f"{m[1]} `{new}`", record, flags=re.M)
        if n != 1:
            raise ValueError(f"the record has {n} lines for {name}")
    return record


def reindexed(root: pathlib.Path, new: dict[str, str]) -> str:
    """INDEX.md with the rows of the records in `new` (path -> text) recomputed, every other line as it is."""
    lines = (root / INDEX).read_text(encoding="utf-8").splitlines()
    rows = {r["path"]: r["id"] for r in vi.parse_index_rows("\n".join(lines))}
    if missing := sorted(set(new) - set(rows)):
        raise ValueError(f"not in the index: {missing}")
    for i, line in enumerate(lines):
        cells = [c.strip().strip("`") for c in line.strip().strip("|").split("|")]
        if len(cells) >= 5 and cells[1] in new:
            text = new[cells[1]]
            f = vi.parse_record_fields(text)
            lines[i] = f"| `{cells[0]}` | `{cells[1]}` | `{vi.b3_bytes(text.encode())}` | `{f['commit']}` | `{f['outcome']}` |"
    return "\n".join(lines) + "\n"


def renew(root: pathlib.Path, rev: str, date: str, logs: dict[str, list[str]], at) -> dict[str, str]:
    """Every file to write, as path -> text. `at(path)` gives a file's bytes at `rev`."""
    docs = evidence(root)
    if bad := problems(wanted(docs), logs, rev):
        raise ValueError("\n".join(bad))
    results = {c: ran(texts) for c, texts in logs.items()}
    files, records = {}, {}
    for artefact, (doc, record) in docs.items():
        names = set()
        for gate in doc["gates"]:
            if len(paths := test_files(gate)) != 1:
                raise ValueError(f"{artefact}: one digest cannot cover {paths}")
            gate["test_file_blake3"] = vi.b3_bytes(at(paths[0]))
            names.add(binary(paths[0]))
        doc |= {"commit": rev, "date": date}
        doc.pop("rch_job", None)  # the old value names a worker, and one record can rest on several jobs
        files[artefact] = json.dumps(doc, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
        if record is None:
            continue
        value = "; ".join(f"{c} {n}: {results[c][n][1]} passed, 0 failed, 0 ignored" for c, n in sorted(names))
        path = str(record.relative_to(root))
        records[path] = rebound(record.read_text(encoding="utf-8"), rev, date, value, vi.b3_bytes(files[artefact].encode()))
    return files | records | {INDEX: reindexed(root, records)}


def bind(root: pathlib.Path, rev: str, date: str, rid: str, value: str) -> dict[str, str]:
    path = f"docs/delivery/records/{rid}.md"
    text = (root / path).read_text(encoding="utf-8")
    raw = (root / vi.parse_record_fields(text)["artefact"]).read_bytes()
    doc = json.loads(raw)
    if doc.get("schema") == "fchem.gate-arm-record.v1":
        raise ValueError(f"{rid}: use `renew`")
    if doc.get("commit", rev) != rev:
        raise ValueError(f"{rid}: its artefact is bound to {doc['commit'][:12]}")
    new = {path: rebound(text, rev, date, value, vi.b3_bytes(raw))}
    return new | {INDEX: reindexed(root, new)}


def plan(root: pathlib.Path, rev: str) -> list[str]:
    out = []
    for crate, names in sorted(wanted(evidence(root)).items()):
        folder = f"crates/{crate}" if crate.startswith("fchem-") else crate
        tests = tomllib.loads(git(root, "show", f"{rev}:{folder}/Cargo.toml").decode()).get("test", [])
        features = sorted({f for t in tests if t["name"] in names for f in t.get("required-features", [])})
        out.append(" ".join(["cargo test -j 1 --locked --no-fail-fast -p", crate, *(["--features", ",".join(features)] if features else []),
                             *(f"--test {n}" for n in sorted(names))]))
    return out


# ---- planted mistakes ----------------------------------------------------------------------------------------------

def self_test() -> int:
    rev, old, failures = "c" * 40, "0" * 40, []
    start = lambda path, name: f"     Running {path} (/x/debug/build/fchem-a/0123456789abcdef/out/{name}-0123456789abcdef)\n"
    # As a worker prints it: the second binary is announced before the first one reports.
    good = f"  Compiling a v0.1.0 (/x/export_{rev[:7]}/crates/fchem-a)\n" + start("tests/g_one.rs", "g_one") + "\nrunning 3 tests\n" \
        + start("tests/g_two/main.rs", "g_two") + "test a ... ok\n\ntest result: ok. 3 passed; 0 failed; 0 ignored; 0 measured\n" \
        "\nrunning 1 test\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured\n"
    with tempfile.TemporaryDirectory(prefix="renew-records-") as d:
        root = pathlib.Path(d)
        base = root / "docs/delivery"
        (base / "records").mkdir(parents=True)
        (base / "BD-1").mkdir()
        gate = lambda i, t: {"gate_id": i, "honest_outcome": "PASS", "planted_outcome": "FAIL", "test": t, "test_file_blake3": "b3:" + "0" * 64}
        doc = {"schema": "fchem.gate-arm-record.v1", "commit": old, "date": "2026-01-01", "rch_job": "j-1-name",
               "gates": [gate("G-ONE", "crates/fchem-a/tests/g_one.rs"), gate("G-TWO", "crates/fchem-a/tests/g_two/main.rs")]}
        (base / "BD-1/gate_evidence.json").write_text(json.dumps(doc))
        (base / "BD-1/report.json").write_text('{"ok": true}\n')
        (base / "BD-047").mkdir()
        (root / ALSO[0]).write_text(json.dumps(doc | {"gates": [gate("G-ALSO", "crates/fchem-a/tests/g_one.rs")]}))
        fields = lambda artefact: "\n".join(["# T", "", *(f"- **{k}:** `{v}`" for k, v in (
            ("Outcome", "PASS"), ("Method", "measured"), ("Value", "old"), ("Artefact", artefact), ("Artefact Digest", "b3:" + "0" * 64),
            ("Commit", old), ("Date", "2026-01-01"))), "", "Notes stay.", ""])
        (base / "records/G-ONE.md").write_text(fields("docs/delivery/BD-1/gate_evidence.json"))
        (base / "records/REPORT.md").write_text(fields("docs/delivery/BD-1/report.json"))
        row = lambda i: f"| `{i}` | `docs/delivery/records/{i}.md` | `b3:{'0' * 64}` | `{old}` | `PASS` |"
        (root / INDEX).write_text("\n".join(["# Index", "", "| Record ID | Path | BLAKE3 Digest | Commit | Outcome |", "|---|---|---|---|---|",
                                             row("G-ONE"), row("REPORT"), ""]))
        at = lambda path: path.encode()
        for name, log in {
            "a failed test": good.replace("ok. 3 passed; 0 failed", "FAILED. 2 passed; 1 failed"),
            "an ignored test": good.replace("1 passed; 0 failed; 0 ignored", "1 passed; 0 failed; 1 ignored"),
            "a binary with no test": good.replace("ok. 3 passed", "ok. 0 passed"),
            "a binary that did not run": good.replace(start("tests/g_two/main.rs", "g_two"), "").split("\nrunning 1 test")[0],
            "a binary that was announced and never reported": good.split("\nrunning 1 test")[0],
            "a binary that gave no result": good.replace("test result: ok. 1 passed", "killed 1 passed"),
            "a log of another commit": good.replace(rev[:7], "ddddddd"),
            "a second run that failed": [good, good.replace("ok. 3 passed; 0 failed", "FAILED. 2 passed; 1 failed")],
            "a first run that failed": [good.replace("ok. 3 passed; 0 failed", "FAILED. 2 passed; 1 failed"), good],
        }.items():
            try:
                renew(root, rev, "2026-02-02", {"fchem-a": log if isinstance(log, list) else [log]}, at)
                failures.append(f"{name}: accepted")
            except ValueError:
                pass
        if vi.verify_index(root, INDEX, rev)[0]:
            failures.append("the old index already passes")
        one, two = good.replace(start("tests/g_two/main.rs", "g_two"), "").split("\nrunning 1 test")
        two = f"export_{rev[:7]}\n" + start("tests/g_two/main.rs", "g_two") + "\nrunning 1 test" + two
        new = renew(root, rev, "2026-02-02", {"fchem-a": [one, two]}, at)  # one crate in two logs
        for path, text in new.items():
            (root / path).write_text(text)
        left = vi.verify_index(root, INDEX, rev)[1]
        if not left or any("[G-ONE]" in x for x in left):
            failures.append(f"after renew, only REPORT may be stale: {left}")
        if json.loads((root / ALSO[0]).read_text())["commit"] != rev:
            failures.append("an evidence file without a record was not renewed")
        for path, text in bind(root, rev, "2026-02-02", "REPORT", "ok").items():
            (root / path).write_text(text)
        ok, left, _ = vi.verify_index(root, INDEX, rev)
        if not ok:
            failures.append(f"the renewed index fails: {left}")
        text = (base / "records/G-ONE.md").read_text()
        if "fchem-a g_one: 3 passed" not in text or "Notes stay." not in text or "name" in (base / "BD-1/gate_evidence.json").read_text().replace("gate_id", ""):
            failures.append("the record lacks its counts, lost its notes, or still names a worker")
        (base / "BD-1/report.json").write_text(json.dumps({"commit": old}))
        try:
            bind(root, rev, "2026-02-02", "REPORT", "ok")
            failures.append("an artefact of another commit: accepted")
        except ValueError:
            pass
    print("\n".join(failures) or "renew_records: all 15 self-tests pass")
    return 1 if failures else 0


def main() -> int:
    args = [a for a in sys.argv[1:] if a != "--apply"]
    if args == ["--test"]:
        return self_test()
    if len(args) < 2 or args[0] not in ("plan", "renew", "bind"):
        print(__doc__)
        return 2
    rev = git(ROOT, "rev-parse", "--verify", args[1] + "^{commit}").decode().strip()
    date = datetime.datetime.now(datetime.UTC).date().isoformat()
    if args[0] == "plan":
        print("\n".join(plan(ROOT, rev)))
        return 0
    try:
        if args[0] == "renew":
            logs: dict[str, list[str]] = {}
            for crate, path in (a.split("=", 1) for a in args[2:]):
                logs.setdefault(crate, []).append(pathlib.Path(path).read_text(encoding="utf-8", errors="replace"))
            new = renew(ROOT, rev, date, logs, lambda path: git(ROOT, "show", f"{rev}:{path}"))
        else:
            new = bind(ROOT, rev, date, *args[2:])
    except ValueError as e:
        print(f"refused:\n{e}")
        return 1
    for path, text in new.items():
        if "--apply" in sys.argv:
            (ROOT / path).write_text(text, encoding="utf-8")
        print("wrote" if "--apply" in sys.argv else "would write", path)
    return 0


if __name__ == "__main__":
    sys.exit(main())
