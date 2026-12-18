"""Replay user commands against public data and shipped virtual protocols, without network access."""
import json
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
NOTEBOOK = HERE.parents[1] / "lab-notebook"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def phase_design():
    # Public cold-start predictions (not observations). Same species order as design.py.
    archive = NOTEBOOK / "thermal-memory"
    extension = archive / "extension"
    pair = read(archive / "routes.json")["split"]["species"]
    rows = read(extension / "cold.json")["rows"]
    phases = {}
    for key, molecule in zip(pair, ("CCCCCCCCCCCC(=O)O", "CCCCCCCCCCCCCCO"), strict=True):
        def card(kind):
            value, = {r["card"] for r in rows if r["target"] == molecule and r["kind"] == kind}
            return value

        # Constant enthalpy of fusion, G_liquid - G_crystal = H_fus (1 - T/T_m).
        h = card("fusion_J_mol")
        g = h * (1 - 150 / card("tm_K"))
        phases[key] = dict(grid_K=[150, 500], pressure_Pa=94600,
                           liquid=dict(g_ref_J_mol=[g, g], h_J_mol=[[h, h], [h, h]]),
                           crystals={"high": dict(g_ref_J_mol=[0, 0], h_J_mol=[[0, 0], [0, 0]])})
    return dict(recipe=read(extension / "split-report.json"), packages=["A", "B"], pair=pair,
                phases=phases, molar_masses_g_mol=dict(zip(pair, [200.322, 214.393], strict=True)),
                hot_K=315.15, read_K=305.15, guard_K=1, separation_K=4, hot_s=60,
                exchange_g_s=1, increment_g=.001, source="Archived cold-start forecasts, constant fusion enthalpy")


class ResearchCommands(unittest.TestCase):
    def invoke(self, script, *args, request=None, status=0):
        result = subprocess.run(
            [sys.executable, "-IB", "-Werror", HERE / script, *args],
            input="" if request is None else json.dumps(request, allow_nan=False),
            cwd=HERE, text=True, capture_output=True, timeout=45, check=False,
        )
        self.assertEqual(result.returncode, status, (script, result.stderr, result.stdout[:600]))
        return result

    def estimate(self, script, *args, request=None, refused=False):
        result = self.invoke(script, *args, request=request, status=2 if refused else 0)
        report = json.loads(result.stdout)
        self.assertIs(report["admitted"], False)
        self.assertEqual(report["grants"], [])
        if refused:
            self.assertEqual(report["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        else:
            self.assertNotIn("refusal", report)
            self.assertEqual(report["colour"], "Estimated")
        return report

    def test_sealed_specimens_keep_units_uncertainty_and_method(self):
        script = "../FW-50/inspect_anchors.py"
        foam = ("--json", "--specimen", "PUF-PCM5.0", "--property", "latent_heat_melting_dsc",
                "--property", "specific_heat_capacity_sensible")
        report = json.loads(self.invoke(script, *foam).stdout)
        self.assertEqual(report["grants"], [])
        source, = report["sources"]
        self.assertEqual((source["journey"], source["doi"]), ("J-A-01", "10.3390/ma11101896"))
        rows = {row["property"]: row for row in source["rows"]}
        self.assertEqual(len(source["rows"]), 2)
        heat, capacity = rows["latent_heat_melting_dsc"], rows["specific_heat_capacity_sensible"]
        self.assertEqual({heat["specimen"], capacity["specimen"]}, {"PUF-PCM5.0"})
        self.assertEqual((heat["claim"], heat["value"], heat["unit"]), ("claim-49", "5242.0", "m^2*s^-2"))
        self.assertEqual(heat["uncertainty"], {
            "half_width": "126.6", "unit": heat["unit"],
            "confidence": "0.682689492137086", "confidence_unit": "1",
        }, "claim-49 must preserve its published uncertainty and the curator's one-sigma convention")
        self.assertEqual((capacity["value"], capacity["unit"]), ("1620.0", "m^2*s^-2*K^-1"))
        self.assertIsNone(capacity["uncertainty"])

        models = json.loads(self.invoke(script, "--json", "--specimen", "SUPUR-1", "--model-only").stdout)
        self.assertEqual(models["grants"], [])
        self.assertEqual(models["seal"], report["seal"])
        coating, = models["sources"]
        self.assertEqual((coating["journey"], coating["pmcid"]), ("J-B-01", "PMC9319899"))
        self.assertCountEqual([(r["specimen"], r["model"], r["value"], r["unit"]) for r in coating["rows"]],
                              [("SUPUR-1", "affine elasticity at 10 Hz", "3900.0", "m^-3*mol"),
                               ("SUPUR-1", "Flory-Rehner in toluene at 295 K", "2200.0", "m^-3*mol")])

        # A partial match must not masquerade as a complete measurement set.
        missing = "crosslink_density_dma_10Hz_affine"
        failure = self.invoke(script, *foam, "--property", missing, status=1)
        self.assertEqual(failure.stdout, "")
        self.assertIn("No matching sealed literature row " + missing, failure.stderr)

    def test_recovery_replays_published_foil_reversal(self):
        args = ("PW05", "foam_contact.json", "--rest-grid-s", "300", "1800", "--freeze-grid-s", "600")
        report = self.estimate("foam_contact.py", *args)
        self.assertEqual((report["specimen"], report["foil"]), ("PW05", "P05"))
        self.assertEqual(report["evidence"]["doi"], "10.3390/polym13121987")
        # The archive is a numerical regression reference, not an independent physical measurement.
        archive = NOTEBOOK / "cooling-rate" / "study3.jsonl"
        records = [json.loads(line) for line in archive.read_text(encoding="utf-8").splitlines()]
        self.assertEqual([r["rest_s"] for r in report["schedules"]], [300, 1800])
        for schedule in report["schedules"]:
            rest = schedule["rest_s"]
            reference, = (r for r in records if r["material"] == "PW05" and r["refinement"] == 1
                          and r["rest"] == rest and r["freeze"] == 600)
            history, = schedule["histories"]
            self.assertEqual(history["freeze_s"], 600)
            self.assertEqual(len(history["contacts"]), 3)
            for contact, front, gain in zip(history["contacts"], reference["front"], reference["foil"], strict=True):
                self.assertAlmostEqual(contact["front_J_m2"], front, delta=1e-5)
                self.assertAlmostEqual(contact["minus_foil_front_J_m2"], gain, delta=1e-5)
                self.assertAlmostEqual(contact["front_J_m2"] - contact["foil_front_J_m2"], gain, delta=1e-5)
            self.assertEqual(schedule["meets_targets"], min(reference["foil"]) > 0)
        short, long = report["schedules"]
        self.assertEqual(short["limiting_use"], 3)
        self.assertLess(short["minimum_minus_foil_J_m2"], 0)
        self.assertGreater(long["minimum_minus_foil_J_m2"], 0)
        self.assertEqual(report["shortest_sampled_rest_s"], 1800)
        invalid = self.estimate("foam_contact.py", "P05", "foam_contact.json", refused=True)
        self.assertIn("paired foam", invalid["reason"])

    def test_coded_readout_scores_before_reveal_and_keeps_a_false_clear(self):
        panel = read(HERE / "counted/readout.json")
        inputs = panel["inputs"]
        blind = self.estimate("thermal.py", "counted/readout.json")
        self.assertNotIn("comparison", blind)
        self.assertEqual(blind["origin"], "illustrative")
        self.assertEqual(blind["clear_outside_window"], ["K29"])
        for code, acid in (("K17", "inside"), ("K29", "outside")):
            item = blind["specimens"][code]
            self.assertEqual(item["optics"]["pattern"], "both cleared")
            self.assertEqual(item["recovery"]["status"], acid)
        roles = dict(K41="intact", K17="opened", K68="pooled", K29="partial")
        inputs["reveal"] = dict(roles=roles, blind_sha256=blind["blind_sha256"])
        inputs["specimens"] = dict(reversed(inputs["specimens"].items()))
        scored = self.estimate("thermal.py", "-", request=panel)
        self.assertEqual(scored["specimens"], blind["specimens"])
        comparison = scored["comparison"]
        self.assertEqual(comparison["thermal_optical_status"], "meets")
        for value, target in zip(comparison["transmission_gap"], [.70, .78], strict=True):
            self.assertAlmostEqual(value, target)
        for role, expected in (("opened", [4.8, 5.8]), ("pooled", [4.5, 5.6])):
            bounds = comparison["controls"][role]["separation_K"]
            for value, target in zip(bounds, expected, strict=True):
                self.assertAlmostEqual(value, target)
        inputs["threshold"] = .69  # Same categories, different protocol.
        denied = self.estimate("thermal.py", "-", request=panel, refused=True)
        self.assertIn("blind score mismatch", denied["cause"])

    def test_blind_acid_spread_binds_the_limit_and_rescores_every_opened_code(self):
        panel = read(HERE / "counted/readout.json")
        inputs = panel["inputs"]
        roles = {"K41": "intact", "K17": "opened", "K68": "pooled", "K29": "partial"}

        def run(refused=False, **changes):
            return self.estimate("thermal.py", "-", request=panel | {"inputs": inputs | changes}, refused=refused)

        legacy = run()
        self.assertNotIn("max_acid_spread", legacy)
        self.assertEqual(legacy["blind_sha256"], "fc23f274e6c940ae199d39dec59ab7cf20cdb91fd54606b8f1e9e037f06907e0")
        inputs["max_acid_spread"] = .003
        blind = run()
        self.assertNotIn("comparison", blind)
        self.assertEqual(blind["max_acid_spread"], .003)
        self.assertNotEqual(blind["blind_sha256"], legacy["blind_sha256"])
        reveal = {"roles": roles, "blind_sha256": blind["blind_sha256"]}
        comparison = run(reveal=reveal)["comparison"]
        self.assertEqual(comparison["thermal_optical_status"], "meets")
        self.assertEqual(comparison["acid_spread"]["status"], "meets")
        self.assertEqual(comparison["acid_spread"]["exact_bounds"], ["0", "54437/24723500"])
        self.assertIn("blind score mismatch", run(True, reveal=reveal, max_acid_spread=.004)["cause"])
        self.assertIn("blind score mismatch", run(True, reveal=reveal | {"acid_spread": "meets"})["cause"])
        # Plant an additional opened replicate that looks clear despite poor mixing.
        roles["K29"] = "opened"
        adverse = run(reveal=reveal)["comparison"]
        self.assertEqual(adverse["thermal_optical_status"], "meets")
        self.assertEqual(adverse["acid_spread"]["status"], "misses")
        self.assertGreater(adverse["acid_spread"]["bounds"][0], .35)
        self.assertEqual(adverse["acid_spread"]["lower_pair"],
                         [{"code": "K29", "package": k} for k in ("B", "A")])
        inputs["specimens"]["K17"]["cells"]["A"]["assay"]["error"] = .0011
        self.assertIn("blind score mismatch", run(True, reveal=reveal)["cause"])
        self.assertIn("coded readout panel", run(True, acid_spread={"status": "meets"})["cause"])
        for limit in (True, -1, 1.01, None, "0.3"):
            self.assertIn("spread limit", run(True, max_acid_spread=limit)["cause"])

    def test_coded_readout_refuses_to_infer_mixing_from_a_single_bright_reading(self):
        panel = read(HERE / "counted/readout.json")
        inputs = panel["inputs"]
        split = phase_design()
        row = inputs["specimens"]["K29"]
        inputs.update(pair=split["pair"], specimens={"K29": row})
        feed = read(HERE / "counted/split-observations.json")["sample"]["reports"][1]
        support = {k:v for k,v in feed.items() if k != "balance_point"}
        row["inventory"] = dict(recipe=split["recipe"], support=support, inventory_error_g=0)
        row["cells"]["A"]["assay"] = None
        row["cells"]["B"]["assay"] = dict(fraction=.410, error=.001, unrecovered_g=0)
        result = self.estimate("thermal.py", "-", request=panel)["specimens"]["K29"]
        self.assertEqual(result["optics"]["pattern"], "both cleared")
        self.assertEqual(result["recovery"]["status"], "unresolved")
        self.assertEqual(result["recovery"]["command"]["route_id"], split["recipe"]["route"]["id"])
        self.assertEqual(result["recovery"]["weighing_record_blake3"], feed["weighing_record_blake3"])
        row["inventory"]["support"] = feed
        denial = self.estimate("thermal.py", "-", request=panel, refused=True)
        self.assertIn("selection", denial["cause"])

    def test_equal_time_exchange_cannot_explain_both_bright_controls(self):
        split = phase_design()
        panel = read(HERE / "counted/readout.json")["inputs"]
        trials = {}
        for code in ("K17", "K29"):
            cells = panel["specimens"][code]["cells"]
            trials[code] = dict(liquid_s=[59,61], assays=[cells[p]["assay"] for p in split["packages"]])
        inputs = {k:split[k] for k in ("pair", "recipe", "packages")}
        inputs.update(trials=trials, acid_window=panel["acid_window"])
        req = dict(operation="exchange_series", inputs=inputs)
        result = self.estimate("thermal.py", "-", request=req)
        self.assertEqual(result["status"], "incompatible")
        self.assertIsNone(result["common_g_s"])
        opened, partial = (result["trials"][k] for k in ("K17","K29"))
        self.assertGreater(opened["lower_g_s"], 2.39)
        self.assertIsNone(opened["upper_g_s"])
        self.assertLess(partial["upper_g_s"], .301)
        self.assertEqual([opened["bulk_status"], partial["bulk_status"]], ["inside","outside"])
        trials["K29"]["liquid_s"] = [5,61]
        self.assertEqual(self.estimate("thermal.py", "-", request=req)["status"], "compatible")

    def test_exchange_series_with_calibration_support_needs_a_replay_for_overlap(self):
        split = phase_design()
        panel = read(HERE / "counted/readout.json")["inputs"]
        feed = read(HERE / "counted/split-observations.json")["sample"]["reports"][1]
        support = {k: v for k, v in feed.items() if k != "balance_point"}
        trials = {}
        for code in ("K17", "K29"):
            cells = panel["specimens"][code]["cells"]
            trials[code] = {"liquid_s": [59, 61], "assays": [cells[p]["assay"] for p in split["packages"]]}
        inputs = {k: split[k] for k in ("pair", "recipe", "packages")}
        inputs.update(trials=trials, acid_window=panel["acid_window"], support=support)

        def run(refused=False, **changes):
            request = {"operation": "exchange_series", "inputs": inputs | changes}
            return self.estimate("thermal.py", "-", request=request, refused=refused)

        conflict = run()
        self.assertEqual(conflict["status"], "incompatible")
        self.assertIsNone(conflict["witness"])
        self.assertIsNone(conflict["outer_common_g_s"])
        self.assertEqual(conflict["origin"], "illustrative")
        self.assertEqual(conflict["weighing_record_blake3"], feed["weighing_record_blake3"])
        self.assertEqual((conflict["lower_source"], conflict["upper_source"]), ("K17", "K29"))
        opened, partial = (conflict["trials"][k] for k in ("K17", "K29"))
        self.assertEqual((opened["bulk_status"], partial["bulk_status"]), ("inside", "outside"))
        self.assertGreater(opened["lower_g_s"], 2.34)
        self.assertIsNone(opened["upper_g_s"])
        self.assertLess(partial["upper_g_s"], .31)
        self.assertEqual(partial["timing_reference"], "K17")
        limit = partial["necessary_max_liquid_s"]
        self.assertTrue(7.7 < limit < 7.74)
        self.assertEqual(conflict, run(trials=dict(reversed(trials.items()))))

        trials["K29"]["liquid_s"][0] = 7.7
        overlap = run()
        self.assertEqual(overlap["status"], "unresolved")
        self.assertIsNone(overlap["witness"])
        self.assertLess(*overlap["outer_common_g_s"])
        trials["K29"]["liquid_s"][0] = 7.6
        tight = run()
        self.assertEqual(tight["status"], "witnessed")
        self.assertEqual(tight, run(trials=dict(reversed(trials.items()))))
        self.assertEqual(tight["trials"]["K29"]["necessary_max_liquid_s"], limit)
        witness = tight["witness"]
        self.assertTrue(2.36 < witness["exchange_g_s"] < 2.37)
        for code, kind in (("K17", "recovery"), ("K29", "corner")):
            point = witness["trials"][code]
            self.assertEqual(point["selection"], kind)
            self.assertNotEqual(point["grams"], tight["command"]["grams"])
            self.assertTrue(trials[code]["liquid_s"][0] <= point["liquid_s"] <= 61)
        self.assertLessEqual(witness["trials"]["K29"]["liquid_s"], limit)
        trials["K29"]["liquid_s"][0] = 7.4
        replay = run()
        self.assertEqual(replay["status"], "witnessed")
        self.assertEqual(replay["trials"]["K29"]["necessary_max_liquid_s"], limit)
        self.assertTrue(7.4 <= replay["witness"]["trials"]["K29"]["liquid_s"] <= limit)
        self.assertEqual(replay["witness"]["trials"]["K17"]["grams"], replay["command"]["grams"])
        self.assertEqual({r["selection"] for r in replay["witness"]["trials"].values()}, {"midpoint"})
        for change in ({"support": feed}, {"support": support | {"article": {}}}, {"weighed": feed},
                       {"trials": {}}, {"trials": {"bad": {"assays": [None, None], "liquid_s": [1, 2]}}},
                       {"trials": {"bad": trials["K29"] | {"liquid_s": [0, 61]}}},
                       {"trials": {"bad": trials["K17"] | {"inventory_error_g": .1}}}):
            with self.subTest(keys=change.keys()):
                self.assertNotIn("witness", run(refused=True, **change))
        request = {"operation": "exchange_series",
                   "inputs": inputs | {"support": support | {"recipe_blake3": "f"*64}}}
        mismatch = json.loads(self.invoke("thermal.py", "-", request=request, status=2).stdout)
        self.assertEqual(mismatch["refusal"], "FCHEM-DATA-COMPOSITION-ENCLOSURE")
        self.assertIn("different recipe", mismatch["cause"])
        self.assertEqual(mismatch["grants"], [])

    def test_split_recipe_rejects_late_exchange_despite_pooled_clearance(self):
        inputs = phase_design()
        request = dict(operation="phase_design", inputs=inputs)
        early = self.estimate("thermal.py", "-", request=request)
        split = read(NOTEBOOK / "thermal-memory" / "routes.json")["split"]
        self.assertEqual(early["command"]["route_id"], split["route"])
        self.assertEqual(early["command"]["candidate_design_id"], split["candidate"])
        self.assertEqual(early["command"]["grams"], [[3.796, 45.651], [40.201, 10.352]])
        self.assertAlmostEqual(sum(map(sum, early["proposed_g"])), 100)
        self.assertTrue(early["meets_design_screen"])
        self.assertGreater(early["proposed"]["partial"]["margin_interval_K"][0], 0)
        self.assertTrue(0 < early["delay_limit_s"] < 20)

        inputs["delay_s"] = 20
        late = self.estimate("thermal.py", "-", request=request)
        self.assertEqual(late["proposed_g"], early["proposed_g"])
        self.assertEqual(late["proposed"]["contact_s"], 40)
        self.assertEqual(late["proposed"]["pooled"]["status"], "meets")
        self.assertEqual(late["proposed"]["partial"]["status"], "misses")
        self.assertLess(late["proposed"]["partial"]["margin_interval_K"][1], 0)
        self.assertFalse(late["meets_design_screen"])
        # Same contact dose requires proportionally more throughput after the delay.
        self.assertAlmostEqual(late["proposed_contact"]["entry_g_s"] * 40,
                               early["proposed_contact"]["entry_g_s"] * 60)
        inputs["phases"][inputs["pair"][0]]["pressure_Pa"] = 96000
        error = self.estimate("thermal.py", "-", request=request, refused=True)
        self.assertIn("pressure", error["fix"])
        self.assertNotIn("proposed_g", error)

    def test_liquid_binary_control_reconstructs_acoustic_and_optical_observables(self):
        # The supplied protocol uses a single midpoint. At x=1/4, reduced interpolation
        # is the quadratic through the two pure controls and that midpoint. Apply
        # Lagrange weights to extensive molar responses, never to speed or index.
        source = read(HERE / "liquid_response.json")
        self.assertEqual(source["x"], {"A": .25, "B": .75})
        pair, = source["pairs"]
        middle, = pair["samples"]
        self.assertEqual((pair["ids"], middle["x"]), (["A", "B"], .5))
        a, b = (source["components"][key] for key in ("A", "B"))
        ma, mb = a["kg_mol"], b["kg_mol"]
        mass = .25 * ma + .75 * mb
        points = [(-1/8, ma, a), (3/8, mb, b), (3/4, (ma + mb) / 2, middle)]
        weights = [(w * m / row["rho"], row) for w, m, row in points]
        volume = sum(v for v, _ in weights)
        compressibility = sum(v / (r["rho"] * r["c"]**2) for v, r in weights) / volume
        refraction = sum(v * (r["n"]**2 - 1) / (r["n"]**2 + 2) for v, r in weights) / volume

        report = self.estimate("liquid_response.py", "liquid_response.json")
        self.assertEqual(report["mole_fractions"], source["x"])
        self.assertEqual(report["frequency_MHz"], source["frequency_MHz"])
        predicted = report["estimates"]
        self.assertAlmostEqual(predicted["rho"], mass / volume)
        self.assertAlmostEqual(predicted["c"], (volume / (mass * compressibility))**.5)
        self.assertAlmostEqual(predicted["n"]**2, (1 + 2 * refraction) / (1 - refraction))
        self.assertAlmostEqual(predicted["c"] * predicted["delay_10mm_us"], 10_000)
        self.assertAlmostEqual(predicted["impedance_Rayl"], predicted["c"] * predicted["rho"])

    def test_coating_reconnection_requires_an_interruption_on_both_grids(self):
        result = self.estimate("reversible.py", "pulse-study.json", "--pulse", "pulse.json", "--refine-by", "2")
        refinement = result["refinement"]
        self.assertEqual(refinement["factor"], 2)
        for run in (result, refinement["refined"]):
            self.assertEqual(run["inputs"]["basis"], "illustrative")
            criteria = run["pulse"]["criteria"]
            times = run["pulse"]["observations"]
            self.assertEqual([row["time_s"] for row in times], [160, 7360, 18160, 36160])
            first, last = [row["cases"][0]["command"]["layered"] for row in (times[0], times[-1])]
            self.assertFalse(first["skin_recovered"])
            self.assertGreater(last["skin_recovery"], criteria["minimum_skin_recovery"])
            self.assertGreater(last["body_retention"], criteria["minimum_body_retention"])
            self.assertLess(last["body_retention"], first["body_retention"])
            self.assertEqual(last["passes"], last["all_skin_off"])

        def final(pulse):
            return pulse["observations"][-1]["cases"][0]["command"]["layered"]

        self.assertTrue(final(result["pulse"])["passes"])
        self.assertFalse(final(refinement["refined"]["pulse"])["passes"])
        joint = final(refinement["joint"])
        self.assertCountEqual(joint["changed"], ["all_skin_off", "passes"])
        self.assertFalse(joint["passes"])


if __name__ == "__main__":
    unittest.main()
