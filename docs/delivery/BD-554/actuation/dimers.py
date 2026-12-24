"""Offline Q1 analysis of the frozen electronic calculations and their controls."""
import hashlib
import json
from math import isfinite, sqrt

PRIMARY = "6-31g*"
DIFFUSE = "6-31+g*"
DEBYE = 3.33564e-30
NA = 6.02214076e23
EXPECTED = ("acetonitrile", "benzonitrile", "N-methylacetamide", "ethane")


def check(condition, reason):
    if not condition:
        raise ValueError(reason)


def contrast(left, right, conversion):
    mu = right["dipole_D"][2] - left["dipole_D"][2]
    kJ = (right["Eh"] - left["Eh"]) * conversion
    gain = mu * DEBYE * 1.e6 * NA / 1000
    return dict(dmu_D=mu, dp_mC_m2_at_1_nm3=mu*DEBYE*1.e30, dU_kJ_mol=kJ,
                field_window_kJ_mol=abs(gain)*30,
                crossing_MVm=kJ/gain if abs(mu) > 1.e-5 else None,
                crossing_in_window=(kJ+10*gain)*(kJ-20*gain) <= 0 and abs(mu) > 1.e-5)


def control_slide():
    """Neutral trial charge group in units of elementary charge and Angstrom."""
    sites = [(1., (.1, .2, 1.)), (-.5, (1., 0., 0.)), (-.5, (0., 1., 0.))]
    def dipole(axis, shift):
        return sum(q*(p[axis] + shift[axis]) for q, p in sites)
    return max(abs(dipole(i, (5., 4., 2.5))-dipole(i, (0., 0., 0.))) for i in range(3))


def study(raw, identities):
    header, *records = [json.loads(line) for line in raw.splitlines()]
    check(header["schema"] == "quiet.dimer.v1" and header["status"] == "Estimated" and
          header["admitted"] is False and header["grants"] == [] and
          header["inventory_sha256"] == hashlib.sha256(identities).hexdigest(), "wrong provenance")
    inventory = json.loads(identities)["molecules"]
    check(tuple(x["name"] for x in inventory) == EXPECTED and len(records) == 69, "incomplete electronic run")
    results = {}
    geometries = {}
    audit = None
    for row in records:
        name = row["name"]
        if row["kind"] == "pair":
            key = (name, row["basis"], row["y_A"], row["x_A"], row["turn_deg"])
            check(key not in results and "refusal" not in row and row["min_A"] >= 1.2 and
                  0 < row["cycles"] <= 75 and len(row["dipole_D"]) == 3 and
                  all(isfinite(x) for x in (*row["dipole_D"], row["Eh"])), "unresolved dimer")
            results[key] = row
        elif row["kind"] == "geometry":
            check(name not in geometries and row["converged_starts"] >= 1, "invalid monomer")
            geometries[name] = row
        elif row["kind"] == "audit" and name == EXPECTED[0] and audit is None:
            audit = row
        else:
            raise ValueError("unexpected record")
    check(audit is not None and len(results) == 64, "missing audit or pair")
    contrasts = []
    for item in inventory:
        name = item["name"]
        geometry = geometries[name]
        check(geometry["id"] == item["id"], "monomer ID changed")
        for basis in (PRIMARY, DIFFUSE):
            for y in (4, 5):
                ref, slip, turn = [results[name, basis, y, x, a] for x, a in [(0, 0), (5, 0), (5, 90)]]
                factor = header["hartree_kJ_mol"]
                row = dict(name=name, gap_A=y, basis=basis, slide=contrast(ref, slip, factor),
                           turn=contrast(slip, turn, factor), combined=contrast(ref, turn, factor))
                if basis == PRIMARY:
                    row["halfway"] = contrast(ref, results[name, basis, y, 2.5, 0], factor)
                    row["opposite"] = contrast(ref, results[name, basis, y, -5, 0], factor)
                contrasts.append(row)

    target = results[EXPECTED[0], PRIMARY, 4, 5, 0]
    mu = target["dipole_D"][2]
    derivative = -header["au_D"]*(audit["field_Eh"][1]-audit["field_Eh"][0])/(2*audit["h_au"])
    controls = dict(derivative_error_D=abs(mu-derivative),
                    exchange_delta_D=abs(mu-audit["exchange"]["dipole_D"][2]),
                    direct_delta_D=abs(mu-audit["direct"]["dipole_D"][2]),
                    neutral_slide_eA=control_slide(), min_contact_A=min(r["min_A"] for r in results.values()))
    check(controls["derivative_error_D"] < 1.e-4 and controls["exchange_delta_D"] < 1.e-5
          and controls["direct_delta_D"] < .01, "failed electronic consistency control")

    def summary(basis):
        sample = [r for r in contrasts if r["basis"] == basis and r["name"] != "ethane"]
        slide = [abs(r["slide"]["dmu_D"]) for r in sample]
        turn = [abs(r["turn"]["dmu_D"]) for r in sample]
        return dict(slide_below=sum(x < 1.2 for x in slide), turn_above=sum(x > 1.2 for x in turn),
                    n=len(sample), worst_slide_D=max(slide), min_turn_D=min(turn), max_turn_D=max(turn),
                    combined_crossings=sum(r["combined"]["crossing_in_window"] for r in sample))
    main = summary(PRIMARY)
    return dict(score={"slide": main["slide_below"] == 6, "turn": main["turn_above"] >= 4},
                primary=main, diffuse=summary(DIFFUSE), audit=controls, contrasts=contrasts,
                per_nm3_D=.004*1.e-27/DEBYE, per_domain_D=.004*125.e-27/DEBYE)
