"""Exposed C36 common-bath challenge. All numerical predictions are conditional, never grants."""

import argparse
import json
import sys
from decimal import Decimal
from fractions import Fraction as F
from functools import lru_cache
from hashlib import sha256
from itertools import pairwise, product
from math import exp, fsum, isfinite, log, pi
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(1, str(HERE.parents[1] / "lab-notebook/thermal-memory/extension"))
import thermal_activity as activity
import wax_transfer as wax
from crystal_score import activity_inputs
from thermal_estimates import DomainError, R, bounded, check, report

P, T = 101300.0, 310.25
MASS = {
    "C36": "C36H74",
    "CS2": "CS2",
    "1MN": "C11H10",
    "tol": "C7H8",
    "hep": "C7H16",
    "decalin": "C10H18",
    "cyclo": "C6H12",
    "disulfide": "C4H10S2",
}
KEYS = {
    8: ("hep", "IMNFDUFMRHMDMM-UHFFFAOYSA-N"),
    9: ("tol", "YXFVVABEGXRONW-UHFFFAOYSA-N"),
    11: ("decalin", "NNBZCPXTIHJBJL-UHFFFAOYSA-N"),
    12: ("cyclo", "XDTMQSROBMDMFD-UHFFFAOYSA-N"),
    14: ("C36", "YDLYQMBWCWFRAI-UHFFFAOYSA-N"),
    13: ("CS2", "QGJOPFRUJISHPQ-UHFFFAOYSA-N"),
    10: ("1MN", "QPUYECUOLPXSFR-UHFFFAOYSA-N"),
    15: ("disulfide", "CETBSQOFQKLHHZ-UHFFFAOYSA-N"),
}
COUNTS = {
    "C36": {"CH3": 2, "CH2": 34},
    "1MN": {"ACH": 7, "AC": 2, "ACCH3": 1},
    "CS2": {"CS2": 1},
    "tol": {"ACH": 5, "ACCH3": 1},
    "hep": {"CH3": 2, "CH2": 5},
    "cyclo": {"CH2": 6},
    "decalin": {"CH2": 8, "CH": 2},
}
MAIN = {
    "CH3": "[1]CH2",
    "CH2": "[1]CH2",
    "CH": "[1]CH2",
    "ACH": "[3]ACH",
    "AC": "[3]ACH",
    "ACCH3": "[4]ACCH2",
    "CS2": "[28]CS2",
}
PARAMS = "4dccd565ace6c5b35f702eef0a4fe81fbc4bcfff9cb307148099bad9ece86453"
FIX = "Recover the original liquid concentrations, phase identities and common-pressure records."
EOS_FIX = "Resolve the stable liquid and vapor roots and check the pure inputs and binary coefficients."
STEPS = (0.0002, 0.0001)


def probes(doc):
    """Use exactly 13/2 and 9/7 by wax mass rank without using any pure melting data."""
    for k, (name, key) in KEYS.items():
        (entry,) = [c for c in doc["Compound"] if c["RegNum"]["nOrgNum"] == k]
        check(entry["sStandardInChIKey"] == key and entry["sFormulaMolec"] == MASS[name], "identity", FIX)
    rows = sorted((row for row in wax.rows(doc) if row[0][0] == 14), key=lambda row: row[0])
    check(len(rows) == 47, "changed C36 row count", FIX)
    for _, group, _ in rows:
        phases = [p["RegNum"]["nOrgNum"] for p in group["PhaseID"] if p["ePhase"] == "Crystal"]
        check(phases == [14], "unexpected reported crystal", FIX)
    args = {"pressure_Pa": P, "T_K": T}
    for role, number, rank, index, solvent in (("warm", 13, 2, 17, 10), ("cold", 9, 7, 45, 13)):
        picks = [i for i, (_, g, _) in enumerate(rows) if g["nPureOrMixtureDataNumber"] == number]
        (_, s, w), group, point = rows[index]
        check(picks[rank - 1] == index and s == solvent, "changed mass ranking", FIX)
        name = KEYS[s][0]
        a, b = (wax.composition(MASS[k])[0] for k in ("C36", name))
        x = Decimal(str((w / a) / (w / a + (1 - w) / b)))
        interval = [wax.physics.outward(x * Decimal(r), low) for r, low in ((".95", True), ("1.05", False))]
        args[role] = {
            "pair": ["C36", name],
            "pressure_Pa": P,
            "x_first": interval,
            "temperature_K": wax.physics.band(group, point),
        }
    args["warm"]["last_solid"] = "C36"
    return args


def load_coefficients(raw):
    def strict(fields):
        check(len(fields) == len(dict(fields)), "duplicate parameter name", EOS_FIX)
        return dict(fields)

    check(isinstance(raw, (bytes, str)) and 0 < len(raw) <= 4096, "invalid coefficient file size", EOS_FIX)
    try:
        values = json.loads(raw, object_pairs_hook=strict)
        data = json.dumps(values, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()
    except DomainError:
        raise
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid PC-SAFT parameter file", EOS_FIX) from exc
    check(sha256(data).hexdigest() == PARAMS, "PC-SAFT parameter drift", EOS_FIX)
    return values


def roots(fn, upper, steps):
    """Bracket upward pressure crossings. Retain dilute roots for the tangent test."""
    check(bounded(upper, 1, 1e8) and type(steps) is int and 32 <= steps <= 512, "density grid", EOS_FIX)
    grid = [upper * 10 ** (-i) for i in range(10, 2, -1)] + [upper * i / steps for i in range(1, steps + 1)]
    roots_found = []
    left = grid[0]
    old = fn(left)
    check(isfinite(old) and old < 0, "unbracketed low pressure", EOS_FIX)
    for right in grid[1:]:
        new = fn(right)
        check(isfinite(new), "nonfinite isotherm", EOS_FIX)
        if old < 0 <= new:
            lo, hi = left, right
            # A logarithmic starting cell may be much wider than 2**52 local ulps.
            for _ in range(72):
                mid = (lo + hi) / 2
                if mid == lo or mid == hi:
                    break
                val = fn(mid)
                check(isfinite(val), "nonfinite root bracket", EOS_FIX)
                if val < 0:
                    lo = mid
                else:
                    hi = mid
            r = min((lo, hi), key=lambda v: abs(fn(v)))
            check(
                abs(fn(r)) < 0.001 and fn(r * 1.000001) > fn(r * 0.999999),
                "unresolved pressure root",
                EOS_FIX,
            )
            roots_found.append(r)
        left, old = right, new
    check(roots_found and old > 0, "unbracketed dense root", EOS_FIX)
    return roots_found


def xlog(x):
    return x * log(x) if x else 0.0


def partial(g, x, relative):
    """Solute partial molar Gibbs energy from changes at fixed T and pressure."""
    check(0 < x < 1 and 0 < relative < 1, "bad composition step", EOS_FIX)
    h = min(x, 1 - x) * relative
    return g(x) + (1 - x) * (g(x + h) - g(x - h)) / (2 * h)


def grid(x):
    return sorted({j / 64 for j in range(65)} | {x * k for k in (0.1, 0.5, 0.9, 1.1, 1.5, 2, 4)})


def mixing_samples(g, x):
    # A numerical stress radius on three local mixing energies. No experimental precision is implied.
    table = []
    for dx in (-STEPS[-1], 0, STEPS[-1]):
        y = x * (1 + dx)
        value = g(y)
        table.append({"x_first": y, "mixing_G_J_mol": [value - 1e-7, value + 1e-7]})
    return {"x_first": x, "samples": table}


def group_pair(name, parameters):
    """Extend the original finite set by exactly subgroup 58. No Dortmund entries or missing edges."""
    check(name in COUNTS and name != "C36", "unknown C36 solvent", FIX)
    if name != "CS2":
        pair = ["C36", name]
        return activity.group_models(pair, {k: COUNTS[k] for k in pair}, parameters)
    required = {"CH3": "1", "CH2": "1", "CS2": "28"}
    subs = parameters["subgroups"]
    check(
        {k: v[0] for k, v in subs.items()} == required
        and all(v[1] > 0 and v[2] > 0 for v in subs.values())
        and set(parameters["interaction_K"]) == {"1", "28"},
        "unresolved original CS2 group",
        "Use only subgroups 1, 2 and 58 of the pinned original parameter table.",
    )
    data = activity._activity_data([COUNTS["C36"], COUNTS[name]], parameters, named=False)
    return activity.Groups(**data), activity.Mixture(**data)


def parameters_for(name):
    check(__debug__, "archived parameter checks disabled", "Remove Python optimization flags.")
    return activity_inputs({k: MAIN[k] for k in COUNTS["C36"] | COUNTS[name]})


def groups(name, x):
    """Original UNIFAC, with the methyl substituent and its aromatic carbon in one subgroup."""
    pair = ["C36", name]
    model = group_pair(name, parameters_for(name))
    profile = model[1].at(T)

    def mixing(y):
        return profile([y, 1 - y])[0] + R * T * (xlog(y) + xlog(1 - y))

    ln_gamma = model[0].log_gamma([x, 1 - x], T)[0]
    mu = R * T * (log(x) + ln_gamma)
    result = {"mu_J_mol": mu, "finite_difference": [partial(mixing, x, step) for step in STEPS]}
    try:
        activity.group_support(pair, P, T, x, model)
        result["stable_screen"] = True
    except DomainError as exc:
        result.update(stable_screen=False, stability_problem=exc.detail)
    return result, mixing_samples(mixing, x)


def divide(band, count):
    lo, hi = band
    if lo == hi:
        return [band]
    knots = [lo + (hi - lo) * k / count for k in range(count + 1)]
    return list(pairwise(knots))


def box(model, t, x):
    pure, coefficients = model
    ranges = [
        activity._solute_box(pure, coefficients, ti, xi) for ti, xi in product(divide(t, 2), divide(x, 8))
    ]
    return min(a for a, _ in ranges), max(b for _, b in ranges)


def order(rows):
    """Every ascending-temperature descending-activity chain can contain at most one hit."""
    times = [r[2] for r in rows]
    intervals = [r[3] for r in rows]
    check(
        rows and len({r[0] for r in rows}) == len(rows) and all(l <= h for l, h in times + intervals),
        "duplicate or invalid order input",
        FIX,
    )
    chains = activity._conflict_chains(times, intervals, strict_growth=True)
    check(sorted(i for c in chains for i in c) == list(range(len(rows))), "incomplete cover", FIX)
    edges = []
    for chain in chains:
        for i, j in pairwise(chain):
            gap = intervals[i][0] - intervals[j][1]
            check(gap >= 0 and times[i][1] < times[j][0], "invalid order witness", FIX)
            edges.append(gap)
    return {
        "n": len(rows),
        "hit_ceiling": len(chains),
        "miss_floor": len(rows) - len(chains),
        "chains": [[rows[i][0] for i in c] for c in chains if len(c) > 1],
        "smallest_log_gap": wax.physics.outward(min(edges), True) if edges else None,
    }


def shape_activity(model, x, upper):
    """Direct combinatorial log activity in a liquid with only main group 1."""
    (wax_totals, solvent_totals), matrix = model
    check(matrix == [[0]] and 0 < x < 1, "expected one noninteracting main group", FIX)
    r, q, _ = wax_totals
    s, u, _ = solvent_totals
    v = r / (x * r + (1 - x) * s)
    z = v * (x * q + (1 - x) * u) / q
    return activity._ln_bound(x * v, upper) + 1 - v + 5 * q * (z - 1 - activity._ln_bound(z, not upper))


def curvature(model):
    """Lower bound for g_mix'' / RT on the full open mole interval."""
    (a, b), matrix = model
    check(matrix == [[0]], "unresolved residual interaction", FIX)
    r, q, _ = a
    s, u, _ = b
    lower = 4 + ((r - s) / max(r, s)) ** 2 - 5 * (r * u - s * q) ** 2 / (min(r, s) ** 2 * min(q, u))
    check(lower > 0, "insufficient curvature", FIX)
    return lower


def single_group(records, models):
    simple = {k: m for k, m in models.items() if m[1] == [[0]]}
    floors = {k: wax.physics.outward(curvature(m), True) for k, m in simple.items()}
    stress = F(1, 20)
    items = {}
    sampled = []
    for key, name, ts, x in records:
        if name not in simple:
            continue
        model = simple[name]
        items[key] = (model, x, ts)
        interval = [shape_activity(model, x * (1 + d), d > 0) for d in (-stress, stress)]
        sampled.append((key, name, ts, interval))
    _, _, cold = items["11/6"]
    _, _, warm = items["12/7"]

    def gap(d, upper):
        a, x, _ = items["11/6"]
        b, y, _ = items["12/7"]
        return shape_activity(a, x * (1 - d), upper) - shape_activity(b, y * (1 + d), not upper)

    extra = (warm[0] - cold[1]) / 2
    lo, hi = F(0), F(1, 2)
    check(extra > 0 and gap(lo, False) > 0 and gap(hi, True) < 0, "unbracketed stress change", FIX)
    for _ in range(25):
        mid = (lo + hi) / 2
        if gap(mid, False) > 0:
            lo = mid
        elif gap(mid, True) < 0:
            hi = mid
        else:
            break
    return {
        "lower_curvature": floors,
        "stress": order(sampled),
        "pair": ["11/6", "12/7"],
        "log_gap_5pct_lower": wax.physics.outward(gap(stress, False), True),
        "extra_half_width_K_lower": wax.physics.outward(extra, True),
        "relative_x_reversal": activity._out([lo, hi]),
    }


def panel(doc):
    models = {}
    for name in sorted(COUNTS.keys() - {"C36"}):
        p = parameters_for(name)
        groups, _ = group_pair(name, p)
        pure = activity._group_totals([COUNTS["C36"], COUNTS[name]], p["subgroups"])
        models[name] = (pure, [list(map(F, row)) for row in groups.a])
    ranks, records, missing = {}, [], []
    for (wax_id, s, w), group, point in sorted(wax.rows(doc), key=lambda row: row[0]):
        if wax_id != 14:
            continue
        number = group["nPureOrMixtureDataNumber"]
        ranks[number] = ranks.get(number, 0) + 1
        label = f"{number}/{ranks[number]}"
        name = KEYS[s][0]
        if name not in models:
            missing.append(label)
            continue
        # The original projection used the reported mass fraction and binary64 molar masses.
        a, b = (wax.composition(MASS[k])[0] for k in ("C36", name))
        x = F(str((w / a) / (w / a + (1 - w) / b)))
        records.append((label, name, list(map(F, wax.physics.band(group, point))), x))
    check(len(records) == 46 and missing == ["14/1"], "unexpected eligibility", FIX)
    result = {
        "rows": 47,
        "unscored": missing,
        "reason": "No assigned original subgroup for the disulfide. Do not substitute CS2.",
        "single_group": single_group(records, models),
    }
    for key, error, extra in (("nominal", 0, 0), ("stress", F(1, 20), 0), ("stress_3K", F(1, 20), 3)):
        rows = []
        for label, name, (low, high), x in records:
            ts = (low - extra, high + extra)
            intervals = box(models[name], ts, (x * (1 - error), x * (1 + error)))
            rows.append((label, name, ts, intervals))
        result[key] = {"all": order(rows), "pair": order([r for r in rows if r[1] in ("CS2", "1MN")])}
    return result


def independent(name, coeff, k, x):
    import feos
    import si_units as u

    pure = []
    for label, (m, d, e) in zip(("C36", name), coeff, strict=True):
        weight = wax.composition(MASS[label])[0]
        pure.append(feos.PureRecord(feos.Identifier(name=label), weight, m=m, sigma=d, epsilon_k=e))
    eos = feos.EquationOfState.pcsaft(feos.Parameters.new_binary(pure, k_ij=k))
    state = feos.State(
        eos,
        temperature=T * u.KELVIN,
        pressure=P * u.PASCAL,
        composition=[x, 1 - x],
        density_initialization="liquid",
    )
    return {
        "density": float(state.density / (u.MOL / u.METER**3)),
        "ln_phi": float(state.ln_phi()[0]),
        "pressure_error_Pa": abs(float(state.pressure() / u.PASCAL) - P),
        "factor": float(state.thermodynamic_factor()[0, 0]),
        "stable": bool(state.is_stable()),
    }


def pcsaft(name, coeff, k, x):
    """Dense roots, Gibbs slopes and stability checks at the archived contrast only."""
    import numpy as np
    import teqp

    inputs = []
    for key, (m, size, e) in zip(("C36", name), coeff, strict=True):
        c = teqp.SAFTCoeffs()
        c.name, c.BibTeXKey = key, "see WAX_ACTIVITY.md"
        c.m, c.sigma_Angstrom, c.epsilon_over_k = m, size, e
        inputs.append(c)
    eos = teqp.PCSAFTEOS(inputs, np.array([[0.0, k], [k, 0.0]]))
    volumes = [pi / 6 * 6.02214076e-7 * m * (d * (1 - 0.12 * exp(-3 * e / T))) ** 3 for m, d, e in coeff]

    @lru_cache(maxsize=128)
    def solve(y, steps=128):
        v = np.array([y, 1 - y])
        volume = y * volumes[0] + (1 - y) * volumes[1]
        check(abs(eos.get_R(v) - R) < 1e-10, "gas constant mismatch", EOS_FIX)

        def residual(r):
            return R * T * r * (1 + eos.get_Ar01(T, r, v)) - P

        candidates = roots(residual, 0.62 / volume, steps)
        check(candidates[-1] * volume > 0.2, "no dense liquid candidate", EOS_FIX)
        energies = []
        for r in candidates:
            z = P / (r * R * T)
            g = R * T * fsum([xlog(y), xlog(1 - y), eos.get_Ar00(T, r, v), z, -1.0, -log(z)])
            energies.append(g)
        return candidates, energies, abs(residual(candidates[-1]))

    base = solve(x)
    refined = solve(x, 256)
    check(
        len(base[0]) == len(refined[0]) and all(abs(a - b) < 1e-6 for a, b in zip(base[0], refined[0])),
        "density grid changed root set",
        EOS_FIX,
    )
    rho = base[0][-1]
    v = np.array([x, 1 - x])
    eig = float(np.linalg.eigvalsh(eos.build_Psi_Hessian_autodiff(T, v * rho))[0])
    ln_phi = log(eos.get_fugacity_coefficients(T, v * rho)[0])
    ref = independent(name, coeff, k, x)
    wax_g, solvent_g = solve(1.0)[1][-1], solve(0.0)[1][-1]

    def mixing(y):
        return solve(y)[1][-1] - y * wax_g - (1 - y) * solvent_g

    mu = R * T * (log(x) + ln_phi) - wax_g
    g = mixing(x)
    slope = (mu - g) / (1 - x)
    risks = []
    for y in grid(x) + [x]:
        values = solve(y)[1]
        tangent = g + slope * (y - x) + y * wax_g + (1 - y) * solvent_g
        risks.append((min(values) - tangent, y))
    gap, worst_x = min(risks)
    check(
        abs(ref["density"] / rho - 1) < 1e-6 and ref["pressure_error_Pa"] < 0.01,
        "liquid root disagreement",
        EOS_FIX,
    )
    return (
        {
            "mu_J_mol": mu,
            "finite_difference": [partial(mixing, x, h) for h in STEPS],
            "stable_screen": eig > 0 and ref["factor"] > 0 and ref["stable"] and gap >= -1e-5,
            "minimum_tangent_gap_J_mol": gap,
            "witness_x": worst_x,
            "density_mol_m3": rho,
            "pressure_error_Pa": base[2],
            "roots": len(base[0]),
            "min_hessian_eigenvalue": eig,
            "pure_wax_reference_J_mol": wax_g,
            "feos": ref,
            "feos_mu_J_mol": R * T * (log(x) + ref["ln_phi"]) - wax_g,
        },
        mixing_samples(mixing, x),
    )


def _routes(data):
    """Return the two Gibbs derivatives and, for PC-SAFT, the independent fugacity route."""
    differences = data.get("finite_difference")
    check(isinstance(differences, list) and len(differences) == len(STEPS), "missing derivative", EOS_FIX)
    cross = list(differences)
    reference = {"feos", "feos_mu_J_mol", "pure_wax_reference_J_mol"}
    if reference.intersection(data):
        check(reference <= data.keys(), "missing C36 reference or fugacity", EOS_FIX)
        cross.append(data["feos_mu_J_mol"])
    # The discrepancy of two contrasts combines four molar energies.
    limit = sys.float_info.max / 4
    energies = [data.get("mu_J_mol"), data.get("pure_wax_reference_J_mol", 0), *cross]
    check(all(bounded(v, -limit, limit) for v in energies), "invalid liquid chemical potential", EOS_FIX)
    return cross


def contrast(args, evaluate):
    required = activity.solvent_contrast(**args)
    check(
        required["pressure_Pa"] == P and required["T_K"] == T and required["solute"] == "C36"
        and args["warm"]["pair"][1] == "1MN" and args["cold"]["pair"][1] == "CS2",
        "solver does not cover this bath or pair",
        FIX,
    )
    results, samples, routes = {}, {}, {}
    for name, x in required["probe_x"].items():
        data, table = evaluate(name, x)
        check(table.get("x_first") == x, "different Gibbs probe", FIX)
        results[name], samples[name], routes[name] = data, table, _routes(data)
    a, b = results["1MN"], results["CS2"]
    check(("feos" in a) == ("feos" in b), "different solver routes", EOS_FIX)
    if "feos" in a:
        check(
            abs(a["pure_wax_reference_J_mol"] - b["pure_wax_reference_J_mol"]) < 1e-5,
            "different C36 reference",
            EOS_FIX,
        )
    value = a["mu_J_mol"] - b["mu_J_mol"]
    comparisons = [u - v for u, v in zip(routes["1MN"], routes["CS2"], strict=True)]
    error = max(abs(value - candidate) for candidate in comparisons)
    out = {
        "liquids": results,
        "delta_mu_J_mol": value,
        "delta_excess_J_mol": value + R * T * log(required["probe_x"]["CS2"] / required["probe_x"]["1MN"]),
        "cross_checks_J_mol": comparisons,
        "discrepancy_J_mol": error,
        "ordering": "unresolved",
    }
    try:
        check(error <= 1, "solver disagreement", EOS_FIX)
        check(all(q["stable_screen"] for q in (a, b)), "unresolved liquid stability", EOS_FIX)
        answer = activity.solvent_contrast(**args, probes=samples)
        # Common offsets cancel from a contrast. Check each liquid in its own reference first.
        for name, data in results.items():
            mu = data["mu_J_mol"]
            check(all(abs(mu - v) <= 1 for v in routes[name]), "liquid solver disagreement", EOS_FIX)
            x, g, left, right = activity._liquid_plane(P, T, **samples[name])
            check(g + (1 - x) * left <= mu <= g + (1 - x) * right, "liquid secant disagreement", EOS_FIX)
        lo, hi = answer["delta_mu_J_mol"]
        check(lo <= value <= hi, "secant disagreement", EOS_FIX)
        out.update(secants_J_mol=[lo, hi], ordering=answer["ordering"])
    except DomainError as exc:
        out.update(exc.detail)
    return out


def run(use_eos, include_panel=False):
    doc = wax.document()
    args = probes(doc)
    models = {}
    versions = {}

    def attempt(label, solver):
        try:
            models[label] = contrast(args, solver)
        except DomainError as exc:
            models[label] = dict(ordering="unresolved", **exc.detail)
        except (ValueError, ArithmeticError, RuntimeError, AssertionError) as exc:
            models[label] = dict(ordering="unresolved", **DomainError(type(exc).__name__, EOS_FIX).detail)

    attempt("unifac", groups)
    if use_eos:
        import feos
        import numpy
        import si_units
        import teqp

        feos.set_num_threads(1)
        versions = {m.__name__: m.__version__ for m in (feos, numpy, si_units, teqp)}
        with Path("quarantine/wax_models.json").open("rb") as source:
            data = load_coefficients(source.read(4097))

        def scenario(w, m, kc, kw):
            def solver(name, x):
                solvent, k = ("CS2", kc) if name == "CS2" else (m, kw)
                return pcsaft(name, (data[w], data[solvent]), k, x)

            attempt(f"{w}/{m}/cold={kc}/warm={kw}", solver)

        for w, m in product(("C36", "C36_sound"), ("1MN", "1MN_alt")):
            scenario(w, m, 0, 0)
        for kc, kw in product((-0.01, 0.01), repeat=2):
            scenario("C36", "1MN", kc, kw)
    return report(
        requirement=activity.solvent_contrast(**args),
        exposed=True,
        measured_phase=False,
        engines=versions,
        models=models,
        panel=panel(doc) if include_panel else None,
        basis="Fixed C36 probes. Estimated liquid responses only. No independent sampling or phase assignment.",
    )


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument(
        "--eos", action="store_true", help="Add the pinned PC-SAFT models and FeOs cross-check."
    )
    cli.add_argument(
        "--panel", action="store_true", help="Also test activity order over all supported rows."
    )
    args = cli.parse_args()
    try:
        result = run(args.eos, args.panel)
        print(json.dumps(result, sort_keys=True, allow_nan=False, indent=2))
        return 2 if any("refusal" in m for m in result["models"].values()) else 0
    except DomainError as exc:
        print(json.dumps(exc.detail), file=sys.stderr)
    except (OSError, ImportError, ValueError, LookupError, ArithmeticError):
        fix = "Check the pinned wax and UNIFAC sources, private coefficients and requested solver versions."
        print(json.dumps(DomainError("incomplete wax replay", fix).detail), file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
