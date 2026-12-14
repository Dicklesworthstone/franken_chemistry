"""One-dimensional finite-probe contact and reuse. Off-graph estimates only."""
import argparse
import json
import runpy
from itertools import pairwise
from math import ceil, fsum, isfinite, sqrt
from pathlib import Path

ex = runpy.run_path(str(Path(__file__).with_name("exposure.py")))
slab, check, read, read_optional, positive = (ex[k] for k in ("slab", "check", "read", "read_optional", "positive"))
nonnegative = slab["nonnegative"]
read_observations = slab["common"]["read_observations"]


def assembly(layers, probe, hot_K, strain, loaded_k_W_mK, contact_resistance):
    """The probe's rear face touches the first article layer. Area is fixed."""
    check(positive(hot_K) and nonnegative(contact_resistance),
          "expected positive probe temperature and nonnegative resistance")
    check(set(probe) == {"cells", "thickness_m", "k_W_mK", "rho_kg_m3", "cp_J_kgK"},
          "give sensible probe geometry and properties")
    loaded = [dict(probe, name="probe", initial_K=hot_K)]
    names = {p["name"] for p in layers}
    check(layers and len(names) == len(layers) and isinstance(loaded_k_W_mK, dict)
          and loaded_k_W_mK.keys() == names and all(map(positive, loaded_k_W_mK.values())),
          "provide positive loaded conductivity for each distinct layer")
    strains = strain if isinstance(strain, dict) else dict.fromkeys(names, strain)
    check(strains.keys() == names and all(nonnegative(v) and v < 1 for v in strains.values()),
          "provide compressive strain in [0,1) for each layer")
    for i, layer in enumerate(layers):
        ratio = 1-strains[layer["name"]]
        prior = layer.get("resistance_before", 0)
        check(layer["name"] != "probe" and nonnegative(prior) and (i or prior == 0),
              "reserve the probe name and give plate contact only in contact_resistance")
        state = dict(layer, thickness_m=layer["thickness_m"]*ratio, rho_kg_m3=layer["rho_kg_m3"]/ratio,
                     k_W_mK=loaded_k_W_mK[layer["name"]])
        if not i:
            state["resistance_before"] = contact_resistance
        loaded.append(state)
    return loaded


def account(row, names, cell_size_m, loaded):
    article = [row["layers"][name] for name in names]
    qa = article[0]["front_J_m2"]
    sensible = fsum(p["sensible_J_m2"] for p in article)
    transition = fsum(p["transition_J_m2"] for p in article)
    rear = row["rear_J_m2"]
    inventory = fsum(p["inventory_J_m2"] for p in article)
    capacity = fsum(p["full_transition_J_m2"] for p in article)
    result = dict(time_s=row["time_s"],
                  article_back_K=article[-1]["rear_K"], front_J_m2=qa, rear_J_m2=rear,
                  sensible_J_m2=sensible, transition_J_m2=transition,
                  residual_J_m2=qa-rear-sensible-transition, inventory_J_m2=inventory,
                  remaining_chart_J_m2=capacity-inventory)
    if row["time_s"] > 0:
        result["article_face_K"] = article[0]["front_K"]
        result["front_W_m2"] = article[0]["front_W_m2"]
    if "probe" in row["layers"]:
        probe = row["layers"]["probe"]
        check(probe["rear_J_m2"] == qa, "interface energy mismatch")
        result.update(probe_supply_J_m2=probe["front_J_m2"], probe_sensible_J_m2=probe["sensible_J_m2"])
        # A discontinuous initial temperature has no mesh-independent flux at t=0.
        if row["time_s"] > 0:
            face = loaded[1]
            alpha = face["k_W_mK"] / (face["rho_kg_m3"]*face["cp_J_kgK"])
            depth = sqrt(alpha*row["time_s"])
            result.update(probe_face_K=probe["rear_K"], sensible_diffusion_length_m=depth,
                          cell_scale_unresolved=bool(depth <= cell_size_m or row["time_s"] <= 1.))
    return result


def history(layers, hot_K, times_s, step_s, *, probe, strain, loaded_k_W_mK, contact_resistance,
            probe_back_resistance, contact_rear_resistance, ambient_K, rest_s, rest_step_s,
            rest_front_resistance, rest_rear_resistance, cycles, cell_size_m, pressure_Pa, source,
            record_probe=False):
    """Replace only the conditioned probe. Preserve the sample through every stage."""
    check(type(record_probe) is bool and type(cycles) is int and 1 <= cycles <= 20 and positive(ambient_K)
          and all(positive(x) for x in (step_s, rest_s, rest_step_s, cell_size_m, pressure_Pa))
          and isinstance(source, str) and source.strip(), "check schedule, cell size, pressure and property source")
    check(all(r is None or nonnegative(r) for r in (
        probe_back_resistance, contact_rear_resistance, rest_front_resistance, rest_rear_resistance)),
        "use null for insulation or give nonnegative resistances")
    check(2 <= len(times_s) <= 500 and nonnegative(times_s[0]) and times_s[0] == 0
          and all(positive(b) and a < b for a, b in pairwise(times_s)), "check observation times")
    loaded = assembly(layers, probe, hot_K, strain, loaded_k_W_mK, contact_resistance)
    loaded[0]["resistance_before"] = probe_back_resistance or 0.
    names = [layer["name"] for layer in layers]
    rest = [dict(layers[0], resistance_before=rest_front_resistance or 0.), *layers[1:]]
    nodes = sum(slab["Layer"](**p).n for p in loaded)
    work = step_count(times_s, step_s, rest_s, rest_step_s)
    check(work*cycles <= 100000 and nodes*work*cycles <= 20000000, "reduce cycle, time or space grid")
    previous = None
    out = []
    for _ in range(cycles):
        contact = slab["Column"](loaded, contact_rear_resistance, front_insulated=probe_back_resistance is None)
        if previous is not None:
            contact.carry(previous, names)
        rows = slab["drive"](contact, [[t, hot_K, ambient_K] for t in times_s], step_s)
        trace = [account(r, names, cell_size_m, loaded) for r in rows["history"]]
        if record_probe:
            for point, state in zip(trace, rows["history"], strict=True):
                sensor = state["layers"]["probe"]
                point.update(probe_center_K=float(sensor["center_K"]), probe_mean_K=float(sensor["mean_K"]))
        cool = slab["Column"](rest, rest_rear_resistance, front_insulated=rest_front_resistance is None)
        cool.carry(contact, names)
        recovery = slab["drive"](cool, [[0, ambient_K, ambient_K], [rest_s, ambient_K, ambient_K]], rest_step_s)
        end = account(recovery["history"][-1], names, cell_size_m, loaded)
        out.append(dict(contact=trace, after_rest=end,
                        steps=rows["steps"]+recovery["steps"],
                        subdivisions=rows["subdivisions"]+recovery["subdivisions"]))
        previous = cool
    return out


def step_count(times, step, rest, rest_step):
    """Count at least one step per interval, including subnormal durations."""
    check(positive(step) and positive(rest) and positive(rest_step), "check contact and rest time steps")
    return max(1, ceil(rest/rest_step)) + sum(max(1, ceil((b-a)/step)) for a, b in pairwise(times))


def compare(layers, hot_K, times_s, step_s, protocol):
    with_pcm = history(layers, hot_K, times_s, step_s, **protocol)
    control = [dict(p, melt=None, freeze=None, initial_J_g=None, relaxation=None) for p in layers]
    sensible = history(control, hot_K, times_s, step_s, **protocol)
    for trial, null in zip(with_pcm, sensible, strict=True):
        for v, w in zip(trial["contact"], null["contact"], strict=True):
            v["sensible_control_front_J_m2"] = w["front_J_m2"]
            v["incremental_front_J_m2"] = v["front_J_m2"]-w["front_J_m2"]
    if any(p.get("relaxation") is not None for p in layers):
        # The fast control carries its own phase history through all stages.
        fast = history([dict(p, relaxation=None) for p in layers], hot_K, times_s, step_s, **protocol)
        for trial, reference in zip(with_pcm, fast, strict=True):
            for v, w in zip(trial["contact"], reference["contact"], strict=True):
                v["instant_control_front_J_m2"] = w["front_J_m2"]
                v["rate_effect_front_J_m2"] = v["front_J_m2"]-w["front_J_m2"]
    return dict(colour="Estimated", admitted=False, grants=[], layers=layers, hot_K=hot_K,
                step_s=step_s, protocol=protocol, sessions=with_pcm)


def blend(record, cards, test, protocol, freeze_shift_K, weighing=None, activity=None, relaxation=None):
    params, binding = ex["blend_input"](record, cards, test, weighing, activity)
    return dict(**contact_run(params, protocol, freeze_shift_K, relaxation), **binding)


def contact_run(params, protocol, freeze_shift_K, relaxation):
    """Run an already prepared article, retaining the caller's unmodified thermal inputs."""
    params = dict(params)
    check("contact_resistance" not in protocol, "use only the blend's resistance_before for probe contact")
    protocol = dict(protocol, contact_resistance=params.pop("resistance_before"))
    hot, times, step = (params.pop(k) for k in ("hot_K", "times_s", "step_s"))
    check(nonnegative(freeze_shift_K) and freeze_shift_K < params["initial_K"]
          and protocol["ambient_K"] == params["initial_K"], "return to initial ambient within the chart")
    layers = ex["article_layers"](**params, resistance_before=0.)
    if relaxation is not None:
        names = {p["name"] for p in layers if "melt" in p}
        check(names and isinstance(relaxation, dict) and relaxation.keys() == names
              and all(isinstance(row, dict) for row in relaxation.values()),
              "supply relaxation for each and only each layer with transition heat")
    for layer in layers:
        if relaxation is not None and "melt" in layer:
            layer["relaxation"] = relaxation[layer["name"]]
        if freeze_shift_K and "melt" in layer:
            layer["freeze"] = [[t-freeze_shift_K, q] for t, q in layer["melt"]]
            layer["initial_J_g"] = 0.
    return dict(**compare(layers, hot, times, step, protocol), assumed_freeze_shift_K=freeze_shift_K)


def sample(record, cards, test, protocol, shift, receipt, activity=None, relaxation=None, *,
           counted=False, pooled=None, rests=None, minimum_gain=None, retain_fraction=None):
    """Propagate each complete balance record, including its own thermal history."""
    coexist = runpy.run_path(str(Path(__file__).with_name("coexist.py")))
    amounts, groups, _ = ex["m"]["mass_feed"](record)
    active = ex["pcm_slots"](test)
    missing = {s["ingredient"]["id"] for s in record["slots"] if (active is None or s["name"] in active)
               and s["ingredient"]["id"] not in cards}
    check(not missing, "missing pure-component cards for recipe ingredient IDs " + ", ".join(sorted(missing)))
    check(pooled is None or counted, "a pooled control requires a counted sample on each route")
    law = None
    if counted:
        joint = runpy.run_path(str(Path(__file__).with_name("joint.py")))
        law = joint["Empirical"](receipt, record, amounts, coexist)
        receipt, draws = law.sample, law.counts
        if pooled is not None:
            check(test.get("front_to_back") is None, "use a single uniform article for both routes")
            other, observations = pooled
            weights, partitions, _ = ex["m"]["mass_feed"](other)
            control = joint["Empirical"](observations, other, weights, coexist)
            joint["match_pool"](record, law, other, control, groups, partitions)
    else:
        draws = coexist["samples"](receipt, record, amounts)
    times, uses = test["times_s"], protocol["cycles"]
    check(type(uses) is int and 1 <= uses <= 20 and 2 <= len(times) <= 500
          and positive(protocol["rest_s"]), "check contact times, cycles and base rest")
    grid = [protocol["rest_s"]]
    if rests is not None:
        check(counted and uses >= 2, "recovery needs counted observations and at least two uses")
        check(isinstance(rests, (list, tuple)) and 1 <= len(rests) <= 64
              and all(map(positive, rests)) and len(set(rests)) == len(rests),
              "supply 1 to 64 distinct positive rest times")
        grid = sorted(rests)
        minimum_gain = 0. if minimum_gain is None else minimum_gain
        retain_fraction = 0. if retain_fraction is None else retain_fraction
        check(nonnegative(minimum_gain) and nonnegative(retain_fraction) and retain_fraction <= 1,
              "require a nonnegative gain and a retained fraction in [0,1]")
    else:
        check(minimum_gain is None and retain_fraction is None, "supply --rest-grid-s with recovery targets")
    cells = test["cells"], protocol["probe"]["cells"]
    check(all(type(n) is int and n > 0 for n in cells), "check article and probe cell counts")
    steps = sum(step_count(times, test["step_s"], rest, protocol["rest_step_s"]) for rest in grid)
    runs = 3 if relaxation is not None else 2
    histories = len(draws) * (2 if pooled is not None else 1)
    work = histories*steps*uses*runs
    check(work*sum(cells) <= 40000000 and histories*uses*len(times)*len(grid) <= 10000
          and (rests is None or work <= 300000),
          "reduce the joint sample or thermal grid")

    if rests is not None:
        def search(recipe, distribution):
            # Material properties and balance selections do not change with the rest.
            prepared = [ex["blend_input"](recipe, cards, test, row, activity)
                        for row in distribution.sample["reports"]]
            schedules = []
            for rest in grid:
                duty = dict(protocol, rest_s=rest)
                ends = {}
                for params, binding in prepared:
                    run = contact_run(params, duty, shift, relaxation)
                    ends[binding["point"]] = [s["contact"][-1] for s in run["sessions"]]
                schedules.append(recovery_score(distribution, rest, ends, minimum_gain, retain_fraction))
            shortest = next((s["rest_s"] for s in schedules if s["meets_targets"]), None)
            return dict(empirical=distribution.summary, schedules=schedules, shortest_sampled_rest_s=shortest)

        result = dict(colour="Estimated", admitted=False, grants=[], base_protocol=protocol,
                      article=test, assumed_freeze_shift_K=shift, relaxation=relaxation, activity=activity,
                      minimum_gain_J_m2=minimum_gain, retain_fraction=retain_fraction,
                      **search(record, law))
        if pooled is not None:
            reference = search(other, control)
            result["pooled_control"] = reference
            for a, b in zip(result["schedules"], reference["schedules"], strict=True):
                a["split_minus_pooled_front_J_m2"] = paired_difference(
                    law, a["by_point_and_use"], b["by_point_and_use"])
        return result

    def evaluate(recipe, selections, distribution):
        reports = {}
        for row in selections["reports"]:
            r = blend(recipe, cards, test, protocol, shift, row, activity, relaxation)
            reports[r["point"]] = r
        return contact_summary(selections, reports, distribution, protocol["cycles"], relaxation is not None)

    result = evaluate(record, receipt, law)
    if pooled is not None:
        reference = evaluate(other, control.sample, control)
        result["pooled_control"] = reference
        result["split_minus_pooled_front_J_m2"] = route_difference(law, result["draws"], reference["draws"])
    return result


def contact_summary(receipt, reports, law, cycles, finite_rate):
    # Keep both witnesses. The range only covers the supplied finite set.
    ranges = []
    for index in range(cycles):
        values = {k: r["sessions"][index]["contact"][-1]["front_J_m2"] for k, r in reports.items()}
        low, high = min(values, key=values.get), max(values, key=values.get)
        ranges.append(dict(session=index+1, min_point=low, min_J_m2=values[low],
                           max_point=high, max_J_m2=values[high]))
    result = dict(colour="Estimated", admitted=False, grants=[], sample_source=receipt["source"],
                  origin=receipt["origin"], finite_sample_front=ranges, draws=reports)
    if finite_rate:
        # Sum the contacts of a single weighing before taking extrema. A
        # different minimizing draw at each use is not one possible history.
        result["paired_totals"] = paired_totals(reports)
    if law is not None:
        result["empirical"] = counted_contacts(law, reports, finite_rate)
    return result


def weighted_history(law, histories):
    totals = {k: fsum(values) for k, values in histories.items()}
    n = len(next(iter(histories.values())))
    return dict(
        mean_by_use=[law.mean({k: v[i] for k, v in histories.items()}) for i in range(n)],
        mean_total=law.mean(totals),
        positive_total_fraction=law.frequency({k: v > 0 for k, v in totals.items()}),
        positive_every_use_fraction=law.frequency({k: all(x > 0 for x in v) for k, v in histories.items()}))


def route_difference(law, split, pooled):
    def ends(reports):
        return {k: [s["contact"][-1] for s in r["sessions"]] for k, r in reports.items()}

    return paired_difference(law, ends(split), ends(pooled))


def paired_difference(law, split, pooled):
    histories = {k: [a["front_J_m2"] - b["front_J_m2"] for a, b in zip(split[k], pooled[k], strict=True)]
                 for k in law.counts}
    return dict(by_point_and_use=histories, **weighted_history(law, histories))


def recovery_score(law, rest, ends, minimum_gain, retain_fraction):
    """Apply both targets to every contact of the same batch before weighting."""
    lengths = {len(rows) for rows in ends.values()}
    check(ends.keys() == law.counts.keys() and len(lengths) == 1 and min(lengths) >= 2,
          "require the same complete reuse schedule for each counted observation")
    by_point, passed = {}, {}
    gains, retained = [], []
    for label, history_rows in ends.items():
        first = float(history_rows[0]["front_J_m2"])
        check(positive(first), "recovery requires positive first-contact heat for each observation")
        contacts = []
        for use, row in enumerate(history_rows, 1):
            heat, gain = float(row["front_J_m2"]), float(row["incremental_front_J_m2"])
            fraction = heat/first
            check(not row["cell_scale_unresolved"] and isfinite(gain) and isfinite(fraction),
                  "need a resolved finite endpoint on every contact")
            gains.append((gain, label, use))
            retained.append((fraction, label, use))
            contacts.append(dict(front_J_m2=heat, incremental_front_J_m2=gain, fraction_of_first=fraction))
        by_point[label] = contacts
        passed[label] = all(c["incremental_front_J_m2"] > minimum_gain
                            and c["fraction_of_first"] >= retain_fraction for c in contacts)
    gain, label, use = min(gains)
    fraction, other, other_use = min(retained)
    return dict(rest_s=rest, by_point_and_use=by_point, minimum_increment_J_m2=gain,
                limiting_point=label, limiting_use=use, minimum_fraction_of_first=fraction,
                fraction_limiting_point=other, fraction_limiting_use=other_use,
                passing_fraction=law.frequency(passed), meets_targets=all(passed.values()))


def counted_contacts(law, reports, finite_rate):
    """Keep a single observation through the whole history, including paired controls."""
    ends = {k: [s["contact"][-1] for s in r["sessions"]] for k, r in reports.items()}
    fields = ["front_J_m2", "incremental_front_J_m2"]
    if finite_rate:
        fields.append("rate_effect_front_J_m2")
    result = dict(law.summary)
    for field in fields:
        histories = {k: [row[field] for row in rows] for k, rows in ends.items()}
        result[field] = weighted_history(law, histories)
    return result


def paired_totals(reports):
    out = {}
    for field in ("front_J_m2", "incremental_front_J_m2", "rate_effect_front_J_m2"):
        values = {k: fsum(s["contact"][-1][field] for s in r["sessions"]) for k, r in reports.items()}
        lo, hi = min(values, key=values.get), max(values, key=values.get)
        out[field] = dict(by_point=values, min_point=lo, max_point=hi, minimum=values[lo], maximum=values[hi])
    return out


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    modes = cli.add_subparsers(dest="mode", required=True)
    modes.add_parser("stack").add_argument("test")
    b = modes.add_parser("blend")
    for name in ("recipe", "cards", "test", "protocol"):
        b.add_argument(name)
    b.add_argument("--freeze-shift-K", required=True, type=float)
    balance = b.add_mutually_exclusive_group()
    balance.add_argument("--weighed", help="Individual weighing report, or - for stdin")
    balance.add_argument("--sample", help="Joint sample of weighing reports, or - for stdin")
    balance.add_argument("--empirical", help="Counted whole-batch observations with their source, or - for stdin")
    b.add_argument("--pooled-control", nargs=2, metavar=("RECIPE", "OBSERVATIONS"),
                   help="Compare against a final mix of the same packages and counted selections")
    b.add_argument("--rest-grid-s", nargs="+", type=float, help="Test each listed rest with --empirical")
    b.add_argument("--minimum-gain-J-m2", type=float, help="Strict lower limit on gain over the sensible control")
    b.add_argument("--retain-fraction", type=float, help="Require at least this fraction of each first contact")
    b.add_argument("--activity")
    b.add_argument("--relaxation", help="JSON by layer with melt_s, freeze_s and source")
    args = cli.parse_args()
    try:
        if args.mode == "stack":
            result = compare(**read(args.test))
        elif args.empirical is not None:
            result = sample(read(args.recipe), read(args.cards), read(args.test), read(args.protocol),
                            args.freeze_shift_K, read_observations(args.empirical), read_optional(args.activity),
                            read_optional(args.relaxation), counted=True,
                            pooled=tuple(map(read, args.pooled_control)) if args.pooled_control else None,
                            rests=args.rest_grid_s, minimum_gain=args.minimum_gain_J_m2,
                            retain_fraction=args.retain_fraction)
        else:
            check(args.pooled_control is None, "use --pooled-control with --empirical")
            check(args.rest_grid_s is None and args.minimum_gain_J_m2 is None and args.retain_fraction is None,
                  "use --empirical for a recovery search")
            run = sample if args.sample is not None else blend
            selection = args.sample if args.sample is not None else args.weighed
            result = run(read(args.recipe), read(args.cards), read(args.test), read(args.protocol),
                         args.freeze_shift_K, read_observations(selection), read_optional(args.activity),
                         read_optional(args.relaxation))
        print(json.dumps(result, allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, IndexError, AttributeError, ValueError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(err), admitted=False, grants=[],
                              repair="Supply a matched weighing, loaded thermal properties, phase histories "
                                     "and contact and rest boundary conditions.")))
        raise SystemExit(2) from err


if __name__ == "__main__":
    main()
