"""Compare recorded probe tack before and after light exposure with matched dark controls.

    python3 -IB light_tack.py light.json
    python3 -IB light_tack.py light.json --trace higher light after | fchem tack trace -

Inputs describe observations or synthetic controls. No virtual light exposure.
See LIGHT_TACK.md for the time histories, common calibration and interaction.
"""

import argparse
from fractions import Fraction as F
import hashlib
import json
from pathlib import Path
import runpy
import sys

TACK = runpy.run_path(str(Path(__file__).with_name("paired_tack.py")))
PANEL = TACK["PANEL"]
Refused = TACK["Refused"]
check = TACK["check"]
bounded = TACK["bounded"]
label = PANEL["label"]
MISMATCH = TACK["MISMATCH"]
DARK = "FCHEM-DUR-NO-DARK-CONTROL"
DARK_FIX = ("Add a dark film with zero irradiance and the same recorded specimen temperature and "
            "humidity over the same times. Otherwise report the light observations separately.")
DOSE_FIX = ("Record time in seconds, irradiance integrated over the stated band in W/m², and total "
            "dose in J/m². Check the radiometer against the sum over the exposure.")
LEVEL_FIX = ("Match the light histories in duration, irradiance, band, filter and specimen temperature. "
             "Record the lower humidity first. Otherwise run the pairs separately.")
INPUT_FIX = "Check the light and dark histories and both visits on each film against LIGHT_TACK.md."
METHOD = ("baseline_source original_area_m2 area_source probe_material probe_geometry probe_surface_finish "
          "contact_time_s contact_pressure_pa debond_rate_m_s temperature_k relative_humidity film_thickness_m "
          "substrate contamination calibration_source baseline_offset_n force_gain separation_gain area_support_m2")
VISIT = "probe_site trace_source failure_mode residue sample"
ARM = "specimen exposure_protocol history_source radiant_dose_j_m2 segments before after"


def fields(obj, names, where):
    if not isinstance(obj, dict):
        raise ValueError(f"{where} needs an object")
    keys = names.split()
    for key in keys:
        if key not in obj:
            raise Refused(TACK["MISSING"], f"{where} lacks {key}", INPUT_FIX)
    if extra := sorted(obj.keys() - set(keys)):
        raise ValueError(f"unexpected {where} field {extra[0]!r}")


def number(raw):
    return PANEL["number"](label(raw), scientific=True)


def history(arm, light):
    """Right-open holds. Distinct sensor sampling grids may describe the same history."""
    logs = arm["segments"]
    check(isinstance(logs, list) and 1 <= len(logs) <= 256, "need 1 to 256 exposure holds", INPUT_FIX)
    keys = "duration_s specimen_k ambient_rh irradiance_w_m2"
    if light:
        keys += " black_standard_k"
    time = dose = F(0)
    holds = []
    for index, log in enumerate(logs, 1):
        fields(log, keys, f"hold {index}")
        step = {k: number(log[k]) for k in keys.split()}
        check(step["duration_s"] > 0 and step["specimen_k"] >= 100 and 0 <= step["ambient_rh"] <= 1,
              f"invalid duration, specimen temperature or RH at hold {index}",
              "Use positive seconds, specimen temperature in kelvin and relative humidity as a fraction.")
        power = step["irradiance_w_m2"]
        if light:
            check(power >= 0 and step["black_standard_k"] >= 100,
                  f"invalid irradiance or black-standard temperature at hold {index}", DOSE_FIX)
        else:
            check(power == 0, f"dark hold {index} has nonzero irradiance", DARK_FIX, DARK)
        time = bounded(time + step["duration_s"])
        dose = bounded(dose + power * step["duration_s"])
        holds.append(dict(step, end_s=time))
    if light:
        check(dose > 0, "illuminated history has no radiant exposure", DOSE_FIX)
    check(dose == number(arm["radiant_dose_j_m2"]), f"recorded dose disagrees with integral {dose} J/m²",
          DOSE_FIX)
    return dict(history_source=label(arm["history_source"]), duration_s=time,
                radiant_dose_j_m2=dose, segments=holds)


def match(a, b, *, between=False):
    """Compare on every nonempty intersection, including the last sliver of a hold."""
    reason, fix = (MISMATCH, LEVEL_FIX) if between else (DARK, DARK_FIX)
    check(a["duration_s"] == b["duration_s"], "exposure durations differ", fix, reason)
    i = j = 0
    start = F(0)
    while start < a["duration_s"]:
        x, y = a["segments"][i], b["segments"][j]
        end = min(x["end_s"], y["end_s"])
        where = f"from {start} to {end} s"
        check(x["specimen_k"] == y["specimen_k"], f"specimen temperatures differ {where}", fix, reason)
        if between:
            check(x["ambient_rh"] < y["ambient_rh"], f"humidity levels not strictly ordered {where}", fix, reason)
            check(x["irradiance_w_m2"] == y["irradiance_w_m2"], f"different irradiance {where}", fix, reason)
        else:
            check(x["ambient_rh"] == y["ambient_rh"], f"dark humidity differs {where}", fix, reason)
        i += x["end_s"] == end
        j += y["end_s"] == end
        start = end


def trace(doc, arm, visit):
    """Expand a compact acquisition into the ordinary fchem tack trace format."""
    pull = arm[visit]
    fields(pull, VISIT, visit)
    info = dict(origin=doc["origin"], exposure_protocol=arm["exposure_protocol"], checkpoint=visit,
                specimen=arm["specimen"], **{k: pull[k] for k in VISIT.split() if k != "sample"})
    info.update((k, doc["method"][k]) for k in METHOD.split())
    rows = [f"{key}={label(value)}" for key, value in info.items()]
    samples = pull["sample"]
    check(isinstance(samples, list) and 2 <= len(samples) <= 4096,
          f"need 2 to 4096 sampled points at {visit}", INPUT_FIX)
    rows.extend(f"sample={label(row)}" for row in samples)
    return "\n".join(rows) + "\n"


def contrast(positive, negative, curves, bounds):
    """Take the signed sum *before* optimizing over the common instrument settings."""
    out = {}
    for name, _, _ in TACK["MEASURES"]:
        a, b = positive[name], negative[name]
        low, high = a["shared_change"]
        other_low, other_high = b["shared_change"]
        out[name] = dict(nominal_change=bounded(a["nominal_change"] - b["nominal_change"]),
                         separate_intervals=[bounded(low - other_high), bounded(high - other_low)],
                         **TACK["change"](curves, bounds, name, difference=True))
    return out


def read_panel(doc):
    fields(doc, "schema origin material matching_source shared_calibration lamp filter band_nm method levels", "panel")
    if doc["schema"] != "fchem.light-tack-input.v1":
        raise ValueError("unsupported light-tack schema")
    if doc["origin"] == "virtual":
        raise Refused("FCHEM-PROT-NO-PHYSICS", "no virtual light experiment",
                      "Record actual specimen and dark-control histories and probe withdrawals.")
    check(doc["origin"] in ("synthetic-control", "declared-measurement"),
          "state the measured or synthetic origin", INPUT_FIX)
    fields(doc["method"], METHOD, "probe method")
    for name in ("material", "matching_source", "shared_calibration", "filter"):
        label(doc[name])
    band = doc["band_nm"]
    check(doc["lamp"] == "xenon-arc" and isinstance(band, list) and len(band) == 2
          and 0 < number(band[0]) < number(band[1]), "need a filtered xenon arc and ordered band in nm", DOSE_FIX)
    levels = doc["levels"]
    check(isinstance(levels, list) and len(levels) in (1, 2), "need one or two matched pairs", INPUT_FIX)
    histories = {}
    seen = {key: set() for key in ("specimen", "exposure_protocol", "trace_source")}
    for level in levels:
        if isinstance(level, dict) and not level.get("dark"):
            raise Refused(DARK, "light exposure without a dark arm", DARK_FIX)
        fields(level, "name light dark", "humidity level")
        name = label(level["name"])
        check(name not in histories, f"repeated humidity level {name}", LEVEL_FIX, MISMATCH)
        arms = {}
        for role in ("light", "dark"):
            arm = level[role]
            fields(arm, ARM, f"{name} {role}")
            for key in ("specimen", "exposure_protocol"):
                text = label(arm[key])
                check(text not in seen[key], f"reused {key} at {name} {role}",
                      "Use separate films with distinct identifiers for each exposure history.", MISMATCH)
                seen[key].add(text)
            arms[role] = history(arm, role == "light")
        match(arms["light"], arms["dark"])
        if histories:
            first = histories[levels[0]["name"]]
            match(first["light"], arms["light"], between=True)
        histories[name] = arms

    traces, pulls = {}, {}
    first_pull = None
    for level in levels:
        name = level["name"]
        for role in ("light", "dark"):
            pair = []
            for visit in ("before", "after"):
                key = name, role, visit
                text = trace(doc, level[role], visit)
                pull = TACK["read"](text, " ".join(key))
                source = pull.identity["trace_source"]
                check(source not in seen["trace_source"], f"reused acquisition {source}", INPUT_FIX, MISMATCH)
                seen["trace_source"].add(source)
                if first_pull is None:
                    first_pull = pull
                else:
                    TACK["same_instrument"](first_pull, pull)
                traces[key] = text
                pair.append(pull)
            TACK["matched"](*pair)
            pulls[name, role] = pair
    return histories, traces, pulls


def compare(text):
    doc = json.loads(text, object_pairs_hook=PANEL["unique"])
    histories, traces, pulls = read_panel(doc)
    first = next(iter(pulls.values()))[0]
    results, groups = [], []
    for name, log in histories.items():
        lit, dark = pulls[name, "light"], pulls[name, "dark"]
        a, b = TACK["pair_rows"](*lit), TACK["pair_rows"](*dark)
        curves = tuple((pull.points, sign) for pull, sign in zip((*lit, *dark), (-1, 1, 1, -1), strict=True))
        adjusted = contrast(a, b, curves, first.bounds)
        groups.append(curves)
        results.append(dict(name=name, exposure=log, light=a, dark=b, adjusted=adjusted))
    interaction = None
    if len(results) == 2:
        curves = groups[1] + tuple((points, -sign) for points, sign in groups[0])
        interaction = contrast(results[1]["adjusted"], results[0]["adjusted"], curves, first.bounds)
    source = {k: doc[k] for k in ("material", "origin", "matching_source", "shared_calibration",
                                  "lamp", "filter", "band_nm")}
    result = dict(schema="fchem.light-tack.v1", **source, claim_class="NoClaim", grants=[], admitted=False,
                  product_verdict="Indeterminate", source_documents_verified=False,
                  inputs_sha256=hashlib.sha256(text.encode()).hexdigest(),
                  method=first.method, original_area_m2=first.area, calibration=first.bounds,
                  levels=results, interaction=interaction, limitations=[
                      "After minus before in light, less after minus before in darkness. Interaction is higher RH minus lower.",
                      "Declared holds and a shared probe calibration on the supplied films only. Extrema have separate settings.",
                      "Time and dose are reported for the exposure program only. Ambient humidity does not give water uptake.",
                      "No exposure simulation, sampling uncertainty, causal mechanism, product decision or life estimate."])
    return result, traces


def display(report):
    shown, span = TACK["shown"], TACK["span"]
    print(f"{report['origin']}  {report['material']}")
    lo, hi = report["band_nm"]
    print(f"Filtered xenon arc, {lo} to {hi} nm  {report['filter']}")
    print("After minus before, light minus dark. One common calibration.")
    for row in report["levels"]:
        light = row["exposure"]["light"]
        a, b = row["light"]["reference"]["specimen"], row["dark"]["reference"]["specimen"]
        print(f"\n{row['name']}  {a} versus {b}, {shown(light['duration_s'])} s, "
              f"{shown(light['radiant_dose_j_m2'])} J/m² in light.")
        for key, title, unit in TACK["MEASURES"]:
            pair = row["adjusted"][key]
            print(f"  {title} ({unit})  {shown(pair['nominal_change'])} nominal, "
                  f"{span(pair['shared_change'])}  {pair['direction']}")
    if report["interaction"]:
        print("\nLight contrast at higher RH minus light contrast at lower RH")
        for name, title, unit in TACK["MEASURES"]:
            row = report["interaction"][name]
            print(f"  {title} ({unit})  {shown(row['nominal_change'])} nominal, "
                  f"{span(row['shared_change'])}  {row['direction']}")
            print(f"  Subtracting separate ranges gives {span(row['separate_intervals'])}")
            TACK["settings"](row)
    print("\nOnly these withdrawals. No mechanism, product verdict or service-life estimate.")


def main(argv):
    parser = PANEL["Parser"](description=__doc__, allow_abbrev=False, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("panel", help="light and dark records in one JSON file, or -")
    options = parser.add_mutually_exclusive_group()
    options.add_argument("--json", action="store_true", help="emit the full comparison as exact fractions")
    options.add_argument("--trace", nargs=3, action="append", metavar=("LEVEL", "ARM", "VISIT"),
                         help="emit one original pull for fchem tack trace, e.g. higher dark before")
    try:
        args = parser.parse_args(argv)
        if len(args.trace or []) > 1 or argv.count("--json") > 1:
            raise ValueError("give each output option at most once")
        text, = PANEL["read_files"]([args.panel])
        report, traces = compare(text)
        if args.trace:
            selection = tuple(args.trace[0])
            if selection not in traces:
                raise ValueError("choose a supplied level, light or dark, and before or after")
            sys.stdout.write(traces[selection])
        elif args.json:
            print(json.dumps(report, default=str, allow_nan=False))
        else:
            display(report)
    except (KeyError, RecursionError, OSError, ValueError) as exc:
        code, fix = "FCHEM-IO-SCHEMA-INVALID", INPUT_FIX
        if isinstance(exc, Refused):
            code, fix = exc.code, exc.fix
        elif isinstance(exc, PANEL["TraceUnitError"]):
            code, fix = TACK["UNDEFINED"], exc.next_measurement
        elif isinstance(exc, PANEL["ForceSignError"]):
            code, fix = TACK["UNDEFINED"], "Check force polarity against a known tensile load."
        print(json.dumps(dict(claim_class="Refused", refusal=code, reason=str(exc), next_measurement=fix,
                              product_verdict="Indeterminate", admitted=False, grants=[])))
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
