"""Reduce full-face compression readings on one foam coupon at 25% and 40% deflection.

Use force in N or engineering stress in kPa for both hypothetical windows. Density
uses the same uncompressed area as the stress calculation. See FIRMNESS.md.
"""

import argparse
from fractions import Fraction as F
from hashlib import sha256
import json
from pathlib import Path
import re
import sys
import tomllib

LIMIT = 16384
INVALID = "FCHEM-IO-ANALYTICAL-CONVENTION"
MISSING = "FCHEM-ID-MISSING-AXIS"
GUIDE = "Check the units and full-face compression record in FIRMNESS.md."
IDENTITY = ("specimen", "state", "method", "conditioning", "force_source", "geometry_source")
SETTINGS = ("temperature_K", "RH_percent", "loading_mm_s", "dwell_s")
PAIRS = ("area_mm2", "height_mm", "mass_g", "gain", "unloaded_N", "at_25_N", "at_40_N")
STRAINS = (25, 40)


class Refused(ValueError):
    def __init__(self, message, code=INVALID, fix=GUIDE):
        super().__init__(message)
        self.code, self.fix = code, fix


def require(ok, *details):
    if not ok:
        raise Refused(*details)


def number(token, key, *, signed=False):
    require(isinstance(token, str) and re.fullmatch(r"-?[0-9]{1,13}(?:\.[0-9]{1,12})?", token),
            f"Give {key} as a quoted decimal with up to 13 integer and 12 fractional digits.")
    value = F(token)
    require(signed or value >= 0, f"{key} cannot be negative.")
    return value


def interval(tokens, key, *, signed=False):
    require(isinstance(tokens, (tuple, list)) and len(tokens) == 2,
            f"Give {key} as a pair of lower and upper bounds.")
    lo, hi = (number(t, key, signed=signed) for t in tokens)
    require(lo <= hi, f"Reversed bounds for {key}.")
    return lo, hi


def read(raw):
    require(0 < len(raw) <= LIMIT, "Give one nonempty record up to 16 KiB.")
    try:
        record = tomllib.loads(raw.decode("utf-8"))
    except (ValueError, RecursionError) as exc:
        raise Refused("Malformed UTF-8 or TOML.") from exc
    keys = {"schema", "origin", "protocol", *IDENTITY, *SETTINGS, *PAIRS}
    missing = sorted(keys - record.keys())
    require(not missing, f"Missing {', '.join(missing)}.", MISSING)
    require(record.keys() == keys, "Unexpected fields. Check the field names and units.")
    require(record["schema"] == "fchem.foam-firmness.v1" and record["origin"] in ("synthetic", "reported"),
            "Identify the schema and declare synthetic or reported inputs.")
    require(record["protocol"] == "full-face-loading",
            "Supply direct readings during full-face compression on the loading branch.", MISSING)
    for key in IDENTITY:
        value = record[key]
        require(isinstance(value, str) and value.isprintable() and 0 < len(value.strip()) <= 160,
                f"Give a nonempty {key} identifier or description.", MISSING)
    settings = {k: number(record[k], k) for k in SETTINGS}
    require(settings["temperature_K"] > 0 and settings["loading_mm_s"] > 0 and settings["RH_percent"] <= 100,
            "Check temperature, loading rate and humidity.")
    ranges = {k: interval(record[k], k, signed=k.endswith("_N")) for k in PAIRS}
    for key in ("area_mm2", "height_mm", "mass_g", "gain"):
        require(ranges[key][0] > 0, f"{key} must stay positive.")
    for strain in STRAINS:
        require(ranges[f"at_{strain}_N"][0] >= ranges["unloaded_N"][1],
                f"The corrected {strain}% force can be negative.", INVALID,
                "Check the unloaded zero and supply compression-positive force readings.")
    return record, ranges


def readings(ranges):
    area, height, mass, gain, zero, *forces = (ranges[k] for k in PAIRS)
    density = (10**6 * mass[0] / (area[1] * height[1]), 10**6 * mass[1] / (area[0] * height[0]))
    samples = []
    for strain, (low, high) in zip(STRAINS, forces, strict=True):
        force = (gain[0] * (low - zero[1]), gain[1] * (high - zero[0]))
        stress = (1000 * force[0] / area[1], 1000 * force[1] / area[0])
        samples.append(dict(deflection_percent=strain, force_N=force, engineering_stress_kPa=stress))
    return density, samples


def scale_support(area, gain, zero, constraints, *, stress):
    """Project (indicated force, response interval) pairs onto a common scale.

    Return both scale limits and one zero at the upper limit. The response is
    force in N or pressure in kPa on the same area in mm² throughout.
    """
    # Response = (indication - zero) / x.  All x between these endpoints are attainable.
    x_lo, x_hi = 1 / gain[1], 1 / gain[0]
    if stress:
        x_lo *= area[0] / 1000
        x_hi *= area[1] / 1000
    lower = [(zero[0], F(0))]
    upper = [(zero[1], F(0))]
    for (low, high), (minimum, maximum) in constraints:
        lower.append((low, -maximum))
        upper.append((high, -minimum))
    # A common zero exists iff every lower line lies below every upper line.
    for a, b in lower:
        for c, d in upper:
            if b > d:
                x_hi = min(x_hi, (c - a) / (b - d))
            elif b < d:
                x_lo = max(x_lo, (c - a) / (b - d))
            elif a > c:
                return None
    if x_lo > x_hi:
        return None
    return x_lo, x_hi, max(a + b * x_hi for a, b in lower)


def compatible(ranges, windows, stress):
    """Project the two response windows onto one common scale and the indicated zero."""
    area, height, mass, gain, zero, *forces = (ranges[k] for k in PAIRS)
    constraints = zip(forces, windows, strict=True) if windows else ()
    support = scale_support(area, gain, zero, constraints, stress=stress)
    if support is None:
        return None
    x_lo, x_hi, z = support

    # At fixed x, a stress window requires area = 1000 * gain * x. Both extreme
    # compatible areas are attained at the corresponding extreme x, even after clipping.
    lo, hi = area
    if stress:
        lo = max(lo, 1000 * gain[0] * x_lo)
        hi = min(hi, 1000 * gain[1] * x_hi)
    density = (10**6 * mass[0] / (hi * height[1]), 10**6 * mass[1] / (lo * height[0]))
    g = hi / (1000 * x_hi) if stress else 1 / x_hi
    example = dict(area_mm2=hi, height_mm=height[1], mass_g=mass[0], density_kg_m3=density[0],
                   gain=g, unloaded_N=z)
    for i, (low, _) in enumerate(forces):
        readout = max(low, z + windows[i][0] * x_hi) if windows else low
        example[f"at_{STRAINS[i]}_N"] = readout
    return dict(area_mm2=(lo, hi), density_kg_m3=density, minimum_density_example=example)


def position(pair, band):
    lo, hi = pair
    if lo > band[1] or hi < band[0]:
        return "outside"
    return "inside" if band[0] < lo and hi < band[1] else "unresolved"


def compare(ranges, density, samples, windows, stress, cap):
    field = "engineering_stress_kPa" if stress else "force_N"
    results = []
    report = {}
    if windows:
        report.update(quantity=field, windows=windows)
        for sample, band in zip(samples, windows, strict=True):
            sample["against_window"] = position(sample[field], band)
            results.append(sample["against_window"])
    if cap is not None:
        # Use the most favorable mass and thickness for a necessary area bound.
        required = 10**6 * ranges["mass_g"][0] / (ranges["height_mm"][1] * cap)
        report.update(max_density_kg_m3=cap, density_alone=position(density, (F(0), cap)),
                      minimum_area_for_density_mm2=required)
        results.append(report["density_alone"])

    support = compatible(ranges, windows, stress)
    report["before_density_limit"] = support
    if support is None:
        report.update(decision="outside", reason="No common area, force zero and gain fit both windows.")
    elif cap is not None and support["density_kg_m3"][0] > cap:
        report.update(decision="outside", reason="Even the lowest compatible density exceeds the limit.")
    elif all(result == "inside" for result in results):
        report.update(decision="inside", reason="All stated ranges lie strictly within the requested limits.")
    else:
        report.update(decision="unresolved", reason="A common choice exists, but a limit can be reached or crossed.")
    return report


def analyze(raw, *, force_n=None, stress_kpa=None, max_density_kg_m3=None):
    return analyze_coupon(raw, *limits(force_n, stress_kpa, max_density_kg_m3))


def limits(force_n, stress_kpa, max_density_kg_m3):
    require(force_n is None or stress_kpa is None, "Use one type of window, force or stress.")
    bands = force_n if force_n is not None else stress_kpa
    windows = []
    if bands is not None:
        require(isinstance(bands, (list, tuple)) and len(bands) == 4, "Give two windows, 25% then 40%.")
        windows = [interval(bands[:2], "25% window"), interval(bands[2:], "40% window")]
    cap = None if max_density_kg_m3 is None else number(max_density_kg_m3, "density limit")
    require(cap is None or cap > 0, "Give a positive maximum density in kg/m³.")
    return windows, stress_kpa is not None, cap


def analyze_coupon(raw, windows, stress, cap):
    record, ranges = read(raw)
    density, samples = readings(ranges)
    report = dict(schema="fchem.foam-firmness-result.v1", claim_class="Estimated", admitted=False, grants=[],
                  product_verdict="Indeterminate", source_documents_verified=False, inputs=record,
                  input_sha256=sha256(raw).hexdigest(), density_kg_m3=density, samples=samples,
                  scope="One coupon and the supplied uncertainty ranges. No interpolation, standards claim "
                        "or qualification of a foam.")
    if windows or cap is not None:
        report["comparison"] = compare(ranges, density, samples, windows, stress, cap)
    return report


def bounds(pair):
    def edge(value, sign):
        scaled = sign * ((sign * value * 10000) // 1)
        return f"{scaled // 10000}.{scaled % 10000:04d}"

    low, high = edge(pair[0], 1), edge(pair[1], -1)
    return low if low == high else f"{low} to {high}"


def display(report):
    meta = report["inputs"]
    print(f"Estimated · {meta['origin']} · {meta['specimen']} · {meta['state']}")
    print(f"Bulk density · {bounds(report['density_kg_m3'])} kg/m³")
    for sample in report["samples"]:
        print(f"{sample['deflection_percent']}% · {bounds(sample['force_N'])} N · "
              f"{bounds(sample['engineering_stress_kPa'])} kPa")
    if "comparison" in report:
        comparison = report["comparison"]
        print(f"Requested limits · {comparison['decision']} · {comparison['reason']}")
        support = comparison["before_density_limit"]
        if "windows" in comparison and support:
            print(f"Density compatible with both windows · {bounds(support['density_kg_m3'])} kg/m³")
        if support and comparison["decision"] == "outside":
            print(f"The density limit needs at least {comparison['minimum_area_for_density_mm2']} mm². "
                  f"The largest compatible face is {support['area_mm2'][1]} mm².")
    print(f"Product verdict · {report['product_verdict']} · {report['scope']}")


class Arguments(argparse.ArgumentParser):
    def error(self, message):
        raise Refused(message, INVALID, "See --help for the file and optional limits.")


class Once(argparse.Action):
    def __call__(self, parser, namespace, values, option_string=None):
        require(getattr(namespace, self.dest) is None, f"Specify {option_string} only once.")
        setattr(namespace, self.dest, values)


def main():
    cli = Arguments(description=__doc__, allow_abbrev=False)
    cli.add_argument("file", help="one TOML record or - for stdin")
    group = cli.add_mutually_exclusive_group()
    for name, unit in (("--force-n", "force in N"), ("--stress-kpa", "stress in kPa")):
        group.add_argument(name, nargs=4, action=Once, metavar=("LO25", "HI25", "LO40", "HI40"),
                           help=f"windows on {unit} at 25%% and 40%% compression")
    cli.add_argument("--max-density-kg-m3", action=Once, metavar="MAX", help="bulk density ceiling in kg/m³")
    cli.add_argument("--json", action="store_true", help="exact fractions, file digest and joint evidence")
    raw = None
    try:
        args = cli.parse_args()
        options = limits(args.force_n, args.stress_kpa, args.max_density_kg_m3)
        if args.file == "-":
            raw = sys.stdin.buffer.read(LIMIT + 1)
        else:
            path = Path(args.file)
            require(path.is_file(), "Supply a regular record file or - for stdin.")
            with path.open("rb") as stream:
                raw = stream.read(LIMIT + 1)
        report = analyze_coupon(raw, *options)
    except (OSError, Refused) as exc:
        if isinstance(exc, OSError):
            exc = Refused(f"Could not read the coupon record ({exc.strerror}).")
        if "--json" in sys.argv:
            digest = sha256(raw).hexdigest() if raw is not None and len(raw) <= LIMIT else None
            print(json.dumps(dict(claim_class="Refused", admitted=False, grants=[], input_sha256=digest,
                                  code=exc.code, reason=str(exc), next_actions=[exc.fix]), sort_keys=True))
        else:
            print(f"{exc.code} · {exc}\n{exc.fix}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(report, default=str, sort_keys=True))
    else:
        display(report)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
