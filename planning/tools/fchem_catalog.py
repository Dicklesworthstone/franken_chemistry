"""Compare catalog query successes with the reviewed FW-50 tables, independently of the Rust pack reader."""
import json
import runpy
from decimal import Decimal
from hashlib import sha256
from itertools import groupby
from operator import itemgetter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
READER = ROOT / "docs/delivery/FW-50/inspect_anchors.py"
EXAMPLE = ROOT / "annex/fchem-cli/tests/golden/catalog-query.example.json"
SOURCE = runpy.run_path(str(READER))
PACKS = {
    "fchem-pcm-ma11101896": "PMC6212961",
    "fchem-pcm-polym13121987": "PMC8235355",
    "fchem-pu-ijms23147904": "PMC9319899",
    "fchem-pu-polym13081255": "PMC8069015",
}
UNITS = {"m^-3*kg": "kg/m^3", "m^-3*mol": "mol/m^3", "m^-1*kg*s^-2": "Pa", "m^2*s^-2": "J/kg",
         "m^2*s^-2*K^-1": "J/(kg K)", "m*kg*s^-3*K^-1": "W/(m K)", "m^2*s^-1": "m^2/s"}


def tables(read=SOURCE["read_bytes"]):
    """These are test inputs, not an alternative seal or permission check.

    Bind the SEAL, then manifest and source per pack in name order, each prefixed by its
    eight-byte big-endian length. Review with FW-50 inventory before accepting new bytes.
    This lets the offline driver run without the inventory command's TOML and b3sum tools.
    """
    files = {"chemdb/SEAL": read("chemdb/SEAL")}
    for pack in sorted(PACKS):
        for part in ("manifest", "properties"):
            path = f"chemdb/{pack}/{part}.tsv"
            files[path] = read(path)
    digest = sha256()
    for data in files.values():
        digest.update(len(data).to_bytes(8, "big"))
        digest.update(data)
    if digest.hexdigest() != "1cd1026eed3800ff8369f8304bd486ce713d986ddcfef66a310b5412f492514e":
        raise ValueError("catalog source changed since the FW-50 review")
    return files


def printed(text):
    # fchem reports the nearest 12 significant digits of the stored binary64.
    return Decimal(format(float(text), ".12g"))


def expected(args):
    """Select by the actual command, never by filters echoed in its reply."""
    options = dict(zip(args[2::2], args[3::2]))
    if (tuple(args[:2]) != ("catalog", "query") or len(options) * 2 + 2 != len(args)
            or options.keys() - {"--root", "--pack", "--property"} or options.get("--root") != str(ROOT)):
        raise ValueError("unexpected catalog query arguments or root")
    pack, prop = options.get("--pack"), options.get("--property")
    files, selected, sources = tables(), [], []
    for name, pmcid in sorted(PACKS.items()):
        if pack is not None and pack != name:
            continue
        rows = SOURCE["claims"](files[f"chemdb/{name}/properties.tsv"], pmcid)
        # All sealed property keys are ASCII. Lowercase ASCII only, as in the CLI.
        if prop is not None:
            rows = [r for r in rows if prop.isascii() and prop.lower() in r["property"].lower()]
        if not rows:
            continue
        manifest = SOURCE["records"](files[f"chemdb/{name}/manifest.tsv"])
        header = {k: v for k, v, *_ in manifest[1:]}
        sources.append({"pack": name, "licence": header["license"], "citation": header["citation"]})
        for row in rows:
            spread = row["uncertainty"]
            selected.append({
                "pack": name, "property": row["property"], "sample": row["specimen"],
                "value": float(row["value"]), "unit": UNITS.get(row["unit"], row["unit"]),
                "plus_minus": printed(spread["half_width"]) if spread else None,
                "confidence": printed(spread["confidence"]) if spread else None,
                "method": row["method"], "place": row["context"],
            })
    if not selected:
        raise ValueError("catalog query should have refused an empty selection")
    selected.sort(key=itemgetter("property", "pack", "value", "sample"))
    groups = []
    for (key, name), items in groupby(selected, itemgetter("property", "pack")):
        group = list(items)
        for item in group:
            item["value"] = printed(item["value"])
        groups.append({"property": key, "pack": name, "values": len(group), "unit": group[0]["unit"],
                       "lowest": group[0]["value"], "highest": group[-1]["value"]})
    # Only the explanatory notice is common to all queries. No numbers or
    # data fields are taken from the recorded CLI response.
    _, response = EXAMPLE.read_bytes().splitlines()
    return {
        "schema": "fchem.catalog-query.v1", "pack": pack, "property": prop, "sources": sources,
        "values": len(selected), "properties": groups, "measurements": selected if prop is not None else None,
        "limitations": json.loads(response)["payload"]["limitations"],
    }


def check(args, stdout):
    # assess already checked for duplicate keys, finite numbers and schema. Compare
    # the actual printed decimals too, including changes too small to affect a float.
    payload = json.loads(stdout, parse_float=Decimal)["payload"]
    fields = expected(args)
    if not isinstance(payload, dict) or payload.keys() != fields.keys():
        raise ValueError("unexpected catalog fields")
    for field, want in fields.items():
        got = payload[field]
        if got == want:
            continue
        if isinstance(want, list) and isinstance(got, list):
            if len(got) != len(want):
                raise ValueError(f"catalog {field} has {len(got)} entries, expected {len(want)}")
            for i, (actual, reference) in enumerate(zip(got, want)):
                if actual != reference:
                    raise ValueError(f"catalog {field}[{i}] differs from the reviewed query")
        raise ValueError(f"catalog {field} differs from the reviewed query")
