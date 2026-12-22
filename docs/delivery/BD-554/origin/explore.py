"""Write a standalone interactive coexistence diagram from the archived potentials."""

import argparse
import hashlib
import json
import math
import sys
from itertools import pairwise
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import bond_check
import exterior
import exterior_angles
import exterior_check
import exterior_contrast
import exterior_gas
import exterior_grid
import exterior_inputs
import exterior_omit
import exterior_paired
import exterior_precision
import exterior_rank
import fluid
import forecast
import gas_support
import hydrogen
import hydrogen_phase
import increment
import isobar
import pressure
import score
import stretch_paths
import stretch_relax
import tail_design
import tail_minimum
import tail_resolution
import tilt
import tilt_check
import triple
import triple_check
import twist
import virial
import well_paths
import window_anchor
import window_blend
import window_check
import window_drivers
import window_noise
import window_orient
import window_paths
from study import check, read_json, refusal


def sampled_points(frozen):
    """Attach only the two actual states sampled on this interaction and mesh."""
    points = []
    for name, (_, protocol) in pressure.SAMPLES.items():
        data = pressure.read_sample(name)
        point = data["target"]
        check(point == frozen["coexistence"][protocol.index], "incompatible rotor data")
        pairs = []
        for gas, liquid in zip(data["runs"][::2], data["runs"][1::2], strict=True):
            result = pressure.energy_test(point, gas, liquid)
            pairs.append(
                {
                    "n": gas["particles"],
                    "energy": result["delta_U_J_mol"] / 1000,
                    "se": result["SE_J_mol"] / 1000,
                    "pressureGap": (liquid["Z"][0]["pressure_Pa"] - gas["Z"][0]["pressure_Pa"]) / 1e6,
                }
            )
        points.append({**point, "test": {"model": result["closure_delta_U_J_mol"] / 1000, "pairs": pairs}})
    return points


def composite(name):
    """Rebuild the retrospective interaction, without consulting comparison tables."""
    matched, _, _ = increment.fixed_inputs()
    if name == "H2":
        virial.validate(matched)
        fine, w = virial.grid(matched, "fine")
        return fluid.PairFluid(hydrogen.RADII, fine["composite"], w), score.load_diagnostic("virial.json")[
            "H2"
        ]["composite"]["fluid"]
    report = score.load_diagnostic("increment.json")
    raw = virial.frozen("N2", "primary")
    angles, mp2 = increment.mesh(raw)
    return fluid.PairFluid(increment.RADII, mp2 + report["delta_K"], angles[:, -1]), report["classical"]


def qz_models():
    result = score.load_diagnostic("basis.json")
    blob = (HERE / "diagnostics/N2.grid.json").read_bytes()
    check(hashlib.sha256(blob).hexdigest() == result["input_sha256"][1], "changed QZ grid")
    angles, mp2 = increment.mesh(read_json(blob))
    delta = score.load_diagnostic("increment.json")["delta_K"]
    return {
        "qz": (fluid.PairFluid(increment.RADII, mp2, angles[:, -1]), result["MP2"]["phase"]["QZ"]),
        "qz_cc": (
            fluid.PairFluid(increment.RADII, mp2 + delta, angles[:, -1]),
            result["composite"]["phase"]["QZ"],
        ),
    }


def matched_models():
    result = {}
    for label, u, weights, prediction in bond_check.matched_surfaces():
        key = "matched" if label == "TZ" else "matched_qz"
        result[key] = (fluid.PairFluid(increment.RADII, u, weights), prediction)
    return result


def distribution():
    study = score.load_diagnostic("populations.json")
    thermal = score.load_diagnostic("thermal.json")
    matched = score.load_diagnostic("basis-fluid.json")
    check(
        matched["finite_boxes_only"] is True
        and matched["parent_sha256"] == score.FROZEN["N2"]
        and matched["bond_sha256"] == score.DIAGNOSTICS["bond.json"]
        and matched["cutoff_A"] == 9
        and matched["temperature_K"] == 100
        and all(b["all_peaks_resolved"] for b in matched["systems"].values()),
        "incompatible fixed-bond ensemble",
    )
    check(
        thermal["numerical_only"] is True
        and thermal["all_peaks_resolved"] is True
        and thermal["prediction_sha256"]
        == hashlib.sha256((HERE / "diagnostics/response.json").read_bytes()).hexdigest(),
        "unresolved thermal comparison",
    )
    check(
        study["model"] == "cutoff_9A"
        and study["temperature_K"] == 135
        and study["finite_boxes_only"] is True
        and study["parent_sha256"] == score.FROZEN["N2"],
        "incompatible population control",
    )

    def entry(label, box, closure, temperature):
        return {
            "label": label,
            "temperature": temperature,
            "closure": closure,
            "est": box["primary"],
            "se": box["block_SE"],
            "seeds": [s["resolved"] for s in box["seed_runs"]],
        }

    boxes = [entry(f"{b['length_A']} Å", b, study["closure"], 135) for b in study["boxes"]]
    for label in ("TZ", "QZ"):
        b = matched["systems"][label]
        check(b["length_A"] == 18.5, "incompatible fixed-bond box")
        boxes.append(entry(label, b, b["closure"], 100))
    return {
        "neighbors": [
            {"temp": box["T_K"], "comparisons": test}
            for box, test in zip(thermal["boxes"], thermal["tests"], strict=True)
        ],
        "slope": thermal["slope_Pa_K"],
        "boxes": boxes,
        "change": matched["QZ_minus_TZ"],
    }


def isobar_series():
    """Keep each prediction independent of the later simulated observations."""
    lock = score.load_diagnostic("isobar.json")
    study = score.load_diagnostic("isobar-test.json")
    check(
        study["prediction_sha256"] == score.DIAGNOSTICS["isobar.json"]
        and study["numerical_only"] is True
        and study["finite_boxes_only"] is True
        and lock["source_T_K"] == 100
        and lock["interaction"]["basis"] == "QZ",
        "incompatible pressure predictions",
    )
    digest, identity, blocks = isobar.input_blocks()
    check(lock["input_sha256"] == digest and lock["interaction"] == identity, "changed isobar input")
    model = isobar.pooled_model(blocks)
    out = []
    for pred, observed in zip(lock["predictions"], study["cases"], strict=True):
        row = pred["prediction"]
        check(
            row["T_K"] == observed["T_K"] and pred["target_Pa"] == observed["target_Pa"],
            "different isobar conditions",
        )
        check(model.solve(pred["target_Pa"]) == row, "pressure endpoint no longer reproduces")
        out.append(
            {
                "target": pred["target_Pa"],
                "T": row["T_K"],
                "SE": pred["SE_fixed_pressure"]["T_K"],
                "prediction": {k: row[k] for k in lock["relative_limits"]},
                "tests": observed["comparisons"],
                "conventional": observed["closure_at_same_T"],
                "resolved": observed["resolved"],
            }
        )
    # Each intermediate point solves both equal branch mass and the requested pressure.
    # Only the two locked endpoints have new simulations or block uncertainties here.
    curve = []
    for target in range(isobar.TARGETS[0] + 10_000, isobar.TARGETS[-1], 10_000):
        state = model.solve(target)
        curve.append(
            {
                "target": target,
                "T": state["T_K"],
                "prediction": {k: state[k] for k in lock["relative_limits"]},
            }
        )
    return [out[0], *curve, out[1]]


def size_series():
    study = score.load_diagnostic("size.json")
    lock = score.load_diagnostic("isobar.json")
    check(
        study["numerical_only"] is True
        and study["finite_boxes_only"] is True
        and study["parent_sha256"] == score.FROZEN["N2"]
        and study["interaction"] == lock["interaction"]
        and study["reference_sha256"]["isobar.json"] == score.DIAGNOSTICS["isobar.json"]
        and study["cutoff_A"] == 9,
        "incompatible volume comparison",
    )
    out = []
    low, high = lock["predictions"]
    for case, pred in zip(study["cases"], (low, None, high), strict=True):
        expected = lock["source_T_K"] if pred is None else pred["prediction"]["T_K"]
        check(
            case["T_K"] == expected
            and case["small"]["length_A"] == 18.5
            and case["large"]["length_A"] == 21.5
            and case["resolved"] is True
            and case["response"]["mobile"] is True
            and ("transfer" in case) == (pred is not None)
            and "refusal" not in case,
            "unresolved volume or branch comparison",
        )
        out.append({key: case[key] for key in ("T_K", "volume", "transfer", "response") if key in case})
    repeat = score.load_diagnostic("grand-repeat.json")
    dense = score.load_diagnostic("dense.json")
    check(
        repeat["first_result_sha256"] == score.DIAGNOSTICS["size.json"]
        and dense["reference_sha256"]["grand-repeat.json"] == score.DIAGNOSTICS["grand-repeat.json"]
        and dense["reference_sha256"]["size.json"] == score.DIAGNOSTICS["size.json"]
        and dense["T_K"] == repeat["T_K"] == out[-1]["T_K"]
        and dense["activity_A3_inv"] == out[-1]["response"]["activity_A3_inv"]
        and repeat["first"] == out[-1]["response"]
        and all(row["post_selection"] is True and "refusal" not in row for row in (repeat, dense)),
        "incompatible activity follow-up",
    )
    out[-1].update(
        repeat=repeat["fresh_only"]["dense"], repeats=len(repeat["individual"]), dense=dense["primary"]
    )
    return out


def crossing_series():
    """Keep the sampling frequencies and the inferred physical law distinct."""
    result = score.load_diagnostic("crossing.json")
    ref = score.load_diagnostic("isobar-test.json")["cases"][-1]
    check(
        result["reference_sha256"] == score.DIAGNOSTICS["isobar-test.json"]
        and result["T_K"] == ref["T_K"]
        and result["activity_A3_inv"] == ref["simulation"]["primary"]["activity_A3_inv"]
        and result["length_A"] == 18.5
        and result["numerical_only"] is True
        and result["finite_boxes_only"] is True
        and result["resolved"] == all(result["gates"].values()),
        "incompatible crossing experiment",
    )
    visits = [sum(xs) for xs in zip(*(s["visits"] for s in result["streams"]), strict=True)]
    check(len(visits) == 128 and sum(visits) == result["production_sweeps"], "incomplete crossing data")
    out = {
        "visits": visits,
        "split": result["split_after"],
        "trips": result["round_trips"],
        "resolved": result["resolved"],
        "activity": result["activity_A3_inv"],
        "reference_ratio": result.get("reference_log_ratio"),
        "reference_se": result.get("reference_SE"),
    }
    if result["resolved"]:
        response = score.load_diagnostic("crossing-response.json")
        check(
            response["crossing_sha256"] == score.DIAGNOSTICS["crossing.json"]
            and response["reference_activity_A3_inv"] == result["activity_A3_inv"]
            and response["T_K"] == result["T_K"]
            and all(abs(r["change_pct"]) <= 3 for r in response["targets"]),
            "incompatible finite-box response",
        )
        out.update(
            targets=response["targets"],
            probability=result["unbiased_probability"],
            ratio=result["log_ratio"],
            se=result["SE"],
            within=result["within"],
            limit=result["limit"],
            reference=ref["simulation"]["primary"]["probability"],
        )
    return out


def bridge_series():
    """Supply the large-box comparison at its own imposed activity and count split."""
    lock = score.load_diagnostic("bridge-lock.json")
    result = score.load_diagnostic("bridge-score.json")
    visits = [sum(xs) for xs in zip(*(s["visits"] for s in result["streams"]), strict=True)]
    check(
        result["lock_sha256"] == score.DIAGNOSTICS["bridge-lock.json"]
        and result["input_sha256"] == score.DIAGNOSTICS["N2.bridge.json"]
        and all(
            result[k] == lock[k] for k in ("T_K", "activity_A3_inv", "reference_log_ratio", "reference_se")
        )
        and result["length_A"] == lock["length_A"] == 21.5
        and result["split_after"] == lock["split_after"] == 59
        and len(visits) == len(lock["reference_probability"]) == 200
        and sum(visits) == result["production_sweeps"]
        and result["resolved"] == all(result["gates"].values())
        and result["numerical_only"]
        and result["finite_boxes_only"]
        and not result["admitted"],
        "incompatible large-box exchange",
    )
    out = {
        "visits": visits,
        "split": result["split_after"],
        "trips": result["round_trips"],
        "resolved": result["resolved"],
        "activity": lock["activity_A3_inv"],
    }
    if result["resolved"]:
        check(
            len(result["unbiased_probability"]) == len(visits)
            and all(abs(r["change_pct"]) <= 3 for r in result["exploratory_targets"]),
            "incompatible large-box probability targets",
        )
        out.update(
            targets=result["exploratory_targets"],
            probability=result["unbiased_probability"],
            ratio=result["log_ratio"],
            se=result["log_ratio_error"]["se"],
            within=result["within"],
            limit=lock["limits"]["absolute_log_odds"],
            reference=lock["reference_probability"],
            reference_ratio=lock["reference_log_ratio"],
            reference_se=lock["reference_se"],
            pressure=result["pressure"],
            predicted_kPa=lock["pressure_Pa"] / 1000,
            forecast_se_kPa=lock["pressure_se_Pa"] / 1000,
        )
    return out


def time_series():
    study = score.load_diagnostic("blocking.json")
    check(study["exploratory"] and not study["admitted"], "wrong time comparison")
    out = {}
    for row, key, name in zip(
        study["cases"], ("crossing", "bridge"), ("crossing.json", "bridge-score.json"), strict=True
    ):
        ref = score.load_diagnostic(name)
        check(
            row["source_sha256"] == score.DIAGNOSTICS[name]
            and row["length_A"] == ref["length_A"]
            and math.isclose(row["log_ratio"], ref["log_ratio"], abs_tol=1e-12),
            "changed time comparison",
        )
        out[key] = {"halves": ref["by_time"], "shift": row["late_minus_early"]}
    return out


def common_series():
    """Keep the six-stream curves and the independent longer warmup separate."""
    curves = score.load_diagnostic("rounding.json")
    lock = score.load_diagnostic("drift-lock.json")
    trial = score.load_diagnostic("drift-score.json")
    shape = score.load_diagnostic("shape.json")
    check(
        curves["inputs"] == {k: score.DIAGNOSTICS[k] for k in ("crossing.json", "bridge-score.json")}
        and shape["inputs"] == {k: score.DIAGNOSTICS[k] for k in ("bridge-score.json", "drift-score.json")}
        and trial["lock_sha256"] == score.DIAGNOSTICS["drift-lock.json"]
        and trial["input_sha256"] == score.DIAGNOSTICS["N2.drift.json"]
        and trial["coverage"]
        and trial["resolved"] == shape["relaxation_resolved"]
        and trial["production_sweeps"] == lock["budget"]["production"]
        and all(trial[k]["outcome"] == shape[k + "_outcome"] for k in ("time", "start"))
        and all(row["numerical_only"] and not row["admitted"] for row in (curves, trial, shape))
        and len(curves["activity_A3_inv"]) == 25
        and len(curves["boxes"]) == 2,
        "inconsistent volume comparison",
    )
    return {
        "curves": curves,
        "limit": lock["goal"]["se_goal"],
        "trips": trial["round_trips"],
        "time": trial["time"],
        "start": trial["start"],
        "long_width": shape["drift"]["estimate"]["width_J_mol"],
        "long_width_se": shape["drift"]["se"]["width_J_mol"],
        "start_width": shape["drift"]["width_by_start_pair_J_mol"],
    }


def dilute_series():
    """Bind both dilute estimates and the pressure normalization to the same finite gas."""
    crossing = score.load_diagnostic("crossing.json")
    gas = score.load_diagnostic("dilute.json")
    anchor = score.load_diagnostic("anchor.json")
    lock = score.load_diagnostic("vapor-lock.json")
    vapor = score.load_diagnostic("vapor-score.json")
    check(
        vapor["lock_sha256"] == score.DIAGNOSTICS["vapor-lock.json"]
        and vapor["input_sha256"] == score.DIAGNOSTICS["N2.vapor.json"]
        and lock["dilute_sha256"] == score.DIAGNOSTICS["dilute.json"]
        and lock["interaction"] == gas["interaction"]
        and lock["length_A"] == gas["boxes"][1]["length_A"] == vapor["length_A"]
        and lock["T_K"] == gas["T_K"] == vapor["T_K"]
        and lock["upper"] == vapor["upper"] == 59
        and lock["activity_A3_inv"] == vapor["activity_A3_inv"]
        and lock["pressure_Pa"] == vapor["predicted_Pa"]
        and lock["SE_Pa"] == vapor["forecast_se_Pa"]
        and vapor["numerical_transfer"] == all(all(m["checks"].values()) for m in vapor["methods"].values()),
        "incompatible confined pressure estimates",
    )
    check(
        gas["crossing_sha256"] == anchor["crossing_sha256"] == score.DIAGNOSTICS["crossing.json"]
        and anchor["dilute_sha256"] == score.DIAGNOSTICS["dilute.json"]
        and gas["interaction"] == crossing["interaction"]
        and gas["T_K"] == anchor["T_K"] == crossing["T_K"]
        and gas["boxes"][0]["length_A"] == anchor["length_A"] == crossing["length_A"]
        and anchor["activity_A3_inv"] == crossing["secondary"]["activity_A3_inv"]["prediction"]
        and gas["numerical_agreement"] == all(c["pass"] for c in gas["checks"].values())
        and all(x["numerical_only"] and x["post_reveal"] and not x["admitted"] for x in (gas, anchor)),
        "incompatible dilute pressure estimates",
    )
    fine = gas["meshes"][-1]
    return {
        "T": gas["T_K"],
        "independent": fine["independent_edges_B3"],
        "closure": gas["closure_B3"],
        "isolated": [fine["B3"], gas["direct"]["B3"]],
        "boxes": [
            {
                "L": box["length_A"],
                "values": [box["periodic_A"], box["periodic_B"]],
                "shifts": [box["shift_A"], box["shift_B"]],
                "images": [[row["count"], row["B3"]["mean"]] for row in box["shells"]],
            }
            for box in gas["boxes"]
        ],
        "pressure": [anchor["methods"][k]["pressure_Pa"] for k in ("A", "B")],
        "confined": [
            {
                "old": m["old_Pa"],
                "old_se": m["old_se_Pa"],
                "new": m["pressure_Pa"],
                "se": m["se_Pa"],
                "paired_shift": m["shift_Pa"],
                "paired_se": m["paired_se_Pa"],
                "canonical": lock["pressure_Pa"],
                "canonical_se": lock["SE_Pa"],
                "se_ratio": m["se_ratio"],
            }
            for m in (vapor["methods"][k] for k in ("A", "B"))
        ],
        "transfer": vapor["numerical_transfer"],
        "gain": anchor["precision_gain"],
        "agreement": gas["numerical_agreement"],
    }


def spin_series():
    """Recover unlike-spin contributions from the three sampled mixtures, block by block."""
    full, spin = score.hydrogen_extension()
    tail = score.load_diagnostic("H2.tail-score.json")
    precision = score.load_diagnostic("H2.precision-score.json")
    joined, _ = score.hydrogen_tail()
    direct_tail = score.load_diagnostic("H2.asymptote-score.json")
    charge = score.load_diagnostic("H2.charge-score.json")
    composite = score.load_diagnostic("H2.constrained-score.json")
    check(
        charge["input_sha256"] == score.DIAGNOSTICS["H2.charge.json"]
        and charge["direct"] == direct_tail["input_sha256"] == score.DIAGNOSTICS["H2.direct.json"]
        and charge["precision"] == score.DIAGNOSTICS["H2.precision.json"]
        and composite["input_sha256"] == score.DIAGNOSTICS["H2.constrained-5z.json"]
        and composite["source"] == charge["direct"]
        and composite["usable"] is True
        and direct_tail["usable"] is True,
        "inconsistent long-range controls",
    )
    check(
        tail["source"] == score.DIAGNOSTICS["H2.5z.json"]
        and tail["input_sha256"] == precision["source"] == score.DIAGNOSTICS["H2.tail.json"]
        and precision["input_sha256"] == score.DIAGNOSTICS["H2.precision.json"]
        and tail["lock"] == precision["lock"] == score.DIAGNOSTICS["H2.tail-lock.json"],
        "different shell precision study",
    )
    study = score.load_diagnostic("rotors.json")
    control = score.load_diagnostic("H2.basis.json")
    direct = score.load_diagnostic("H2.correlation.json")
    check(direct["basis_sha256"] == score.DIAGNOSTICS["H2.basis.json"], "wrong correlation grid")
    check(control["rotors_sha256"] == score.DIAGNOSTICS["rotors.json"], "changed hydrogen control")
    fraction = study["odd_fraction"]
    check(
        fraction == 0.75
        and study["parent_sha256"] == score.FROZEN["H2"]
        and study["intermolecular_exchange"] is False,
        "unexpected spin protocol",
    )
    series = []
    for t, row, paired, cc, basis, sensitivity, outer, tight, shift, shell, fixed in zip(
        virial.TEMPERATURES,
        study["rows"],
        control["paired"],
        direct["paired"],
        full["rows"],
        spin["rows"],
        tail["rows"],
        precision["rows"],
        joined["rows"],
        direct_tail["rows"],
        composite["rows"],
        strict=True,
    ):
        check(
            shift["T_K"] == shell["T_K"] == fixed["T_K"] == t and shift["inner"] == basis["quantum"]["five"],
            "mismatched hydrogen shift",
        )
        check(
            cc["T_K"] == basis["T_K"] == outer["T_K"] == tight["T_K"] == t, "changed correlation temperature"
        )
        check(row["T_K"] == paired["T_K"] == t and row["numerical_screens_met"], "unresolved quantum control")
        samples = row["delta_blocks"]
        base = row["classical"]["cells"]
        pairs = []
        for even, normal, odd, translation in zip(
            samples["even"], samples["cells"], samples["odd"], samples["translation"], strict=True
        ):
            # Pair counts follow (1−x)², 2x(1−x), x² for a fixed mixture.
            mixed = (normal[-1] - (1 - fraction) ** 2 * even[-1] - fraction**2 * odd[-1]) / (
                2 * fraction * (1 - fraction)
            )
            pairs.append([even[-1], mixed, odd[-1], translation[-1]])
        check(
            len(pairs) == study["blocks"] and all(math.isfinite(v) for p in pairs for v in p),
            "missing spin pair block",
        )
        series.append(
            {
                "T": t,
                "base": base,
                "pairs": pairs,
                "electronic": {key: values[-1] for key, values in cc["B2"].items()},
                "radial": cc["changes"]["radial"],
                "five": {
                    "pairs": [[p[-1] for p in block] for block in sensitivity["blocks"]],
                    "range": sensitivity["range"],
                    "sensitivity": sensitivity["sensitivity"],
                    "errors": basis["quantum_error"],
                    "matched": {
                        "count": direct_tail["energy"]["count"],
                        "means": sum(direct_tail["energy"]["mean_within"]),
                        "noise": direct_tail["energy"]["noise_K"],
                        "direct": shell["direct"]["classical"],
                        "fixed": {
                            "count": composite["energy"]["count"],
                            "previous": composite["old_forecast_count"],
                            "change": fixed["change_from_TZ"],
                            "noise": composite["energy"]["noise_K"],
                        },
                        "terms": shift["classical_terms"][0],
                        "inner": shift["inner"],
                        "quantum": shift["quantum"],
                        "switch": [v["mean"] for v in shift["switch_changes"]],
                        "charge": {
                            name: [v["cases"], v["raw_rms_K"], v["corrected_rms_K"]]
                            for name, v in charge["results"].items()
                        },
                    },
                    "tail": {
                        "counts": [tail["within_count"], precision["within_count"]],
                        "forecast": outer["predicted"]["classical"],
                        "original": outer["direct"]["classical"],
                        "sameEdge": tight["same_edge"]["classical"],
                        "tight": tight["tight"]["classical"],
                    },
                    "shells": {
                        k: basis["classical_error_bands"][k]["signed"] for k in ("inverse_cube", "nine")
                    },
                },
            }
        )
    return series


def well_series():
    test, paths = score.hydrogen_well()
    lock = score.load_diagnostic("H2.well-lock.json")
    prediction = score.load_diagnostic("H2.well-prediction.json")
    check(
        [row["T_K"] for row in paths["rows"]] == list(virial.TEMPERATURES)
        and prediction["lock"] == test["lock_sha256"],
        "inconsistent well comparison",
    )
    return {
        "r": prediction["reserved_A"],
        "limits": [
            [
                max(lock["floor_K"], lock["relative"] * abs(row[lock["r_A"].index(r)]))
                for r in prediction["reserved_A"]
            ]
            for row in test["QZ_increment_K"]
        ],
        "scores": test["reserved"],
        "fine": test["angular"],
        "transfer": test["transfer"],
        "terms": [
            {
                "inner": row["quantum"]["qz"],
                "matched": row["matched"]["quantum"],
                "shift": row["matched"]["shift"],
                "split": row["terms"],
                "errors": row["quantum_error"],
                "angles": row["angular"],
            }
            for row in paths["rows"]
        ],
    }


def stretch_series():
    result, relaxed, paths = score.hydrogen_stretch()
    raw = score.load_diagnostic("H2.stretch.json")
    lock = score.load_diagnostic("H2.stretch-lock.json")
    props, x, p, _, _ = stretch_relax.radial_grid(lock, [z["hartree"][0] for z in raw["isolated"]])
    check(
        props == result["bond"]["properties"] and lock["T_K"] == list(virial.TEMPERATURES),
        "inconsistent stretch state",
    )
    keep = (x >= 0.4) & (x <= 1.2)
    return {
        "density": list(zip(x[keep].tolist(), (p[keep] / (x[1] - x[0])).tolist(), strict=True)),
        "props": props,
        "nodes": result["bond"]["rules"]["2"],
        "lengths": paths["effective_lengths_A"],
        "holds": [[result[k]["hits"], result[k]["count"]] for k in ("radial", "angular")],
        "relax": [sum(r["within"] for r in relaxed["quadrature"]), len(relaxed["quadrature"])],
        "extension": [row["mean_shift_A"] for row in relaxed["rotation"]["rows"]],
        "rotation": sum(z["within"] for row in relaxed["rotation"]["rows"] for z in row["quadrature"]),
        "bands": stretch_paths.rotation_bands(lock, result, relaxed["rotation"], paths["rows"])
        if relaxed["rotation"]["integrate"]
        else None,
        "checks": paths["checks"],
        "rows": [{k: row[k] for k in ("T_K", "quantum", "changes", "shifts")} for row in paths["rows"]],
    }


def response_series():
    control, prediction, gas = score.hydrogen_response()
    lock = score.load_diagnostic("H2.stretch-basis-lock.json")
    bound = score.load_diagnostic("H2.exchange.json")
    check(
        bound["source"] == score.DIAGNOSTICS["H2.stretch-paths.json"]
        and bound["basis"] == score.DIAGNOSTICS["H2.stretch-basis-score.json"]
        and [row["T_K"] for row in bound["rows"]] == list(virial.TEMPERATURES)
        and prediction["laws"] == ["J=0", *virial.TEMPERATURES],
        "inconsistent exchange or response comparison",
    )
    terms = []
    if control["rotation"]:
        split = score.load_diagnostic("H2.stretch-basis-split.json")
        check(
            split["source"] == score.DIAGNOSTICS["H2.stretch-basis-paths.json"]
            and all(
                a["T_K"] == b["T_K"]
                and a["seeds"] == b["seeds"]
                and abs(a["terms"]["change"]["mean"] - b["changes"]["centrifugal_change"]["mean"]) < 1e-10
                for a, b in zip(split["rows"], gas["rows"], strict=True)
            ),
            "different rotation comparisons",
        )
        terms = [row["terms"] for row in split["rows"]]
    return {
        "poses": prediction["reserved"],
        "angles": [
            [math.degrees(math.acos(x)), math.degrees(math.acos(y)), math.degrees(phi)]
            for x, y, phi, _ in lock["orientations"]
        ],
        "actual": control["actual_K"],
        "limits": control["results"]["6"]["limit_K"],
        "sparse": control["results"]["6"]["errors_K"],
        "alternate": control["results"]["5"]["errors_K"],
        "transfer": control["prior"]["errors_K"],
        "numerics": control["numerics"],
        "supported": control["integrate"],
        "rotating": control["rotation"],
        "terms": terms,
        "gas": [{k: r[k] for k in ("T_K", "quantum", "changes")} for r in gas["rows"]] if gas else [],
        "exchange": bound["rows"],
    }


def offgrid_series():
    lock, result = score.hydrogen_offgrid()
    prediction, radius = score.hydrogen_polar_radius()
    sparse = score.load_diagnostic("H2.sparse-mean.json")
    design, estimate, trial = score.hydrogen_sparse_trial()
    check(
        sparse["retrospective"] is True
        and design["sparse"] == sparse["rule"]
        and trial["terms"] == sparse["terms"]
        and sparse["T_K"] == radius["T_K"]
        and sparse["terms"] == radius["terms"]
        and all(score.DIAGNOSTICS[k] == v for k, v in sparse["sources"].items())
        and [row["r_A"] for row in sparse["rows"]] == [2.70, 3.32, 4.12, 5.50, radius["r_A"]]
        and sparse["local_cm3_per_mol_A"]["original"] == radius["local_cm3_per_mol_A"]["corrected"],
        "unmatched angular mean comparison",
    )
    rows = result["rows"]
    polar = score.load_diagnostic("H2.polar.json")
    check(
        polar["source"] == score.DIAGNOSTICS["H2.offgrid-score.json"]
        and polar["lock"] == result["lock"]
        and polar["retrospective"] is True
        and polar["T_K"] == result["T_K"]
        and polar["held"] == [6, 10, 11]
        and [row["r_A"] for row in polar["rows"]] == lock["radii_A"],
        "unmatched polar test",
    )

    def polar_errors(row):
        pairs = list(zip(row["original_errors_K"], row["corrected_errors_K"], strict=True))
        worse = [
            [sum(abs(new[j][k]) > abs(old[j][k]) for old, new in pairs) for k in range(3)] for j in range(7)
        ]
        return {"before": row["original_rms_K"], "after": row["corrected_rms_K"], "worse": worse}

    return {
        "eligible": result["replay"],
        "controls": sum(test["within"] for test in result["controls"]),
        "hits": sum(row["transfer"]["hits"] for row in rows),
        "radii": lock["radii_A"],
        "predicted": lock["mean_K"],
        "actual": [row["transfer"]["mean_K"] for row in rows],
        "limits": [row["transfer"]["limit_K"] for row in rows],
        "worst": [row["transfer"]["max_K"] for row in rows],
        "hiddenMean": result["hidden_mean"],
        "polar": [polar_errors(row) for row in polar["rows"]],
        "radius": {
            "passed": radius["passed"],
            "controls": sum(test["within"] for test in radius["controls"]),
            "forecast": radius["forecast"],
            "matched_diagnostic": radius["matched_diagnostic"],
            "local": radius["local_cm3_per_mol_A"],
            "sparse": sparse,
            "trial": {
                "passed": trial["passed"],
                "controls": sum(z["within"] for z in trial["controls"]),
                "old": design["original_mean_K"],
                "new": estimate["mean_K"],
                "held": estimate["reserve_mean_K"],
                "errors": trial["errors"],
            },
            "axial": [prediction["original_K"][11], prediction["corrected_K"][11], radius["direct_K"][11]],
        },
        "probe": result["probe"],
    }


def excitation_series():
    lock, result, gas = score.hydrogen_excitation()
    errors = {}
    for key, prediction in lock["forecasts"].items():
        trial = result["errors"][key]
        errors[key] = {
            **prediction,
            **{
                field: trial[field]
                for field in ("actual_K", "angular_K", "angular_error_K", "checks", "hits", "MAE_K", "passed")
            },
        }

    def contrast(term):
        return [term["classical"], term["quantum"]["mean"], term["quantum"]["SE"]]

    rows = []
    if gas:
        for row in gas["rows"]:
            rows.append(
                {
                    "T": row["T_K"],
                    "changes": {k: contrast(v) for k, v in row["contrasts"].items()},
                    "matched": contrast(row["matched_change"]),
                    "native": [[row["quantum"][k][v] for v in ("mean", "SE")] for k in ("fitted", "ci")],
                    "transfer": [
                        [row["matched"][k]["combined"][v] for v in ("mean", "SE")]
                        for k in ("full", "combined")
                    ],
                }
            )
    return {
        "r": lock["r_A"],
        "errors": errors,
        "controls": result["controls"]["checks"],
        "rows": rows,
        "gas": gas["checks"] if gas else None,
    }


def triple_series():
    result = triple_check.archived()
    cfg = triple.protocol()
    reduced = None
    if result["usable"]:
        well = [x for x in result["comparison"]["rows"] if x["r_A"] == 3.32]
        reduced = twist.analyze(well, cfg["orientations"])
    return {
        "twist": reduced,
        "checks": result["controls"]["checks"],
        "comparison": result["comparison"],
        "shell": result["classical_change_at_well_cm3_mol_A"],
        "angles": cfg["orientations"],
        "bond": cfg["bond_A"],
        "limits": cfg["limits"],
        "forecast": cfg["well_forecast_K"],
    }


def precision_series(design, plan, study, inputs):
    """Keep the conditional repeat exercise separate from the scored electronic run."""
    expected = (exterior.LOCK, exterior.RAW, exterior.SCORE, exterior_gas.ARCHIVE, exterior_inputs.ARCHIVE)
    check(
        design["schema"] == "fchem.h2.exterior-precision.v1"
        and design["dry_only"] is design["numerical_only"] is design["post_reveal"] is True
        and design["executed"] is design["admitted"] is design["writes_to_chemdb"] is False
        and design["colour"] == "Estimated"
        and design["grants"] == []
        and design["original_forecast_passed"] is study["passed"] is False
        and design["sources"] == {k: score.DIAGNOSTICS[k] for k in expected}
        and design["proposed"]["limits"] == plan["limits"],
        "inconsistent conditional repeat design",
    )
    target = [x for x in inputs["groups"] if x["r_A"] == 6.70]
    check(
        len(target) == 1
        and design["leverage"] == exterior_precision.leverage(plan, target[0], study["controls"]["noise_K"]),
        "conditional ranges do not reproduce the original miss",
    )
    return design["leverage"]


def exterior_series():
    """Require matched energy, sign, radial and numerical control records before showing any band."""
    plan = exterior.protocol()
    study = exterior_check.archived()
    gas = score.load_diagnostic(exterior_gas.ARCHIVE)
    stress = score.load_diagnostic(exterior_grid.ARCHIVE)
    omission = score.load_diagnostic(exterior_omit.ARCHIVE)
    paired = score.load_diagnostic(exterior_paired.ARCHIVE)
    rank = score.load_diagnostic(exterior_rank.ARCHIVE)
    contrast = score.load_diagnostic(exterior_contrast.ARCHIVE)
    angles = score.load_diagnostic(exterior_angles.ARCHIVE)
    for data in (gas, stress, omission, paired, rank, contrast, angles):
        check(
            data["colour"] == "Estimated"
            and data["admitted"] is data["writes_to_chemdb"] is False
            and data["grants"] == []
            and data["post_reveal"] is data["numerical_only"] is True
            and data["unit"] == "cm3/mol"
            and all(score.DIAGNOSTICS[k] == v for k, v in data["sources"].items())
            and [row["T_K"] for row in data["rows"]] == plan["T_K"],
            "inconsistent exterior studies",
        )
    check(
        study["usable"] is True
        and all(
            x["sources"][gas_support.ARCHIVE] == score.DIAGNOSTICS[gas_support.ARCHIVE]
            for x in (gas, stress, omission)
        )
        and paired["sources"][exterior_omit.ARCHIVE] == score.DIAGNOSTICS[exterior_omit.ARCHIVE]
        and rank["sources"][exterior_paired.ARCHIVE] == score.DIAGNOSTICS[exterior_paired.ARCHIVE]
        and rank["omitted_A"] == list(exterior.RADII[1:-1])
        and paired["registered_after_scoring"] is rank["registered_after_scoring"] is True
        and gas["sources"][exterior.SCORE] == score.DIAGNOSTICS[exterior.SCORE]
        and stress["sources"][exterior.SCORE] == score.DIAGNOSTICS[exterior.SCORE]
        and omission["sources"][exterior_grid.ARCHIVE] == score.DIAGNOSTICS[exterior_grid.ARCHIVE]
        and gas["pose_forecast_passed"] is study["passed"]
        and gas["radii_A"] == list(exterior.RADII)
        and stress["sources"][exterior_gas.ARCHIVE] == score.DIAGNOSTICS[exterior_gas.ARCHIVE]
        and gas["ranges_A"] == {key: list(v) for key, v in exterior_gas.BANDS.items()}
        and study["controls"]["noise_K"] >= plan["limits"]["noise_floor_K"],
        "unresolved exterior controls or integration boundaries",
    )
    check(
        contrast["registered_after_scoring"] is True
        and contrast["original_forecast_passed"] is study["passed"]
        and contrast["sources"][exterior_gas.ARCHIVE] == score.DIAGNOSTICS[exterior_gas.ARCHIVE]
        and contrast["coefficients"] == exterior_contrast.contrast(study, plan)
        and all(
            abs(row[name]["interpolated"] - before[name]["scaled"]["bands"]["far"]["signed"]) < 1e-10
            for row, before in zip(contrast["rows"], gas["rows"], strict=True)
            for name in gas_support.MODELS
        ),
        "incompatible outer-shell comparison",
    )
    check(
        angles["registered_after_scoring"] is True
        and angles["original_forecast_passed"] is study["passed"]
        and angles["sources"][exterior_contrast.ARCHIVE] == score.DIAGNOSTICS[exterior_contrast.ARCHIVE]
        and angles["weights"][0] == gas["weights"]
        and len(angles["weights"]) == 16
        and all(len(w) == 9 and min(w) >= 0 and abs(math.fsum(w) - 1) < 1e-12 for w in angles["weights"])
        and all(
            abs(
                math.fsum(
                    w * p[field]
                    for w, p in zip(angles["weights"][j], contrast["coefficients"]["poses"], strict=True)
                )
                - value
            )
            < 1e-10
            for field, value, j in zip(
                ("difference", "difference", "low", "high"),
                angles["direct"]["nominal"] + angles["direct"]["joint"],
                angles["direct"]["witnesses"],
                strict=True,
            )
        ),
        "inconsistent angular extrema",
    )
    inputs = score.load_diagnostic(exterior_inputs.ARCHIVE)
    check(
        inputs["registered_after_scoring"] is True
        and inputs["forecast_passed"] is study["passed"]
        and inputs["sources"][exterior.SCORE] == score.DIAGNOSTICS[exterior.SCORE]
        and [x["r_A"] for x in inputs["groups"]] == [x["r_A"] for x in study["radii"]],
        "inconsistent post-reveal sensitivity",
    )
    design = precision_series(score.load_diagnostic(exterior_precision.ARCHIVE), plan, study, inputs)
    return {
        "study": study,
        "inputs": inputs,
        "precision": design,
        "repeat_ranges": exterior_precision.angular_leverage(plan, design, angles),
        "contrast": contrast,
        "angles": angles,
        "gas": gas,
        "stress": stress,
        "omission": omission,
        "paired": paired,
        "rank": rank,
        "limits": plan["limits"],
    }


def reference_swaps(entry):
    """Only the paired ordering, its step test and the five order-averaged effects reach the page."""

    def point(stat):
        return [stat["mean"], stat["SE"], stat["last"]["within"]]

    key = "outer_minus_inner"
    return {
        "effects": [point(v["contribution"][key]) for v in entry["terms"].values()],
        "change": point(entry["change"][key]),
        "cases": [point(v) for v in entry["orderings"]],
    }


def tail_series(design, precision):
    """Display only the two conditional designs, with their original decisions and common inputs."""
    for row, module in ((design, tail_design), (precision, tail_resolution)):
        check(
            hashlib.sha256(tilt.encode(row)).hexdigest() == score.DIAGNOSTICS[module.ARCHIVE]
            and row["post_reveal"] is row["numerical_only"] is row["dry_only"] is True
            and not any(
                row[k]
                for k in ("executed", "original_forecast_passed", "writes_to_chemdb", "admitted", "grants")
            )
            and row["sources"] == {k: score.DIAGNOSTICS[k] for k in module.SOURCES},
            "unverified tail design",
        )
    chosen, history = design["chosen"], design["history"]
    check(
        design["passed"]
        and not design["last_gap_prediction_passed"]
        and chosen["r_A"] == 5.74
        and len(history) == 6
        and all(not row["compatible"] for row in history)
        and design["limits"]["common_K"] == precision["endpoint_K"] == 20e-6
        and design["limits"]["hypothetical_K"] == precision["target_K"] == 5e-6
        and design["limits"]["pad_K"] == precision["pad_K"] == 1e-12
        and precision["all_historical_columns_rejected"]
        and not precision["passed"]
        and len(precision["tests"]) == 9
        and [k for k, v in precision["tests"].items() if not v] == ["inset_separate"]
        and precision["constant_poses"] == [8]
        and precision["pose"] == 4,
        "missing tail comparisons or changed registered outcomes",
    )
    pose = precision["poses"][precision["pose"] - 1]
    mean = precision["least_favorable"]
    contacts = [
        [group["r_A"], group["angular"]["contact_K"], group["column"]["contact_K"]]
        for group in precision["triplets"]
    ]
    check(
        len(contacts) == 2
        and all(
            group[key]["separated"]
            == (2 * (group[key]["contact_K"] - precision["target_K"]) > precision["pad_K"])
            for group in precision["triplets"]
            for key in ("angular", "column")
        )
        and [group["angular"]["separated"] for group in precision["triplets"]] == [True, False],
        "inconsistent three-distance resolution",
    )
    return {
        "ranges": {k: chosen["models"][k]["reported_range_K"] for k in tail_design.MODELS},
        "historical": [
            [row["r_A"], *(len(row["models"][k]["rejected_poses"]) for k in tail_design.MODELS)]
            for row in history
        ],
        "pad": precision["pad_K"],
        "equal": [mean["equal"]["contact_K"], pose["equal"]["contact_K"]],
        "contacts": [
            [
                [precision["single"]["r_A"]],
                precision["single"]["angular_contact_K"],
                precision["single"]["column_contact_K"],
            ],
            *contacts,
            [[], mean["fixed"]["contact_K"], pose["fixed"]["contact_K"]],
        ],
    }


def minimum_series(record):
    """Keep information about the preset pair distinct from the grid optima."""
    check(
        hashlib.sha256(tilt.encode(record)).hexdigest() == score.DIAGNOSTICS[tail_minimum.ARCHIVE]
        and record["sources"] == {k: score.DIAGNOSTICS[k] for k in tail_minimum.SOURCES}
        and record["dry_only"] is record["numerical_only"] is record["post_reveal"] is True
        and record["all_historical_columns_rejected"]
        and not any(
            record[k]
            for k in (
                "executed",
                "admitted",
                "grants",
                "writes_to_chemdb",
                "inset_prediction_passed",
                "original_forecast_passed",
            )
        )
        and record["minimum_distances"] == {"column": 2, "angular": 3}
        and record["planned"]["column"]["r_A"] == record["planned"]["angular"]["r_A"] == [5.74, 6.69]
        and record["pose"] == 4
        and record["continuous"]["angular_upper_K"] < record["target_K"]
        and record["planned"]["column"]["separated"]
        and not record["planned"]["angular"]["separated"],
        "unverified minimum-distance comparison",
    )
    planned, grid = record["planned"], record["grid"]
    return {
        "pair": [planned["column"]["r_A"], planned["angular"]["contact_K"], planned["column"]["contact_K"]],
        "poses": record["sufficient_poses"],
        "counts": record["minimum_distances"],
        "pairs": record["pairs_tested"],
        "above": grid["column"]["above"],
        "best": grid["column"]["best"]["r_A"],
        "threshold": grid["column"]["best"]["contact_K"],
    }


def quantum_range():
    """Keep the perturbation separate from the earlier full-range DZ gas calculation."""
    primary = window_check.archived()
    blends = window_blend.archived()
    replacements = window_drivers.archived()
    sensitivity = window_noise.archived()
    origins = score.load_diagnostic(window_anchor.ARCHIVE)
    angular = window_orient.verify(
        score.load_diagnostic(window_orient.ARCHIVE), score.load_diagnostic(window_paths.RAW)
    )
    check(
        primary["pose_forecast_passed"] is False
        and primary["control_values"] == 288
        and blends["passed"] is False
        and blends["tests"]
        == {
            "uniform": {"tested": 9, "passed": 9},
            "last_gap": {"tested": 1, "passed": 0},
            "dominates": {"tested": 72, "passed": 72},
        }
        and origins["tests"] == window_anchor.tests(origins["rows"])
        and origins["sources"]
        == {
            k: score.DIAGNOSTICS[k]
            for k in (window_paths.LOCK, window_paths.RAW, window_noise.ARCHIVE, exterior_gas.ARCHIVE)
        }
        and origins["admitted"] is origins["writes_to_chemdb"] is False
        and origins["grants"] == []
        and origins["colour"] == "Estimated"
        and origins["post_reveal"] is origins["numerical_only"] is True
        and origins["unit"] == sensitivity["unit"] == primary["unit"] == blends["unit"] == "cm3/mol",
        "incompatible finite-range quantum comparisons",
    )
    rows = []
    for p, s, a, angle, swap, blend in zip(
        primary["rows"],
        sensitivity["rows"],
        origins["rows"],
        angular["rows"],
        replacements["rows"],
        blends["rows"],
        strict=True,
    ):
        check(
            p["T_K"] == s["T_K"] == a["T_K"] == angle["T_K"] == swap["T_K"] == blend["T_K"],
            "different path temperatures",
        )
        row = {
            "T_K": p["T_K"],
            "swaps": {k: reference_swaps(swap[k]) for k in exterior_gas.METHODS},
            "knots": blends["knots_A"],
            "limits": blends["limits"],
        }
        for model in window_paths.MODELS:
            envelope = blend[model]["envelope"]
            row[model] = {
                "blend": {
                    key: envelope[key]
                    for key in ("mean", "SE", "step", "node_cost", "node_step_cost", "joint")
                }
            }
            for method in exterior_gas.METHODS:
                case = p[model][method]["scenarios"]["signed"]
                stats = s[model][method]
                raw = a[model][method]
                angular_case = angle[model][method]
                variants = angular_case["variants"]
                for key, ref in (
                    ("controlled", case["quantum"]["outer_minus_inner"]),
                    ("direct", raw["direct"]),
                    ("anchor", raw["first"]),
                    ("controlled", variants["CC"]["estimate"]["outer_minus_inner"]),
                    ("controlled", swap[method]["orderings"][0 if model == "native" else 31]),
                ):
                    check(
                        all(abs(stats[key][k] - ref[k]) < 1e-12 for k in ("mean", "SE")),
                        "unpaired origin or sensitivity statistic",
                    )
                row[model][method] = {
                    "classical": case["classical"],
                    "angles": {
                        key: {
                            qty: [v[qty]["outer_minus_inner"][k] for k in ("mean", "SE")]
                            for qty in ("estimate", "shift")
                        }
                        for key, v in variants.items()
                    },
                    "interaction": angular_case["interaction"]["outer_minus_inner"]["mean"],
                    "quantum": {k: [v["mean"], v["SE"]] for k, v in case["quantum"].items()},
                    "lower": stats["controlled"]["lower_margin"],
                    "order": stats["controlled"]["status"],
                    "raw": {k: [raw[k]["mean"], raw[k]["SE"]] for k in ("direct", "first", "cyclic")},
                    "flows": {k: v["mean"] for k, v in raw["flows"].items()},
                    "corner": (raw["substitution"]["target"] if "substitution" in raw else None),
                }
        rows.append(row)
    return rows


def sixth_series():
    lock, result, gas = score.hydrogen_six()
    rows = []
    if gas:
        for row in gas["rows"]:
            rows.append(
                {
                    "T": row["T_K"],
                    "errors": {
                        k: [v["classical"], v["quantum"]["mean"], v["quantum"]["SE"]]
                        for k, v in row["errors"].items()
                    },
                    "pair": {
                        k: [v["classical"], v["quantum"]["mean"], v["quantum"]["SE"]]
                        for k, v in row["pair"].items()
                    },
                    "matched": {
                        k: [v["classical"], v["combined"]["mean"], v["combined"]["SE"]]
                        for k, v in row["matched"].items()
                    },
                }
            )
    return {
        "r": lock["r_A"],
        "limits": lock["limits"],
        "forecasts": lock["predictions_K"],
        "actual": result["step_K"],
        "checks": result["checks"],
        "controls": sum(c["within"] for c in result["controls"]),
        "errors": {
            k: {field: x[field] for field in ("hits", "MAE_K", "mean_K", "well")}
            for k, x in result["errors"].items()
        },
        "rows": rows,
        "gas": gas["checks"] if gas else None,
        "pair": gas["pair_checks"] if gas else None,
    }


def continuation_series():
    lock, result = score.hydrogen_basis_limit()
    rows = []
    for row in result["rows"]:
        methods = {}
        for key in lock["methods"]:
            gas = row["quantum"][key]
            values = [[row["classical"][key], gas["mean"], gas["SE"]]]
            if key in row["matched"]:
                joined = row["matched"][key]
                values.append([joined["classical"], joined["combined"]["mean"], joined["combined"]["SE"]])
            methods[key] = values
        rows.append(
            {
                "T": row["T_K"],
                "methods": methods,
                "shiftSE": [row["changes"]["primary"]["SE"], row["matched"]["primary"]["paired"]["SE"]],
            }
        )
    return {"rows": rows, "powers": lock["powers"]}


def radial_series():
    lock, result, envelope, points = score.hydrogen_radial()
    rows = []
    for gas, mean, point in zip(result["rows"], envelope["rows"], points["rows"], strict=True):
        shifts = {}
        for key in lock["variants"]:
            shifts[key] = [
                [
                    gas["classical_changes"][key][metric],
                    gas["changes"][key][metric]["mean"],
                    gas["changes"][key][metric]["SE"],
                ]
                for metric in ("B2", "rotation")
            ]
        rows.append(
            {
                "T": gas["T_K"],
                "shifts": shifts,
                "initial": gas["quantum"]["rotating"]["mean"],
                "bounds": [
                    [mean["bounds"]["estimator"][k], point["bounds"]["estimator"][k], mean["margins"][k]]
                    for k in ("B2", "rotation")
                ],
                "caps": [point["ground_cap_K"], point["thermal_cap_K"]],
            }
        )
    return {
        "rows": rows,
        "counts": points["violations"],
        "poses": points["poses"],
        "hits": result["checks"]["hits"],
        "passed": result["checks"]["passed"],
    }


def mesh_series():
    controls, paths, witness = score.hydrogen_mesh()
    if paths is None:
        return None

    def values(z):
        return [z["mean"], z["SE"]]

    return {
        "transfer": sum(row["transfer"]["hits"] for row in controls["held"]),
        "copy": sum(row["copy"]["hits"] for row in controls["held"]),
        "tz": controls["fine_TZ"]["hits"],
        "gas": [
            [
                [values(row["quantum"][key + "_rotating"]), values(row["terms"][key]["rotation"])]
                for key in paths["methods"]
            ]
            for row in paths["rows"]
        ],
        "witness": [[r["amplitude_K"], *values(r["rotation"])] for r in witness["rows"]],
        "peak": witness["peak_A"],
        "bond": witness["peak_bond_A"],
        "offgrid": offgrid_series(),
        "radial": radial_series(),
    }


def tables(name, *, post_reveal=False):
    folder = HERE / "frozen" / name
    blob = (folder / "forecast.json").read_bytes()
    check(hashlib.sha256(blob).hexdigest() == score.FROZEN[name], "forecast digest mismatch")
    frozen = read_json(blob)
    output = {}
    models = ["primary", "linear_attraction", "basis", "cutoff_9A"]
    if post_reveal:
        models.append("composite")
    extra = qz_models() if name == "N2" and post_reveal else {}
    if name == "N2" and post_reveal:
        extra.update(matched_models())
    if name == "H2" and post_reveal:
        extra.update(hydrogen_phase.models())
        extra.update(well_paths.models())
    models.extend(extra)
    for key in models:
        if key in extra:
            pair, result = extra[key]
        elif key == "composite":
            pair, result = composite(name)
        else:
            grid = "basis" if key == "basis" else "primary"
            source = (folder / (grid + ".cp.json")).read_bytes()
            check(hashlib.sha256(source).hexdigest() == frozen["input_sha256"][grid], "surface mismatch")
            pair = forecast.model(
                read_json(source), linear=key == "linear_attraction", stop=-2 if key == "cutoff_9A" else None
            )
            result = frozen["predictions"][key]
        critical = result["critical"]
        tc = critical["T_K"]
        # Sample actual saturation states, with finer spacing where the branches meet.
        normal = result["normal"]
        check(normal and 0 < normal["T_K"] < tc, "unresolved boiling endpoint")
        points = [normal]
        points.extend(fluid.sat(pair, tc - (tc - normal["T_K"]) * (i / 60) ** 2) for i in range(59, 0, -1))
        points.append(
            {
                "T_K": tc,
                "vapor_mol_L": critical["mol_L"],
                "liquid_mol_L": critical["mol_L"],
                "heat_J_mol": 0.0,
                "pressure_Pa": critical["pressure_Pa"],
            }
        )
        if name == "N2" and key == "cutoff_9A":
            for sample in sampled_points(result):
                idx = min(range(1, 60), key=lambda j: abs(points[j]["T_K"] - sample["T_K"]))
                check("test" not in points[idx], "two sampled states map to one slider position")
                points[idx] = sample
        check(
            all(
                a["T_K"] < b["T_K"]
                and a["heat_J_mol"] > 0
                and a["pressure_Pa"] < b["pressure_Pa"]
                and a["vapor_mol_L"] < b["vapor_mol_L"]
                and a["liquid_mol_L"] > b["liquid_mol_L"]
                for a, b in pairwise(points)
            ),
            "nonmonotone boundary",
            "Inspect the stability of each coexistence branch.",
        )
        output[key] = {"points": points}
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    try:
        check(
            args.destination.parent.is_dir() and not args.destination.exists(),
            "cannot create diagram",
            "Choose a new HTML path inside an existing directory.",
        )
        page = (HERE / "explore.template.html").read_text()
        check(
            page.count("/*DATA*/null") == 1,
            "bad diagram template",
            "Restore the template with one data insertion point.",
        )
        data = {name: tables(name, post_reveal=True) for name in score.FROZEN}
        data["population"] = distribution()
        data["isobars"] = isobar_series()
        data["sizes"] = size_series()
        data["crossing"] = crossing_series()
        data["bridge"] = bridge_series()
        data["sensitivity"] = time_series()
        data["common"] = common_series()
        data["dilute"] = dilute_series()
        data["spin"] = spin_series()
        data["well"] = well_series()
        data["stretch"] = stretch_series()
        data["response"] = response_series()
        data["continuation"] = continuation_series()
        data["six"] = sixth_series()
        data["excitation"] = excitation_series()
        data["triple"] = triple_series()
        data["tilt"] = {**tilt_check.archived(), "limits": tilt.protocol()["limits"]}
        data["support"] = score.load_diagnostic(gas_support.ARCHIVE)
        data["exterior"] = exterior_series()
        data["quantum_range"] = quantum_range()
        data["tail_design"] = tail_series(
            score.load_diagnostic(tail_design.ARCHIVE), score.load_diagnostic(tail_resolution.ARCHIVE)
        )
        data["tail_minimum"] = minimum_series(score.load_diagnostic(tail_minimum.ARCHIVE))
        check(
            data["support"]["forecast_sha256"] == score.FROZEN
            and all(score.DIAGNOSTICS[k] == v for k, v in data["support"]["sources"].items()),
            "inconsistent gas support study",
        )
        data["mesh"] = mesh_series()
        full, _ = score.hydrogen_extension()
        data["reserved"] = {k: v["reserved"] for k, v in full["energy"].items()}
        data["bands"] = full["bands_A"]
        payload = page.replace("/*DATA*/null", json.dumps(data, allow_nan=False))
        with args.destination.open("x") as output:
            output.write(payload)
    except (OSError, ValueError, TypeError, KeyError, ArithmeticError, RuntimeError) as exc:
        refusal(exc, "cannot render diagram", "Check the output path and frozen study inputs.")
