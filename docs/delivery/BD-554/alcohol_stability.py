"""Post-reveal liquid stability of the five exposed alcohol pairs. No fit or feed inference."""
import argparse
from fractions import Fraction
from hashlib import sha256
from html import unescape
import json
from math import inf, nextafter
from pathlib import Path
import re
from statistics import median
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import alcohol_score as score
from alcohol_score import trial
from thermal_estimates import report
from thermal_equilibrium import outward
from triester_trial import HEAT

SOURCES = {
    "je0340856": "71513512e1cb1a1ab625792a918919dd058716d365b082a49dd11c274bab7778",
    "je025524o": "eaa1d68639bd611cc21db02cbc40e342528374a2f176fd4be4b53af1c83159a1",
}


def webbook_transitions():
    """Pin the two SI tables, excluding unrelated site markup and transient tokens."""
    _, ids = trial.library()
    tables = [
        ("C111875", trial.OCTANOL, "Enthalpy of fusion",
         "9fb56e7923c2d7f9281a26284b53b9f56b020454c6f9c668ebe0f2d90ee79580"),
        ("C112721", ids[trial.alcohol(14)], "Enthalpy of phase transition",
         "65d6a7e10c7ceb62384b62f51b4dbacee743ff362ebe9bc240a445d0cedf29f4"),
    ]
    result, transitions = {}, {}
    unresolved = 0
    for cas, identity, title, digest in tables:
        page = Path("quarantine", cas+".html").read_text(encoding="utf8")
        assert f'<span class="inchi-text">{identity}</span>' in page
        table, = re.findall(f'<table class="data" aria-label="{title}">.*?</table>', page, re.S)
        assert sha256(table.encode()).hexdigest() == digest
        assert "kJ/mol" in table and "Temperature (K)" in table
        for row in re.findall('<tr class="exp">(.*?)</tr>', table, re.S):
            h, t, *phases = re.findall('<td class="right-nowrap">(.*?)</td>', unescape(row), re.S)
            if phases and phases[-1] != "liquid":
                # Do not complete the archive's unnamed destination by guesswork.
                initial, final = (s.split(", ")[1] for s in phases)
                if not final:
                    unresolved += 1
                    continue
                assert (initial,final) not in transitions
                transitions[initial,final] = Fraction(t), Fraction(h)*1000
                continue
            key = phases[0].split(", ")[1] if phases else "octanol"
            assert key not in result
            result[key] = constant(dict(tm_K=float(t), fusion_J_mol=float(Fraction(h)*1000)))
    assert result.keys() == {"octanol", "α", "β"}
    assert transitions.keys() == {("β","α")} and unresolved == 1
    return result, transitions["β","α"], unresolved


def webbook():
    return webbook_transitions()[0]


def measurement(row, prop_number):
    entry, = row["PropertyValue"]
    assert entry["nPropNumber"] == prop_number
    value = entry["nPropValue"]
    width = entry["CombinedUncertainty"]["nCombExpandUncertValue"]
    assert 0 < width < value
    return Fraction(str(value)), Fraction(str(width))


def calorimetry():
    """Read only the pure transitions and tabulated heat capacities at the transition."""
    docs = {}
    for key, digest in SOURCES.items():
        doc = trial.document(trial.pinned(Path("quarantine", key + ".json"), digest))
        assert doc["Citation"]["sDOI"] == "10.1021/" + key
        docs[key] = doc
    _, ids = trial.library()
    ids[trial.alcohol(8)] = trial.OCTANOL
    cards = {}
    for n, part, start in [(8, 3, 21), (10, 4, 31), (12, 1, 1)]:
        name = trial.alcohol(n)
        doc = docs["je025524o" if n == 12 else "je0340856"]
        assert trial.identifiers(doc)[part] == ids[name]
        groups = {g["nPureOrMixtureDataNumber"]:g for g in doc["PureOrMixtureData"]}
        assert len(groups) == len(doc["PureOrMixtureData"])
        heat, melt, crystal, liquid = [groups[start+i] for i in (0, 1, 4, 5)]
        assert all(trial.component_ids(g) == (part,) for g in (heat, melt, crystal, liquid))
        assert trial.property_name(heat) == HEAT and trial.property_name(melt) == "Triple point temperature, K"
        readings = []
        for g in heat, melt:
            assert {p["ePhase"] for p in g["PhaseID"]} == {"Crystal", "Liquid", "Gas"}
            row, = g["NumValues"]
            readings.append(measurement(row, g["Property"][0]["nPropNumber"]))
        (h, dh), (t, dt) = readings
        capacities = []
        for g, phase in ((crystal, "Crystal"), (liquid, "Liquid")):
            mode = "constant" if n == 12 else "saturation"
            assert trial.property_name(g) == f"Molar heat capacity at {mode} pressure, J/K/mol"
            if n == 12:
                c, = g["Constraint"]
                assert c["ConstraintID"]["ConstraintType"]["ePressure"] == "Pressure, kPa"
                assert c["nConstraintValue"]*1000 == trial.P
            var, = g["Variable"]
            prop, = g["Property"]
            assert var["VariableID"]["VariableType"]["eTemperature"] == "Temperature, K"
            assert var["VarPhaseID"]["eVarPhase"] == prop["PropPhaseID"]["ePropPhase"] == phase
            row, = [r for r in g["NumValues"] if Fraction(str(r["VariableValue"][0]["nVarValue"])) == t]
            value, = row["VariableValue"]
            assert value["nVarNumber"] == var["nVarNumber"]
            capacities.append(measurement(row, prop["nPropNumber"]))
        (s, ds), (l, dl) = capacities
        cards[name] = dict(tm_K=(t,dt), fusion_J_mol=(1000*h,1000*dh), delta_cp_J_mol_K=(l-s,dl+ds))
    return cards


def band(t, width):
    if isinstance(t, Fraction):
        return [outward(t-width, True), outward(t+width, False)]
    return [nextafter(t-width, -inf), nextafter(t+width, inf)] if width else [t,t]


def constant(card):
    return dict(pressure_Pa=trial.P, tm_K=[card["tm_K"]]*2, fusion_J_mol=[card["fusion_J_mol"]]*2,
                delta_cp_J_mol_K=[0,0])


def substitute(record, mode):
    card = dict(pressure_Pa=trial.P)
    for key, (v, width) in record.items():
        if key == "delta_cp_J_mol_K" and mode == "transition":
            v = 0
        card[key] = band(v, width if mode == "bands" else 0)
    return card


def check_liquid(pair, cards, interval, **options):
    out = trial.thermal.estimate(dict(operation="liquid_stability",
        inputs=dict(pair=pair, pressure_Pa=trial.P, temperature_interval_K=interval, cards=cards, **options)))
    assert not out["admitted"] and not out["grants"] and out["x_first_interval"] == [0, 1]
    assert out["ideal_excluded"] == (out["excess_G_J_mol_upper"] < 0)
    return out


def evaluate(pair, cards, rows, *, competing=None):
    """Keep each row separate. A group median is a sensitivity point only."""
    center = median(t for t, _ in rows)
    point = check_liquid(pair, cards, [center,center])
    result = dict(n=len(rows), median_minimum_stabilization_J_mol=max(0, -point["excess_G_J_mol_upper"]),
                  median_single_pure_drop_J_mol_lower=[point["single_pure_drop_J_mol_lower"][s] for s in pair],
                  median_min_ln_gamma_upper=point["min_ln_gamma_upper"])
    for key, radius in (("reported", None), ("stress", 3)):
        values = [check_liquid(pair, cards, band(t, w if radius is None else radius)) for t,w in rows]
        result[key] = dict(excluded=sum(r["ideal_excluded"] for r in values),
                           weakest_minimum_J_mol=max(0, -max(r["excess_G_J_mol_upper"] for r in values)),
                           strongest_minimum_J_mol=max(0, -min(r["excess_G_J_mol_upper"] for r in values)))
        if competing is not None:
            screens = [r["form_competition"][competing] for r in values]
            result[key]["sole_candidate"] = {
                k:sum(s["possible_crystals"] == [k] and not s["pure_liquid_possible"] for s in screens)
                for k in cards[competing]["forms"]}
    return result


def form_cards(book, dt, dh, width):
    forms = {}
    for k in ("α","β"):
        m, h = (Fraction(str(book[k][name][0])) for name in ("tm_K", "fusion_J_mol"))
        forms[k] = dict(pressure_Pa=trial.P, tm_K=band(m,dt), fusion_J_mol=band(h,dh),
                        delta_cp_J_mol_K=band(Fraction(0),width))
    return forms


def capacity_limit(pure):
    # Stress scale only. Transfer no measured Cp or confidence claim to C14.
    return max(abs(v)+w for v,w in (p["delta_cp_J_mol_K"] for p in pure.values()))


def replay_forms():
    """Compete both fusion entries. The solid transition tests closure and is never a second heat."""
    jobs, _, _ = score.locked()
    pure = calorimetry()
    book, (temp, heat), unresolved = webbook_transitions()
    readings = score.readings(trial.document(trial.pinned(Path("quarantine", score.ARTICLE+".json"),
                                                        score.SOURCE)))
    species = trial.alcohol(14)
    cap = capacity_limit(pure)
    results = {}
    for mode in ("central", "rounding", "capacity_stress"):
        dt, dh = (0,0) if mode == "central" else (Fraction(1,20), Fraction(1,2))
        width = cap if mode == "capacity_stress" else Fraction(0)
        forms = form_cards(book, dt, dh, width)
        transition = dict(pressure_Pa=trial.P, initial="β", final="α", temperature_K=band(temp,dt),
                          enthalpy_J_mol=band(heat,dh))
        cycle = trial.thermal.estimate(dict(operation="transition_cycle",
            inputs=dict(smiles=species, pressure_Pa=trial.P, forms=forms, transition=transition)))
        assert not cycle["admitted"] and not cycle["grants"]
        pairs = {}
        for k, job in jobs.items():
            if job["partner_smiles"] != species:
                continue
            target = job["smiles"]
            cards = {target:substitute(pure[target],"bands"), species:dict(forms=forms)}
            pairs[k] = evaluate([target,species], cards, readings[k], competing=species)
        assert {k:r["n"] for k,r in pairs.items()} == {"4":13, "6":14}
        results[mode] = dict(cycle=cycle, pairs=pairs, abs_delta_cp_limit_J_mol_K=float(width))
    return report(post_reveal=True, independent_custody_verified=False, original_forecast=score.FORECAST,
                  source=score.SOURCE, pure_sources=SOURCES, scenarios=results,
                  unresolved_phase_destinations=unresolved,
                  basis="Conditional on access to both pure forms and transfer to one pressure. "
                        "Rounding and heat capacity ranges are sensitivity tests. No event assignment.")


def replay_groups():
    """No observed mole fractions or fitted coefficients. Check both pure-input choices."""
    jobs, predicted, _ = score.locked()
    design = trial.project()
    assert trial.fingerprint(design) == score.DESIGN
    pure = calorimetry()
    inputs = {k:substitute(card,"bands") for k,card in pure.items()}
    inputs[trial.alcohol(14)] = dict(forms=form_cards(webbook(), Fraction(1,20), Fraction(1,2),
                                                     capacity_limit(pure)))
    readings = score.readings(trial.document(trial.pinned(Path("quarantine", score.ARTICLE+".json"),
                                                        score.SOURCE)))
    results = {}
    for key, job in jobs.items():
        a, b = job["smiles"], job["partner_smiles"]
        counts = {k:trial.thermal.crystal.groups(k) for k in (a,b)}
        frozen = {a:constant(predicted[key]["target_card"]), b:constant(job["partner"])}
        measured = {a:inputs[a], b:inputs.get(b, frozen[b])}
        result = dict(n=len(readings[key]), partner_updated=b in inputs)
        for mode, cards in (("frozen",frozen), ("substituted",measured)):
            result[mode] = {}
            for label, width in (("reported",None), ("stress",3)):
                rows = [check_liquid([a,b], cards, band(t, w if width is None else width),
                                     counts=counts, parameters=design["parameters"]) for t,w in readings[key]]
                gaps = [r["group_stability"]["gap_J_mol_lower"] for r in rows]
                assert all(not r["group_stability"]["excluded"] or r["ideal_excluded"] for r in rows)
                result[mode][label] = dict(ideal_excluded=sum(r["ideal_excluded"] for r in rows),
                    group_excluded=sum(r["group_stability"]["excluded"] for r in rows),
                    minimum_gap_J_mol=min(gaps), median_gap_J_mol=median(gaps), maximum_gap_J_mol=max(gaps))
        results[key] = result
    return report(post_reveal=True, independent_custody_verified=False, original_forecast=score.FORECAST,
                  source=score.SOURCE, pure_sources=SOURCES, pairs=results,
                  basis="Original UNIFAC at any liquid composition, conditional on pure inputs, common pressure "
                        "and stable equilibrium. Positive gaps exclude, zero is inconclusive.")


def replay():
    jobs, predicted, _ = score.locked()
    pure, book = calorimetry(), webbook()
    doc = trial.document(trial.pinned(Path("quarantine", score.ARTICLE+".json"), score.SOURCE))
    readings = score.readings(doc)
    results = {}
    for k, job in jobs.items():
        a, b = job["smiles"], job["partner_smiles"]
        rows = readings[k]
        cards = {a:constant(predicted[k]["target_card"]), b:constant(job["partner"])}
        arms = {"frozen":evaluate([a,b], cards, rows)}
        # Independent check against the locked forward root, for both width rules.
        root = predicted[k]["temperatures_K"]["crystal"]
        assert arms["frozen"]["reported"]["excluded"] == sum(t+w < root for t,w in rows)
        assert arms["frozen"]["stress"]["excluded"] == sum(t+3 < root for t,_ in rows)
        # One substitution at a time. The archive's triple-point control
        # is distinct from the original normal-melting control.
        for key in ("tm_K", "fusion_J_mol"):
            value = band(pure[a][key][0], 0)
            arms[key] = evaluate([a,b], {a:{**cards[a], key:value}, b:cards[b]}, rows)
        for mode in ("transition", "capacity", "bands"):
            arms[mode] = evaluate([a,b], {**cards, a:substitute(pure[a], mode)}, rows)
        if b in pure:
            arms["both_bands"] = evaluate([a,b], {s:substitute(pure[s], "bands") for s in (a,b)}, rows)
        if a == trial.alcohol(8):
            arms["webbook"] = evaluate([a,b], {**cards, a:book["octanol"]}, rows)
        if b == trial.alcohol(14):
            for label in ("α", "β"):
                arms[label] = evaluate([a,b], {a:substitute(pure[a], "bands"), b:book[label]}, rows)
        results[k] = arms
    return report(post_reveal=True, independent_custody_verified=False, original_forecast=score.FORECAST,
                  source=score.SOURCE, pure_sources=SOURCES, pairs=results,
                  basis="Conditional on stable equilibrium, pressure transfer and pure thermodynamic inputs. "
                        "Heat capacities at the transition are extrapolated. These are sensitivity tests.")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    parser = argparse.ArgumentParser(description=__doc__)
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--forms", action="store_true", help="cross-check the two named C14 forms")
    choice.add_argument("--groups", action="store_true", help="bound original UNIFAC over all compositions")
    args = parser.parse_args()
    result = replay_groups() if args.groups else replay_forms() if args.forms else replay()
    print(json.dumps(result, allow_nan=False, sort_keys=True, indent=1))
