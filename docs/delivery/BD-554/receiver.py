"""Read the retained receiver in native foam recharge records. No thermal solve here."""
from fractions import Fraction
from math import exp, fsum, isclose, isfinite

ARTICLES = ("recipe", "weighed-article", "counted-article")
FIXED = {"fchem." + name + "-coupled-recharge.v1": name for name in ARTICLES}
FINITE = {"fchem." + name + "-finite-bath-recharge.v1": name for name in ARTICLES}
KIND = FIXED | FINITE
SCOPE = ("each observation is an independent article and receiver run from the same declared receiver initial "
         "condition; receivers are not pooled across observations")
CONTRACT = ("specimen sensible change + receiver sensible change = released crystallization heat; "
            "receiver exchange is internal")
FIELDS = {"bath_temperature_k", "bath_temperature_change_k", "bath_sensible_energy_change_j",
          "bath_energy_residual_j", "joint_energy_residual_j"}
MEANS = {"receiver_temperature": ("K", "bath_temperature_k"),
         "receiver_sensible_energy_change": ("J", "bath_sensible_energy_change_j")}


def matches(report):
    """Check the native tag against the location and kind of the cooling record."""
    if not isinstance(report, dict):
        return False
    tag = report.get("schema")
    if not isinstance(tag, str) or tag not in KIND:
        return False
    finite = tag in FINITE
    if KIND[tag] == "counted-article":
        rows = report.get("observations")
        expected = FINITE if finite else FIXED
        return (isinstance(rows, list) and 1 <= len(rows) <= 64 and "finite_bath" not in report and "coupled" not in report
                and (report.get("receiver_scope") == SCOPE if finite else "receiver_scope" not in report)
                and all(isinstance(r, dict) and isinstance(r.get("report"), dict)
                        and expected.get(r["report"].get("schema")) == "weighed-article"
                        and matches(r["report"]) for r in rows))
    recipe = KIND[tag] == "recipe"
    if ("observations" in report or "receiver_scope" in report or ("thermal_inventory" in report) != recipe
            or ("selected_inventory" in report) == recipe):
        return False
    if not finite:
        return "finite_bath" not in report and isinstance(report.get("coupled"), dict)
    inner = report.get("finite_bath")
    return ("coupled" not in report and isinstance(inner, dict)
            and inner.get("schema") == "fchem.finite-bath-recharge.v1" and inner.get("ok") is True
            and inner.get("admitted") is False and inner.get("grants") == [] and inner.get("model_status") == "Estimated"
            and inner.get("energy_contract") == CONTRACT and isinstance(inner.get("coupled"), dict))


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def named(text):
    return isinstance(text, str) and bool(text.strip())


def real(x):
    return type(x) in (int, float) and isfinite(x)


def numeric(x):
    # Same as pcm_coupled::number, including rounding the operands before division.
    return float(x.numerator) / float(x.denominator)


def point(row, unit, interval, *, zero=False):
    lo, hi = interval(row, unit)
    require(lo == hi and (lo >= 0 if zero else lo > 0) and named(row["source"])
            and row["input_kind"] in ("illustrative", "measurement", "specification", "derived"),
            "expected a sourced receiver or contact point in " + unit)
    return lo


def diagnostics(current, prior, controls):
    counters = ("work_evaluations", "attempted_steps", "accepted_substeps")
    work, attempts, accepted = (current[k] for k in counters)
    require(all(type(current[k]) is int and current[k] > prior.get(k, 0) for k in counters)
            and accepted % 2 == 0 and accepted <= 2*attempts and attempts <= work <= controls["maximum_work"],
            "inconsistent receiver work across contact stages")
    for field, limit in (("maximum_accepted_local_temperature_error_k", "temperature_tolerance_k"),
                         ("maximum_accepted_local_fraction_error", "fraction_tolerance"),
                         ("maximum_latent_solve_residual_j", "energy_tolerance_j"),
                         ("maximum_absolute_energy_residual_j", "energy_tolerance_j")):
        require(real(current[field]) and prior.get(field, 0) <= current[field] <= controls[limit],
                "inconsistent cumulative numerical diagnostics")


def check_liquid(trace, classes, tolerance):
    """Use the reported pending fraction. It need not equal the growing population."""
    require(len(trace["classes"]) == len(classes), "incomplete receiver crystallization classes")
    remaining, fractions = [], []
    for row in trace["classes"]:
        full, weight, growth = classes[row["name"]]
        solid, liquid = row["crystallized_fraction"], row["uncrystallized_fraction"]
        pending, growing = row["nucleated_uncrystallized_fraction"], row["nucleated_growing_fraction"]
        survival = row["survival"]
        clock = row["effective_growth_time_s"]
        require(all(real(x) and 0 <= x <= 1 for x in (survival, solid, liquid))
                and real(pending) and real(growing) and 0 <= pending <= growing <= 1 + 2**-46
                and growing <= 1-survival + 1e-10 and liquid == min(1., survival + pending)
                and abs(solid + survival + pending - 1) <= max(tolerance, 2**-50)
                and ((growth == "instantaneous" and clock is None and growing == 0)
                     or (growth == "linear" and real(clock) and clock >= 0)),
                "inconsistent liquid or growing fraction")
        for key, value in (("full", full), ("released", full*solid), ("remaining", full*liquid)):
            reported = row[key+"_crystallization_energy_j"]
            require(real(reported) and reported == value, "inconsistent receiver class energy")
        remaining.append(full*liquid)
        fractions.append(weight*liquid)
    for key, values in (("remaining_crystallization_energy_j", remaining),
                        ("uncrystallized_energy_fraction", fractions)):
        require(real(trace[key]) and isclose(trace[key], fsum(values), rel_tol=1e-12),
                "inconsistent remaining crystallization inventory")


def contacts(finite, m):
    """Expose the specimen trace without inventing a prescribed temperature for the contact."""
    interval = m["interval"]
    bath, coupled = finite["bath"], finite["coupled"]
    body, controls = coupled["thermal_body"], coupled["controls"]
    lo, hi = interval(bath["temperature_domain"], "K")
    low, high = interval(body["temperature_domain"], "K")
    initial = point(bath["initial_temperature"], "K", interval)
    require(named(bath["declaration"]) and 0 < lo <= initial <= hi and low <= initial <= high,
            "check the receiver declaration and initial temperature in both domains")
    cb = numeric(point(bath["heat_capacity"], "J/K", interval))
    cs = numeric(interval(body["sensible_heat_capacity"]["quantity"], "J/K")[0])
    start = numeric(interval(body["initial_temperature"]["quantity"], "K")[0])
    t0 = numeric(initial)
    tolerance, budget = controls["energy_tolerance_j"], controls["maximum_work"]
    require(coupled["kind"] == "coupled_pcm_recharge" and cs > 0 and type(budget) is int and 0 < budget <= 20_000_000
            and all(real(controls[k]) and controls[k] > 0 for k in
                    ("maximum_step_s", "minimum_step_s", "temperature_tolerance_k", "fraction_tolerance",
                     "energy_tolerance_j")) and controls["minimum_step_s"] <= controls["maximum_step_s"]
            and controls["fraction_tolerance"] <= 1, "invalid receiver controls or specimen capacity")
    classes = {c["name"]: (numeric(m["rational"](c["full_crystallization_energy_j"])),
                            numeric(m["rational"](c["crystallization_energy_share"])), c["growth"])
               for c in coupled["classes"]}
    stages = coupled["stages"]
    require(isinstance(stages, list) and 1 <= len(stages) <= 64 and len({s["label"] for s in stages}) == len(stages),
            "expected 1 to 64 distinct contact stages")
    prior, previous, boundary, released = {}, 0., 0., 0.
    difference = start - t0
    for stage in stages:
        require(stage.keys() == FIELDS | {"label", "duration", "conductance", "specimen"}
                and named(stage["label"]) and all(real(stage[k]) for k in FIELDS), "invalid finite contact stage")
        duration = point(stage["duration"], "s", interval)
        g = point(stage["conductance"], "W/K", interval, zero=True)
        trace = stage["specimen"]
        require(not trace.keys() & (FIELDS | {"label", "conductance", "duration", "bath_temperature", "receiver"}),
                "mixed contact and specimen histories")
        diagnostics(trace["numerical_diagnostics"], prior, controls)
        prior = trace["numerical_diagnostics"]
        check_liquid(trace, classes, controls["fraction_tolerance"])
        delta, energy = stage["bath_temperature_change_k"], stage["bath_sensible_energy_change_j"]
        ts, tb = trace["temperature_k"], stage["bath_temperature_k"]
        qs, new = trace["boundary_heat_into_specimen_j"], trace["released_crystallization_energy_j"]
        require(all(real(x) for x in (ts, qs, new)) and numeric(lo-initial) <= delta <= numeric(hi-initial)
                and tb == t0 + delta and energy == cb*delta, "inconsistent receiver temperature or sensible change")
        # Independently match all three cumulative residuals to the rounded native terms.
        sensible = cs*(ts-start)
        require(trace["sensible_energy_change_j"] == sensible, "different specimen sensible change")
        for residual, expected in ((trace["energy_residual_j"], sensible-new-qs),
                                   (stage["bath_energy_residual_j"], energy+qs),
                                   (stage["joint_energy_residual_j"], sensible+energy-new)):
            require(real(residual) and residual == expected
                    and abs(residual) <= prior["maximum_absolute_energy_residual_j"],
                    "inconsistent specimen, receiver or joint energy residual")
        if g == 0:
            require(delta == previous and qs == boundary, "heat crossed a disconnected contact")
        # D = Ts-Tb decays exponentially. Every increment of crystallization heat
        # contributes between its fully decayed and undiminished rise to D.
        decay = exp(-numeric(g)*numeric(duration)*(1/cs+1/cb))
        rise = (new-released)/cs
        slack = 1e-8 + 2*tolerance*(1/cs+1/cb)
        require((difference+rise)*decay-slack <= ts-tb <= difference*decay+rise+slack,
                "temperature difference inconsistent with contact duration, conductance or release")
        difference, previous, boundary, released = ts-tb, delta, qs, new
        receiver = {k: stage[k] for k in FIELDS}
        receiver.update(label=stage["label"], elapsed_s=trace["elapsed_s"], bath=bath,
                        boundary_heat_into_specimen_j=qs, detached_before_heating=True)
        yield dict(trace, label=stage["label"], duration={"quantity": stage["duration"]},
                   conductance=stage["conductance"], receiver=receiver)


def view(report, m):
    """Keep the native value intact for hashing. Make a common specimen view for heating."""
    require(matches(report), "expected a complete prescribed or finite receiver recharge report")
    tag = report["schema"]
    finite = tag in FINITE
    if KIND[tag] == "counted-article":
        rows = report["observations"]
        require(all((s.keys() & MEANS.keys()) == (MEANS.keys() if finite else set()) for s in report["stage_means"]),
                "mixed or incomplete receiver means")
        return dict(report, observations=[dict(r, report=view(r["report"], m)) for r in rows])
    if not finite:
        require(all(not (s.keys() & (FIELDS | {"specimen", "receiver"})) for s in report["coupled"]["stages"]),
                "unexpected finite receiver in a prescribed bath")
        return report
    native = report["finite_bath"]
    return dict(report, coupled=dict(native["coupled"], stages=list(contacts(native, m))))


def check_means(mean, rows, count, traces):
    """Receiver energy is signed. Demand outward containment even near cancellation."""
    for field, (unit, key) in MEANS.items():
        span = mean[field]
        lo, hi = span["lo"], span["hi"]
        terms = [r["count"]*Fraction(s["receiver"][key]) for r, s in zip(rows, traces, strict=True)]
        value = sum(terms)/count
        scale = float(sum(map(abs, terms))/count)
        require(span["unit"] == unit and real(lo) and real(hi) and lo <= value <= hi
                and hi-lo <= 1e-10*scale+1e-12, "inconsistent counted receiver mean")
