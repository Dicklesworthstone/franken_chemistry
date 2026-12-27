"""From a fresh PU recipe, declared cure and independently specified dry volume to a shear test."""
from fractions import Fraction as F
from hashlib import sha256
from pathlib import Path
import re
import runpy
import shlex
import subprocess

HERE = Path(__file__).resolve().parent
DRY = runpy.run_path(str(HERE / "dry_reference.py"))
b3_bytes = runpy.run_path(str(HERE.parent / "records" / "verify_index.py"))["b3_bytes"]
BRIDGE, MATCH = DRY["BRIDGE"], DRY["MATCH"]
named, endpoints = DRY["named"], DRY["endpoints"]
CHECK = ("Check the recipe and run fchem network --args FILE --format json with the recipe on stdin. "
         "Specify one dry reference for the whole participating batch. See dry-network.args.")
# One network. No further files, global commands, receipt writes, bond deletion
# or extra elastic contributions. Only --planes can request a deformed tangent.
OPTIONS = frozenset("""
    --functionality --functionality-mixture --select-nominals --select-equivalents
    --residual-water --water-network --conversion --dry-volume-m3 --dry-mass-g
    --plateau-scope --temperature-k --frequency-hz --tg-k --plateau-margin-k
    --bound-pu --recipe --batch-g --expect-formulation --residual-water-g --exclude
""".split())


def arguments(dma, raw, *, planes=False):
    """A subset of fchem --args. Parse once, then pass the actual words, never the path."""
    words = []
    for line in raw.decode("utf-8-sig").split("\n"):
        if line.lstrip().startswith("#"):
            continue
        dma["require"]("#" not in line and "\\" not in line and "\0" not in line
                       and all(not c.isspace() or c in " \t\r" for c in line),
                       "Use full-line comments, plain spaces and single-line quoted words", BRIDGE, CHECK)
        lexer = shlex.shlex(line, posix=True)
        lexer.whitespace_split = True
        lexer.commenters = lexer.escape = ""
        words.extend(lexer)
    ordinary = words
    if planes:
        flag = "--deformed-shear"
        dma["require"](words.count(flag) == 1 and "--bound-pu" in words,
                       "Use one --deformed-shear before the recipe binding", BRIDGE, CHECK)
        pos = words.index(flag)
        end = pos + 15
        # Permit negative gradient entries only in the nine designated positions.
        dma["require"](end <= words.index("--bound-pu")
                       and all(not w.startswith("-") for w in words[pos+1:pos+6])
                       and all(re.fullmatch(r"[+-]?[0-9]+(?:[.][0-9]+|/[0-9]+)?", w) for w in words[pos+6:end]),
                       "Supply a member, phase, frame, checkpoint, source and nine F entries", BRIDGE, CHECK)
        ordinary = words[:pos] + words[end:]
    dma["require"](words.count("--bound-pu") == words.count("--recipe") == 1
                   and all(word in OPTIONS or not word.startswith("-") or word == "-" for word in ordinary),
                   "Supply only the fresh-network options in dry-network.args", BRIDGE, CHECK)
    i = words.index("--bound-pu")
    dma["require"](words[i+1:i+3] == ["--recipe", "-"],
                   "Use --bound-pu --recipe - in the network options", BRIDGE, CHECK)
    return words


def selection(dma, doc, words, raw):
    """Bind the recipe route, formulation and physical batch to the same native calculation."""
    DRY["envelope"](dma, doc, ["network"], CHECK)
    require = dma["require"]
    p = doc["payload"]
    pu = p["bound_pu"]
    design = pu["design"]
    recipe = design["recipe_document"]
    source = recipe["input"]
    require(source.get("document_blake3") == b3_bytes(raw).removeprefix("b3:")
            and source.get("source_documents_verified") is False,
            "The native result must identify this recipe and leave its source documents unverified",
            BRIDGE, "Rerun the network on the exact recipe bytes supplied for this sweep. " + CHECK)
    require(doc["replay_handle"]["argv"] == ["fchem", "network", *words, "--format", "json"]
            and all(obj["schema"] == schema and obj["ok"] is True and obj["authority"] == "unadmitted"
                    for obj, schema in ((p, "fchem.network.v1"), (pu, "fchem.bound-pu.v1"),
                                        (design, "fchem.design.v1"), (recipe, "fchem.recipe.report.v1")))
            and p["model_status"] == "Estimated" and p["grants"] == design["grants"] == []
            and recipe["admitted"] is False and recipe["input"]["schema"] == "fchem.recipe.v1"
            and design["input_mode"] == "recipe-file" and design["arguments"] == words[words.index("--recipe"):]
            and pu["batch_mass_g"] == design["physical_batch"]["mass_g"]
            and pu["expected_formulation"] == design["recipe"]["id"] == recipe["formulation_id"]
            == design["candidate"]["formulation"]
            and design["candidate"]["id"] == recipe["candidate_design_id"]
            and design["candidate"]["route"] == design["route"]["id"] == recipe["route"]["id"],
            "Recipe, route, batch or authority differs in the native result", BRIDGE, CHECK)
    return p


def reference(dma, p, specimen, settings, rows, *, measured_hz=False):
    require = dma["require"]
    pu, binding, network, densities, plateau = (p[k] for k in ("bound_pu", "binding", "network", "densities", "plateau"))
    # The gel calculation can succeed even when density or plateau was refused.
    for result in (densities, plateau):
        if result["status"] == "refused":
            why = result["refusal"]
            raise dma["Refused"](why["reason"], why["code"], " ".join(why["next_actions"]))
    require(densities["status"] == plateau["status"] == "estimated"
            and densities["authority"] == plateau["authority"] == "unadmitted"
            and densities["volume_basis"] == plateau["volume_basis"] == "declared-reference"
            and densities["reference_volume"] == plateau["reference_volume"]
            and densities["conversion_a"] == binding["conversion_a"]["quantity"]
            and p["point"] is None and p["scission"]["status"] == "absent"
            and plateau["trapped_entanglement"]["status"] == plateau["temporary_entanglement"]["status"] == "absent",
            "Need one dry network with no separate conversion, scission or entanglement terms", BRIDGE, CHECK)
    measured, state, mode, temp, _, _ = settings
    tg, use = plateau["measured_tg"], plateau["use_temperature"]["quantity"]
    require(specimen == measured and mode == plateau["modulus"] == "shear"
            and state == plateau["family_or_phase"] == tg["family_or_phase"],
            "Recipe specimen, dry scope or shear mode differs from the sweep", "FCHEM-ID-POOLED-METHOD", MATCH)
    margin = F(plateau["margin_k"])
    require(tg["temperature"]["origin"] == "measurement" and named(tg["method"])
            and named(tg["temperature"]["source"]) and use["unit"] == tg["temperature"]["quantity"]["unit"] == "K"
            and endpoints(use) == (temp, temp) and margin > 0
            and temp > endpoints(tg["temperature"]["quantity"])[1] + margin,
            "Match temperature above measured Tg plus margin", "FCHEM-RUNG-OFF-PLATEAU", MATCH)
    band = plateau["frequency_band"]
    volume = plateau["reference_volume"]["quantity"]
    v_min, v_max = endpoints(volume)
    require(band["unit"] == "Hz" and volume["unit"] == "m^3" and v_min > 0
            and plateau["gas_constant_j_per_mol_k"] == "8.31446261815324",
            "Need a positive dry volume, a frequency band in Hz and R in J/(mol K)", BRIDGE, CHECK)
    DRY["frequency"](dma, rows, *endpoints(band), *endpoints(band), measured_hz=measured_hz)
    rt = F(plateau["gas_constant_j_per_mol_k"]) * temp
    products, members = {}, {}
    for key, amount in (("affine", "effective_strand_mol"), ("phantom", "phantom_effective_strand_mol")):
        native = plateau[key + "_permanent_shear"]
        n_min, n_max = endpoints(network[amount])
        lo, hi = endpoints(native)
        # Keep the *same* V in G=nRT/V and in the inverse problem. Multiplying a previously
        # widened interval for G by the original V would reintroduce independent volume error.
        product = (rt*n_min, rt*n_max)
        lower, upper = product[0]/v_max, product[1]/v_min
        require(network[amount]["unit"] == "mol" and native["unit"] == "Pa" and 0 <= lo <= lower <= upper <= hi,
                f"The {key} shear interval does not enclose the strand calculation", BRIDGE, CHECK)
        products[key] = list(map(str, product))
        members[key] = (lower, upper)
    design = pu["design"]
    return dict(network=specimen, state=state, recipe_input=design["recipe_document"]["input"],
                candidate=design["candidate"], batch_mass_g=pu["batch_mass_g"], binding=binding, model=p["model"],
                gel_regime=network["regime"], conversion_b=network["conversion_b"], conditions=plateau,
                strand_RT_Pa_m3=products, members=members)


def read(dma, recipe_for, args_path, program, premise, settings, rows, *, measured_hz=False, planes=False):
    specimen, path = recipe_for
    dma["require"](named(specimen) and specimen == settings[0] and named(premise) and args_path is not None,
                   "Match --recipe-for SPECIMEN FILE and give --network-args and --same-dry-reference",
                   "FCHEM-ID-POOLED-METHOD", MATCH)
    raw = DRY["source"](dma, path, "recipe", CHECK)
    options = DRY["source"](dma, args_path, "network options file", CHECK, 32768)
    try:
        words = arguments(dma, options, planes=planes)
        doc = DRY["native"](dma, program, ["network", *words, "--format", "json"], raw, CHECK)
        data = selection(dma, doc, words, raw)
        ref = reference(dma, data, specimen, settings, rows, measured_hz=measured_hz)
        if planes:
            pos = words.index("--deformed-shear") + 1
            ref["deformation_args"] = words[pos:pos+14]
        else:
            dma["require"]("deformed_shear" not in ref["conditions"],
                           "Unexpected deformed tangent for a dry comparison", BRIDGE, CHECK)
        return dict(**ref, same_dry_reference=premise, recipe_sha256=sha256(raw).hexdigest(),
                    network_args_sha256=sha256(options).hexdigest(), inputs_blake3=doc["inputs_blake3"])
    except dma["Refused"]:
        raise
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, IndexError, TypeError, AttributeError,
            ArithmeticError, RecursionError) as exc:
        raise dma["Refused"]("Cannot read the network options or native result", BRIDGE, CHECK) from exc


def inverse(volume, product, spring, covered):
    """Intersect V>0 with spring bounds for K/V. K and V are nonnegative independent enclosures.

    For overlap the smallest K must reach down to the spring cap and the largest K
    up to the floor. For inclusion require these tests of the opposite endpoints.
    """
    lo, hi = volume
    high_test, low_test = reversed(product) if covered else product
    floor = F(spring.get("lower_Pa", "0"))
    cap = F(spring["upper_Pa"])
    closed = spring.get("upper_included", True)
    if cap == 0:
        if high_test > 0 or not closed:
            return None
    else:
        bound = high_test/cap
        if bound >= lo:
            lo = bound
        else:
            closed = True
    if floor > 0:
        hi = min(hi, low_test/floor)
    if hi < lo or (hi == lo and not closed):
        return None
    return dict(low=str(10**6*lo), high=str(10**6*hi), low_included=closed)


def constructive(limit, grid):
    """Convex combinations of fits to the same boxes cover the interval between them."""
    inside = limit if limit["status"] == "exact_projection" else limit.get("attainable")
    if grid is None:
        return inside
    if inside is None:
        return grid
    low, high = F(grid["lower_Pa"]), F(grid["upper_Pa"])
    top = F(inside["upper_Pa"])
    return dict(lower_Pa=min(low, F(inside["lower_Pa"])), upper_Pa=max(high, top),
                upper_included=high >= top or inside["upper_included"])


def windows(volume, product, extremes, limit):
    """Separate the surviving volumes from those with constructive or exact compatibility."""
    if limit["status"] == "inconsistent":
        return {}
    grid = None
    result = {}
    if extremes is not None:
        low, high = (s[0] for s in extremes)
        grid = dict(lower_Pa=low, upper_Pa=high)
        result["grid"] = dict(not_excluded=inverse(volume, product, grid, False),
                              covered=inverse(volume, product, grid, True))
    inside = constructive(limit, grid)
    result["arbitrary_times"] = dict(not_excluded=inverse(volume, product, limit, False),
                                     covered=inverse(volume, product, inside, True) if inside else None)
    return result


def display_volumes(regions):
    for key, intervals in regions.items():
        group = "Listed times" if key == "grid" else "Arbitrary times"
        if intervals["not_excluded"] is None:
            print(f"  {group} · excluded throughout the declared dry volume range.")
            continue
        # Report conservative outer and inner decimal bounds, even at an open lower endpoint.
        outer = intervals["not_excluded"]
        lo = (F(outer["low"])*1000)//1
        hi = -((-F(outer["high"])*1000)//1)
        def cm3(ticks):
            return f"{ticks//1000}.{ticks%1000:03d}"
        print(f"  {group} · any fit requires a dry volume within {cm3(lo)} to {cm3(hi)} cm³ (rounded outward).")
        inner = intervals["covered"]
        if inner is not None:
            low, high = F(inner["low"])*1000, F(inner["high"])*1000
            left = -((-low)//1) if inner["low_included"] else low//1 + 1
            right = high//1
            if left <= right:
                print(f"    Fits cover the full strand interval from {cm3(left)} to {cm3(right)} cm³.")
            else:
                print("    See JSON for the narrow compatible interval.")
