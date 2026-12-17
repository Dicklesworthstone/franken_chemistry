"""Isooctane, methanol and o-xylene. Hide all coexisting phase responses during prediction."""
from decimal import Decimal
from hashlib import sha256
from math import log
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_challenge as challenge
from solvent_bath import nap, parameters, trial
from solvent_blend import source
from solvent_challenge import ISO, identities, inventory
from solvent_score import locked
from thermal_activity import _binary_vapor_liquid, _solute_models, liquid_tie_line
from thermal_estimates import DomainError, R, check, report
from thermal_flash import excludes_equilibrium, liquid_flash, potential_bands
from thermal_layers import liquid_layer_test

DOI = "10.1016/j.fluid.2013.10.048"
SOURCE = "8772a906b8196829d5fcedd69dbd9706a0972db5197ab4c668028272e78aff17"
LLE = "515d115c4e542edf750c21556dae148d2d84865f681a414c9613a7a6e9c3d7f9"
RELATIVE = "44a55bb3b8c2fc64eb4577c82a7ccc39d47a3e32a3cf588797ae10c15aea9b6f"
METHANOL, XYLENE = "methanol", "o-xylene"
CYCLO, TOLUENE = "cyclohexane", "toluene"
ARMS = ("original", "dortmund", "lle")
BATHS = {2: (298.15, 8), 3: (283.15, 5)}
CONTRAST = {1: (298.15, 7)}
INPUTS = "440426c37dc52fcbab52fe0a21212e92e765e00e1c67e26d7b78ebdfe807c435"
FORECAST = "f42ec4217716a0c2b805798c8e1fc0f8fdc5ed4702e81b1d671889ac63e3af50"
OTHER_INPUTS = "52ed65f4ac76d949a0cc4e5dcbfb27a42be41524e98a9e640ca2c557fb1dcfd9"
OTHER_FORECAST = "d663d3fbaf39b6f2f158882a2842a824236934af560ac01871390ff0d0df516f"


def tables():
    """Original UNIFAC size and area parameters with the separate LLE interaction table."""
    params = parameters(branched=True)
    raw = Path("quarantine/lle.tsv").read_bytes()
    check(sha256(raw).hexdigest() == LLE, "LLE parameter digest mismatch")
    # In the LLE tables 6 is 1-propanol, not the Original methanol group.
    interactions = {k: {} for k in ("1", "3", "4", "5")}
    for line in raw.decode("ascii").splitlines():
        i, j, v = line.split("\t")
        if i in interactions and j in interactions:
            check(i != j and j not in interactions[i], "duplicate LLE interaction")
            interactions[i][j] = float(v)
    check(all(row.keys() == interactions.keys()-{i} for i, row in interactions.items()),
          "incomplete LLE interactions")
    groups = params["original"]["subgroups"]
    params["lle"] = dict(subgroups={k: groups[k] for k in ("CH3", "CH2", "CH", "C", "ACH", "AC", "ACCH3", "OH")},
                         interaction_K=interactions)
    return params


def datasets(doc):
    ids = identities(doc)
    check([ids[k] for k in (1, 2, 3, 4, 5)] == [key+"-UHFFFAOYSA-N" for key in
          ("OKKJLVBELUTLKV", "YXFVVABEGXRONW", "XDTMQSROBMDMFD", "CTQNGGLPUBDAKN", "NHTMVDHEPJAVLT")]
          and len(ids) == len(doc["Compound"]),
          "wrong solvent identities")
    groups = {}
    for g in doc["PureOrMixtureData"]:
        n = g["nPureOrMixtureDataNumber"]
        if n not in (1, 2, 3, 5, 6):
            continue
        panels = CONTRAST if n == 1 else BATHS
        aromatic, alkane = (2, 3) if n == 1 else (4, 5)
        ternary = n in panels
        check(n not in groups and trial.ids(g) == ((1, aromatic, alkane) if ternary else (1, 5)),
              "wrong or duplicate mixture")
        var, = g["Variable"]
        key = var["VariableID"]
        if ternary:
            check(key["RegNum"]["nOrgNum"] == alkane and key["VariableType"]["eComponentComposition"] == "Mole fraction"
                  and var["VarPhaseID"]["eVarPhase"] == "Liquid mixture 2", "wrong conditioning variable")
            fields = [(2, aromatic), (1, aromatic), (1, alkane)]
            conditions = [("eTemperature", "Temperature, K", panels[n][0])]
        else:
            check(key["VariableType"]["eTemperature"] == "Temperature, K", "wrong binary temperature scale")
            fields = [(2 if n == 5 else 1, 5)]
            conditions = []
        conditions.append(("ePressure", "Pressure, kPa", 101.3))
        for c, (kind, unit, value) in zip(g["Constraint"], conditions, strict=True):
            check(c["ConstraintID"]["ConstraintType"][kind] == unit and float(c["nConstraintValue"]) == value,
                  "wrong liquid equilibrium bath")
        for i, (p, (phase, species)) in enumerate(zip(g["Property"], fields, strict=True), 1):
            prop = p["Property-MethodID"]
            method = prop["PropertyGroup"]["CompositionAtPhaseEquilibrium"]
            check(p["nPropNumber"] == i and prop["RegNum"]["nOrgNum"] == species
                  and p["PropPhaseID"]["ePropPhase"] == f"Liquid mixture {phase}"
                  and method["ePropName"] == "Mole fraction" and method["eMethodName"] == "Chromatography",
                  "different species, layer or measurement")
            if ternary:
                u = p["CombinedUncertainty"]
                check(u["nCombUncertLevOfConfid"] == 95 and u["nCombUncertAssessNum"] == 1,
                      "different uncertainty convention")
        rows = []
        for row in g["NumValues"]:
            v, = row["VariableValue"]
            check(v["nVarNumber"] == var["nVarNumber"], "variable index mismatch")
            rows.append((float(v["nVarValue"]), row))
        if ternary:
            check(len(rows) == panels[n][1] and all(0 < z < 1 for z, _ in rows), "missing tie line")
        else:
            check(sorted(t for t, _ in rows) == [283.15, 298.15], "wrong binary temperatures")
        groups[n] = rows
    check(groups.keys() == {1, 2, 3, 5, 6}, "missing phase panel")
    return groups


def project(doc, *, contrast=False):
    groups = datasets(doc)
    if contrast:
        return dict(baths=[dict(T_K=t, x_cyclo=[x for x, _ in groups[n]]) for n, (t, _) in CONTRAST.items()],
                    pressure_Pa=101300, parameters=tables(), contrast=True)
    return dict(baths=[dict(T_K=t, x_iso=[x for x, _ in groups[n]]) for n, (t, _) in BATHS.items()],
                pressure_Pa=101300, parameters=tables())


def counts(model, *, contrast=False):
    base = inventory(model)
    methanol = base[METHANOL]
    if contrast:
        return {METHANOL: methanol, CYCLO: {"CY-CH2" if model == "dortmund" else "CH2": 6},
                TOLUENE: {"ACH": 5, "ACCH3": 1}}
    return {METHANOL: methanol, ISO: base[ISO], XYLENE: {"ACH": 4, "ACCH3": 2}}


def binary(t, params, assignments):
    keys = [ISO, METHANOL]
    at, bulk = _solute_models(keys, {k: assignments[k] for k in keys}, params)
    groups, profile = at(t), bulk.at(t)
    for feed in (.5, .25, .75, .1, .9):
        _, phases = _binary_vapor_liquid(feed, groups, profile, t)
        if len(phases) == 2:
            return dict(x_iso=[round(z, 10) for z, _ in phases])
    return dict(refusal="no binary separation resolved")


def predict(inputs):
    result = {}
    contrast = inputs.get("contrast", False)
    alkane, aromatic = (CYCLO, TOLUENE) if contrast else (ISO, XYLENE)
    for arm in ARMS:
        params = inputs["parameters"][arm]
        assignments = counts(arm, contrast=contrast)
        series = []
        for bath in inputs["baths"]:
            t = bath["T_K"]
            ties = []
            for x in bath["x_cyclo" if contrast else "x_iso"]:
                try:
                    out = liquid_tie_line(list(assignments), inputs["pressure_Pa"], t, alkane, x, "lower",
                                          assignments, params)
                    values = (out["lower"][aromatic], out["upper"][aromatic], out["upper"][alkane])
                    ties.append(dict(x=[round(v, 10) for v in values]))
                except DomainError as error:
                    ties.append(dict(refusal=error.detail["cause"]))
            panel = dict(T_K=t, ties=ties)
            if not contrast:
                try:
                    panel["binary"] = binary(t, params, assignments)
                except DomainError as error:
                    panel["binary"] = dict(refusal=error.detail["cause"])
            series.append(panel)
        result[arm] = series
    if contrast:
        return report(predictions=result, basis="One measured cyclohexane fraction in liquid 2, assumed lower. "
                      "Predict toluene in 2, toluene in 1 and cyclohexane in 1.")
    return report(predictions=result, basis="One measured isooctane fraction in liquid 2, assumed lower. "
                  "Predict o-xylene in 2, o-xylene in 1 and isooctane in 1. Binary control orders low to high. "
                  "Ideal liquids have no distinct equilibrium layers.")


def reading(row, n):
    items = {r["nPropNumber"]: r for r in row["PropertyValue"]}
    check(len(row["PropertyValue"]) == n and items.keys() == set(range(1, n+1)), "missing or duplicate property")
    values, widths = [], []
    for k in range(1, n+1):
        prop = items[k]
        value = Decimal(prop["nPropValue"])
        check(0 <= value <= 1, "invalid phase composition")
        values.append(value)
        u = prop.get("CombinedUncertainty")
        if u is None:
            widths.append(None)
        else:
            width = Decimal(u["nCombExpandUncertValue"])
            check(u["nCombUncertAssessNum"] == 1 and 0 < width <= 1, "invalid expanded uncertainty")
            widths.append(width)
    return values, widths


def observations(doc):
    groups = datasets(doc)
    binary = {t: tuple(reading(dict(groups[n])[t], 1)[0][0] for n in (5, 6)) for t, _ in BATHS.values()}
    result = {}
    for n, (t, _) in (BATHS | CONTRAST).items():
        rows = []
        for u, record in groups[n]:
            values, widths = reading(record, 3)
            x, y, v = values
            z = Decimal(str(u))
            check(z < v and z+x < 1 and v+y < 1 and (x == 0) == (y == 0), "inconsistent liquid branches")
            if x == 0:
                check(n in BATHS and (z, v) == binary[t], "binary endpoints disagree")
            rows.append((z, values, widths))
        check(sum(row[1][0] == 0 for row in rows) == int(n in BATHS), "unexpected endpoint count")
        result[n] = rows
    return result, binary


TOL = Decimal(".05")


def metrics(rows):
    errors = []
    hits = band_hits = bands = covered_bands = 0
    for (_, values, widths), point in rows:
        bands += sum(w is not None for w in widths)
        if "refusal" in point:
            continue
        error = [abs(Decimal(str(x))-v) for x, v in zip(point["x"], values, strict=True)]
        hits += max(error) <= TOL
        errors.extend(error)
        for e, width in zip(error, widths, strict=True):
            if width is not None:
                covered_bands += 1
                band_hits += e <= width
    covered = len(errors)//3
    return dict(n=len(rows), covered=covered, refused=len(rows)-covered, all_three_within_0_05=hits,
                covered_mae=float(mean(errors)) if errors else None,
                reported_bands=bands, covered_bands=covered_bands, in_band=band_hits)


def summarize(panels, observed, forecasts, binary=None):
    records = {}
    for model in ARMS:
        records[model] = {}
        for n, p in zip(panels, forecasts[model], strict=True):
            check(p["T_K"] == panels[n][0], "different temperature")
            records[model][n] = list(zip(observed[n], p["ties"], strict=True))
    common = {(n, i) for n in panels for i in range(len(observed[n]))
              if all("x" in records[m][n][i][1] for m in ARMS)}
    results = {}
    for model, series in records.items():
        all_rows = [row for rows in series.values() for row in rows]
        result = dict(metrics(all_rows), panels={str(n): metrics(rows) for n, rows in series.items()},
                      shared=metrics([series[n][i] for n, i in sorted(common)]))
        if binary is not None:
            result["interior"] = metrics([row for row in all_rows if row[0][1][0] > 0])
            control = []
            for panel in forecasts[model]:
                p = panel["binary"]
                if "x_iso" in p:
                    control.extend(abs(Decimal(str(x))-y) for x, y in
                                   zip(p["x_iso"], binary[panel["T_K"]], strict=True))
            result["binary"] = dict(n=2*len(binary), covered=len(control), within_0_05=sum(e <= TOL for e in control),
                                    mae=float(mean(control)) if control else None)
        results[model] = result
    primary = results["lle"]
    primary["passed"] = (primary["covered"] == primary["n"]
                         and primary["all_three_within_0_05"] >= (11 if binary is not None else 6)
                         and bool(common) and all(primary["shared"]["covered_mae"] < results[m]["shared"]["covered_mae"]
                                                  for m in ("original", "dortmund")))
    return results


def score():
    doc = nap.paper(DOI, SOURCE)
    primary = locked(predict(locked(project(doc), INPUTS)), FORECAST)
    secondary = locked(predict(locked(project(doc, contrast=True), OTHER_INPUTS)), OTHER_FORECAST)
    obs, binary = observations(doc)
    return report(source=DOI, source_sha256=SOURCE, primary_sha256=FORECAST, secondary_sha256=OTHER_FORECAST,
                  isooctane=summarize(BATHS, obs, primary["predictions"], binary),
                  cyclohexane=summarize(CONTRAST, obs, secondary["predictions"]),
                  basis="All registered rows, including two binary duplicates in isooctane. Each hit requires "
                        "all three mole fractions. Bands count only properties with reported widths. "
                        "Refusals miss, errors on returned rows only. A zero shared count gives no comparison. "
                        "One measured coordinate supplied. Local masking without independent custody or training exclusion.")


def midpoint_feed(row, names):
    """Reconstitute equal moles of the observed liquids. Never an independent input."""
    u, (x, y, v), _ = row
    a, b = (x+y)/2, (u+v)/2
    return {k: float(n) for k, n in zip(names, (a, b, 1-a-b), strict=True) if n}


def flash_scores(rows, t, pressure, arm, params, *, contrast=False):
    names = [TOLUENE, CYCLO, METHANOL] if contrast else [XYLENE, ISO, METHANOL]
    inventory = counts(arm, contrast=contrast)
    errors, shares = [], []
    one = refused = hits = 0
    for row in rows:
        feed = midpoint_feed(row, names)
        try:
            state = liquid_flash(feed, pressure, t, counts={k: inventory[k] for k in feed}, parameters=params)
        except DomainError:
            refused += 1
            continue
        if len(state["liquids"]) == 1:
            one += 1
            continue
        phases = sorted(state["liquids"], key=lambda p: p["mole_fractions"][names[1]])
        u, (x, y, v), _ = row
        observed = [(x, u, 1-x-u), (y, v, 1-y-v)]
        residuals = [abs(Decimal(str(p["mole_fractions"].get(k, 0)))-value)
                     for p, target in zip(phases, observed, strict=True)
                     for k, value in zip(names, target, strict=True)]
        errors.extend(residuals)
        hits += max(residuals) <= TOL
        shares.append(abs(phases[0]["mole_share"]-.5))
    return dict(n=len(rows), splits=len(shares), one_liquid=one, refused=refused, all_six_within_0_05=hits,
                split_mae=float(mean(errors)) if errors else None, share_mae=mean(shares) if shares else None)


def partition(rows, t, arm, params, *, contrast=False):
    """Residual invariant to adding any extensive term in the two solvent amounts alone."""
    names = [TOLUENE, CYCLO, METHANOL] if contrast else [XYLENE, ISO, METHANOL]
    at, _ = _solute_models(names, counts(arm, contrast=contrast), params)
    groups = at(t)

    def potentials(z, b):
        check(z > 0 and b > 0 and z+b < 1, "invalid measured liquid layer")
        f = [float(z), float(b), float(1-z-b)]
        return [log(x)+g for x, g in zip(f, groups.log_gamma(f, t), strict=True)]

    def bracket(z, b, width, target):
        check(width is not None and z >= width, "missing or invalid aromatic concentration band")
        # At zero the aromatic chemical potential tends to minus infinity.
        lower = potentials(z-width, b)[0] if z > width else float("-inf")
        upper = potentials(z+width, b)[0]
        return min(lower, upper) <= target <= max(lower, upper)

    gaps = []
    vary_lower = vary_upper = 0
    for u, (x, y, v), (dx, dy, _) in rows:
        if not x:
            continue
        lo, hi = potentials(x, u), potentials(y, v)
        gaps.append([R*t*abs(a-b) for a, b in zip(lo, hi, strict=True)])
        vary_lower += bracket(x, u, dx, hi[0])
        vary_upper += bracket(y, v, dy, lo[0])
    return dict(interior=len(gaps), mean_abs_gap_J_mol=dict(zip(names, map(mean, zip(*gaps, strict=True)), strict=True)),
                aromatic_equality_bracketed_vary_lower=vary_lower, aromatic_equality_bracketed_vary_upper=vary_upper)


def diagnostic():
    doc = nap.paper(DOI, SOURCE)
    inputs = locked(project(doc), INPUTS)
    locked(project(doc, contrast=True), OTHER_INPUTS)
    obs, _ = observations(doc)
    result = {}
    for n, (t, _) in (BATHS | CONTRAST).items():
        panel = result[str(n)] = {}
        for arm in ARMS:
            params = inputs["parameters"][arm]
            panel[arm] = dict(flash=flash_scores(obs[n], t, inputs["pressure_Pa"], arm, params, contrast=n == 1),
                              partition=partition(obs[n], t, arm, params, contrast=n == 1))
    return report(source=DOI, source_sha256=SOURCE, panels=result,
                  basis="Exposed diagnostic. Equal-mole feeds use both measured layers. Split errors use all "
                        "six fractions. Potential gaps use nominal interior compositions. Each aromatic interval "
                        "is varied separately with alkane fractions fixed. A bracket is an existence test only.")


def consistency():
    """Test all three potentials simultaneously without selecting a tie-line root."""
    doc = nap.paper(DOI, SOURCE)
    inputs = locked(project(doc), INPUTS)
    locked(project(doc, contrast=True), OTHER_INPUTS)
    obs, _ = observations(doc)
    result = {}
    for n, (t, _) in (BATHS | CONTRAST).items():
        panel = result[str(n)] = {}
        names = [TOLUENE, CYCLO, METHANOL] if n == 1 else [XYLENE, ISO, METHANOL]
        for arm in ARMS:
            at, _ = _solute_models(names, counts(arm, contrast=n == 1), inputs["parameters"][arm])
            bounds = potential_bands(at(t), t)
            excluded, unresolved = [], []
            for i, (u, (x, y, v), (dx, dy, _)) in enumerate(obs[n], 1):
                if not x:
                    continue
                check(dx is not None and dy is not None, "missing aromatic uncertainty")
                left = (float(max(0, x-dx)), float(x+dx), float(u))
                right = (float(max(0, y-dy)), float(y+dy), float(v))
                if excludes_equilibrium(bounds, left, right):
                    excluded.append(i)
                else:
                    unresolved.append(i)
            panel[arm] = dict(interior=len(excluded)+len(unresolved), excluded_rows=excluded,
                              unresolved_rows=unresolved)
    return report(source=DOI, source_sha256=SOURCE, panels=result,
                  basis="Exposed diagnostic on nonbinary rows, one-based within each source panel. "
                        "Vary both aromatic fractions within their expanded bands, hold alkane fractions fixed. "
                        "Every excluded box separates at least one log activity. Numerical bounds, no claim "
                        "about unreported errors. A surviving box does not establish coexistence.")


def publication_scales(lines):
    # Table numbers differ from ThermoML panel numbers. In the paper,
    # the alkane-rich phase comes first, with alkane then aromatic.
    result = {}
    for line, (table, panel) in zip(lines, ((1, 1), (3, 3), (4, 2)), strict=True):
        key, *values = line.split("\t")
        widths = list(map(Decimal, values))
        check(key == str(table) and len(widths) == 4 and all(0 < v < 1 for v in widths),
              "invalid uncertainty table or composition scale")
        result[panel] = widths
    return result


def layer_ranges(row, scales, multiplier, alkane, aromatic):
    u, (x, y, v), _ = row
    dv, dy, du, dx = scales

    def span(value, scale):
        delta = multiplier*value*scale
        return [float(value-delta), float(value+delta)]

    return [{alkane: span(u, du), aromatic: span(x, dx)},
            {alkane: span(v, dv), aromatic: span(y, dy)}]


def uncertainty():
    """Vary all four coordinates together using the authors' table notes."""
    doc = nap.paper(DOI, SOURCE)
    inputs = locked(project(doc), INPUTS)
    locked(project(doc, contrast=True), OTHER_INPUTS)
    scales = publication_scales(source("dechambre-ur.tsv", RELATIVE))
    obs, _ = observations(doc)
    result = {}
    for n, (t, _) in (CONTRAST | BATHS).items():
        panel = result[str(n)] = {}
        alkane, aromatic = (CYCLO, TOLUENE) if n == 1 else (ISO, XYLENE)
        for arm in ARMS:
            params = inputs["parameters"][arm]
            assignments = counts(arm, contrast=n == 1)
            series = panel[arm] = {}
            for factor in (1, 2):
                excluded, unresolved = [], []
                gaps = {k: [] for k in assignments}
                for i, row in enumerate(obs[n], 1):
                    if not row[1][0]:
                        continue
                    layers = layer_ranges(row, scales[n], factor, alkane, aromatic)
                    out = liquid_layer_test(layers, METHANOL, inputs["pressure_Pa"], t, assignments, params)
                    (excluded if out["status"] == "excluded" else unresolved).append(i)
                    for k, value in out["gap_floor_J_mol"].items():
                        if value > 0:
                            gaps[k].append((i, value))
                series[str(factor)] = dict(excluded_rows=excluded, unresolved_rows=unresolved,
                    by_species={k: dict(separated_rows=[i for i, _ in rows],
                                         largest_floor_J_mol=int(max((v for _, v in rows), default=0)))
                                for k, rows in gaps.items()})
    return report(source=DOI, source_sha256=SOURCE, scales_sha256=RELATIVE, panels=result,
                  basis="Exposed sensitivity at nominal T,P. One and two times the paper's average relative "
                        "uncertainties on both measured fractions in both layers. No confidence level. "
                        "One-based source rows excluding two binary repeats. Numerical gap floors rounded "
                        "down to J/mol. A zero floor or unresolved box does not imply equilibrium.")


def transfer():
    """Keep the previous crystal and volume assumptions and change only the liquid table."""
    doc = nap.paper(challenge.DOI, challenge.TARGET)
    inputs = locked(challenge.project(doc), challenge.INPUTS)
    inputs["parameters"]["lle"] = tables()["lle"]
    observed = challenge.observations(doc)[METHANOL]
    result = {}
    for ref in (True, False):
        for split in (False, True):
            contacts = []
            points = challenge.panel(inputs, METHANOL, "lle", ref, mean(inputs["solute_v"]),
                                     split=split, contacts=contacts)
            rows = list(zip(observed, points, strict=True))
            stats = challenge.metrics(rows)
            if contacts:
                check(all(max(x)-min(x) < 1e-9 for x in zip(*contacts, strict=True)), "different tie lines")
                stats["shape"] = challenge.shape_test([r for r, p in rows if p.get("phase_count") == 2])
            result[("one" if ref else "pure")+("_split" if split else "")] = stats
    return report(source=challenge.DOI, source_sha256=challenge.TARGET, lle_sha256=LLE, scores=result,
                  unstable_with_solute=challenge.solvent_exchange(inputs, "lle", observed),
                  basis="Exposed methanol diagnostic only. Identical inputs except LLE group assignment and "
                        "interactions. Overall concentration for split states. Unknown experimental phase identity.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode in ("project", "contrast"):
        result = project(nap.paper(DOI, SOURCE), contrast=mode == "contrast")
    elif mode == "predict":
        result = predict(trial.melt_window.document(sys.stdin))
    elif mode == "score":
        result = score()
    elif mode == "diagnostic":
        result = diagnostic()
    elif mode == "consistency":
        result = consistency()
    elif mode == "uncertainty":
        result = uncertainty()
    elif mode == "transfer":
        result = transfer()
    else:
        raise SystemExit("expected project, contrast, predict, score, diagnostic, consistency, uncertainty or transfer")
    sys.stdout.buffer.write(trial.encode(result))
