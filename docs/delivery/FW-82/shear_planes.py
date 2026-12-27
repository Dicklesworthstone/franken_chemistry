"""Compare measured shear planes with one prestrained Gaussian network.

For each ordered displacement/gradient pair (i, j) the permanent spatial
tangent is G0 * (F F^T)[j,j] / det(F). Keep the *same* dry modulus G0, even
when each plane is allowed its own passive spectrum of transient modes.
"""
import csv
from fractions import Fraction as F
from hashlib import sha256
import io
from itertools import permutations
from pathlib import Path
import runpy

RECIPE = runpy.run_path(str(Path(__file__).with_name("recipe_shear.py")))
BRIDGE, CHECK = RECIPE["BRIDGE"], RECIPE["CHECK"]
LABELS = ["checkpoint", "frame", "displacement_axis", "gradient_axis"]
MISMATCH = "FCHEM-ID-POOLED-METHOD"
REPEAT = ("Match one specimen, phase, checkpoint and orthonormal frame. "
          "Record each displacement direction and its distinct gradient direction in that frame.")
SCOPE = ("Estimated under the declared Gaussian prestrain at fixed solvent content. "
         "One dry chemical network, independent passive relaxation spectra by plane. "
         "No inference of swelling, changes in the network, tack, service life or admission.")


def split(dma, raw):
    """Retain labels attached to the measured rows and use the ordinary DMA reader for every group."""
    require = dma["require"]
    require(0 < len(raw) <= dma["LIMIT"], "Supply a labelled CSV up to 64 KiB")
    try:
        reader = csv.reader(io.StringIO(raw.decode("utf-8"), newline=""), strict=True)
        header = next(reader, [])
        require(header in (LABELS+dma["HEADER"], LABELS+dma["EXPORT"]["HEADER"]),
                "Use the four plane labels followed by the unchanged sweep header",
                "FCHEM-ID-MISSING-AXIS", REPEAT)
        rows = list(reader)
    except (UnicodeError, csv.Error) as exc:
        raise dma["Refused"]("Malformed plane CSV", dma["INVALID"], REPEAT) from exc
    require(rows, "At least one ordered shear plane is required")
    groups = {}
    for n, row in enumerate(rows, 2):
        require(len(row) == len(header) and all(RECIPE["named"](v) for v in row[:2])
                and row[:2] == rows[0][:2], f"Row {n} needs the same checkpoint and frame", MISMATCH, REPEAT)
        i, j = row[2:4]
        require(i in ("1", "2", "3") and j in ("1", "2", "3") and i != j,
                f"Row {n} needs distinct axes 1, 2 or 3", "FCHEM-ID-MISSING-AXIS", REPEAT)
        groups.setdefault((int(i), int(j)), []).append(row[4:])
    settings = None
    sweeps, frequencies = {}, []
    for plane, points in sorted(groups.items()):
        stream = io.StringIO(newline="")
        csv.writer(stream, lineterminator="\r\n").writerows([header[4:], *points])
        sweep = stream.getvalue().encode()
        config, readings, lab = dma["observations"](sweep)
        require(config[2] == "shear" and (settings is None or (config, lab) == settings),
                "Sweep conditions differ between planes", MISMATCH, REPEAT)
        settings = config, lab
        frequencies.extend(readings)
        sweeps[plane] = sweep
    return rows[0][:2], settings, sorted(frequencies), sweeps


def geometry(matrix):
    """det(F) and the factors for all three spatial gradient directions."""
    (a, b, c), (d, e, f), (g, h, i) = matrix
    jacobian = a*(e*i-f*h)-b*(d*i-f*g)+c*(d*h-e*g)
    if jacobian <= 0:
        raise ValueError("nonpositive volume change")
    return jacobian, [sum(x*x for x in row)/jacobian for row in matrix]


def directions(dma, ref, labels):
    """Bind the native six-plane output to the input options and rational geometric factors."""
    require = dma["require"]
    try:
        data = ref["conditions"]["deformed_shear"]
        if data["status"] == "refused":
            why = data["refusal"]
            raise dma["Refused"](why["reason"], why["code"], " ".join(why["next_actions"]))
        values = ref["deformation_args"]
        keys = ("member", "family_or_phase", "frame", "checkpoint", "source")
        require(data["status"] == "estimated" and data["authority"] == "unadmitted" and data["grants"] == []
                and data["model"] == "Gaussian permanent network" and data["volume_basis"] == "current"
                and data["protocol"] == "undrained spatial simple shear"
                and data["member"] in ("affine", "phantom") and "loaded_stress" not in data
                and [data[k] for k in keys] == values[:5] and RECIPE["named"](data["source"]),
                "Incomplete or changed prestate in the native result", BRIDGE, CHECK)
        require(data["family_or_phase"] == ref["state"] and [data["checkpoint"], data["frame"]] == labels,
                "The measured phase, checkpoint or frame differs from the model", MISMATCH, REPEAT)
        matrix = [[F(v) for v in row] for row in data["dry_to_current_F"]]
        jacobian, factors = geometry(matrix)
        require([v for row in matrix for v in row] == list(map(F, values[5:]))
                and jacobian == F(data["J"]) and F(1, 2) <= jacobian <= 1000,
                "Changed deformation or reference volume ratio", BRIDGE, CHECK)
        expected = set(permutations(range(1, 4), 2))
        lower, upper = ref["members"][data["member"]]
        result = {}
        for row in data["planes"]:
            i, j = row["displacement_axis"], row["gradient_axis"]
            require(type(i) is int and type(j) is int and (i, j) in expected,
                    "Invalid or repeated native shear plane", BRIDGE, CHECK)
            expected.remove((i, j))
            factor = factors[j-1]
            lo, hi = RECIPE["endpoints"](row["tangent"])
            require(row["tangent"]["unit"] == "Pa" and 0 <= lo <= lower*factor <= upper*factor <= hi,
                    "A tangent fails the F, strand and dry volume check", BRIDGE, CHECK)
            result[i, j] = factor
        require(not expected, "Missing native shear plane", BRIDGE, CHECK)
        return data["member"], result
    except dma["Refused"]:
        raise
    except (KeyError, TypeError, ValueError, ArithmeticError, IndexError) as exc:
        raise dma["Refused"]("Invalid deformed network result", BRIDGE, CHECK) from exc


def dry_band(region, factor):
    if region is None:
        return None
    return dict(lower_Pa=str(F(region.get("lower_Pa", "0"))/factor),
                upper_Pa=str(F(region["upper_Pa"])/factor), upper_included=region.get("upper_included", True))


def bounds(report, factor):
    grid, limit = report["grid"], report["arbitrary_times"]
    curve, result = None, {}
    if grid["status"] == "feasible":
        curve = dict(lower_Pa=grid["low"]["equilibrium_Pa"], upper_Pa=grid["high"]["equilibrium_Pa"])
    if grid["status"] != "not_requested":
        band = dry_band(curve, factor)
        result["grid"] = dict(necessary=band, attainable=band)
    if limit["status"] == "inconsistent":
        result["arbitrary_times"] = dict(necessary=None, attainable=None)
    else:
        inside = RECIPE["constructive"](limit, curve)
        result["arbitrary_times"] = dict(necessary=dry_band(limit, factor), attainable=dry_band(inside, factor))
    return result


def common(bands):
    if any(b is None for b in bands):
        return None
    lo = max(F(b["lower_Pa"]) for b in bands)
    hi = min(F(b["upper_Pa"]) for b in bands)
    closed = all(b["upper_included"] for b in bands if F(b["upper_Pa"]) == hi)
    if hi < lo or (hi == lo and not closed):
        return None
    return dict(lower_Pa=str(lo), upper_Pa=str(hi), upper_included=closed)


def joint(planes, volume, product):
    """Intersect *before* projecting into dry volume. Otherwise each plane could pick its own n."""
    result = {}
    for domain in planes[0]:
        outer = common([p[domain]["necessary"] for p in planes])
        inner = common([p[domain]["attainable"] for p in planes])
        permitted = RECIPE["inverse"](volume, product, outer, False) if outer else None
        covered = RECIPE["inverse"](volume, product, inner, True) if inner else None
        status = ("no_common_spring" if outer is None else "outside_recipe" if permitted is None else
                  "covered_volume" if covered else "unresolved")
        result[domain] = dict(status=status, necessary_dry_Pa=outer, attainable_dry_Pa=inner,
                              dry_volume_cm3=dict(not_excluded=permitted, covered=covered))
    return result


def analyze(dma, single, raw, tau, peaks_hz, recipe_for, args_path, premise, program, pivots):
    labels, (settings, instrument), rows, sweeps = split(dma, raw)
    ref = RECIPE["read"](dma, recipe_for, args_path, program, premise, settings, rows,
                         measured_hz=bool(instrument), planes=True)
    member, factors = directions(dma, ref, labels)
    volume = RECIPE["endpoints"](ref["conditions"]["reference_volume"]["quantity"])
    product = tuple(map(F, ref["strand_RT_Pa_m3"][member]))
    dry = ref["members"][member]
    ref["members"] = {k: list(map(str, v)) for k, v in ref["members"].items()}
    comparisons, domains = [], []
    for (i, j), sweep in sweeps.items():
        report = single(sweep, tau, peaks_hz=peaks_hz, pivots=pivots)
        factor = factors[i, j]
        region = bounds(report, factor)
        domains.append(region)
        # This hash refers to the normalized subseries, not the source sheet.
        report["subseries_sha256"] = report.pop("input_sha256")
        report.pop("next_action")
        comparisons.append(dict(displacement_axis=i, gradient_axis=j, tangent_over_dry=str(factor),
                                tangent_Pa=[str(g*factor) for g in dry], sweep=report,
                                alone=joint([region], volume, product)))
    return dict(claim_class="Estimated", admitted=False, grants=[], product_verdict="Indeterminate",
                input_sha256=sha256(raw).hexdigest(), specimen=settings[0], state=settings[1],
                checkpoint=labels[0], frame=labels[1], temperature_K=str(settings[3]), member=member,
                reference=ref, planes=comparisons, joint=joint(domains, volume, product), scope=SCOPE,
                next_action=("Check the axes and prestrain under load. Measure the dry volume of the participating "
                             "batch and extend the shear tests to lower frequencies at the same checkpoint."))


def display(dma, result):
    print(f"{result['specimen']} · {result['state']} · {result['checkpoint']} · {result['frame']} · "
          f"{dma['unit_value'](result['temperature_K'])} K · {result['member']} · Estimated")
    print("Axes are displacement then gradient. G0 is the dry permanent shear modulus.")
    for plane in result["planes"]:
        i, j = plane["displacement_axis"], plane["gradient_axis"]
        lo, hi = plane["tangent_Pa"]
        left, right = dma["label"](lo, True), dma["label"](hi, False)
        print(f"({i}, {j}) · {plane['tangent_over_dry']} × G0 · {left} to {right} Pa")
        RECIPE["display_volumes"]({key: group["dry_volume_cm3"] for key, group in plane["alone"].items()})
    print("One dry spring and volume for all planes")
    for key, group in result["joint"].items():
        if group["status"] == "no_common_spring":
            name = "Listed times" if key == "grid" else "Arbitrary times"
            print(f"  {name} · no common dry spring fits the shear readings.")
        else:
            RECIPE["display_volumes"]({key: group["dry_volume_cm3"]})
    print(result["scope"], result["next_action"], sep="\n")
