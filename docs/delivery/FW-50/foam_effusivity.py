"""Offline sensitivity calculation for Sobolciak et al., Tables 3 and 4 (BD-145.06).

Compute on the published digits, never on a latent heat or post-leakage row.
Fractions decide all comparisons. Square roots are only for display.
"""

import argparse
import json
import shlex
import sys
from fractions import Fraction as F
from math import sqrt
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from inspect_anchors import inventory, require

PACK = "fchem-pcm-polym13121987"
# Half of the paper's last printed place, converted to SI. The normalized TSV
# drops trailing zeros (notably 0.460 mm²/s). These are NOT experimental errors.
FIELDS = {
    "k": ("thermal_conductivity_tps", "m*kg*s^-3*K^-1", F("0.0005")),
    "rho": ("bulk_density", "m^-3*kg", F("0.5")),
    "cp": ("specific_heat_capacity_dsc_sapphire", "m^2*s^-2*K^-1", F(5)),
    "alpha": ("thermal_diffusivity_tps", "m^2*s^-1", F("0.5e-9")),
}
# Table 3 (as-prepared foam) and Table 4 observation IDs in the pinned pack.
OBS = {"P05": (4, 3), "PW05": (11, 10), "P1": (7, 6), "PW1": (16, 15)}


def inputs(source, label):
    require(source["pack"] == PACK and source["pmcid"] == "PMC8235355", "foreign source")
    density, thermal = OBS[label]
    values, ids = {}, {}
    for key, (prop, unit, half) in FIELDS.items():
        matches = [r for r in source["rows"] if r["specimen"] == label and r["property"] == prop]
        require(len(matches) == 1, f"{label} needs exactly one {prop}")
        row = matches[0]
        expected = density if key == "rho" else thermal
        method = "specific_density_and_gel_content" if key == "rho" else "HotDisk_2500_TPS_and_DSC8500_cp"
        context = "PMC8235355 Table 3; fresh as-prepared foam" if key == "rho" else "PMC8235355 Table 4;"
        require(row["observation"] == f"obs-{expected}" and row["unit"] == unit and
                row["method"] == method and row["context"].startswith(context) and
                row["model"] is None and row["uncertainty"] is None, f"review changed {label} {prop}")
        values[key], ids[key] = row["value"], row["claim"]
        require(F(values[key]) > half, f"{label} needs positive {key} throughout")
    return values, ids


def squared_bounds(values):
    """Extrema of k*C with C=rho*cp, under alpha=k/C and nearest-place rounding.

    Positive rho and cp attain their entire product interval. The feasible
    rectangle clipped by alpha_lo*C <= k <= alpha_hi*C has a simultaneous
    least and greatest (k,C). Check these corners before using monotonicity.
    """
    (kl, kh), (rl, rh), (cl, ch), (al, ah) = [
        (F(values[key]) - half, F(values[key]) + half) for key, (_, _, half) in FIELDS.items()
    ]
    vl, vh = rl * cl, rh * ch
    lower = max(kl, al * vl), max(vl, kl / ah)
    upper = min(kh, ah * vh), min(vh, kh / al)
    for k, capacity in (lower, upper):
        require(kl <= k <= kh and vl <= capacity <= vh and al <= k / capacity <= ah,
                "no joint solution at the published precision")
    return lower[0] * lower[1], upper[0] * upper[1]


def point(values):
    k, rho, cp = (F(values[key]) for key in ("k", "rho", "cp"))
    return k * rho * cp, k / (rho * cp)


def controls(samples):
    """Hold P1 fixed and move PW1 inside its printed cells, with no probability assumption."""
    bare, wax = samples["P1"]["values"], samples["PW1"]["values"]
    alternate = dict(wax, k="0.0657", rho="83.6")
    cases = {}
    for case, label, values in [("P1", "P1", bare), ("PW1", "PW1", wax), ("PW1-reversal", "PW1", alternate)]:
        original = samples[label]["values"]
        squared, alpha = point(values)
        for key, (_, _, half) in FIELDS.items():
            actual = alpha if key == "alpha" else F(values[key])
            require(abs(actual - F(original[key])) < half, f"outside printed {key} cell")
        args = ["properties"]
        for key in ("k", "rho", "cp"):
            claim = samples[label]["claims"][key]
            args.extend([f"--{key}", values[key], values[key], "illustrative", f"PMC8235355/{case}/{claim}"])
        args.extend(["--temperature-domain", "298.15", "298.15"])
        cases[case] = dict(args=args, alpha=str(alpha), effusivity_squared=str(squared))
    require(point(alternate)[0] < point(bare)[0] < point(wax)[0], "no reversal")
    return cases


def calculate():
    source = next(s for s in inventory()["sources"] if s["pack"] == PACK)
    samples = {}
    for label in OBS:
        values, ids = inputs(source, label)
        lo, hi = squared_bounds(values)
        samples[label] = dict(values=values, claims=ids, via_cp_squared=str(point(values)[0]),
                              via_alpha_squared=str(F(values["k"]) ** 2 / F(values["alpha"])),
                              joint_squared=[str(lo), str(hi)])
    require(F(samples["PW05"]["joint_squared"][1]) < F(samples["P05"]["joint_squared"][0]),
            "review P05 and PW05 overlap")
    return dict(attribution=source["attribution"], pack=PACK, content_hash=source["content_hash"],
                scope="Estimated, illustrative sensible heat only. Nearest-place rounding is a sensitivity "
                      "assumption. Experimental uncertainty is unstated. No product ranking or cooling claim.",
                units="k in W/(m K), rho in kg/m^3, cp in J/(kg K), alpha in m^2/s. "
                      "Squared effusivity in W^2 s/(m^4 K^2).",
                samples=samples, controls=controls(samples), grants=[])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true", help="exact squares, source rows and thermal argument lists")
    args = parser.parse_args()
    result = calculate()
    if args.json:
        print(json.dumps(result, indent=2, ensure_ascii=False))
        return
    print(result["attribution"], result["scope"], sep="\n")
    print("\nEffusivity in W s^(1/2)/(m^2 K), approximate display")
    print("Foam      via cp   via alpha   joint range from rounding")
    for label, sample in result["samples"].items():
        cp, alpha, lo, hi = [sqrt(F(x)) for x in (sample["via_cp_squared"], sample["via_alpha_squared"],
                                                 *sample["joint_squared"])]
        print(f"{label:<5}  {cp:9.4f}   {alpha:9.4f}   {lo:9.4f} to {hi:9.4f}")
    print("\nWithin this rounding model, PW05 stays below P05. P1 and PW1 can exchange order.")
    print("The third input is a constructed witness. All three use a single illustrative temperature.")
    print("Run these single-body checks individually from the repository root")
    for case in result["controls"].values():
        print("cargo run -j 1 --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso "
              "--example thermal --", shlex.join(case["args"]))


if __name__ == "__main__":
    main()
