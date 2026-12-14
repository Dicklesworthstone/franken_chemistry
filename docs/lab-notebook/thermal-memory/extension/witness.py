"""Post-reveal engineering scenarios. No rate, transmission or diffusivity in this file was measured."""
import json
from pathlib import Path
import sys
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cold_start import OLD, digest, library, model, save
from thermal import estimate
from mask import extract


def recipe():
    refs, _ = library()
    lock = json.loads((OLD / "lock.json").read_bytes())
    assert digest(OLD / "predictions.json") == lock["prediction"]
    assert digest(OLD / "split.toml") == lock["code"]["docs/lab-notebook/thermal-memory/split.toml"]
    slots = tomllib.loads((OLD / "split.toml").read_text())["slot"]
    pairs = [slot["smiles"] for slot in slots]
    assert pairs[:2] == pairs[2:] and len(pairs) == 4
    mg = json.loads((OLD / "predictions.json").read_bytes())["design"]["mg"]
    assert mg == [round(1000 * float(s["amount"])) for s in slots]
    return [refs[key] for key in pairs[:2]], pairs[:2], [[g/1000 for g in mg[i:i+2]] for i in (0, 2)]


def chord_window(cards, limit_K):
    """Interpolate original liquidus plus reported expanded T uncertainty. Only a sensitivity test."""
    data = extract("2014")
    path = Path("quarantine/j.fluid.2014.01.004.json")
    assert data["sha256"] == digest(path)
    groups = {r["nPureOrMixtureDataNumber"]: r for r in json.loads(path.read_bytes())["PureOrMixtureData"]}
    points = {}
    for row in data["points"]:
        if row["ids"] != [1, 4] or row["x"] is None:
            continue
        value, = groups[row["group"]]["NumValues"][row["row"]]["PropertyValue"]
        upper = value["nPropValue"] + value["CombinedUncertainty"]["nCombExpandUncertValue"]
        x = row["x"]
        points[x] = max(points.get(x, 0.), upper)
    roots = []
    ordered = sorted(points.items())
    for (a, ta), (b, tb) in zip(ordered, ordered[1:]):
        if (ta - limit_K) * (tb - limit_K) < 0:
            assert b-a < .2
            x = a + (b-a) * (limit_K-ta)/(tb-ta)
            roots.append(x * cards[0].g_mol / (x*cards[0].g_mol + (1-x)*cards[1].g_mol))
    assert len(roots) == 2 and points[0.] > limit_K and points[1.] > limit_K
    return roots


def scenarios():
    cards, keys, grams = recipe()
    transport = estimate(dict(operation="transport", inputs=dict(temperature_K=315.15, viscosity_Pa_s=.01,
                         radius_m=4e-10, density_kg_m3=850, area_m2=1e-4, length_m=.001)))
    window = chord_window(cards, 304.15)
    basis = "Illustrative kinetics, optics and transport. No lab calibration."
    default = dict(library={k: vars(p) for k, p in zip(keys, cards)}, pair=keys, grams=grams,
                   hot_K=315.15, hot_s=60, cold_K=293.15, cold_s=120, read_K=305.15, read_s=60,
                   hazards_per_s=[.02, .02], growth_s=30, melt_s=10, source=basis,
                   optics=dict(full_solid_T=.15, threshold=.7, error=.03))
    def run(k, **kw):
        return estimate(dict(operation="history", inputs=dict(default, exchange_g_s=k, **kw)))

    layers = {}
    for microns in (50, 100, 1000):
        layers[str(microns)] = estimate(dict(operation="lamella", inputs=dict(
            grams=grams, acid_window=window, hold_s=60, thickness_m=microns/1e6,
            diffusivity_m2_s=transport["diffusivity_m2_s"])))
    # Matched unfilled DSC rows only, Materials 2013 Tables 2 and 5.
    scans = {}
    for name, heating, cooling in [
        ("TD-CA", [19.13, 22.74, 25.49], [13.32, 11.93, 10.63]),
        ("TD-LA", [24.40, 26.59, 27.91], [24.43, 21.94, 18.65]),
        ("TD-MA", [34.45, 36.46, 38.05], [31.98, 30.51, 29.43]),
    ]:
        scans[name] = estimate(dict(operation="scan", inputs=dict(
            heating_C=heating, cooling_C=cooling, cold_C=20, hot_C=42, guard_K=1,
            source="10.3390/ma6104758 unfilled " + name)))
    scans["TD-LA-2016"] = estimate(dict(operation="scan", inputs=dict(
        heating_C=[24.2, 26.5, 28.8], cooling_C=[24.8, 22, 19.9], cold_C=20, hot_C=42,
        guard_K=1, source="10.3390/ma9110896 Table 4 unfilled TD-LA")))
    return model.report(assumptions={k: v for k, v in default.items() if k != "library"},
                        intact=run(0), diffusion_channel=run(transport["exchange_g_s"]),
                        rapid_exchange=run(1), short_read=run(1, read_s=2), no_nuclei=run(0, hazards_per_s=[0, 0]),
                        longer_hold=run(1, cold_s=300), missing_optics=run(0, optics=None),
                        acid_mass_window=window, transport=transport, bilayer_um=layers, DSC=scans)


if __name__ == "__main__":
    save(Path("witness.json"), scenarios())
