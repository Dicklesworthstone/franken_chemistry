"""FW-51.09. Compare the two published coating recipes with separate lots and with all lots shared."""
from fractions import Fraction
from pathlib import Path
import runpy

import fchem_session as session

ROOT = Path(__file__).resolve().parents[2]
ORACLE = session.DELIVERY / "FW-51/compare_oracle.py"
GOLDEN = ROOT / "annex/fchem-cli/tests/golden"
EXAMPLES = {("compare", kind): GOLDEN / f"compare-{kind}.example.json" for kind in ("index", "sol")}
LOTS = ("hdi_trimer", "polyester_diol", "triol")
SHARED = tuple(arg for slot in LOTS for arg in ("--shared", slot))


def require(actual, expected, path):
    """Locate the first difference, including a changed type, missing entry or extra field."""
    if type(actual) is type(expected):
        if isinstance(expected, dict) and actual.keys() == expected.keys():
            for key, value in expected.items():
                require(actual[key], value, f"{path}.{key}")
            return
        if isinstance(expected, list) and len(actual) == len(expected):
            for i, (got, value) in enumerate(zip(actual, expected)):
                require(got, value, f"{path}.{i}")
            return
        if actual == expected:
            return
    raise ValueError(f"{path} differs from the reviewed comparison")


def check(args, record, *, shared, digest):
    """Bind the actual invocation, including the two files and the conversion model, before checking its answer."""
    path = tuple(args[:2])
    source = EXAMPLES[path]
    ask, answer = source.read_text(encoding="utf-8").splitlines()
    question = session.parse_json(ask, source)
    require(digest(answer.encode()), "b3:" + question["blake3"], source.name)
    expected = session.parse_json(answer, source)["payload"]
    wanted = question["args"]
    wanted[2:4] = [str((ROOT / name).resolve()) for name in wanted[2:4]]
    require(list(args), wanted + (list(SHARED) if shared else []), "argv")
    require(record["claim_class"], question["claim_class"], "claim_class")
    payload = record["payload"]
    if shared:
        # The command must actually reproduce the alternative advertised by the separate-lot run.
        other = expected["if_one_lot_each"]
        require(other["options"], " ".join(SHARED), "payload.if_one_lot_each.options")
        require(payload["shared_lots"], [dict(A=n, B=n) for n in LOTS], "payload.shared_lots")
        require(payload["verdict"], other["verdict"], "payload.verdict")
        for key in ("quantity", "formulation_ids", "declared_functionality", "same_conversion"):
            require(payload.get(key), expected.get(key), "payload." + key)
        if "ratio" in other:
            require(payload["ratio"], other["ratio"], "payload.ratio")
    else:
        require(payload, expected, "payload")
    independent(args, payload, shared)


def independent(args, payload, shared):
    """Recalculate from the inputs even if both the binary and its recorded answer changed together.

    The independent search can disprove sol bounds. Agreement at its sampled points cannot prove them.
    """
    oracle = runpy.run_path(str(ORACLE))
    try:
        recipes = [oracle["recipe"](name) for name in args[2:4]]
    except SystemExit as error:
        raise ValueError(f"compare oracle rejected a recipe: {error}") from error

    def values(flag):
        return [args[i + 1] for i, word in enumerate(args) if word == flag]

    pair = oracle["Pair"](*recipes, set(values("--shared")), groups=values("--functionality"),
                          conversion=values("--conversion"), same="--same-conversion" in args)
    require(payload["verdict"], "B_higher" if shared else "not_separated", "payload.verdict")
    if not shared:
        require(payload["if_one_lot_each"]["verdict"], "B_higher", "payload.if_one_lot_each.verdict")
    for side, recipe in zip("AB", recipes):
        name, grams, *_ = recipe["nco"]
        if not recipe["dosed"]:
            raise ValueError(f"recipe {side} must dose {name} from the commanded index")
        if args[1] == "index" and not shared:
            # The advice is conditional on holding the original doses fixed during the new assay.
            # dose_note prints the low endpoint at four decimal places. Work in exact 0.1 mg ticks.
            whole, fraction = divmod(grams * 10_000 // 1, 10_000)
            dose = f"{whole}.{fraction:04d}"
            if f"{dose} g of {name} in recipe {side}" not in payload["advice"]:
                raise ValueError(f"payload.advice needs the original dose for recipe {side}")
    for i, row in enumerate(payload["assays"]):
        lo, hi = pair.spans[row["assay"]]
        for key, value in (("lo", lo), ("hi", hi)):
            require(Fraction(row[key]), value, f"payload.assays.{i}.{key}")
    problems = oracle["check"](pair, payload)
    if problems:
        raise ValueError("payload failed the independent comparison: " + problems[0])
