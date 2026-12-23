"""Read the four FW-50 literature packs offline. No acquisition, admission or profile execution."""

import argparse
import json
import subprocess
import sys
from hmac import compare_digest
from pathlib import Path

DATA = Path(__file__).resolve().parents[3] / "data"
# Reviewed bytes from CLOSEOUT_RECEIPT.md, plus the J-A profile at 6ba5132 (matrix rights_source).
PINS = {
    "chemdb/SEAL": "414a219dff434cf4cf3aca5c6c65f282c1d644753c3d1b652d96dc8b20cc01e2",
    "chemreg/SEAL": "8bd95b46f35faee18c2e97423d9d02a66ad01eb57bef91435e92407bb817d83a",
    "journeys/j-a-01-touch/anchors_ccby.toml": "e33816f8adbed9f489ddf013ffd50ddbce0d02da411197af6496a1d7e55b7ef4",
    "journeys/j-b-01-network/anchors_ccby.toml": "a33ea1274b9c2f06a01c24c55dbbbf8d4c8e914e7a9e0982c8fa8163aaa0920e",
    "journeys/j-a-01-touch/ingredients.toml": "39774286658c17722bf1e4004c76fd071b9d9276cc6ea337797418dd11237fcd",
}
PARTS = {
    "compiled": "pack.bin", "manifest": "manifest.tsv", "provenance_ext": "provenance_ext.bin",
    "rights_ext": "rights_ext.tsv", "sidecar": "sidecar.tsv", "source": "properties.tsv",
}
# The source-specific IndirectUnderModel annotations in stage_ccby_packs.py.
MODELS = {
    "pcm_mass_fraction_dsc_eq4": "Eq. 4 DSC enthalpy ratio",
    "crosslink_density_dma_affine": "affine elasticity at 1 Hz",
    "crosslink_density_dma_10Hz_affine": "affine elasticity at 10 Hz",
    "crosslink_density_flory_rehner_toluene": "Flory-Rehner in toluene at 295 K",
}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def digest(data, *options):
    return "b3:" + subprocess.check_output(
        ["b3sum", "--num-threads", "1", "--no-names", *options], input=data, timeout=10
    ).decode().strip()


def read_bytes(name):
    path = DATA
    for part in name.split("/"):
        require(part not in ("", ".", ".."), "invalid path")
        path /= part
        require(not path.is_symlink(), f"symlink in {name}")
    require(path.is_file(), f"missing regular file {name}")
    return path.read_bytes()


def records(data):
    return [line.split("\t") for line in data.decode().splitlines()]


def pack_parts(pack, content_hash, composite_digest, read):
    """Match pack/mod.rs digest_with. Bind filenames separately, before reading any part."""
    table = records(read(f"chemdb/{pack}/COMPOSITE"))
    header = ["pack_id", "kind", "origin", "role", "wire_version", "compiled_hash", "supersedes", "consumer"]
    require(table[0] == ["fchem.composite-manifest.v1"] and [r[0] for r in table[1:9]] == header
            and table[1][1] == pack and all(len(r) == 2 for r in table[1:9]), f"{pack} header")
    fields = [r[1].encode() for r in table[1:9]]
    hashes = {}
    for tag, key, name, schema, flag, value in table[9:]:
        require(tag == "part" and PARTS.get(key) == name and flag == "mandatory", f"{pack} part {key}")
        fields.extend([key.encode(), schema.encode(), b"\x01", bytes.fromhex(value.removeprefix("b3:"))])
        hashes[key] = value
    payload = b"".join(len(f).to_bytes(8, "little") + f for f in fields)
    actual = digest(payload, "--derive-key", "org.franken-chemistry.packs.composite.v1")
    require(compare_digest(actual, composite_digest) and hashes.keys() == PARTS.keys()
            and compare_digest(hashes["compiled"], content_hash), f"{pack} composite")
    return {key: read(f"chemdb/{pack}/{name}", hashes[key]) for key, name in PARTS.items()}


def claims(source, pmcid):
    """Join within one sealed pack. Never pair by file order or across specimen labels."""
    obs, values, errors = {}, {}, {}
    for kind, key, *fields in records(source)[1:]:
        bucket = {"observation": obs, "scalar": values, "uncertainty": errors}[kind]
        require(key not in bucket, f"duplicate {kind} {key}")
        bucket[key] = fields
    require(values.keys() == errors.keys() and {v[0] for v in values.values()} == obs.keys(),
            "unmatched observation, scalar or uncertainty")
    rows = []
    for key, (oid, prop, value, unit, _) in values.items():
        specimen, method, context = obs[oid]
        require(context.startswith(pmcid + " "), f"{oid} source mismatch")
        kind, delta, u_unit, confidence, confidence_unit = errors[key]
        if kind == "unstated":
            require(errors[key][1:] == ["-"] * 4, f"{key} inconsistent uncertainty")
            uncertainty = None
        else:
            require(kind == "absolute" and u_unit == unit and confidence_unit == "1",
                    f"{key} incompatible uncertainty")
            uncertainty = {"half_width": delta, "unit": u_unit, "confidence": confidence,
                           "confidence_unit": confidence_unit}
        # The pure PCM reference is 100% by definition, outside the foam calculation.
        model = MODELS.get(prop) if specimen != "PCM" else None
        rows.append({"claim": key, "observation": oid, "specimen": specimen, "method": method,
                     "context": context, "property": prop, "value": value, "unit": unit,
                     "uncertainty": uncertainty, "model": model})
    return rows


def check_matrix_source(matrix, record):
    require(record.get("subject_kind") == "source"
            and matrix.get("rights_source") == record.get("subject_id") == "fsri-materials"
            and record.get("basis_kind") == "unknown" and not record.get("grant"),
            "review changed matrix rights source or grants")


def inventory(load=read_bytes):
    # The offline CLI check uses only the table join on Python 3.10.
    import tomllib

    def read(name, expected=None):
        data = load(name)
        if expected is not None:
            require(compare_digest(digest(data), expected), f"digest mismatch in {name}")
        return data

    pinned = {name: read(name, "b3:" + pin) for name, pin in PINS.items()}
    seal = records(pinned["chemdb/SEAL"])
    packs = {r[1]: r[-2:] for r in seal if r[0] == "pack"}
    registry = {r[1]: r[2] for r in records(pinned["chemreg/SEAL"]) if r[0] == "file"}

    def rights(subject):
        name = f"rights/{subject}.toml"
        return tomllib.loads(read(f"chemreg/{name}", registry[name]).decode())

    sources = []
    for name, data in pinned.items():
        if not name.endswith("/anchors_ccby.toml"):
            continue
        journey = tomllib.loads(data.decode())
        for anchor in journey["anchor"]:
            pack = anchor["pack_id"]
            parts = pack_parts(pack, *packs[pack], read)
            record = rights(pack)
            notice = record["attribution_notice"]
            purposes = {g["purpose"] for g in record["grant"] if g["allowed"] and g["scope"] == "AnyUse"
                        and g["conditions"] == ["attribution"] and not g["conjoined_scopes"]}
            require(record["subject_id"] == pack and record["id"] == anchor["rights_record_id"]
                    and record["basis_primary"] == journey["licence"] == "CC-BY-4.0"
                    and {"Obtain", "Compute", "Publish", "RedistributeDerived", "RedistributeRaw"} <= purposes
                    and ["tier", journey["tier"]] in records(parts["rights_ext"])
                    and ["citation", notice] in records(parts["manifest"]), f"{pack} rights")
            _, chain, root, step = records(parts["provenance_ext"])
            citation = f"DOI {anchor['doi']} ({anchor['pmcid']})"
            require(chain == ["chain", "*"] and root[:2] == ["root", "lab-acquisition"]
                    and root[2] in record["evidence"] and root[3].startswith(citation + " ")
                    and step[:2] == ["step", "observable-extraction"], f"{pack} provenance")
            rows = claims(parts["source"], anchor["pmcid"])
            require(len(rows) == anchor["claims"]
                    and len({r["observation"] for r in rows}) == anchor["observations"], f"{pack} counts")
            sources.append({
                "journey": journey["journey_id"], "pack": pack, "pmcid": anchor["pmcid"],
                "doi": anchor["doi"], "attribution": notice, "publication_xml": root[2],
                "rights": record["id"], "content_hash": packs[pack][0], "composite": packs[pack][1],
                "exclusions": anchor["open_anomalies"], "rows": rows,
            })
    require(sorted(s["pack"] for s in sources) == sorted(packs), "unbound or repeated pack")
    ingredients = tomllib.loads(pinned["journeys/j-a-01-touch/ingredients.toml"].decode())
    cards = {c["id"]: c for c in ingredients["ingredient"]}
    selected = next(p["cards"] for p in ingredients["profile"] if p["name"] == "real-anchor")
    matrix = next(cards[key] for key in selected if cards[key]["role"] == "matrix")
    fixture = next(cards[key] for key in selected if cards[key]["synthetic"])
    pending = next(c for c in cards.values() if c.get("status") == "licence-pending")
    fsri = rights("fsri-materials")
    check_matrix_source(matrix, fsri)
    require(matrix["pack_id"] not in packs and pending["pack_id"] not in packs, "review changed profile inputs")
    return {
        "seal": seal[-1][1], "sources": sources, "grants": [],
        "scope": "Publication extracts only. The lab-acquisition roots point to paper XML. "
                 "Unmarked rows can include derived observables. The curator encoded reported standard "
                 "deviations as half-widths using a normal one-sigma convention. "
                 "No independent events or validation established.",
        "real_anchor": {
            "missing_matrix": matrix["pack_id"], "required_specimen": matrix["id"],
            "expected_unstated_rows": matrix["uncertainty_rows"], "required_keys": matrix["compiled_keys"],
            "rights_record": fsri["id"], "basis": fsri["basis_kind"], "grants": [],
            "synthetic_pcm": fixture["id"], "licence_pending": pending["pack_id"],
        },
    }


def render(report, detail):
    print(report["scope"])
    gap = report["real_anchor"]
    print(f"J-A-01 real-anchor lacks {gap['missing_matrix']} (FSRI basis unknown, no grants).")
    print(f"Selected PCM {gap['synthetic_pcm']} is synthetic. Licence pending for {gap['licence_pending']}.")
    for source in report["sources"]:
        rows = source["rows"]
        specimens = sorted({r["specimen"] for r in rows})
        print(f"\n{source['journey']}  {source['pack']}  {source['pmcid']}")
        print(f"{len(rows)} rows, {len({r['observation'] for r in rows})} observation IDs, "
              f"{sum(r['uncertainty'] is None for r in rows)} uncertainties unstated, "
              f"{sum(bool(r['model']) for r in rows)} flagged as model-dependent")
        print(", ".join(specimens))
        if not detail:
            print("Properties  " + ", ".join(sorted({r["property"] for r in rows})))
        for exclusion in source["exclusions"]:
            print(f"Excluded  {exclusion}")
        if detail:
            for row in rows:
                error = row["uncertainty"]
                quantity = (f"{row['value']} ± {error['half_width']} {row['unit']}" if error
                            else f"{row['value']} {row['unit']} (uncertainty unstated)")
                model = f"  [under model · {row['model']}]" if row["model"] else ""
                print(f"  {row['specimen']}  {row['property']}  {quantity}{model}")
                print(f"    {row['claim']} / {row['observation']}  {row['method']}  {row['context']}")
        print(source["attribution"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--specimen", help="exact specimen label, e.g. PUF-PCM5.0")
    parser.add_argument("--property", action="append", help="exact property key, repeat to compare")
    parser.add_argument("--model-only", action="store_true", help="only the flagged model-dependent rows")
    parser.add_argument("--json", action="store_true", help="include all matching rows, source and profile details")
    args = parser.parse_args()
    try:
        report = inventory()
    except (KeyError, IndexError, ValueError, OSError, subprocess.SubprocessError) as exc:
        print(f"Cannot inspect FW-50 inputs · {exc}", file=sys.stderr)
        return 2
    for source in report["sources"]:
        source["rows"] = [r for r in source["rows"]
                          if (args.specimen is None or args.specimen == r["specimen"])
                          and (not args.property or r["property"] in args.property)
                          and (not args.model_only or r["model"])]
    report["sources"] = [s for s in report["sources"] if s["rows"]]
    found = {r["property"] for s in report["sources"] for r in s["rows"]}
    missing = sorted(set(args.property or []) - found)
    if not found or missing:
        print("No matching sealed literature row", *missing, file=sys.stderr)
        return 1
    if args.json:
        print(json.dumps(report, ensure_ascii=False, indent=2))
    else:
        render(report, args.specimen is not None or args.property or args.model_only)
    return 0


if __name__ == "__main__":
    sys.exit(main())
