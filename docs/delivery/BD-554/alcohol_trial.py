"""Five binary eutectics from pure cards alone. No reader for the test article here."""
import argparse
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from triester_trial import (activity_inputs, component_ids, document, fingerprint, identifiers,
                            library, MELT, model, pinned, property_name, save, thermal, values)

# ThermoML group number, shorter chain, longer chain, count of invariant readings.
SYSTEMS = ((2, 8, 12, 9), (4, 8, 14, 13), (6, 10, 14, 14), (8, 10, 16, 17), (10, 12, 18, 9))
OCTANOL = "KBPLFHHGFOOTCA-UHFFFAOYSA-N"
P = 101325  # assumed common pressure, not a measured field
DESIGN = Path("alcohol-input.json")
FORECAST = Path("alcohol-forecast.json")


def alcohol(n):
    return "C"*n + "O"


def project():
    cards, _ = library()
    refs = {k: vars(v) for k, v in cards.items() if model.structure(k)[0] == "alcohol"}
    assert set(refs) == {alcohol(n) for n in range(10, 19, 2)}
    jobs = {}
    for number, n, m, _ in SYSTEMS:
        target, partner = alcohol(n), alcohol(m)
        jobs[str(number)] = dict(smiles=target, partner_smiles=partner, partner=refs[partner],
                                 library={k: v for k, v in refs.items() if k != target},
                                 basis="mole", target_fractions=[.5], include_crystal=True)
    # The required feed above is arbitrary. Only invariant predictions enter the scores.
    return dict(jobs=jobs, parameters=activity_inputs({"CH3": "[1]CH2", "CH2": "[1]CH2", "OH": "[5]OH"}))


def forecast(design):
    rows = {}
    for key, args in design["jobs"].items():
        target = args["smiles"]
        assert target not in args["library"]
        out = thermal.estimate(dict(operation="mixture", inputs=args))
        assert not out["admitted"] and not out["grants"]
        pure = out["pure"]
        temperatures = {name: curve["eutectic_K"] for name, curve in out["curves"].items()}
        near = alcohol(pure["nearest_n"])
        single = thermal.melting(target, {near: args["library"][near]["tm_K"]})
        best = pure["crystal"]
        partner = model.Solid(**args["partner"])
        temperatures["one"] = model.invariant([model.Solid(**dict(best, tm_K=single["tm_K"])), partner])[0]
        try:
            group = thermal.group_mixture(out, partner, design["parameters"], P)
            assert group["temperature_input"] == "crystal" and not group["admitted"]
            lo, hi = group["eutectic"]["temperature_interval_K"]
            assert 0 <= hi-lo < 1e-6
            temperatures["group"] = (lo+hi)/2
        except model.DomainError as exc:
            temperatures["group"] = exc.detail
        rows[key] = dict(temperatures_K=temperatures, target_card=best, train=pure["train"])
    return model.report(design=fingerprint(design), jobs=rows)


def controls(design, predictions):
    """Substitute only the pure melting temperature after freezing the other arms."""
    assert predictions["design"] == fingerprint(design)
    doc = document(pinned(Path("quarantine/j.tca.2014.05.022.json"),
                          "0cb5af7a4d4eb59d531c5ec83d996444dda1db8ceff3546bd379bf15b722bf09"))
    assert identifiers(doc)[1] == OCTANOL
    group, = [g for g in doc["PureOrMixtureData"] if component_ids(g) == (1,) and property_name(g) == MELT]
    assert "Liquid" in {v["ePhase"] for v in group["PhaseID"]}
    tm, = values(group)
    cards, _ = library()
    temps = {k: c.tm_K for k, c in cards.items()} | {alcohol(8): tm}
    rows = {}
    for k, args in design["jobs"].items():
        card = dict(predictions["jobs"][k]["target_card"], tm_K=temps[args["smiles"]])
        rows[k] = model.invariant([model.Solid(**card), model.Solid(**args["partner"])])[0]
    return model.report(forecast=fingerprint(predictions), temperatures_K=rows)


def curve_forecast(design):
    """Last-solid interpretation, with unchanged pure inputs and two simple controls."""
    rows = {}
    for key, job in design["jobs"].items():
        a, b = job["target"], job["partner"]
        xs = job["x_first"]
        out = thermal.estimate(dict(operation="crystal_curve", inputs=dict(
            pair=job["pair"], temperatures=[dict(tm_K=c["tm_K"]) for c in (a,b)],
            fusion_J_mol=[c["fusion_J_mol"] for c in (a,b)],
            target_x=xs, parameters=design["parameters"])))
        assert not out["admitted"] and not out["grants"] and out["target_x"] == xs
        rows[key] = dict(x_first=xs, ideal=out["ideal_K"], group=out["unifac_K"],
                         invariant=[job["invariant_K"]]*len(xs),
                         chord=[x*a["tm_K"]+(1-x)*b["tm_K"] for x in xs])
    return model.report(design=fingerprint(design), jobs=rows)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=["project", "forecast", "controls", "curve"])
    action = parser.parse_args().step
    if action == "project":
        save(DESIGN, project())
    elif action == "forecast":
        save(FORECAST, forecast(document(DESIGN.read_bytes())))
    elif action == "curve":
        save(Path("curve-forecast.json"), curve_forecast(document(Path("curve-input.json").read_bytes())))
    else:
        save(Path("alcohol-control.json"), controls(project(), document(FORECAST.read_bytes())))
