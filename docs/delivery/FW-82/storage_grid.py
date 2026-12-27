"""Storage limits at every declared temperature/frequency pair of one master.

Use superpose.py. The query is a finite Cartesian product. Each cell carries
the full uncertainty of every retained shift, including every supported
temperature law. The optional continuous check also bounds the full rectangle.
Neither calculation is a product decision.
"""
from fractions import Fraction as F
from pathlib import Path
import runpy

MAX_POINTS = 64


def prepare(record, band, temperatures, frequencies, densities, laws, dma, *, continuous=False, density_band=None):
    """Expand the conditions and check every density before solving the first spectrum."""
    require, number = dma["require"], dma["number"]
    require(band is not None and len(band) == 2 and temperatures and frequencies,
            "Supply --storage-grid MIN_PA MAX_PA, --temperatures-c and --frequencies-hz")
    require(len(temperatures)*len(frequencies) <= MAX_POINTS, f"Ask for at most {MAX_POINTS} condition pairs",
            dma["BUDGET"], "Choose a smaller temperature by frequency grid for this comparison.")
    low, high = (number(v, "storage limit in Pa") for v in band)
    require(low < high, "The lower storage limit must be smaller than the upper one")
    measured = {F(row["temperature_K"]): row["density_kg_m3"] for row in record["isotherms"]}
    points = [dma["celsius"](temp) for temp in temperatures]
    hz = [number(rate, "frequency_Hz", positive=True) for rate in frequencies]
    require(len(set(points)) == len(points) and len(set(hz)) == len(hz),
            "List each temperature and frequency only once")
    require(all(min(measured) <= t <= max(measured) for _, t in points),
            "A temperature is outside the recorded range", dma["OUTSIDE"],
            "Measure another sweep to cover the requested temperatures.")
    new = any(t not in measured for _, t in points)
    require(not new or laws is not None, "Use --laws for temperatures between recorded sweeps")
    if densities is not None:
        require(record["vertical_shift"] == "rho_t" and len(densities) == len(points),
                "With rho_t supply one --grid-density in kg/m³ per requested temperature in input order")
        density = [number(d, "grid density in kg/m³", positive=True) for d in densities]
        require(all(t not in measured or d == F(measured[t]) for (_, t), d in zip(points, density, strict=True)),
                "A grid density differs from the recorded density at the same temperature")
    else:
        require(not new or record["vertical_shift"] != "rho_t",
                "With rho_t specify --grid-density for the full temperature grid")
        density = [None]*len(points)
    spanning = continuous and len(points) > 1
    require(not spanning or laws is not None, "Supply --laws for a continuous temperature range")
    rho_bounds = None
    if spanning and record["vertical_shift"] == "rho_t":
        require(density_band is not None and len(density_band) == 2,
                "Individual densities cannot bound density between temperatures", dma["OUTSIDE"],
                "Supply --density-band MIN_RHO MAX_RHO in kg/m³ covering the full temperature range.")
        rho_bounds = tuple(number(x, "density bound in kg/m³", positive=True) for x in density_band)
        cold, warm = min(t for _, t in points), max(t for _, t in points)
        known = [F(d) for t, d in measured.items() if cold <= t <= warm]
        known.extend(d for d in density if d is not None)
        require(rho_bounds[0] <= rho_bounds[1] and all(rho_bounds[0] <= d <= rho_bounds[1] for d in known),
                "The density band must be ordered and cover every supplied density in the interval")
    else:
        require(density_band is None,
                "Use --density-band only with --continuous, rho_t and more than one temperature")
    queries = []
    for temp, (_, t), rho in zip(temperatures, points, density, strict=True):
        for rate in frequencies:
            lab = dma["lab_query"]([temp, rate])
            queries.append((lab, (t, None, rho)))
    return (low, high), queries, continuous, rho_bounds


def comparison(bounds, band):
    lo, hi = bounds
    floor, ceiling = band
    if lo > floor and hi < ceiling:
        status = "inside"
    elif hi < floor:
        status = "below"
    elif lo > ceiling:
        status = "above"
    else:
        status = "unresolved"
    return dict(storage_Pa=[str(lo), str(hi)], position=status)


def summarize(cells, key, band):
    """Strict comparisons. The nearest limiting point can be different on each side."""
    lower = min(cells, key=lambda item: F(item[key]["storage_Pa"][0]))
    upper = max(cells, key=lambda item: F(item[key]["storage_Pa"][1]))
    failed = [row for row in cells if row[key]["position"] in ("below", "above")]
    unclear = [row for row in cells if row[key]["position"] == "unresolved"]

    def limit(row, index):
        x = F(row[key]["storage_Pa"][index])
        return dict(temperature_C=row["temperature_C"], frequency_Hz=row["frequency_Hz"], bound_Pa=str(x),
                    clearance_Pa=str(band[1]-x if index else x-band[0]))

    action = "No further reading is needed for these points under the stated assumptions."
    if failed:
        action = "Recheck both moduli at the listed out-of-range conditions on this specimen."
    elif unclear:
        action = "Measure storage and loss at each unresolved condition with tighter simultaneous bounds."
    return dict(decision="outside" if failed else "unresolved" if unclear else "inside",
                below=sum(row[key]["position"] == "below" for row in cells),
                above=sum(row[key]["position"] == "above" for row in cells),
                unresolved=len(unclear), lower=limit(lower, 0), upper=limit(upper, 1), next_action=action)


def one_mode(a, b, costs, dma, budget):
    """Project W once. At fixed W the best spring is on a known linear envelope."""
    # Convexity makes every W between these certified witnesses feasible.
    pair = dma["project"](a, b, [(F(0), F(1))], budget)
    if pair is None:
        raise ValueError("a previously compatible master no longer fits")
    lo, hi = (point[1] for point in pair[0])
    # Add E >= 0 and the two proved weight bounds to the certificate check.
    rows = a + [(-F(1), F(0)), (F(0), -F(1)), (F(0), F(1))]
    rhs = b + [F(0), -lo, hi]

    def extrema(sign):
        lines = ((k, rhs[i], i) for i, (u, k) in enumerate(rows) if u == sign)
        active = dma["active_lines"](lines, lo, hi)
        for _, c in costs:
            # Maximize sign*E + d*W. Each envelope segment has slope d-k.
            # A maximum is at an endpoint or where that slope changes sign.
            d = sign*c
            j = next((i for i, line in enumerate(active) if line[0] >= d), len(active))
            k, intercept, index, start = active[min(j, len(active)-1)]
            dual = [F(0)]*len(rows)
            if j == 0:
                weight = lo
                dual[index], dual[-2] = F(1), k-d
            elif j == len(active):
                weight = hi
                dual[index], dual[-1] = F(1), d-k
            else:
                weight = start
                prev, _, left, _ = active[j-1]
                dual[left], dual[index] = (k-d)/(k-prev), (d-prev)/(k-prev)
            spring = sign*(intercept-k*weight)
            point = (spring, weight)
            dma["LP"]["check_certificate"](rows, rhs, dual, (sign, d), point)
            yield point

    return zip(extrema(-1), extrema(1), strict=True)


def master_limits(rows, windows, times, dma, budget):
    """Storage is monotone in frequency for each spectrum, including between bands."""
    extremes = [(min(a for a, _ in window), max(b for _, b in window)) for window in windows]
    rates = sorted({v for pair in extremes for v in pair})
    costs = [dma["response"](w, times)[0] for w in rates]
    a, b = dma["constraints"](rows, times)
    points = one_mode(a, b, costs, dma, budget) if len(times) == 1 else dma["project"](a, b, costs, budget)
    if points is None:
        raise ValueError("a previously compatible master no longer fits")
    dot = dma["LP"]["dot"]
    bounds = {w: (dot(c, low), dot(c, high)) for w, c, (low, high) in zip(rates, costs, points, strict=True)}
    return [(bounds[x][0], bounds[y][1]) for x, y in extremes]


def unrestricted(rows, windows, dma):
    # Evaluate each endpoint once. As in the individual query, use the
    # lowest lower bound and highest upper bound over the retained families.
    bands = sorted({pair for window in windows for pair in window})
    bounds = dma["unlisted_bounds"](rows, bands)
    limits = {F(p["omega_rad_s"]): tuple(map(F, p["storage_Pa"])) for p in bounds["endpoints"]}
    return [(min(limits[x][0] for x, _ in window), max(limits[y][1] for _, y in window)) for window in windows]


def continuous_plans(record, cells, rho_bounds, laws, dma, forecast):
    """Cover the rectangle by temperature intervals. Each uses the full frequency band."""
    recorded = {F(r["temperature_K"]): r for r in record["isotherms"]}
    temperatures = list(recorded)
    ref = F(record["reference_K"])
    scale = {F(cell["temperature_K"]): F(cell["b_T"]) for cell in cells}
    hz = [F(cell["frequency_Hz"]) for cell in cells]
    rates = (min(hz), max(hz))
    if "instrument" not in record:
        rates = (rates[0]*dma["RAD_LO"], rates[1]*dma["RAD_HI"])
    cuts = sorted(set(scale) | {t for t in recorded if min(scale) <= t <= max(scale)})
    # Test unrequested recorded temperatures separately as well. A recorded
    # shift can be decisive even when the surrounding law envelope is wide.
    spans = list(zip(cuts, cuts[1:])) or [(cuts[0], cuts[0])]
    spans.extend((t, t) for t in cuts if t not in scale)
    tolerance = F(record["law_check"]["max_error_log10"]) if laws else None
    sections, plans = [], []
    for cold, warm in spans:
        if cold == warm:
            value = scale[cold] if cold in scale else F(recorded[cold]["b_T"])
            factors = value, value
        elif record["vertical_shift"] == "none":
            factors = F(1), F(1)
        else:
            factors = cold/ref, warm/ref
            if rho_bounds is not None:
                baseline = F(recorded[ref]["density_kg_m3"])
                factors = factors[0]*rho_bounds[0]/baseline, factors[1]*rho_bounds[1]/baseline
        limits = [str(t-F("273.15")) for t in (cold, warm)]
        section = dict(temperature_C=limits, b_T=list(map(str, factors)))
        requests = []
        for index, alt in enumerate(record["alternatives"], 1):
            try:
                windows, detail = forecast["frequency_windows"](
                    alt, index, temperatures, ref, (cold, warm), rates, tolerance, laws, dma)
            except dma["Refused"] as exc:
                a, b = map(dma["unit_value"], limits)
                raise dma["Refused"](f"{a} to {b} °C · {exc}", exc.code,
                                     "Extend frequency coverage across the requested range and measure "
                                     "another sweep inside this temperature interval.") from exc
            requests.append((alt, windows, detail))
        sections.append(section)
        plans.append(requests)
    return sections, plans


def continuous_result(cells, sections, keys, band, rho_bounds):
    hz = [F(cell["frequency_Hz"]) for cell in cells]
    degrees = [F(cell["temperature_C"]) for cell in cells]
    result = dict(temperature_C=list(map(str, (min(degrees), max(degrees)))),
                  frequency_Hz=list(map(str, (min(hz), max(hz)))), sections=sections,
                  scope="Closed rectangle. Storage bounds include the stated shift discrepancy between sweeps. "
                        "A bound need not be attained. An exact touch remains unresolved.")
    if rho_bounds is not None:
        result["density_band_kg_m3"] = list(map(str, rho_bounds))
    for key in keys:
        lo = min(F(row[key]["storage_Pa"][0]) for row in cells + sections)
        hi = max(F(row[key]["storage_Pa"][1]) for row in cells + sections)
        answer = dict(storage_Pa=list(map(str, (lo, hi))))
        # An outer bound crossing a limit is not evidence of failure.
        # A whole section on one side certifies its cold, slow corner too.
        for row in cells + sections:
            position = row[key]["position"]
            if position in ("above", "below"):
                t = row["temperature_C"] if "frequency_Hz" in row else row["temperature_C"][0]
                w = row.get("frequency_Hz", result["frequency_Hz"][0])
                answer.update(decision="outside", counterexample=dict(temperature_C=t, frequency_Hz=w,
                                                                      **row[key]),
                              next_action="Recheck storage and loss at the named condition.")
                break
        else:
            inside = lo > band[0] and hi < band[1]
            answer.update(decision="inside" if inside else "unresolved",
                          next_action="Check recovery separately." if inside else
                          "Measure both moduli in the uncertain intervals and tighten the shift or scale bounds.")
        result[key] = answer
    return result


def evaluate(request, record, laws, dma, budget, forecast, unlisted):
    band, queries, continuous, rho_bounds = request
    cells, plans = [], []
    for lab, args in queries:
        point, pending = forecast["prepare_query"](record, args, laws, dma, lab=lab)
        if not pending:
            c, f = (dma["unit_value"](lab[k]) for k in ("temperature_C", "frequency_Hz"))
            raise dma["Refused"](f"{c} °C and {f} Hz · {point['reason']}", point["code"], point["next_actions"][0])
        cells.append(dict(lab, recorded_temperature=point["recorded_temperature"], b_T=point["b_T"],
                          density_kg_m3=point["density_kg_m3"]))
        plans.append(pending)

    sections = []
    if continuous:
        sections, extra = continuous_plans(record, cells, rho_bounds, laws, dma, forecast)
        plans.extend(extra)

    times = list(map(F, record["tau_s"]))
    totals = {"grid": []}
    if unlisted:
        totals["arbitrary_times"] = []
    for alt, requests in zip(record["alternatives"], zip(*plans, strict=True), strict=True):
        rows = forecast["master_rows"](alt)
        windows = [intervals for _, intervals, _ in requests]
        totals["grid"].append(master_limits(rows, windows, times, dma, budget))
        if unlisted:
            totals["arbitrary_times"].append(unrestricted(rows, windows, dma))

    for key, alternatives in totals.items():
        for cell, values in zip(cells + sections, zip(*alternatives, strict=True), strict=True):
            # Even when the horizontal factor decreases, the vertical
            # factor may increase. Bound their product, not just its corners.
            if "frequency_Hz" in cell:
                lower = upper = F(cell["b_T"])
            else:
                lower, upper = map(F, cell["b_T"])
            low = lower*min(a for a, _ in values)
            high = upper*max(b for _, b in values)
            cell[key] = comparison((low, high), band)
    result = dict(storage_band_Pa=list(map(str, band)), cells=cells, grid=summarize(cells, "grid", band),
                  product_verdict="Indeterminate",
                  scope="Storage modulus only at the listed conditions. An exact touch is unresolved. "
                        "No conclusion between grid points, about comfort, recovery or product compliance.")
    if unlisted:
        result["arbitrary_times"] = summarize(cells, "arbitrary_times", band)
    if continuous:
        result["continuous"] = continuous_result(cells, sections, totals, band, rho_bounds)
        result["scope"] = ("Point decisions apply only to the listed conditions. The continuous check covers "
                           "the full rectangle. Neither decides recovery or product compliance.")
    return result


def measure_recovery(record, recovery, window, dma):
    """One actual height series, on the named coupon at the reference temperature."""
    reader = runpy.run_path(str(Path(__file__).with_name("recovery.py")))
    raw, fraction = recovery
    try:
        measured = reader["analyze"](raw, height_fraction=fraction, crossing_window=window)
    except reader["Refused"] as exc:
        raise dma["Refused"](str(exc), exc.code, exc.action) from exc
    meta = measured["protocol"]
    require = dma["require"]
    require(meta["property"] in ("compression_set_iso1856", "compression_set_astm_d3574_d"),
            "The foam comparison needs a flexible foam method", "FCHEM-ID-POOLED-METHOD",
            "Measure heights on the declared ISO 1856 or ASTM D3574 D basis. Keep comparator methods separate.")
    require(all(meta[key] == record[key] for key in ("specimen", "state"))
            and meta["recovery_K"] == record["reference_K"],
            "Recovery must use the same specimen, state and reference temperature as the sweeps",
            "FCHEM-ID-POOLED-METHOD", "Measure isothermal recovery on this specimen at the reference temperature.")
    if "instrument" in record:
        height = F(record["instrument"]["dimensions_mm"]["thickness"])
        require(F(meta["initial_min_mm"]) <= height <= F(meta["initial_max_mm"]),
                "The sweep thickness falls outside the original heights",
                "FCHEM-ID-POOLED-METHOD", "Confirm specimen identity, loading axis and original thickness in mm.")
    return measured


def pair(result, measured):
    """Intersect decisions for two distinct observations. Never infer one from the other."""
    def both(storage, recovery):
        conditions = {"storage": storage, "recovery": recovery}
        outside = [k for k, v in conditions.items() if v == "outside"]
        open_axes = [k for k, v in conditions.items() if v == "unresolved"]
        decision = "outside" if outside else "unresolved" if open_axes else "inside"
        return dict(**conditions, decision=decision, outside=outside, unresolved=open_axes)

    result["recovery"] = measured
    crossing = measured["crossing"]["decision"]
    for region in (result, result.get("continuous")):
        if region is None:
            continue
        for domain in ("grid", "arbitrary_times"):
            if domain in region:
                item = region[domain]
                item["paired"] = both(item["decision"], crossing)
                if item["decision"] == "inside":
                    item["next_action"] = measured["crossing"]["next_action"]
    result["scope"] = ("One measured recovery protocol at the reference temperature and a separate storage comparison. "
                       "Only continuous covers intervening temperatures and frequencies. "
                       "No conversion of shear or tension into recovery, no comfort rating or product decision.")


def display(result, dma):
    units, label = dma["unit_value"], dma["label"]
    def extent(bounds):
        a, b = map(units, bounds)
        return a if a == b else f"{a} to {b}"

    def joint(item):
        if "paired" in item:
            pair = item["paired"]
            print(f"  Storage {pair['storage']} · recovery {pair['recovery']} · together {pair['decision']}")

    if measured := result.get("recovery"):
        p = measured["protocol"]
        print(f"Recovery · {p['condition']} · {p['method_variant']} · {p['indentor_geometry']} "
              f"· {units(p['dwell_s'])} s at {units(p['recovery_K'])} K")
        module = runpy.run_path(str(Path(__file__).with_name("recovery_window.py")))
        module["display"](measured["crossing"])
    low, high = map(units, result["storage_band_Pa"])
    print(f"Storage band {low} to {high} Pa · {len(result['cells'])} conditions")
    for key, title in (("grid", "Declared relaxation grid"), ("arbitrary_times", "Unlisted times allowed")):
        if key not in result:
            continue
        item = result[key]
        print(f"{title} · {item['decision']} on the listed conditions")
        for cell in result["cells"]:
            a, b = cell[key]["storage_Pa"]
            print(f"  {units(cell['temperature_C'])} °C  {units(cell['frequency_Hz'])} Hz   "
                  f"{label(a, True)} to {label(b, False)} Pa   {cell[key]['position']}")
        joint(item)
        if "paired" not in item or item["decision"] != "inside":
            print(item["next_action"])
        if window := result.get("continuous"):
            thermal = extent(window["temperature_C"])
            rate = extent(window["frequency_Hz"])
            answer = window[key]
            a, b = answer["storage_Pa"]
            print(f"Continuous · {thermal} °C and {rate} Hz · {answer['decision']}")
            print(f"  Outer storage bounds {label(a, True)} to {label(b, False)} Pa")
            if example := answer.get("counterexample"):
                c, hz = units(example["temperature_C"]), units(example["frequency_Hz"])
                print(f"  {example['position']} at {c} °C and {hz} Hz")
            joint(answer)
            if "paired" not in answer or answer["decision"] != "inside":
                print(answer["next_action"])
    print(result["scope"])
