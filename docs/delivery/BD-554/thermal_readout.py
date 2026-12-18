"""Score coded two-cell observations before comparing thermal-memory controls."""
from fractions import Fraction
from hashlib import sha256
import json
from math import inf, nextafter

from joint import identifier
from thermal_estimates import DomainError, bounded, check, report
from thermal_history import isolated_assay, read_photos

PRIMARY = ("intact", "opened", "pooled")


def _temperature(span):
    return (isinstance(span, list) and len(span) == 2 and
            all(bounded(v, -120, 200) for v in span) and span[0] <= span[1])


def _specimen(row, packages, pair, threshold, acid_window, origin, estimate, include_mean):
    check(isinstance(row, dict) and row.keys() == {"source", "read_C", "cells", "inventory"}
          and identifier(row["source"]), "identify a single observation record per code")
    read = row["read_C"]
    check(_temperature(read) and 31 < read[0] <= 32 <= read[1] < 33,
          "read interval misses 32 C or overlaps a guard",
          "Check the calibrated temperature at the common 32 C readout.")
    cells = row["cells"]
    check(isinstance(cells, dict) and cells.keys() == set(packages)
          and all(isinstance(c, dict) and c.keys() == {"cold", "warm", "last_crystal_C", "assay"}
                  and (c["last_crystal_C"] is None or _temperature(c["last_crystal_C"]))
                  for c in cells.values()), "need paired readings keyed by both packages",
          "Use an ordered last-crystal interval in C or null for a missing determination.")

    def column(name):
        return [cells[k][name] for k in packages]

    optics = read_photos(column("cold"), column("warm"), threshold, row["source"])
    assays, inventory = column("assay"), row["inventory"]
    recovery = None
    if inventory is None:
        check(assays == [None, None], "assay without an inventory",
              "Supply the isolated masses and total acid, or the matching split and weighing bounds.")
    else:
        check(isinstance(inventory, dict) and "inventory_error_g" in inventory,
              "bound acid inventory uncertainty in grams")
        args = dict(assays=assays, acid_window=acid_window, source=row["source"],
                    inventory_error_g=inventory["inventory_error_g"], include_mean=include_mean)
        if inventory.keys() == {"recipe", "support", "inventory_error_g"}:
            check(isinstance(inventory["support"], dict) and inventory["support"].get("origin") == origin,
                  "weighing and observation origins differ")
            # Reuse the same ingredient, package, calibration and recipe checks as assay_window.
            args.update(inventory, packages=packages, pair=pair)
            recovery = estimate(dict(operation="assay_window", inputs=args))
        else:
            check(inventory.keys() == {"isolated_g", "acid_g", "inventory_error_g"}
                  and isinstance(inventory["isolated_g"], dict)
                  and inventory["isolated_g"].keys() == set(packages), "invalid isolated inventory",
                  "Supply both isolated masses by package and the total acid mass in grams.")
            recovery = isolated_assay([inventory["isolated_g"][k] for k in packages], inventory["acid_g"], **args)
    return dict(source=row["source"], read_C=read, last_crystal_C=column("last_crystal_C"),
                optics=optics, recovery=recovery, assayed=[v is not None for v in assays])


def _status(checks):
    return "misses" if "misses" in checks else "unresolved" if "unresolved" in checks else "meets"


def _margin(lo, hi):
    # Match the conservative numerical guard in phase_witness.
    return "meets" if lo > 1e-8 else "misses" if hi < -1e-8 else "unresolved"


def _arm(rows, intact):
    target = "visible" if intact else "clear"
    outcomes, spans = {}, []
    for code, row in rows.items():
        optics = row["optics"]
        optical, thermal = [], []
        for cold, warm, span in zip(optics["cold"], optics["warm"], row["last_crystal_C"], strict=True):
            # A missing cold witness prevents a positive call. It cannot
            # excuse a definite wrong signal at the actual readout.
            if warm != "ambiguous" and warm != target:
                optical.append("misses")
            else:
                optical.append("meets" if cold == "visible" and warm == target else "unresolved")
            if span is None:
                thermal.append("unresolved")
            else:
                spans.append(span)
                lo, hi = span
                thermal.append(_margin(lo - 33, hi - 33) if intact else _margin(31 - hi, 31 - lo))
        outcomes[code] = dict(optical=optical, thermal=thermal, status=_status(optical + thermal))
    return dict(codes=outcomes, status=_status([v["status"] for v in outcomes.values()])), spans


def _compare(rows, roles):
    check(isinstance(roles, dict) and roles.keys() == rows.keys() and all(map(identifier, roles.values()))
          and set(PRIMARY) <= set(roles.values())
          and set(roles.values()) <= {*PRIMARY, "partial", "pure", "premature", "no_nucleation"},
          "incomplete or unknown control assignment",
          "Assign every code exactly once, including intact, opened and directly pooled controls.")
    arms, spans = {}, {}
    for role in PRIMARY:
        group = {k: v for k, v in rows.items() if roles[k] == role}
        arms[role], spans[role] = _arm(group, role == "intact")
    for role in ("opened", "pooled"):
        # The weakest intact and highest mixed readings can come from different replicates.
        arm = arms[role]
        intact, mixed = spans["intact"], spans[role]
        gap, decision = None, "unresolved"
        if intact and mixed:
            bounds = [min(t[i] for t in intact) - max(t[1-i] for t in mixed) for i in (0, 1)]
            complete = len(intact) + len(mixed) == 2 * (len(arms["intact"]["codes"]) + len(arm["codes"]))
            if complete:
                gap, decision = bounds, _margin(bounds[0] - 4, bounds[1] - 4)
            elif bounds[1] < 4 - 1e-8:
                # A missing reading cannot rescue an observed failure.
                decision = "misses"
        arm.update(separation_K=gap, separation_status=decision, status=_status([arm["status"], decision]))
    # A common optical cut must separate every cold witness and intact warm
    # reading from every mixed warm reading. Do not retune the declared cut.
    visible, clear = [], []
    for code, role in roles.items():
        if role in PRIMARY:
            signal = rows[code]["optics"]["transmission"]
            visible.extend(signal["cold"])
            (visible if role == "intact" else clear).extend(signal["warm"])
    contrast = [min(t[a] for t in clear) - max(t[b] for t in visible)
                for a, b in (("lower", "upper"), ("upper", "lower"))]
    return dict(roles=roles, controls=arms, thermal_optical_status=_status([arm["status"] for arm in arms.values()]),
                transmission_gap=contrast)


def _fixed_example(masses, cells, mean, left, right):
    """Recover one inventory in the narrowest simultaneous band, in package order."""
    lower, upper = zip(*[(m*max(left, a), m*min(right, b))
                         for m, (a, b) in zip(masses, cells, strict=True)], strict=True)
    total = max(sum(lower), sum(masses)*mean[0])
    first = min(upper[0], total-lower[1])
    acid = (first, total-first)
    check(total <= sum(masses)*mean[1] and all(a <= q <= b for a, q, b in zip(lower, acid, upper, strict=True)),
          "could not reproduce a simultaneous acid inventory")
    return {"acid_g": list(map(str, acid)),
            "acid_fractions": [str(q/m) for q, m in zip(acid, masses, strict=True)]}


def _spread(rows, roles, data):
    """Bounds on the largest difference across *all* opened and directly pooled cells."""
    cells, means, fixed, missing, weighed = {}, {}, {}, [], []
    for code, row in rows.items():
        if roles[code] not in ("opened", "pooled"):
            continue
        recovery = row["recovery"]
        if not recovery or recovery["exact_fractions"] is None:
            missing.append(code)
            for package in data["packages"]:
                cells[code, package] = (Fraction(0), Fraction(1))
            continue
        bounds = [tuple(map(Fraction, pair)) for pair in recovery["exact_fractions"]]
        for package, interval in zip(data["packages"], bounds, strict=True):
            cells[code, package] = interval
        mean = tuple(map(Fraction, recovery["exact_mean_fraction"]))
        means[code, None] = mean
        inventory = data["specimens"][code]["inventory"]
        if "isolated_g" in inventory:
            masses = [Fraction(str(inventory["isolated_g"][k])) for k in data["packages"]]
            fixed[code] = masses, bounds, mean
        else:
            weighed.append(code)

    # Any band containing both cells must contain their mass-weighted mean.
    # For two fixed masses these three projections suffice: after clipping
    # the cell ranges to the band, the sums of the lower and upper endpoints
    # still intersect the total-acid interval. Construct that intersection.
    projections = cells | means
    high = max(projections, key=lambda k: projections[k][0])
    low = min(projections, key=lambda k: projections[k][1])
    left = projections[low][1]
    right = max(left, projections[high][0])
    lower = right-left
    # Distinct cells only. For fixed masses one cell's maximum and the other's
    # minimum can coexist under their sum constraint. Weighing extrema may not.
    upper, above, below = max(((a[1]-b[0], i, j) for i, a in cells.items() for j, b in cells.items() if i != j),
                              key=lambda entry: entry[0])
    tight = not missing and not weighed
    example = None
    if tight:
        example = {code: _fixed_example(*record, left, right) for code, record in fixed.items()}

    def endpoint(key):
        return {"code": key[0], "package": key[1]}

    def outward(value, up):
        v = float(value)
        return nextafter(v, inf if up else -inf) if (v < value if up else v > value) else v

    limit = Fraction(str(data["max_acid_spread"]))
    return {"status": "misses" if lower > limit else "meets" if upper < limit else "unresolved",
            "limit": data["max_acid_spread"], "bounds": [outward(lower, False), outward(upper, True)],
            "exact_bounds": [str(lower), str(upper)], "tight": tight,
            "lower_pair": [endpoint(high), endpoint(low)] if lower else None,
            "upper_pair": [endpoint(above), endpoint(below)], "minimum_example": example,
            "unresolved_codes": missing, "weighed_codes": weighed,
            "basis": "Largest absolute difference in bulk acid mass fraction across all opened and pooled cells. "
                     "A null package denotes a specimen mean. Assays and total acid constrain each preparation. "
                     "No conclusion about spatial uniformity or activation."}


def score(inputs, estimate):
    """A reveal always reruns the blind scoring on the original records."""
    data = dict(inputs)
    reveal = data.pop("reveal", None)
    include_mean = "max_acid_spread" in data
    if include_mean:
        check(bounded(data["max_acid_spread"], 0, 1), "invalid bulk acid spread limit",
              "Before unblinding, set the maximum absolute difference in acid mass fraction between 0 and 1.")
    check(data.keys() - {"max_acid_spread"} == {"origin", "packages", "pair", "threshold", "acid_window", "specimens"}
          and data["origin"] in ("illustrative", "batch_record"),
          "supply the coded readout panel and its origin")
    packages, pair = data["packages"], data["pair"]
    check(all(isinstance(keys, list) and len(keys) == 2 and all(map(identifier, keys))
              and keys[0] != keys[1] for keys in (packages, pair)), "need two package and ingredient identifiers")
    win, threshold = data["acid_window"], data["threshold"]
    check(isinstance(win, list) and len(win) == 2 and all(bounded(x, 0, 1) for x in win)
          and win[0] < win[1] and bounded(threshold, 0, 1) and 0 < threshold < 1,
          "supply a fixed acid window and a resolved optical threshold")
    specimens = data["specimens"]
    check(isinstance(specimens, dict) and 1 <= len(specimens) <= 32 and all(map(identifier, specimens)),
          "supply 1 to 32 distinct specimen codes")
    rows, sources, balances, counterexamples = {}, set(), set(), []
    for code, row in sorted(specimens.items()):
        try:
            item = _specimen(row, packages, pair, threshold, win, data["origin"], estimate, include_mean)
            check(item["source"] not in sources, "observation record reused across specimens")
            balance = (item["recovery"] or {}).get("weighing_record_blake3")
            if balance:
                check(balance not in balances, "weighing record reused across specimens",
                      "Use a distinct weighing record for each separately prepared split.")
                balances.add(balance)
        except DomainError as exc:
            raise DomainError(f"{code}: {exc}", exc.detail["fix"]) from exc
        sources.add(item["source"])
        rows[code] = item
        if (item["optics"]["pattern"] == "both cleared" and item["recovery"] is not None
                and item["recovery"]["status"] == "outside"):
            counterexamples.append(code)
    # Bind the cut, the entire panel and the per-code results, never a caller's verdict.
    digest = sha256(json.dumps([data, rows], sort_keys=True, separators=(",", ":"),
                               allow_nan=False).encode()).hexdigest()
    result = report(origin=data["origin"], packages=packages, pair=pair, acid_window=win, threshold=threshold,
                    blind_sha256=digest, specimens=rows, clear_outside_window=counterexamples,
                    basis="Declared observations only. Bulk composition is separate from optical and thermal "
                          "performance. No independent custody, activation or validation.")
    if include_mean:
        result["max_acid_spread"] = data["max_acid_spread"]
    if "reveal" in inputs:
        check(isinstance(reveal, dict) and reveal.keys() == {"blind_sha256", "roles"}
              and reveal["blind_sha256"] == digest, "blind score mismatch",
              "Compare the original coded records and protocol with the saved blind result.")
        result["comparison"] = _compare(rows, reveal["roles"])
        if include_mean:
            result["comparison"]["acid_spread"] = _spread(rows, reveal["roles"], data)
    return result
