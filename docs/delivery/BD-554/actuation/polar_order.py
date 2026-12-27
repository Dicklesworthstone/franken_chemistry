"""Bound the signed projection of mobile polar cores and check charge on a moving electrode.

One record describes one precursor population in one loaded state. All shares are
fractions of that same population. No sign is inferred from an optical axis.
"""
from fractions import Fraction
import hashlib
import json
from math import isqrt
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
reader = runpy.run_path(str(D/"measurement.py"))
cycle, check, Refused = (reader[k] for k in ("cycle", "check", "Refused"))
interval, intersect, add, mul, minus = (reader[k] for k in ("interval", "intersect", "add", "mul", "minus"))
ONE = 1_000_000
UNIT = (0, ONE)
SCHEMA = "quiet.polar_order.v1"
REFERENCE = "847b2839bb5a3c6f70a02bc25cec9858d1102212d47aed64e0c8de7a7fe4788d"
GRAPHS = {"J2": "junction", "J3": "junction", "PETA": "junction", "HDDA": "mesogen",
          "RFM-5": "mesogen", "N2-35": "planar", "N2-45": "anchor"}
META = ("specimen", "protocol", "state", "bounds_source", "positive_head", "axis")
SHARES = ("cos2_ppm", "forward_ppm", "converted_ppm", "connected_ppm", "phase_ppm", "mobile_ppm")
FIELDS = {"schema", "source", "precursor", "precursor_id", "bonded_sha256", "support", "role",
          "joint_ppm", "signed_joint_ppm", "electrode", "phase", "modulus_Pa", "precursor_mol_m3",
          *SHARES, *META}
ELECTRODE = {"positive", "F_ppm", "F_error_ppm", "D0_uC_m2", "D1_uC_m2", "D_error_uC_m2",
             "initial_area_mm2", "delta_pC"}


def graph(name):
    book = json.loads((D/f"{GRAPHS[name]}_identities.json").read_bytes())
    item, = (g for g in book["molecules"] if g["name"] == name)
    return item["id"]


def maximum(q, forward, eligible, *, outward=True):
    """Upper endpoint of E[A X] in ppm. See JUNCTIONS.md for the extremizers."""
    # A is the eligible indicator. For fixed r=P(A), at most h=min(r,f) can
    # contribute positively. Put squared projection there first, then on
    # inactive cores, forcing negative projection only when both are full.
    r = min(eligible[1], max(eligible[0], forward))
    h = min(r, forward)
    square = min(q[1], max(q[0], h))
    moment = h*min(h, square)
    root = isqrt(moment)
    return root + (outward and root*root < moment) - max(0, square-h-(ONE-r))


def projected(q, forward, eligible):
    """Sharp closed range for the rectangular marginal bounds, to one ppm."""
    return -maximum(q, ONE-forward[0], eligible), maximum(q, forward[1], eligible)


def population(row):
    q, heads, converted, connected, phase, mobile = (row[k] if row[k] is not None else UNIT for k in SHARES)
    # An active attachment requires conversion. Counts of reacted *arms* are not this fraction.
    connected = intersect(connected, (0, converted[1]), "more connected than converted cores")
    overlap = (max(0, connected[0]+phase[0]+mobile[0]-2*ONE), min(connected[1], phase[1], mobile[1]))
    if row["joint_ppm"] is not None:
        overlap = intersect(overlap, row["joint_ppm"], "joint fraction contradicts the three marginals")
    bounds = projected(q, heads, overlap)
    signed = bounds
    if (observed := row["signed_joint_ppm"]) is not None:
        # The outward display rounding must never make a disjoint observation touch the interval.
        reason = "signed joint projection contradicts the population measurements"
        check(observed[0] <= maximum(q, heads[1], overlap, outward=False)
              and -observed[1] <= maximum(q, ONE-heads[0], overlap, outward=False), reason,
              "Check the measured population and the sign convention.", cycle["EXTRACT"])
        signed = intersect(bounds, observed, reason)
    out = dict(eligible_ppm=overlap, marginal_projection_ppm=bounds, signed_projection_ppm=signed)
    if (amount := row["precursor_mol_m3"]) is not None:
        out["eligible_mol_m3"] = [amount[i]*overlap[i]/ONE for i in (0, 1)]
    return out


def _budget():
    raw = (D/"junction_budget.json").read_bytes()
    check(hashlib.sha256(raw).hexdigest() == REFERENCE, "different Q56 inventory",
          "Reconcile the ideal and imperfect mass budgets before comparing.", cycle["EXTRACT"])
    return json.loads(raw)


def references(name, bounds):
    """Only the two saved Q56 endpoint calculations. A gap of a ppm covers their last printed digit."""
    if name not in ("J2", "J3"):
        return None
    sets = _budget()["Q56"]["sets"]
    out = {}
    for kind in ("ideal", "imperfect"):
        rows = [sets[end][kind]["rows"] for end in ("lo", "hi")]
        cases = [r[name] for r in rows]
        if not all(c["feasible"] for c in cases):
            out[kind] = dict(state="mass_exceeded", required_fraction=[c["required_fraction"] for c in cases])
            continue
        out[kind] = {}
        for other in ("PETA", "HDDA"):
            targets = [c["match_order"][other] for c in cases]
            lo, hi = int(ONE*min(targets)), int(ONE*max(targets))+1
            verdict = "below" if bounds[1] < lo else "above" if bounds[0] > hi else "unresolved"
            out[kind][other] = dict(match_ppm=[lo, hi], projection=verdict)
    return out


def dot(a, b):
    return add(*(mul(x, y) for x, y in zip(a, b, strict=True)))


def cross(a, b):
    return [minus(mul(a[i], b[j]), mul(a[j], b[i])) for i, j in ((1, 2), (2, 0), (0, 1))]


def charge(e, *, external, rotation):
    """Compare a separate charge reading with D dot (F ex cross F ey). Inputs use a fixed lab frame."""
    check(type(e) is dict and e.keys() == ELECTRODE and e["positive"] == "material+z",
          "unknown electrode or sign", "Use the material +z electrode with the outward flux convention.")
    ef, ed, f = e["F_error_ppm"], e["D_error_uC_m2"], e["F_ppm"]
    def vector(v):
        return type(v) is list and len(v) == 3 and all(type(x) is int and abs(x) <= 10**9 for x in v)

    check(type(f) is list and len(f) == 3 and all(vector(v) for v in [*f, e["D0_uC_m2"], e["D1_uC_m2"]])
          and all(type(x) is int and int(external) <= x <= ONE for x in (ef, ed))
          and interval(e["initial_area_mm2"], 1, 10**8, external=external)
          and interval(e["delta_pC"], -10**18, 10**18, external=external),
          "missing electrode bounds", "Give F by rows, both D vectors, initial area and an independent charge change.",
          cycle["UNCERTAIN"])
    def band(v, error):
        return [(x-error, x+error) for x in v]
    d0, d1 = (band(e[k], ed) for k in ("D0_uC_m2", "D1_uC_m2"))
    matrix = [band(row, ef) for row in f]
    a, b, c = cols = list(zip(*matrix, strict=True))
    normal = cross(a, b)
    determinant = dot(normal, c)
    check(determinant[0] > 0, "singular or reversed deformation within bounds",
          "Measure a full orientation-preserving deformation gradient.", cycle["BOX"])
    scale = ONE*ONE
    delta = minus(dot(normal, d1), mul(d0[2], (scale, scale)))
    predicted = mul(delta, e["initial_area_mm2"])  # µC/m² × mm² = pC
    measured = mul(e["delta_pC"], (scale, scale))
    agrees = max(predicted[0], measured[0]) <= min(predicted[1], measured[1])
    result = dict(lab_delta_z_uC_m2=minus(d1[2], d0[2]),
                  surface_delta_uC_m2=[x/scale for x in delta],
                  predicted_pC=[x/scale for x in predicted], observed_pC=e["delta_pC"],
                  flux_sign="positive" if delta[0] > 0 else "negative" if delta[1] < 0 else "unresolved",
                  charge_check="compatible" if agrees else "contradiction")
    if rotation:
        def contains(box, value=0):
            return box[0] <= value <= box[1]
        orthogonal = all(contains(dot(u, v), scale*int(i == j))
                         for i, u in enumerate(cols) for j, v in enumerate(cols))
        rotates = all(contains(minus(dot(row, d0), mul(d, (ONE, ONE))))
                      for row, d in zip(matrix, d1, strict=True))
        compatible = orthogonal and rotates and contains(delta) and contains(measured)
        result["rigid_check"] = "compatible" if compatible else "contradiction"
    return result


def read(raw):
    row = reader["decode"](raw)
    check(type(row) is dict and row.keys() == FIELDS and row["schema"] == SCHEMA
          and row["source"] in ("external", "synthetic") and row["role"] in ("fit", "challenge", "rigid_rotation")
          and row["support"] in ("fixed", "moving", "free_swivel") and type(row["precursor"]) is str
          and row["precursor"] in GRAPHS and row["precursor_id"] == graph(row["precursor"]),
          "wrong fields, probe or support", "Use --show-input. Identify the actual precursor graph and support.")
    external = row["source"] == "external"
    digest = row["bonded_sha256"]
    check(digest is None or (type(digest) is str and len(digest) == 64
          and all(c in "0123456789abcdef" for c in digest) and not row["precursor_id"].endswith(digest)),
          "bonded evidence cannot be the monomer graph", "Use a separate bonded record digest or null.")
    check(all(type(row[k]) is str and 0 < len(row[k].strip()) <= 300 for k in META)
          and (row["phase"] is None or type(row["phase"]) is str and 0 < len(row["phase"].strip()) <= 300),
          "missing population, axis, protocol or bounds", "Name the state, signed axis and evidence for the bounds.",
          cycle["UNCERTAIN"])
    for k in (*SHARES, "joint_ppm", "signed_joint_ppm", "modulus_Pa", "precursor_mol_m3"):
        low, high = {"signed_joint_ppm": (-ONE, ONE), "modulus_Pa": (1, 10**12),
                     "precursor_mol_m3": (1, 10**6)}.get(k, UNIT)
        check(row[k] is None or interval(row[k], low, high, external=external), f"invalid {k}",
              "Use inclusive integer bounds with positive width for external readings, or null if absent.",
              cycle["UNCERTAIN"])
    return row


def analyze(raw):
    row = read(raw)
    identity = {k: row[k] for k in (*META, "phase", "source", "support", "role", "precursor", "precursor_id",
                                   "bonded_sha256", "modulus_Pa", "precursor_mol_m3")}
    order = population(row)
    is_rotation = row["role"] == "rigid_rotation"
    electrode = None if row["electrode"] is None else charge(
        row["electrode"], external=row["source"] == "external", rotation=is_rotation)
    comparison = None if is_rotation else references(row["precursor"], order["signed_projection_ppm"])
    missing = [k for k in ("phase", "bonded_sha256", "precursor_mol_m3", "modulus_Pa",
                            "electrode", *SHARES) if row[k] is None]
    issues = []
    if missing:
        issues.append("missing observations")
    if electrode and "contradiction" in (electrode["charge_check"], electrode.get("rigid_check")):
        issues.append("electrode control failed")
    if is_rotation:
        issues.append("rigid rotation control only")
    if row["source"] != "external":
        issues.append("illustration only")
    return dict(schema="quiet.polar_order.result.v1", status="Estimated", grants=[], admitted=False,
                input_sha256=hashlib.sha256(raw).hexdigest(), **identity, **order, electrode=electrode,
                population={k: row[k] for k in (*SHARES, "joint_ppm", "signed_joint_ppm")},
                conditional_Q56=comparison, missing=missing, issues=issues,
                material_conclusion="unresolved",
                next="Compare independent bonded specimens at matched modulus, temperature, phase and load. "
                     "Check a held-out axis, rigid rotation, free swivel and charge reversal.",
                limits="Projection is a necessary inventory input only. Q56 uses isolated axial moments and an ideal "
                       "parent. A compatible charge does not identify the source, prove order or establish a phase.")


def inventory(row):
    """Bound tagged cores on one volume basis, separately from the Q56 arm model."""
    amount = row["precursor_mol_m3"]
    shares = row["population"]
    connected = shares["connected_ppm"]
    converted = shares["converted_ppm"]
    signed = row["signed_projection_ppm"]
    # |E[A X]| <= E[A] <= P(connected) <= P(converted), since |X| <= 1.
    eligible = intersect(row["eligible_ppm"], (max(0, signed[0], -signed[1]), ONE),
                         "projection exceeds eligible population")
    cores = intersect(connected, (eligible[0], converted[1]), "inconsistent connected population")
    # Multiplying mol/m³ by ppm yields integer µmol/m³, including for negative projections.
    counts = dict(connected_umol_m3=mul(amount, cores), eligible_umol_m3=mul(amount, eligible),
                  signed_umol_m3=mul(amount, signed))
    name = row["precursor"]
    if name in ("N2-35", "N2-45"):
        return dict(**counts, Q56=None)

    # Bind the mass interval to the same precursor graph used for Q56.
    budget = _budget()
    family = GRAPHS[name]
    file, ids = family+"s.json", family+"_identities.json"
    raw = (D/file).read_bytes()
    check(hashlib.sha256(raw).hexdigest() == budget["inputs"][file]
          and hashlib.sha256((D/ids).read_bytes()).hexdigest() == budget["inputs"][ids],
          "different Q56 mass or graph record", "Restore the referenced Q56 inventory.", cycle["EXTRACT"])
    item, = (r for r in json.loads(raw)["rows"] if r["name"] == name)
    check(item["id"] == row["precursor_id"] and item["mass"]["unit"] == "g/mol",
          "incompatible Q56 precursor", "Check graph identity and mass units.", cycle["EXTRACT"])
    mass = mul(amount, [Fraction(item["mass"][k])/1000 for k in ("lo", "hi")])
    state = "exceeded" if mass[0] > 1200 else "within" if mass[1] <= 1200 else "unresolved"
    capacity = None
    if name != "RFM-5":
        # Even if every connected junction used all of its arms on distinct strands,
        # at most (arms-1) equivalents could come from it. No lower efficiency assumed.
        arms = budget["Q56"]["sets"]["lo"]["ideal"]["rows"][name]["arms"]
        capacity = (arms-1)*counts["connected_umol_m3"][1]
    return dict(**counts, Q56=dict(precursor_kg_m3=list(map(str, mass)), mass_at_1200_kg_m3=state,
                                  max_equivalents_umol_m3=capacity))


def compare(raw, other):
    """Second minus first on one protocol and signed axis, conditional on compatible shear moduli."""
    a, b = analyze(raw), analyze(other)
    fix = "Use separate specimens on the same protocol, load, temperature, phase, support and signed axis."
    check(a["specimen"].strip() != b["specimen"].strip(), "same specimen", fix, cycle["UNCERTAIN"])
    for key in ("source", "protocol", "state", "phase", "role", "axis", "positive_head"):
        check(a[key] == b[key], "different "+key, fix, cycle["UNCERTAIN"])
    swivel = "free_swivel" in (a["support"], b["support"])
    check(a["support"] == b["support"] or swivel, "different support", fix, cycle["UNCERTAIN"])
    check(a["role"] != "rigid_rotation", "rotation control only", fix, cycle["UNCERTAIN"])
    for row in (a, b):
        check(all(row[k] is not None for k in ("phase", "modulus_Pa", "precursor_mol_m3"))
              and all(row["population"][k] is not None for k in ("connected_ppm", "converted_ppm")),
              "missing inventory", "Bound precursor amount, conversion and connected cores in one phase at load.",
              cycle["UNCERTAIN"])
        check(row["source"] != "external" or row["bonded_sha256"] is not None,
              "missing bonded evidence", "Identify the bonded structure separately from the monomer.",
              cycle["UNCERTAIN"])
        digest = row["bonded_sha256"]
        check(digest is None or not any(item["precursor_id"].endswith(digest) for item in (a, b)),
              "bonded evidence names a precursor", "Supply the separate bonded record.", cycle["EXTRACT"])
        check("electrode control failed" not in row["issues"], "contradictory charge control",
              "Reconcile moving area and signed charge before comparing.", cycle["EXTRACT"])
    common = intersect(a["modulus_Pa"], b["modulus_Pa"], "disjoint shear moduli")
    for row in (a, b):
        row["inventory"] = inventory(row)
    change = {k: minus(b["inventory"][k], a["inventory"][k])
              for k in ("connected_umol_m3", "eligible_umol_m3", "signed_umol_m3")}
    change["signed_projection_ppm"] = minus(b["signed_projection_ppm"], a["signed_projection_ppm"])
    return dict(schema="quiet.polar_order.pair.v1", status="Estimated", admitted=False, grants=[],
                reference=a, comparison=b, common_modulus_Pa=common, swivel_control=swivel,
                comparison_minus_reference=change, material_conclusion="unresolved",
                limits="Modulus overlap permits a match. Signed counts omit moment magnitude. "
                       "Q56 assumes precursor mass retention and counts only the tagged precursor. "
                       "Arm capacity is an upper bound, with unknown strand participation and efficiency.",
                next="Verify actual matched loads, arm participation, retained mass and independent "
                     "bonded populations on a held-out direction. Keep swivel and rotation controls separate.")


def example(kind):
    name = "N2-35" if kind == "swivel" else "J3"
    rotation = kind == "rotation"
    e = dict(positive="material+z", F_error_ppm=0, D_error_uC_m2=0, initial_area_mm2=[2, 2],
             F_ppm=[[ONE, 0, 0], [0, ONE, 0], [100000, 0, ONE]], D0_uC_m2=[20000, 0, 0],
             D1_uC_m2=[20000, 0, 1500], delta_pC=[-1000, -1000])
    if rotation:
        e.update(F_ppm=[[0, 0, -ONE], [0, ONE, 0], [ONE, 0, 0]], D1_uC_m2=[0, 0, 20000], delta_pC=[0, 0])
    full = [ONE, ONE]
    return dict(schema=SCHEMA, source="synthetic", specimen="geometry example", state="one illustrative load",
                protocol="simultaneous intervals on one tagged population", bounds_source="exact synthetic control",
                phase="assumed uniform", role="rigid_rotation" if rotation else "challenge",
                support="free_swivel" if kind == "swivel" else "moving", axis="material x",
                precursor=name, precursor_id=graph(name), bonded_sha256=None, positive_head="tagged end toward +x",
                modulus_Pa=None, precursor_mol_m3=None, phase_ppm=full, converted_ppm=full,
                connected_ppm=full, mobile_ppm=full, joint_ppm=None, signed_joint_ppm=None,
                forward_ppm=None if kind == "optical" else [900000, 900000], cos2_ppm=full, electrode=e)


def main(argv=None):
    return reader["run_cli"](argv, __doc__, ("optical", "signed", "rotation", "swivel"),
                          "synthetic population or electrode control", example, analyze, compare=compare)


if __name__ == "__main__":
    sys.exit(main())
