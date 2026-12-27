"""Blind binary liquidus predictions and an isothermal mixing candidate. See CLEARING.md."""

import json
import subprocess
import sys
from base64 import b64encode
from dataclasses import asdict
from functools import lru_cache
from hashlib import sha256
from itertools import product
from math import fsum, log
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import liquidus
import melt_window as mw
from lipid_trial import encode
from thermal_estimates import DomainError, check, report

# ThermoML compound numbers. Keep the five fusion records outside Git.
MASS = {1: 156.269, 2: 150.221, 3: 158.285, 4: 108.14, 6: 142.286}
FUSION = "8b14c8c8dd8384ffceb7583e4f0512e9519c541181b2c09a9f5eceb2d8ebf880"
GROUPS = {
    1: {"CH3": 3, "CH2": 3, "CH": 4, "OH": 1},
    2: {"ACH": 3, "ACOH": 1, "ACCH3": 1, "ACCH": 1, "CH3": 2},
    3: {"CH3": 1, "CH2": 9, "OH": 1},
    4: {"ACH": 5, "ACCH2": 1, "OH": 1},
    6: {"CH3": 2, "CH2": 8},
}
SMILES = {1: "CC(C)[C@@H]1CC[C@@H](C)C[C@H]1O", 2: "CC(C)c1ccc(C)cc1O", 3: "CCCCCCCCCCO"}
SLOTS = {"A_menthol": 1, "A_carrier": 3, "B_thymol": 2, "B_carrier": 3}
TEMPS = (281.15, 285.15, 293.15)
RULE = {
    "primary": "ideal_K",
    "max_mae_K": 3,
    "min_within_5K": 0.8,
    "beat": "linear_K",
    "feed_max_absolute_error_K": 3,
    "both_feeds_above_K": max(TEMPS),
    "pooled_at_most_K": min(TEMPS) - 2,
    "min_solid_mass_fraction_at_warm": 0.20,
}
WEB = HERE.parents[2] / "web"
ENGINE = "e1d22e342e9698927f3d1c5e4b06ba66a31835525e4fd4901ffa4b505cb94095"
ISSUED = "cc6704c155c456911227100b3b526d38febd6c8f0d622e20c9c27b4892f350b1"


def pure(values):
    check(
        sha256(encode(values)).hexdigest() == FUSION,
        "pure inputs changed",
        "Recover the five independent melting and fusion records listed in CLEARING.md.",
    )
    return {i: mw.Solid(mass, *pair) for (i, mass), pair in zip(MASS.items(), values, strict=True)}


def temperatures(ids, x, parameters, solids):
    cards = [solids[i] for i in ids]
    activity = dict(counts=[GROUPS[i] for i in ids], **parameters)
    result = liquidus.forecast(
        x, [p.tm_K for p in cards], [p.fusion_J_mol for p in cards], [125, 450], activity
    )
    return {k: round(v, 6) for k, v in result.items() if k.endswith("_K")}


def feed(i, x, grams):
    a, c = x * MASS[i], (1 - x) * MASS[3]
    mg = round(1000 * grams * a / (a + c))
    return mg, grams * 1000 - mg


def design(grid, solids):
    """Search commanded milligrams, including rechecking all constraints after rounding."""

    def choices(i):
        return sorted({x for a, b, x in grid if (a, b) == (i, 3) and x >= 0.55})

    def separate(i, x, grams):
        masses = feed(i, x, grams)
        h, liquid = mw.equilibrium([solids[i], solids[3]], [m / 1000 for m in masses], max(TEMPS))
        return masses, h, 1 - liquid / grams

    # At the warm end there can only be carrier liquid + pure-solute crystal.
    # With constant positive fusion heats, this minimizes the heat still available.
    cap = [solids[i].at(RULE["pooled_at_most_K"])[0] for i in (1, 2, 3)]
    best = None
    tested = feasible = 0
    for a, b, grams in product(choices(1), choices(2), range(20, 81)):
        tested += 1
        (m, c), ha, fa = separate(1, a, grams)
        (t, d), hb, fb = separate(2, b, 100 - grams)
        if min(fa, fb) < RULE["min_solid_mass_fraction_at_warm"]:
            continue
        n = [mass / 1000 / MASS[i] for i, mass in enumerate((m, t, c + d), 1)]
        if any(v > s * fsum(n) for v, s in zip(n, cap, strict=True)):
            continue
        feasible += 1
        q = (fsum(v * solids[i].fusion_J_mol for i, v in enumerate(n, 1)) - ha - hb) / 100
        if best is None or q > best[0]:
            best = q, (a, b), (m, c, t, d), [v / fsum(n) for v in n]
    check(best is not None, "no feasible command", "Measure additional binary compositions.")
    q, x, mg, pooled = best
    return {
        "tested": tested,
        "feasible": feasible,
        "feed_x": x,
        "mg": dict(zip(SLOTS, mg, strict=True)),
        "pooled_x": pooled,
        "warm_J_g": q,
    }


def recipe(mg, mix):
    lines = [
        'schema = "fchem.recipe.v1"',
        'values = "illustrative"',
        'entry_basis = "mass_g"',
        'conversions = "PU-CONV-1"',
        "slot = [",
    ]
    for name, i in SLOTS.items():
        lines.append(
            f'  {{ name = "{name}", package = "{name[0]}", role = "matrix", '
            f'smiles = "{SMILES[i]}", amount = "{mg[name] / 1000:.3f}" }},'
        )
    ops = ["premix A_menthol+A_carrier", "premix B_thymol+B_carrier"]
    if mix:
        ops.append("mix A:B")
    return "\n".join([*lines, "]", "[route]", f"ops = {json.dumps(ops)}", ""])


def _archived_engine():
    """Read a bounded, byte-identical copy. Never install an older website module."""
    pkg = WEB / "wasm/pkg"
    for name in (ENGINE[:8] + ".wasm", "engine.wasm"):
        path = pkg / name
        if not path.is_file():
            continue
        try:
            with path.open("rb") as handle:
                raw = handle.read(1261818 + 1)
        except OSError:
            continue
        if sha256(raw).hexdigest() == ENGINE:
            return raw
    raise DomainError("archived clearing engine missing or changed",
                      f"Supply web/wasm/pkg/{ENGINE[:8]}.wasm with SHA-256 {ENGINE}, or omit --live-wasm.")


def _reports(raw):
    def unique(pairs):
        obj = dict(pairs)
        if len(obj) != len(pairs):
            raise ValueError("duplicate report field")
        return obj

    try:
        return json.loads(raw, object_pairs_hook=unique)
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid recipe report JSON", "Recover both original reports without duplicate fields.") from exc


def issue(docs):
    """Send the verified snapshot, avoiding a second path lookup at execution."""
    module = b64encode(_archived_engine()).decode("ascii")
    script = """
import {wrap} from "./src/figures/engine";
const {moduleBytes, docs} = JSON.parse(await Bun.stdin.text());
const {instance} = await WebAssembly.instantiate(Buffer.from(moduleBytes, "base64"), {});
const engine = wrap(instance, "candidate");
const answers = docs.map(doc => engine.recipe(doc));
if (answers.some(answer => answer.status !== 0)) throw Error("historical recipe refused");
console.log(JSON.stringify(answers.map(answer => answer.json)));
"""
    try:
        proc = subprocess.run(
            ["bun", "-e", script], input=encode(dict(moduleBytes=module, docs=docs)),
            capture_output=True, cwd=WEB, timeout=30, check=True,
        )
        return _reports(proc.stdout)
    except (OSError, subprocess.SubprocessError, ValueError) as exc:
        raise DomainError("could not reissue the two archived recipes",
                          "Check Bun, the local web bridge and the archived build in CLEARING.md.") from exc


def _document_hash(raw):
    digest = subprocess.run(["b3sum"], input=raw, capture_output=True, timeout=10, check=True)
    return digest.stdout.split()[0].decode()


# Repeated offline inventory lookups generate the same two byte strings.
# Cache only their hashes. Always read and verify the reports anew.
_archived_hash = lru_cache(maxsize=2)(_document_hash)


def issued(mg, live=False):
    docs = [recipe(mg, mix) for mix in (False, True)]
    records = _reports((HERE / "clearing_recipes.json").read_bytes())
    check(
        sha256(encode(records)).hexdigest() == ISSUED,
        "issued recipe reports changed",
        "Recover the two original commands and their WASM reports.",
    )
    document_hash = _document_hash if live else _archived_hash
    for doc, record in zip(docs, records, strict=True):
        check(
            document_hash(doc.encode()) == record["input"]["document_blake3"],
            "command differs from the issued recipe",
            "Restore the original command and route.",
        )
    for name, doc in zip(("separate", "mix"), docs, strict=True):
        check((HERE / f"clearing_{name}.toml").read_bytes() == doc.encode(),
              "archived command changed", "Compare both TOML documents with the issued command hashes.")
    if live:
        actual = issue(docs)
        check(encode(actual) == encode(records), "reissued recipe reports differ",
              "Compare the local bridge and original module against both archived reports.")
        return actual
    return records


def routes(mg, solids, live=False):
    """Bind by ingredient identity. Replaying stored reports does not exercise the WASM binary."""
    records = issued(mg, live)
    check(
        records[0]["formulation_id"] == records[1]["formulation_id"]
        and records[0]["input"] != records[1]["input"],
        "recipe identity or route mismatch",
    )
    states = []
    for expected, record in zip((2, 1), records, strict=True):
        weights, groups, slots = mw.mass_feed(record)
        check(
            len(groups) == expected and {k: v * 1000 for k, v in weights.items()} == mg,
            "recipe lost mass or compartments",
        )
        cards = {s["ingredient"]["id"]: asdict(solids[SLOTS[k]]) for k, s in slots.items()}
        check(len(cards) == 3, "carrier identity mismatch")
        _, _, cells, _ = mw.prepare(record, cards)
        states.append([mw.state(cells, list(map(float, weights.values())), t) for t in TEMPS])
    lifts = []
    for pre, post in zip(*states, strict=True):
        check(post["liquid_mass_fraction"] > 1 - 1e-10, "pooled crystals remain")
        lifts.append(
            {
                "K": pre["K"],
                "separated_solid": round(1 - pre["liquid_mass_fraction"], 6),
                "fusion_J_g": round(post["excess_J_g"] - pre["excess_J_g"], 6),
            }
        )
    return {
        "formulation_id": records[0]["formulation_id"],
        "wasm_sha256": ENGINE,
        "states": lifts,
        "documents": [r["input"]["document_blake3"] for r in records],
    }


def predict(inputs, solids, live=False):
    check(set(inputs) == {"grid", "parameters"}, "unexpected projection fields")
    grid, params = inputs["grid"], inputs["parameters"]
    points = []
    for i, j, x in grid:
        check(i in (1, 2) and j in (3, 4, 5, 6) and 0 < x < 1, "invalid design coordinate")
        if j == 5:
            p = solids[i]
            # Only a lower bound on the model maximum, never a point forecast.
            pred = {"ideal_floor_K": round(1 / (1 / p.tm_K - mw.R * log(x) / p.fusion_J_mol), 6)}
        else:
            pred = temperatures([i, j], [x, 1 - x], params, solids)
        points.append(dict(at=[i, j, x], **pred))
    choice = design(grid, solids)
    route = routes(choice["mg"], solids, live)
    check(abs(route["states"][-1]["fusion_J_g"] - choice["warm_J_g"]) < 1e-6, "route heat mismatch")
    pooled = temperatures((1, 2, 3), choice["pooled_x"], params, solids)
    return report(
        rule=RULE,
        points=points,
        candidate=dict(
            **route,
            pooled=pooled,
            mg=choice["mg"],
            feed_x=choice["feed_x"],
            tested=choice["tested"],
            feasible=choice["feasible"],
            pooled_x=[round(x, 9) for x in choice["pooled_x"]],
        ),
    )


def run(action):
    try:
        sys.stdout.buffer.write(encode(action()))
    except (
        ArithmeticError,
        AttributeError,
        KeyError,
        IndexError,
        OSError,
        TypeError,
        ValueError,
        AssertionError,
        subprocess.SubprocessError,
    ) as exc:
        error = (
            exc
            if isinstance(exc, DomainError)
            else DomainError(str(exc), "Check pinned sources, projection, Bun and the shipped WASM build.")
        )
        sys.stdout.buffer.write(encode(error.detail))
        raise SystemExit(2) from exc


def main():
    check(sys.argv[1:] in ([], ["--live-wasm"]), "expected optional --live-wasm")
    return predict(json.load(sys.stdin), pure(json.loads(Path("fusion.json").read_bytes())), bool(sys.argv[1:]))


if __name__ == "__main__":
    run(main)
