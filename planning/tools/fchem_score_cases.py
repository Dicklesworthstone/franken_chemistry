"""FW-76.07 exercises FW-78.04 only on the staged, explicitly synthetic bulk-density example."""
import ast
from math import isclose
from pathlib import Path
import re

from fchem_e2e_cases import CLI, Case, USAGE

SOURCE = CLI / "tests/score.rs"
SAMPLE = CLI / "examples/inputs/score"
MODEL, GRID, NULL_1 = (f"forecasts/synthetic__bulk-density__{name}.json" for name in ("model", "null0", "null1"))
OBS, SEAL = "observations.toml", "SEAL.toml"
PRESEAL = "FCHEM-GYM-PRESEAL-INGEST"
FILES = (MODEL, GRID, NULL_1, OBS, SEAL)


def defects(source):
    """Read Rust's table of (name, substitutions, reseal, refusal) as data. Never run source expressions."""
    names = dict(re.findall(r'(?m)^const (\w+): &str = "([^"\n]+)";', source))
    names.update(true=True, false=False)
    body = source.partition("const DEFECTS:")[2].partition("= &")[2].partition("];")[0]

    def literal(node):
        if isinstance(node, (ast.Tuple, ast.List)):
            return tuple(literal(item) for item in node.elts)
        if isinstance(node, ast.Constant) and isinstance(node.value, str):
            return node.value
        if isinstance(node, ast.Name) and node.id in names:
            return names[node.id]
        raise ValueError("unexpected expression in the synthetic scoring cases")

    if not body.startswith("["):
        raise ValueError("missing synthetic scoring cases")
    try:
        rows = literal(ast.parse(body.replace("&[", "[") + "]", mode="eval").body)
    except SyntaxError as error:
        raise ValueError("malformed synthetic scoring cases") from error
    if len(rows) != 26 or len({row[0] for row in rows}) != len(rows):
        raise ValueError("review the changed score refusal table")
    for name, edits, reseal, code in rows:
        if (not re.fullmatch(r"[a-z0-9-]+", name) or type(reseal) is not bool or not edits
                or any(file not in FILES or not old or old == new for file, old, new in edits)
                or not code.startswith("FCHEM-")):
            raise ValueError(f"bad score refusal case {name}")
    return rows


def synthetic_seal(files, digest):
    """Recompute the example only. The actual FW-78 seal and forecast directory are never inputs."""
    head, *blocks = files[SEAL].split("[[row]]")
    lines, result = [], [head]
    for block in blocks:
        entry = dict(re.findall(r'(?m)^(\w+) = "([^"\n]+)"$', block))
        name = entry["file"]
        new = digest(files["forecasts/" + name].encode())
        result.append(block.replace(entry["blake3"], new))
        lines.append("\t".join([name, new, entry["family"], entry["lead_id"], entry["status"]]) + "\n")
    root = digest("".join(sorted(lines)).encode())
    result[0], count = re.subn(r'(?m)^root_digest = "b3:[0-9a-f]{64}"$', f'root_digest = "{root}"', head)
    if count != 1 or len(lines) != 3:
        raise ValueError("expected the synthetic three-forecast seal")
    return "[[row]]".join(result)


def score_cases(folder, digest):
    original = {key: (SAMPLE / key).read_text(encoding="utf-8") for key in FILES}
    if not original[SEAL].startswith("# Synthetic.") or synthetic_seal(original, digest) != original[SEAL]:
        raise ValueError("the synthetic score inputs no longer match the example seal")

    def case(name, files, code="", asked=GRID):
        dest = folder / ("score-" + name)
        (dest / "forecasts").mkdir(parents=True)
        for file, data in files.items():
            with (dest / file).open("x", encoding="utf-8") as stream:
                stream.write(data)
        args = ("score", *(str(dest / key) for key in (asked, OBS, SEAL)))
        if code:
            return Case("score-refusal", args, (1 if code == USAGE else 2,), code)
        return Case("score-control", args, claim="Estimated")

    for name, edits, reseal, code in defects(SOURCE.read_text(encoding="utf-8")):
        files = original.copy()
        for file, old, new in edits:
            if old not in files[file]:
                raise ValueError(f"{name} would leave {file} unchanged")
            files[file] = files[file].replace(old, new)
        if reseal:
            files[SEAL] = synthetic_seal(files, digest)
        yield case(name, files, code)
    # Keep the originals intact even for the missing-file and wrong-file cases.
    yield case("missing", {k: v for k, v in original.items() if k != NULL_1}, USAGE)
    yield case("substitution", {**original, GRID: original[NULL_1]}, PRESEAL, MODEL)
    head, model, grid, other = original[SEAL].split("[[row]]")
    # A single family containing the next row's tab-delimited text can have the same root.
    def value(block, key):
        return re.search(rf'(?m)^{key} = "([^"\n]+)"$', block)[1]

    fields = [value(grid, key) for key in ("family", "lead_id", "status")]
    tail = [value(other, key) for key in ("file", "blake3", "family")]
    joined = grid.replace(fields[0], r"\t".join(fields) + r"\n" + r"\t".join(tail))
    yield case("swallowed", {**original, SEAL: "[[row]]".join((head, model, joined))}, USAGE, MODEL)
    yield case("plain", original)
    rows = original[OBS].strip().split("\n\n")
    rows[2], rows[3] = rows[3], rows[2]
    yield case("turned", {**original, OBS: "\n\n".join(rows) + "\n"})
    yield case("other-arm", original, asked=NULL_1)


def check_score(args, payload):
    """Check the worked example at its registered rules and on the common 90% interval scale."""
    asked = {Path(key).name: arm for key, arm in zip((GRID, NULL_1, MODEL), ("NULL-0", "NULL-1", "model"))}
    if (payload["schema"] != "fchem.forecast-score.v1" or payload["asked_arm"] != asked[Path(args[1]).name]
            or payload["label"] != "Estimated, sealed-scored (unwitnessed)"
            or payload["seal"]["witness_status"] != "unwitnessed" or payload["exposure"]["class"] != "synthetic"
            or payload["entry_id"] != "synthetic-example/bulk-density" or payload["unit"] != "kg/m^3"
            or (payload["observations"]["count"], payload["observations"]["groups"]) != (4, 3)
            or payload["lowest_interval_90"] != ["NULL-0"]):
        raise ValueError("wrong synthetic score population, comparison or witness status")
    blocks = (SAMPLE / SEAL).read_text(encoding="utf-8").split("[[row]]")
    if f'root_digest = "{payload["seal"]["root_blake3"]}"' not in blocks[0].splitlines():
        raise ValueError("score refers to a different synthetic seal")
    check_means(payload["scores"])
    for row in payload["scores"]:
        if not any(f'arm = "{row["arm"]}"' in block.splitlines()
                   and f'blake3 = "{row["forecast_blake3"]}"' in block.splitlines() for block in blocks[1:]):
            raise ValueError("score refers to a different forecast")


def check_means(scores):
    # 82 and 104 form one group. The other two groups have a single reading each.
    expected = (("NULL-0", "WeightedIntervalScore", ((4.8 + 7.6) / 2 + 8.2 + 14.5) / 3, 60, 4),
                ("NULL-1", "IntervalWinklerScore", (70 + 40 + 450) / 3, 560 / 3, 2),
                ("model", "IntervalWinklerScore", (70 + 130 + 140) / 3, 340 / 3, 1))
    if len(scores) != len(expected):
        raise ValueError("expected three synthetic forecasts")
    for row, (arm, rule, score, common, hits) in zip(scores, expected):
        interval = row["interval_90"]
        if (row["arm"] != arm or row["rule"] != rule or type(interval["inside"]) is not int
                or interval["inside"] != hits or not isclose(row["mean"], score, rel_tol=1e-12)
                or not isclose(interval["mean"], common, rel_tol=1e-12)):
            raise ValueError(f"wrong synthetic group-weighted scores for {arm}")
