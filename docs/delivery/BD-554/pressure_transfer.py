"""Post-reveal pressure tests on the original microscopy panels."""
from collections import Counter, defaultdict
from decimal import Decimal
from hashlib import sha256
import json
from itertools import combinations, product
from math import log
from pathlib import Path
from statistics import mean, median
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import thermal
import thermal_panel
import thermal_pressure
from thermal_equilibrium import outward
from thermal_estimates import DomainError, report


STUDIES = {
    "10.1021/acs.jced.5b00330": ("1d13ba1c0ba9c90834a6ea3157bec377c1e77333f20fc44deca59c83b1be74a1",
                                "high pressure microscope", 4, 39),
    "10.1016/j.fluid.2014.09.007": ("868dc800d4d6dbeed21e6b75be57256bbe7277f0a8a5617f36fae533d2a22fcd",
                                   "visobs", 3, 23),
}
PRESSURES = (100, 20000, 40000, 60000, 80000)  # kPa


def require(condition, message):
    if not condition:
        raise ValueError(message)


def document(doi):
    raw = Path("quarantine", doi.split("/")[1]+".json").read_bytes()
    require(sha256(raw).hexdigest() == STUDIES[doi][0], "pressure study bytes differ from the original panel")
    return json.loads(raw, parse_float=Decimal)


def panel(doi):
    _, method, size, n_traces = STUDIES[doi]
    data = document(doi)
    species = {c["RegNum"]["nOrgNum"]: c["sCommonName"][0] for c in data["Compound"]}
    require(data["Citation"]["sDOI"] == doi and len(set(species.values())) == size, "wrong study or species")
    readings, pure, locations, centers = [], [], [], []
    grid = defaultdict(list)
    for group in data["PureOrMixtureData"]:
        fields = {v["nVarNumber"]: v for v in group.get("Variable", [])}
        if not any("ePressure" in v["VariableID"]["VariableType"] for v in fields.values()):
            continue
        ids = sorted(c["RegNum"]["nOrgNum"] for c in group["Component"])
        prop, = group["Property"]
        kind = prop["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]
        require(kind["ePropName"] == "Solid-liquid equilibrium temperature, K"
                and kind["sMethodName"].lower() == method
                and prop["CombinedUncertainty"]["nCombUncertLevOfConfid"] == 95
                and len(ids) in (1, 2) and len(fields) == len(ids), "wrong observable or conditions")
        for index, point in enumerate(group["NumValues"], 1):
            pressure = x = None
            for v in point["VariableValue"]:
                field = fields[v["nVarNumber"]]
                spec = field["VariableID"]
                if spec["VariableType"].get("ePressure") == "Pressure, kPa":
                    pressure = v["nVarValue"]
                else:
                    require(spec["VariableType"].get("eComponentComposition") == "Mole fraction"
                            and field["VarPhaseID"]["eVarPhase"] == "Liquid"
                            and spec["RegNum"]["nOrgNum"] == ids[0], "unexpected fraction basis")
                    x = v["nVarValue"]
            require(pressure in PRESSURES and (x is None) == (len(ids) == 1), "missing pressure or fraction")
            value, = point["PropertyValue"]
            t = Decimal(value["nPropValue"])
            u = Decimal(value["CombinedUncertainty"]["nCombExpandUncertValue"])
            band = [outward(t-u, True), outward(t+u, False)]
            obs = dict(pressure_Pa=int(pressure)*1000, temperature_K=band)
            if x is None:
                pure.append(dict(obs, species=species[ids[0]]))
            elif 0 < x < 1:
                grid[tuple(ids), x].append(pressure)
                readings.append(dict(obs, pair=[species[k] for k in ids], x_first=float(x)))
                locations.append([group["nPureOrMixtureDataNumber"], index])
                centers.append(t)
    require(len(pure) == size*len(PRESSURES) and len(grid) == n_traces
            and all(sorted(p) == list(PRESSURES) for p in grid.values()), "incomplete pressure panel")
    return readings, pure, locations, centers


def _trace(row):
    # Match the solver's exact decimal complement, including a reversed pair.
    return thermal_pressure.trace_key(*thermal_pressure.composition(row))


def _pair_groups(rows):
    # Keep the archive's reported order for each pair, but mask both spellings together.
    groups = defaultdict(list)
    names = {}
    for i, row in enumerate(rows):
        pair = tuple(row["pair"])
        key = frozenset(pair)
        groups[names.setdefault(key, pair)].append(i)
    return groups


def _pure_index(pure, requested=None):
    by_key = {}
    for row in pure:
        key = row["species"], row["pressure_Pa"]
        if requested is not None and key not in requested:
            continue
        if key in by_key:
            raise DomainError("repeated pure condition", "Resolve duplicate pure melting bands before transfer.")
        by_key[key] = row
    return by_key


def shift_floor(rows, centers):
    """An oracle choosing a separate median shift at each scored pressure minimizes all pooled L1 errors."""
    series = defaultdict(dict)
    for row, t in zip(rows, centers, strict=True):
        trace = series[_trace(row)]
        if row["pressure_Pa"] in trace:
            raise DomainError("repeated score condition", "Use one center per composition and pressure.")
        trace[row["pressure_Pa"]] = t
    residuals = []
    for p in PRESSURES[2:]:
        shifts = [trace[1000*p]-trace[100000] for trace in series.values()]
        best = median(shifts)
        residuals.extend(abs(shift-best) for shift in shifts)
    return dict(count=len(residuals), minimum_common_shift_mae_K=float(sum(residuals)/len(residuals)))


def without_pure(rows, locations, ids, p, width):
    # Let the pure phase functions be arbitrary at this pressure. Only
    # require monotone saturation with temperature, as in liquidus_transfer.
    observations = []
    for i in ids:
        x = Decimal(str(rows[i]["x_first"]))
        xs = [outward(max(0, x-width), True), outward(min(1, x+width), False)]
        observations.append(dict(rows[i], x_first=xs))
    out = thermal.estimate(dict(operation="liquidus_transfer",
                                inputs=dict(pressure_Pa=p, observations=observations)))
    conflicts = out["ideal"]["conflicts"]
    result = dict(count=len(conflicts))
    if conflicts:
        def margin(conflict):
            return min(v["ln_activity_cold_over_warm_lower"] for v in conflict["blockers"].values())
        strongest = max(conflicts, key=margin)
        result.update(warm=locations[ids[strongest["warmer_index"]]],
                      cold={name: locations[ids[v["colder_index"]]] for name, v in strongest["blockers"].items()},
                      min_ln_gamma_warm_over_cold=margin(strongest))
    return result


def fold(rows, pair):
    """Remove all upper pressures together, exposing only query conditions."""
    training, targets = [], {}
    for i, row in enumerate(rows):
        if frozenset(row["pair"]) == frozenset(pair) and row["pressure_Pa"] > 1000*PRESSURES[1]:
            targets[i] = {k: row[k] for k in ("pair", "x_first", "pressure_Pa")}
        else:
            training.append(row)
    return training, targets


def omissions(doi):
    rows, _, locations, centers = panel(doi)
    widths, counts, misses = [], [], []
    for pair in sorted(_pair_groups(rows)):
        training, targets = fold(rows, pair)
        refused = inside = overlap = 0
        for i, target in targets.items():
            try:
                out = thermal.estimate(dict(operation="pressure_interval",
                                            inputs=dict(observations=training, target=target)))
            except DomainError as exc:
                if exc.detail["cause"] != "inconsistent common pressure shift":
                    raise
                refused += 1
                continue
            lo, hi = out["temperature_K"]
            widths.append(hi-lo)
            if Decimal(lo) <= centers[i] <= Decimal(hi):
                inside += 1
            else:
                misses.append(locations[i])
            left, right = rows[i]["temperature_K"]
            overlap += lo <= right and left <= hi
        counts.append(dict(pair=list(pair), attempted=len(targets), refused=refused,
                           centers_inside=inside, bands_overlap=overlap))
    totals = {k: sum(c[k] for c in counts) for k in ("attempted", "refused", "centers_inside", "bands_overlap")}
    require(totals["attempted"] == STUDIES[doi][3]*3, "incomplete omission study")
    return dict(sha256=STUDIES[doi][0], pairs=counts, **totals, intervals=len(widths), center_misses=misses,
                median_width_K=median(widths) if widths else None,
                max_width_K=max(widths, default=None))


def evaluate(doi):
    rows, pure, locations, centers = panel(doi)

    def solve(ids):
        return thermal.estimate(dict(operation="pressure_consistency",
                                     inputs=dict(observations=[rows[i] for i in ids], pure=pure)))

    def summary(ids):
        result = solve(ids)
        shift, component = result["common_shift"], result["component"]
        out = dict(readings=len(ids), compositions=shift["traces"], common_shift_excluded=shift["excluded"],
                   minimum_extra_K=shift["minimum_extra_K"], component_excluded=component["excluded"],
                   linear_excluded=shift["linear"]["excluded"], slope_K_MPa=shift["linear"]["slope_K_MPa"])
        for key in ("common_shift", "component"):
            subset = [ids[i] for i in result[key]["conflicting_rows"]]
            if subset:
                require(solve(subset)[key]["excluded"], "reported conflicting rows do not reproduce")
            out[key+"_conflict"] = [locations[i] for i in subset]
        return out

    pairs, pressures = _pair_groups(rows), defaultdict(list)
    for i, row in enumerate(rows):
        pressures[row["pressure_Pa"]].append(i)
    require(len(pairs) == (6 if STUDIES[doi][2] == 4 else 3), "incomplete pair selection")
    return dict(sha256=STUDIES[doi][0], pure_readings=len(pure), family=summary(range(len(rows))),
                post_reveal_floor=shift_floor(rows, centers),
                pairs=[dict(pair=list(pair), **summary(ids)) for pair, ids in sorted(pairs.items())],
                pure_free=[dict(pressure_Pa=p, checks={w: without_pure(rows, locations, ids, p, Decimal(w))
                                                        for w in ("0", "0.005", "0.01")})
                           for p, ids in sorted(pressures.items())],
                excluded_at_Pa=[p for p, ids in sorted(pressures.items()) if solve(ids)["component"]["excluded"]])


def branch_inputs(rows, pure, mode, references):
    """Withhold the entire high-pressure mixture series, including phase labels."""
    if mode not in ("linear", "measured"):
        raise DomainError("invalid pure pressure mode", "Choose linear or measured pure melting bands.")
    if not references or len(set(references)) != len(references) or not set(references) <= {100_000, 20_000_000}:
        raise DomainError("invalid reference pressures", "Choose distinct low pressures at 0.1 or 20 MPa.")

    def anchor_keys(row):
        pressures = (100_000, 20_000_000) if mode == "linear" else (*references, row["pressure_Pa"])
        return [(name, q) for name in row["pair"] for q in pressures]

    # Out-of-fold pure measurements must not affect even the refusal decision.
    requested = {k for row in rows if row["pressure_Pa"] > 20_000_000 for k in anchor_keys(row)}
    melting = _pure_index(pure, requested)
    training = defaultdict(list)
    for row in rows:
        if row["pressure_Pa"] in references:
            training[_trace(row), row["pressure_Pa"]].append(row)
    for index, row in enumerate(rows):
        p = row["pressure_Pa"]
        if p <= 20_000_000:
            continue
        key = _trace(row)
        anchors = anchor_keys(row)
        if any((key, q) not in training for q in references) or any(k not in melting for k in anchors):
            raise DomainError("missing calibration", "Supply the requested mixture and pure reference bands.")
        # The solver intersects all repeats and rejects an empty intersection.
        yield index, dict(mode=mode, target={k: row[k] for k in ("pair", "x_first", "pressure_Pa")},
                          observations=[r for q in references for r in training[key, q]],
                          pure=[melting[k] for k in anchors])


def score_intervals(rows, centers, locations, labels, estimates):
    widths, misses, label_misses = [], [], []
    inside = overlap = single = refused = 0
    for i, out in estimates.items():
        if out is None:
            refused += 1
            continue
        lo, hi = out["temperature_K"]
        widths.append(hi-lo)
        spans = out["by_last_solid_K"]
        left, right = rows[i]["temperature_K"]
        single += len(spans) == 1
        ranges = [s for intervals in spans.values() for s in intervals]
        inside += any(Decimal(a) <= centers[i] <= Decimal(b) for a, b in ranges)
        if any(a <= right and left <= b for a, b in ranges):
            overlap += 1
        else:
            misses.append(locations[i])
        if not any(a <= right and left <= b for a, b in spans.get(labels[i], [])):
            label_misses.append(locations[i])
    return dict(attempts=len(estimates), refused=refused, centers_inside=inside,
                median_hull_width_K=round(median(widths), 8) if widths else None,
                single_possible_crystal=single, overlaps=overlap, disjoint=misses,
                disjoint_with_recorded_label=label_misses)


def component_scores(doi, rows, pure, centers, labels, ids):
    # Reuse the original card reader, including its source locks.
    sys.path.insert(0, str(Path(__file__).resolve().parents[2]/"lab-notebook/thermal-memory/extension"))
    from comparisons import panel as original
    digest, cards, anchors, _ = original(doi.split("/")[1])
    require(digest == STUDIES[doi][0], "different source in original prediction")
    measured = {k: mean(r["temperature_K"]) for k, r in _pure_index(pure).items()}
    index = {(_trace(r), r["pressure_Pa"]): i for i, r in enumerate(rows)}
    require(len(index) == len(rows), "ambiguous score condition")
    errors = defaultdict(list)
    hits = corrected = 0
    for i, row in enumerate(rows):
        p, x = row["pressure_Pa"], row["x_first"]
        if p <= 20_000_000:
            continue
        pair = tuple(row["pair"])
        keys = tuple(ids[k] for k in pair)
        family = "fatty_alcohol" if STUDIES[doi][2] == 4 else "ethyl_ester"
        original_out = thermal.model.pressure([cards[k] for k in keys], keys, x, p/1e6, anchors, family=family)
        base, linear, observed = {}, {}, {}
        for k, fraction in zip(pair, (x, 1-x), strict=True):
            t0, t20 = anchors[ids[k]]
            scale = 1/(1-thermal.model.R*t0*log(fraction)/cards[ids[k]].fusion_J_mol)
            base[k] = scale*t0
            linear[k] = scale*(t0+(t20-t0)*(p/1e6-.1)/19.9)
            observed[k] = scale*measured[k, p]
        require(abs(max(base.values())-original_out["ambient_K"]) < 1e-9 and
                abs(max(linear.values())-original_out["component_K"]) < 1e-9, "component rule drift")

        j = index[_trace(row), 100_000]
        at_target, at_reference = labels[i], labels[j]
        hits += linear[at_target] == max(linear.values())
        corrected += observed[at_target] == max(observed.values())
        for name, a, b in (
            ("component", max(base.values()), max(linear.values())),
            ("pool", max(base.values()), original_out["pooled_K"]),
            ("force_label", base[at_reference], linear[at_target]),
            ("supply_pure", max(base.values()), max(observed.values())),
            ("supply_both", base[at_reference], observed[at_target]),
        ):
            errors[name].append((b-float(centers[i]), b-a-float(centers[i]-centers[j])))

    def score(values):
        return dict(absolute_mae_K=round(mean(abs(a) for a, _ in values), 8),
                    shift_mae_K=round(mean(abs(s) for _, s in values), 8),
                    worst_shift_K=round(max(abs(s) for _, s in values), 8),
                    within_3_K=sum(abs(a) <= 3 for a, _ in values))

    return dict(scored=len(errors["component"]), label_matches=hits, label_matches_with_measured_pure=corrected,
                scores={key: score(values) for key, values in errors.items()})


def series_drift(rows, pure, locations):
    # Individual traces may choose different points in the same pure
    # temperature band. Passing all traces would not imply a joint fit.
    traces = defaultdict(list)
    for i, r in enumerate(rows):
        traces[_trace(r)].append(i)
    conflicts = []
    for (a, b, _), indices in traces.items():
        measured = defaultdict(list)
        for i in indices:
            measured[rows[i]["pressure_Pa"]].append(i)
        args = dict(observations=[rows[i] for i in indices],
                    pure=[r for r in pure if r["species"] in (a, b) and r["pressure_Pa"] in measured])
        out = thermal.estimate(dict(operation="pressure_drift", inputs=args))
        if out["constant_excluded"]:
            w = out["witness"]
            # The intersection uses the largest lower endpoint at the witness,
            # and the smallest upper endpoint at each blocking pressure.
            lower = min(measured[w["pressure_Pa"]], key=lambda i: (-rows[i]["temperature_K"][0], locations[i]))
            limiting = {}
            for name, p in w["limiting_pressure_Pa"].items():
                if p is None:
                    limiting[name] = None
                else:
                    upper = min(measured[p], key=lambda i: (rows[i]["temperature_K"][1], locations[i]))
                    limiting[name] = locations[upper]
            conflicts.append(dict(row=locations[lower], limiting_rows=limiting,
                                  minimum_log_rate_per_MPa=out["minimum_log_rate_per_MPa"]))
    return dict(traces=len(traces), excluded=len(conflicts), conflicts=conflicts)


def branches(doi):
    rows, pure, locations, centers = panel(doi)
    calculations = {}
    for mode, refs in product(("linear", "measured"), [(100_000,), (100_000, 20_000_000)]):
        estimates = {}
        for i, args in branch_inputs(rows, pure, mode, refs):
            try:
                estimates[i] = thermal.estimate(dict(operation="pressure_branches", inputs=args))
            except DomainError as exc:
                if exc.detail["cause"] != "no common branch factors":
                    raise
                estimates[i] = None
        require(len(estimates) == 3*STUDIES[doi][3], "incomplete pressure transfer")
        calculations[f"{mode}_{len(refs)}"] = estimates

    # Read the phase identifiers only for scoring. They can be database
    # assignments and do not establish crystal purity or polymorph.
    data = document(doi)
    ids = {c["sCommonName"][0]: c["RegNum"]["nOrgNum"] for c in data["Compound"]}
    groups = {g["nPureOrMixtureDataNumber"]: g for g in data["PureOrMixtureData"]}
    labels = []
    for (group, _), row in zip(locations, rows, strict=True):
        phases = groups[group]["PhaseID"]
        require(sorted(p["ePhase"] for p in phases) == ["Crystal", "Liquid"], "ambiguous event")
        crystal, = [p["RegNum"]["nOrgNum"] for p in phases if p["ePhase"] == "Crystal"]
        label, = [k for k in row["pair"] if ids[k] == crystal]
        labels.append(label)
    return dict(sha256=STUDIES[doi][0], component=component_scores(doi, rows, pure, centers, labels, ids),
                drift=series_drift(rows, pure, locations),
                intervals={key: score_intervals(rows, centers, locations, labels, estimates)
                           for key, estimates in calculations.items()})


def projection_fold(training, targets, pure):
    """Select by support and number of anchors only. No omitted reading enters this function."""
    for target in targets.values():
        thermal_pressure.query(target)
    try:
        base = thermal_panel.projection_panel(training)
    except DomainError as exc:
        if exc.detail["cause"] != "inconsistent constant ordered branches":
            raise
        return {i: dict(status="inconsistent") for i in targets}
    _, pressures, _, _ = base
    panels = {(): base}

    def solve(keys, target, by_key):
        if keys not in panels:
            panels[keys] = thermal_panel.projection_panel(training, [by_key[k] for k in keys])
        try:
            return thermal_panel.project(panels[keys], target)["temperature_K"]
        except DomainError as exc:
            if exc.detail["cause"] != "insufficient pressure ratio support":
                raise
            return None

    results = {}
    for i, target in targets.items():
        initial = solve((), target, {})
        if initial is not None:
            results[i] = dict(status="unassisted", span=initial, anchors=())
            continue
        # Compare both target singletons. Break ties deterministically by pressure,
        # then species. Test larger subsets until one supports both bounds.
        q = target["pressure_Pa"]
        pair = sorted(target["pair"])
        # A missing reference point can itself be the target. Consider it once.
        requested = [(s, p) for p in sorted({100_000, 20_000_000, q}) if p in pressures for s in pair]
        by_key = _pure_index(pure, set(requested))
        options = [k for k in requested if k in by_key]
        singles = [s for s in pair if (s, q) in by_key and solve(((s, q),), target, by_key) is not None]
        found = None
        for n in range(1, len(options)+1):
            for keys in combinations(options, n):
                span = solve(keys, target, by_key)
                if span is not None:
                    found = dict(status="assisted", span=span, anchors=keys, single_at_target=singles)
                    break
            if found:
                break
        results[i] = found or dict(status="unsupported")
    return results


def projection_scores(rows, pure, locations, centers):
    results, shift = {}, {}
    for pair in sorted(_pair_groups(rows)):
        training, targets = fold(rows, pair)
        results.update(projection_fold(training, targets, pure))
        for i, target in targets.items():
            try:
                shift[i] = thermal.estimate(dict(operation="pressure_interval",
                                                 inputs=dict(observations=training, target=target)))["temperature_K"]
            except DomainError as exc:
                if exc.detail["cause"] != "inconsistent common pressure shift":
                    raise
    require(set(results) == {i for i, r in enumerate(rows) if r["pressure_Pa"] > 20_000_000}, "missing query")

    def score(spans):
        widths, misses, disjoint = [], [], []
        for i, (lo, hi) in spans.items():
            widths.append(hi-lo)
            if not Decimal(lo) <= centers[i] <= Decimal(hi):
                misses.append(locations[i])
            left, right = rows[i]["temperature_K"]
            if right < lo or hi < left:
                disjoint.append(locations[i])
        return dict(count=len(widths), median_width_K=round(median(widths), 8) if widths else None,
                    max_width_K=round(max(widths), 8) if widths else None, center_misses=misses, disjoint=disjoint)

    spans = {i: r["span"] for i, r in results.items() if "span" in r}
    initial = {i: s for i, s in spans.items() if not results[i]["anchors"]}
    matched = initial.keys() & shift.keys()
    return dict(attempts=len(results), outcomes=Counter(r["status"] for r in results.values()),
                unassisted=score(initial), with_recovery=score(spans),
                anchors_per_query=Counter(len(results[i]["anchors"]) for i in spans),
                distinct_anchors=sorted({k for i in spans for k in results[i]["anchors"]}),
                single_at_target=Counter(s for r in results.values() for s in r.get("single_at_target", [])),
                matched=score({i: initial[i] for i in sorted(matched)}),
                shift_matched=score({i: shift[i] for i in sorted(matched)}))


def joint(doi):
    rows, pure, locations, centers = panel(doi)
    projections = projection_scores(rows, pure, locations, centers)

    def test(ids, ordered):
        def solve(indices):
            return thermal.estimate(dict(operation="pressure_panel",
                                         inputs=dict(observations=[rows[i] for i in indices], pure=pure,
                                                     ordered=ordered)))
        answer = solve(ids)
        interval = answer["minimum_log_rate_per_MPa"]
        require(interval is not None, "no joint fit at any rate")
        subset = [ids[i] for i in answer["conflicting_rows"]]
        if subset:
            check = solve(subset)["minimum_log_rate_per_MPa"]
            require(check and check[0] > 0 and check[1] >= interval[0], "joint conflict did not reproduce")
            # Keep a small replayable obstruction. No claim of minimum cardinality.
            for i in subset.copy():
                smaller = [j for j in subset if j != i]
                if smaller and solve(smaller)["minimum_log_rate_per_MPa"][0] >= interval[0]-1e-12:
                    subset = smaller
        return dict(minimum_log_rate_per_MPa=interval, conflict=[locations[i] for i in subset])

    def both(ids):
        return dict(readings=len(ids), unordered=test(ids, False), ordered=test(ids, True))

    pairs = _pair_groups(rows)
    contrast = thermal.estimate(dict(operation="pressure_contrast", inputs=dict(observations=rows)))
    strongest = contrast["strongest"]
    if strongest:
        keys = ("at_lower_pressure", "at_higher_pressure")
        ids = [i for key in keys for i in strongest[key]]
        def count(sub):
            return thermal_panel.pressure_contrast([rows[i] for i in sub])["conflicts"]
        require(count(ids) and all(not count(ids[:i]+ids[i+1:]) for i in range(len(ids))),
                "direct contrast did not reproduce or was redundant")
        for key in keys:
            strongest[key] = [locations[i] for i in strongest[key]]
        contrast["basis"] = "ThermoML group and one-based row for forced, blocking and limiting readings."
    return dict(sha256=STUDIES[doi][0], family=both(range(len(rows))),
                pairs=[dict(pair=list(pair), **both(ids)) for pair, ids in sorted(pairs.items())],
                mixture_only=contrast, projections=projections)


def main():
    if sys.argv[1:] == ["--joint"]:
        return report(studies={doi: joint(doi) for doi in STUDIES},
                      basis="Exposed panels at nominal conditions. Shared pure points with and without "
                            "composition ordering. Mixture contrasts use no pure data. Projections omit "
                            "40, 60 and 80 MPa together per pair. Recovery adds the first smallest subset "
                            "of pure bands at 0.1, 20 and target MPa sufficient for this bounding method. "
                            "Matched shift uses the same unassisted queries. No independent validation.")
    if sys.argv[1:] == ["--branches"]:
        return report(studies={doi: branches(doi) for doi in STUDIES},
                      basis="Exposed panels. Component and pool use original inputs. Force_label uses recorded "
                            "crystals, supply_pure uses pure target temperatures, supply_both uses both. "
                            "Intervals use one or two measured low-pressure mixture bands. Measured mode also "
                            "uses pure target bands. Disjoint addresses are ThermoML group and one-based row. "
                            "Drift uses all five pressures one composition at a time. No validation or "
                            "experimental phase identification.")
    if sys.argv[1:] == ["--missing"]:
        return report(studies={doi: omissions(doi) for doi in STUDIES},
                      basis="Exposed data. Omit all 40, 60 and 80 MPa readings for one pair at a time. "
                            "Other pairs supply the same pressures. No pure data or target temperatures "
                            "in the calculation. Refusals count inconsistent training bands. Overlap is "
                            "expected for a feasible full panel. Center misses identify the ThermoML group "
                            "and one-based row. No independent validation.")
    if sys.argv[1:]:
        raise SystemExit("usage: pressure_transfer.py [--missing|--branches|--joint]")
    return report(studies={doi: evaluate(doi) for doi in STUDIES},
                  basis="Exposed pressure panels. Interior compositions only. Assume simultaneous temperature "
                        "bands and nominal pressures. Only pure_free varies composition by the indicated "
                        "absolute mole fraction. Conflict addresses are ThermoML group and one-based NumValues "
                        "row. Floors use the original point observations. No new forecast or experimental validation.")


if __name__ == "__main__":
    print(json.dumps(main(), sort_keys=True, allow_nan=False))
