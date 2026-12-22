"""Replay a local FrankenChemistry research register. Never read sessions or write to EE."""

import argparse
import ast
import csv
import hashlib
import json
import math
import os
import re
import subprocess
import sys
import tomllib
from collections import Counter, defaultdict
from datetime import datetime
from pathlib import Path

BOOK = "docs/lab-notebook/"
DELIVERY = "docs/delivery/BD-554/"
DIAGNOSTICS = DELIVERY + "origin/diagnostics/"
TOPICS = ("BD-554 |", "Structure to phases |", "J-A |", "J-B |")
EMBED = '<script type="application/json" id="entries">'


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, "duplicate key or identifier")
        result[key] = value
    return result


def reject_number(value):
    raise ValueError("nonfinite JSON number")


def finite_float(value):
    number = float(value)
    require(math.isfinite(number), "nonfinite JSON number")
    return number


def decode(raw):
    try:
        return json.loads(
            raw, object_pairs_hook=unique, parse_constant=reject_number, parse_float=finite_float
        )
    except json.JSONDecodeError as error:
        raise ValueError(f"invalid JSON at line {error.lineno}, column {error.colno}") from error


def same(left, right):
    # Boolean false, integer zero and floating-point zero compare equal in Python.
    return json.dumps(left, sort_keys=True, allow_nan=False) == json.dumps(
        right, sort_keys=True, allow_nan=False
    )


def in_repo(workspace, name):
    """Allow only canonical, public paths. Never follow an alias into a private store."""
    path = Path(name)
    require(
        name == path.as_posix()
        and "\\" not in name
        and (name == "AGENTS.md" or name.startswith(("docs/", "web/", "planning/", "crates/")))
        and all(not p.startswith(".") and p not in ("quarantine", "cache", "evidence") for p in path.parts),
        "expected a public workspace file",
    )
    full = workspace / path
    require(full.resolve() == full, "noncanonical workspace file")
    return full


def check_files(workspace, manifest):
    status = {"checked": 0, "absent": [], "changed": []}
    for name, expected in manifest.items():
        require(re.fullmatch("[a-f0-9]{64}", expected), "invalid file digest")
        path = in_repo(workspace, name)
        if not path.is_file():
            status["absent"].append(name)
        elif digest(path.read_bytes()) != expected:
            status["changed"].append(name)
        else:
            status["checked"] += 1
    return status


def check_graph(rows):
    require(isinstance(rows, list), "missing records")
    by_key = unique((r["key"], r) for r in rows)
    ids = unique((r["id"], r) for r in rows)
    require("register" in by_key, "missing register")
    visiting, done = set(), set()

    def visit(key):
        if key in done:
            return
        require(key in by_key and key not in visiting, "missing parent or cycle at " + key)
        visiting.add(key)
        parents = by_key[key]["parents"]
        require(bool(parents) == (key != "register"), "disconnected record " + key)
        for parent in parents:
            visit(parent)
        visiting.remove(key)
        done.add(key)

    for key, row in by_key.items():
        visit(key)
        require(re.fullmatch("[a-z0-9-]+", key), "invalid record key")
        require(
            all(
                isinstance(row[k], str) and row[k].strip()
                for k in ("title", "summary", "topic", "category")
            )
            and row["kind"] in ("fact", "risk", "failure", "playbook-step")
            and row["level"] in ("semantic", "procedural", "episodic"),
            key + " invalid study metadata",
        )
        for name in ("trials", "cass", "negative_routes"):
            require(isinstance(row[name], list), f"{key} invalid {name}")
        for name in ("files", "anchors", "beads", "parents", "earlier", "tags"):
            values = row[name]
            require(isinstance(values, list) and len(values) == len(set(values)), f"{key} invalid {name}")
        require(not ids.keys() & set(row["earlier"]), key + " earlier link into register")
        for mid in [row["id"], *row["earlier"]]:
            require(re.fullmatch("mem_[0-9A-Z]{26}", mid), key + " invalid EE ID")
        require(
            row["anchors"]
            and set(row["anchors"]) <= set(row["files"])
            and row["citation"]["path"] in row["files"],
            key + " missing evidence",
        )
        require(
            row["tags"][0] == "fchem"
            and row["tags"][2:5] == ["research-register", row["topic"], row["category"]],
            key + " invalid tags",
        )
    return by_key


def fragment(cite, separator="-"):
    lo, hi = cite["lo"], cite["hi"]
    require(type(lo) is int and type(hi) is int and 1 <= lo <= hi, "invalid source span")
    return f"L{lo}" + (separator + str(hi) if hi != lo else "")


def reconstruct(workspace, row, manifest, baselines):
    """The first file identifies a study. The verbatim excerpt may cite a different file."""
    key, cite = row["key"], row["citation"]
    source = in_repo(workspace, cite["path"])
    fragment(cite)
    lines = source.read_text(encoding="utf-8").splitlines()
    require(cite["hi"] <= len(lines), key + " source span past EOF")
    excerpt = "\n".join(lines[cite["lo"] - 1 : cite["hi"]]).strip()
    require(excerpt, key + " empty source excerpt")
    text = row["title"] + ". " + row["summary"]
    if row["level"] == "episodic":
        first = row["files"][0]
        text += f" Retrospective on {baselines[key]}, {first} (SHA256 {manifest[first][:12]})."
    if row["cass"]:
        text += " CASS " + ", ".join(f"{m['session']} L{m['line']}" for m in row["cass"]) + "."
    text += " " + " ".join([row["tags"][1].upper(), *row["beads"]]) + "."
    # Both original EE renderings exist. The stored body hash selects the exact spelling.
    for separator in ("-", "-L"):
        body = text + f"\n\n{source.name} {fragment(cite, separator)}\n{excerpt}"
        if digest(body.encode()) == row["content_sha256"]:
            return body
    raise ValueError(key + " displayed account or source excerpt differs from the EE body")


def check_messages(rows, messages):
    """Compare pointers with the separate public-message audit, including uncited messages."""
    require(isinstance(messages, list) and messages, "missing handoff receipts")
    expected = defaultdict(list)
    for msg in messages:
        require(
            msg["agent"] in ("codex", "claude")
            and re.fullmatch("[0-9a-f]{8}", msg["session"])
            and re.fullmatch("[0-9a-f]{64}", msg["sha256"])
            and msg["at"].endswith("Z")
            and datetime.fromisoformat(msg["at"]).tzinfo
            and isinstance(msg["refs"], list),
            "invalid public-message receipt",
        )
        for key in msg["refs"]:
            expected[key].append({k: v for k, v in msg.items() if k != "refs"})
    require(expected.keys() <= {r["key"] for r in rows}, "unknown handoff target")

    def address(msg):
        require(type(msg["line"]) is int and msg["line"] > 0, "invalid message line")
        return msg["session"], msg["line"]

    unique((address(m), m) for m in messages)
    for row in rows:
        key = row["key"]
        links = row["cass"]
        unique((address(m), m) for m in links)
        require(
            same(sorted(links, key=address), sorted(expected[key], key=address)), key + " handoff mismatch"
        )
    return {
        "sessions": len({m["session"] for m in messages}),
        "cass_checked": len(messages),
        "cass_cited": sum(bool(m["refs"]) for m in messages),
        "cass_references": sum(len(m["refs"]) for m in messages),
        "cass_range": [min(m["at"] for m in messages), max(m["at"] for m in messages)],
    }


def notebook_files(workspace, manifest):
    pending, visited = [BOOK + "SHA256SUMS"], set()
    while pending:
        path = pending.pop()
        require(path in manifest, "missing notebook manifest")
        for line in in_repo(workspace, path).read_text(encoding="utf-8").splitlines():
            h, sep, rel = line.partition("  ")
            target = path.removesuffix("SHA256SUMS") + rel
            require(
                sep and target not in visited and manifest.get(target) == h, "notebook manifest mismatch"
            )
            visited.add(target)
            if target.endswith("/SHA256SUMS"):
                pending.append(target)
    return visited


def check_lock(item, raw):
    """A Python constant or a named checksum binds the unavailable forecast, not an arbitrary digest."""
    if item["lock"].endswith(".sha256"):
        label = Path(item["path"]).relative_to(Path(item["lock"]).parts[0]).as_posix()
        matches = [s[:64] for s in raw.splitlines() if s[64:] == "  " + label]
    elif item["lock"].endswith(".py"):
        matches = [
            stmt.value.value
            for stmt in ast.parse(raw).body
            if isinstance(stmt, ast.Assign)
            and isinstance(stmt.value, ast.Constant)
            and any(isinstance(t, ast.Name) and t.id == item["symbol"] for t in stmt.targets)
        ]
    else:
        raise ValueError("unknown forecast lock type")
    require(matches == [item["sha256"]], "missing or ambiguous forecast digest")


def check_notebook(workspace, rows, manifest, history, freeze_report=None):
    """Compare both ways with all declared trials and all negative results, including misses."""
    files = notebook_files(workspace, manifest)

    def load(name, field):
        require(BOOK + name in files, "unsealed notebook index")
        return tomllib.loads(in_repo(workspace, BOOK + name).read_text(encoding="utf-8"))[field]

    def published(name):
        require(BOOK + name in files, "missing notebook evidence " + name)
        return BOOK + name

    def evidence(item):
        if "lock" in item:
            lock = published(item["lock"])
            check_lock(item, in_repo(workspace, lock).read_text(encoding="utf-8"))
            return {"lock": lock, "kind": "digest only"}
        name = published(item["path"])
        require(manifest[name] == item["sha256"], "mismatched notebook digest " + name)
        return {"path": name, "kind": "public file"}

    trials = unique((t["id"], t) for t in load("FREEZES.toml", "trial"))
    with in_repo(workspace, published("sources.tsv")).open(encoding="utf-8", newline="") as stream:
        archived = {
            (s["study"] + "/" + s["original_path"], s["original_sha256"])
            for s in csv.DictReader(stream, delimiter="\t")
            if s["status"] == "digest-only"
        }
    missing_scorers = []
    index = BOOK + "TRIALS.toml"
    headlines = tomllib.loads(in_repo(workspace, published("TRIALS.toml")).read_text(encoding="utf-8"))
    families = {r["key"].removeprefix("trial-") for r in rows if r["trials"]}
    require(headlines.keys() == families, "trial family index mismatch")
    routes = unique((n["title"], n) for n in load("NEGATIVE_RESULTS.toml", "route"))
    seen_trials, seen_routes = set(), set()
    require(history.keys() == trials.keys(), "incomplete trial history")
    if freeze_report is not None:
        actual = unique((item["id"], item) for item in freeze_report["records"])
        require(actual.keys() == trials.keys(), "incomplete freeze report")
        for name, t in trials.items():
            evidence_row = {k: v for k, v in t.items() if k != "scorer"}
            evidence_row.update(
                history=history[name], scope_origin="reconstructed after scoring", outcomes_ordered=False
            )
            require(same(actual[name], evidence_row), name + " differs from freeze report")
    for row in rows:
        key = row["key"]
        require(
            bool(row["trials"]) == (row["category"] == "notebook-trial"), key + " trial family mismatch"
        )
        # Some failures occurred outside the notebook. Only notebook families carry route rows.
        if row["negative_routes"]:
            require(row["category"] == "negative-result", key + " route mismatch")
        if row["trials"]:
            study = headlines[key.removeprefix("trial-")]
            names = " ".join(t["id"] for t in row["trials"])
            require(
                row["citation"]["path"] == index
                and same(study["n"], len(study["scores"]))
                and f"lists {study['n']} entries for its headline endpoint" in row["summary"]
                and all(published(f) in row["files"] for f in study["sources"]),
                key + " headline mismatch",
            )
        for trial in row["trials"]:
            name = trial["id"]
            require(name in trials and name not in seen_trials, "unknown or repeated trial " + name)
            seen_trials.add(name)
            require(key == "trial-" + name.rsplit("/", 1)[0].replace("/", "-"), name + " misplaced trial")
            t = trials[name]
            require(
                t["freeze"] == "asserted" and t["score_kind"] in ("summary", "report"), "review new trial"
            )
            scorer = t["scorer"]
            if (scorer["path"], scorer["sha256"]) in archived and not in_repo(
                workspace, BOOK + scorer["path"]
            ).exists():
                missing_scorers.append(scorer["path"])
            else:
                evidence(scorer)
            require(
                history[name] in ("ordered", "digest only", "no strict precedence")
                and (history[name] == "digest only") == ("lock" in t["prediction"])
                and (history[name] != "ordered" or t["score_kind"] == "summary")
                and published(t["page"]) in row["files"],
                name + " invalid history or page",
            )
            expected = {
                "id": name,
                "history": history[name],
                "freeze": t["freeze"],
                "score_kind": t["score_kind"],
                "page": published(t["page"]),
                "scope": dict(t["scope"], source=published(t["scope"]["source"])),
                "prediction": evidence(t["prediction"]),
                "score": evidence(t["score"]),
                "scope_origin": "reconstructed after scoring",
                "outcomes_ordered": False,
            }
            require(same(trial, expected), name + " trial differs from notebook or history")
        if row["trials"]:
            require(
                f"scopes ({names}) were reconstructed" in row["summary"],
                key + " omitted or reordered trial",
            )
        for item in row["negative_routes"]:
            title = item["title"]
            require(title in routes and title not in seen_routes, "unknown or repeated route " + title)
            seen_routes.add(title)
            route = routes[title]
            expected = {k: route[k] for k in ("title", "bead", "failure", "retry")}
            expected["files"] = [evidence(e)["path"] for e in route["evidence"]]
            require(
                same(item, expected)
                and item["bead"] in row["beads"]
                and set(item["files"]) <= set(row["files"]),
                title + " route differs from notebook",
            )
    require(seen_trials == trials.keys() and seen_routes == routes.keys(), "omitted trial or failed route")
    return {
        "families": len(families),
        "trials_with_digest_only_scorer": len(missing_scorers),
        "distinct_digest_only_scorers": len(set(missing_scorers)),
        "trials": len(trials),
        "negative_routes": len(routes),
        "notebook_checksums": len(files),
        "pages": len({t["page"] for t in trials.values()}),
        "history": dict(Counter(history.values())),
        "ordered_against_outcomes": 0,
    }


def inspect_snapshot(workspace, snapshot, support, freeze_report=None):
    require(
        snapshot["schema"] == "franken_chemistry.local_research_register.v1", "unexpected register schema"
    )
    require(snapshot["revision"] == support["revision"], "wrong notebook revision")
    if freeze_report is not None:
        require(snapshot["revision"] == freeze_report["revision"], "wrong freeze report revision")
    rows, manifest = snapshot["records"], snapshot["sha256"]
    check_graph(rows)
    baselines = support["baselines"]
    require(
        baselines.keys() == {r["key"] for r in rows if r["level"] == "episodic"}, "missing study revision"
    )
    references = {f for row in rows for f in row["files"]}
    require(references <= manifest.keys(), "missing evidence digest")
    beads = snapshot["beads"]
    require({bid for row in rows for bid in row["beads"]} == beads.keys(), "incomplete Bead inventory")
    bodies = {r["key"]: reconstruct(workspace, r, manifest, baselines) for r in rows}
    totals = {
        "memories": len(rows),
        "roles": dict(Counter(r["kind"] for r in rows)),
        "references": len(references),
        "files": len(manifest),
        "anchors": sum(len(r["anchors"]) for r in rows),
        "related": sum(len(r["parents"]) + len(r["earlier"]) for r in rows),
        "earlier": len({mid for r in rows for mid in r["earlier"]}),
        "beads": len(beads),
        "bead_status": dict(Counter(b["status"] for b in beads.values())),
        "mapped_titles": sum(b["title"].startswith(TOPICS) for b in beads.values()),
        "bd554_markdown": sum(p.startswith(DELIVERY) and p.endswith(".md") for p in references),
        "diagnostics": sum(p.startswith(DIAGNOSTICS) and p.endswith(".json") for p in references),
    }
    totals.update(check_messages(rows, support["messages"]))
    totals.update(check_notebook(workspace, rows, manifest, support["history"], freeze_report))
    for name, count in totals.items():
        if name in ("families", "trials_with_digest_only_scorer", "distinct_digest_only_scorers"):
            # These are new diagnostics, absent from the preserved v1 inventory.
            continue
        require(same(snapshot["stats"][name], count), "wrong count for " + name)
    return bodies, totals


def check_html(html, snapshot):
    require(html.count(EMBED) == 1, "expected one embedded register")
    data, sep, _ = html.split(EMBED)[1].partition("</script>")
    require(sep and same(decode(data), snapshot), "HTML and register disagree")


def inspect_beads(snapshot, live):
    old = snapshot["beads"]
    present = {k for k, r in live.items() if r["status"] not in ("deleted", "tombstone")}
    return {
        "absent": sorted(old.keys() - present),
        "status_changes": {
            k: [old[k]["status"], live[k]["status"]]
            for k in old.keys() & present
            if old[k]["status"] != live[k]["status"]
        },
        "title_changes": sorted(k for k in old.keys() & present if old[k]["title"] != live[k]["title"]),
        "uncatalogued_titles": sorted(
            k for k in present - old.keys() if live[k]["title"].startswith(TOPICS)
        ),
    }


def ee(workspace, *args):
    process = subprocess.run(
        ["ee", *args, "--workspace", str(workspace), "--json", "--max-output-tokens", "600000"],
        env={**os.environ, "EE_EMBED_DOWNLOAD": "off", "RAYON_NUM_THREADS": "2"},
        cwd=workspace,
        capture_output=True,
        check=True,
        timeout=45,
    )
    output = decode(process.stdout)
    require(output.get("success") is True and output.get("data"), f"incomplete EE {args[0]} response")
    return output["data"]


def metadata_ok(workspace, row, item, *, listed=True):
    cite = row["citation"]
    # Only the list response guarantees this field. Check that first for every row.
    active = item.get("is_tombstoned", None if listed else False) is False
    return (
        all(item.get(field) == row[field] for field in ("id", "kind", "level"))
        and active
        and item.get("validity_status") == "current"
        and sorted(row["tags"]) == sorted(item["tags"])
        and item["provenance_uri"] == in_repo(workspace, cite["path"]).as_uri() + "#" + fragment(cite)
    )


def check_ee(workspace, snapshot, bodies, deep):
    items = ee(workspace, "memory", "list", "--tag", "research-register", "--limit", "1000")
    live = unique((r["id"], r) for r in items["memories"])
    require(same(len(live), items["total_count"]), "incomplete EE page")
    ids = {r["key"]: r["id"] for r in snapshot["records"]}
    checked, errors = Counter(), []
    for row in snapshot["records"]:
        mid, key = row["id"], row["key"]
        if mid not in live or not metadata_ok(workspace, row, live[mid]):
            errors.append(key + " metadata")
            continue
        checked["metadata"] += 1
        if not deep:
            continue
        detail = ee(workspace, "show", mid)["memory"]
        if (
            detail["workspace_id"] != snapshot["workspace"]
            or not metadata_ok(workspace, row, detail, listed=False)
            or detail["content"] != bodies[key]
        ):
            errors.append(key + " body")
            continue
        checked["bodies"] += 1
        anchors = {
            a["locator"]
            for a in ee(workspace, "memory", "anchors", mid)["anchors"]
            if a["anchorKind"] == "path"
        }
        links = {
            link["target_memory_id"]
            for link in ee(workspace, "memory", "link", mid)["links"]
            if link["source_memory_id"] == mid and link["relation"] == "related"
        }
        targets = {ids[k] for k in row["parents"]} | set(row["earlier"])
        for label, expected, found in (
            ("anchors", set(row["anchors"]), anchors),
            ("links", targets, links),
        ):
            if expected - found:
                errors.append(key + " missing " + label)
            checked[label] += len(expected & found)
    return {
        "checked": dict(checked),
        "mismatches": errors,
        "added_since_snapshot": sorted(live.keys() - ids.values()),
    }


def sealed_entries(raw, seal):
    require(digest(raw) == seal, "unexpected checksum manifest")
    entries = unique(
        (line[66:], line[:64])
        for line in raw.decode().splitlines()
        if re.fullmatch(r"[a-f0-9]{64}  [a-zA-Z0-9][a-zA-Z0-9_.-]*", line)
    )
    require(len(entries) == len(raw.splitlines()), "malformed checksum manifest")
    require({"REGISTER.json", "index.html", "SUPPORT.json"} <= entries.keys(), "unsealed register")
    return entries


def check_seal(bundle, seal):
    entries = sealed_entries((bundle / "SHA256SUMS").read_bytes(), seal)
    for name, expected in entries.items():
        path = bundle / name
        require(
            not path.is_symlink() and digest(path.read_bytes()) == expected, "changed bundle member " + name
        )


def audit(workspace, bundle, *, live=False, deep=False, seal=None, freeze_report=None):
    if seal is not None:
        check_seal(bundle, seal)
    support = decode((bundle / "SUPPORT.json").read_bytes())
    raw = (bundle / "REGISTER.json").read_bytes()
    require(digest(raw) == support["research_register_sha256"], "changed register bytes")
    snapshot = decode(raw)
    html = (bundle / "index.html").read_bytes()
    check_html(html.decode(), snapshot)
    require(digest(html) == support["html_sha256"], "changed HTML renderer")
    files = check_files(workspace, snapshot["sha256"])
    with (workspace / ".beads/issues.jsonl").open(encoding="utf-8") as stream:
        issues = unique((b["id"], b) for b in (decode(line) for line in stream if line.strip()))
    beads = inspect_beads(snapshot, issues)
    base = workspace / DELIVERY
    additions = sorted(
        name
        for path in [*base.rglob("*.md"), *(workspace / DIAGNOSTICS).glob("*.json")]
        if (name := path.relative_to(workspace).as_posix()) not in snapshot["sha256"]
    )
    result = {
        "snapshot": snapshot["as_of"],
        "records": len(snapshot["records"]),
        "files": files,
        "beads": beads,
        "unmapped_bd554_files": additions,
        "matches": False,
        "review_updates": bool(additions or any(beads.values())),
        "seal_checked": seal is not None,
        "freeze_report_checked": False,
        "requested_ee": "deep" if deep else "metadata" if live else "off",
    }
    if files["absent"] or files["changed"]:
        # Never quote newer bytes as though they were the archived evidence.
        result["incomplete"] = "source drift prevents reconstruction"
        return result
    bodies, totals = inspect_snapshot(workspace, snapshot, support, freeze_report)
    result["freeze_report_checked"] = freeze_report is not None
    result["reconstructed"] = totals
    if live or deep:
        result["ee"] = check_ee(workspace, snapshot, bodies, deep)
        result["review_updates"] |= bool(result["ee"]["added_since_snapshot"])
    result["matches"] = not (beads["absent"] or result.get("ee", {}).get("mismatches"))
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workspace", type=Path, default=Path.cwd())
    parser.add_argument("--bundle", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--seal", help="independently retained SHA-256 of the bundle's SHA256SUMS")
    parser.add_argument("--freeze-report", type=Path, help="compare with output of check_freezes.py --json")
    parser.add_argument("--ee", action="store_true", help="also compare active EE metadata")
    parser.add_argument(
        "--deep", action="store_true", help="also compare full EE text, file anchors and links"
    )
    args = parser.parse_args()
    try:
        freeze_report = None
        if args.freeze_report:
            freeze_report = decode(args.freeze_report.read_bytes())
            require(isinstance(freeze_report, dict), "invalid freeze report")
        report = audit(
            args.workspace.resolve(),
            args.bundle.resolve(),
            live=args.ee,
            deep=args.deep,
            seal=args.seal,
            freeze_report=freeze_report,
        )
    except (
        OSError,
        ValueError,
        TypeError,
        KeyError,
        IndexError,
        AttributeError,
        RecursionError,
        RuntimeError,
        SyntaxError,
        subprocess.SubprocessError,
    ) as error:
        print(json.dumps({"matches": False, "incomplete": str(error)}))
        return 2
    print(json.dumps(report, sort_keys=True, indent=2))
    return 0 if report["matches"] else 1


if __name__ == "__main__":
    sys.exit(main())
