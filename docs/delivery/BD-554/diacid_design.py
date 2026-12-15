"""Compare residual crystal masses after replaying the frozen diacid study in its private workspace."""
import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lab-notebook/thermal-memory/extension"))
import diacid_score as study


def compare(probe, mass_fraction_error):
    """Use only the selected pair and original switches. Keep the scorer and predictions unchanged."""
    trial = study.trial
    design = study.document(study.pinned(Path("isolated") / trial.INPUT, trial.DESIGN))
    frozen = study.document(study.pinned(Path("isolated") / trial.OUTPUT, study.FORECAST))
    abstract = study.abstract_values(study.document(study.pinned(trial.RAW, trial.SOURCE)))
    ids = tuple(n-5 for n in probe["carbons"])
    forecast, = [p for p in frozen["pairs"] if tuple(p["ids"]) == ids]
    switches = [forecast[k]["eutectic"]["x_first_interval"] for k in study.ARMS]
    model_range = [min(x[0] for x in switches), max(x[1] for x in switches)]
    reported = abstract[ids][1]
    low, high = sorted((model_range, [reported, reported]))
    cards = [design["cards"][i-1] for i in ids]
    names = [c["name"] for c in cards]
    # Nominal g/mol for saturated straight-chain diacids, C_n H_(2n-2) O_4.
    masses = {k: n*12.011 + (2*n-2)*1.008 + 4*15.999 for k, n in zip(names, probe["carbons"], strict=True)}
    result = trial.lt.thermal.estimate(dict(operation="eutectic_contrast", inputs=dict(
        pair=names, pressure_Pa=design["pressure_Pa"], low_x_first=low, high_x_first=high,
        molar_mass_g_mol=masses, target_x_first=probe["x_first"], mass_fraction_error=mass_fraction_error)))

    # Check that both complete model curves actually assign the predicted primary species here.
    phases = {c["name"]: trial.lt.data(c, None, design["pressure_Pa"]) for c in cards}
    counts = {c["name"]: {"CH2": c["carbons"]-2, "COOH": 2} for c in cards}
    expected = names[probe["carbons"].index(probe["models_last_carbon"])]
    temperatures = {}
    for arm, op in zip(study.ARMS, ("phase_curve", "group_phase_curve"), strict=True):
        args = dict(pair=names, phases=phases, target_x=[result["maximin"]["x_first"]])
        if arm == "group":
            args.update(parameters=design["parameters"], counts=counts)
        curve = trial.lt.thermal.estimate(dict(operation=op, inputs=args))
        point, = curve["points"]
        trial.model.check({s["smiles"] for s in point["possible_last_solids"]} == {expected},
                          "unresolved primary crystal at the comparison feed")
        temperatures[arm] = point["liquidus_interval_K"]
    return dict(primary_mass=result, maximin_liquidus_interval_K=temperatures)


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--mass-fraction-error", type=float, default=0, help="absolute half-width on feed mass fraction")
    cli.add_argument("--audit", action="store_true", help="also return the original study rows and audit")
    args = cli.parse_args()
    try:
        report = study.run(with_audit=True)
        probe = report["post_reveal_experiment"]
        probe.update(compare(probe, args.mass_fraction_error))
        print(json.dumps(report if args.audit else study.trial.model.report(**probe), allow_nan=False))
        return 0
    except study.trial.model.DomainError as exc:
        detail = exc.detail
    except (OSError, ArithmeticError, AssertionError, LookupError, TypeError, ValueError) as exc:
        detail = study.trial.model.report(refusal="FCHEM-DATA-COMPOSITION-ENCLOSURE",
                                          cause=f"unresolved diacid replay ({type(exc).__name__})",
                                          fix="Check the original quarantine and isolated archives and run with assertions enabled.")
    print(json.dumps(detail, allow_nan=False))
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
