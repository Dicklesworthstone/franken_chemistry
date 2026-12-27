"""Public synthetic controls for the melting library selector and endpoint comparison."""

import json
import subprocess
import sys
import unittest
from copy import deepcopy
from fractions import Fraction
from itertools import combinations, product
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
import thermal_crystal as crystal
from test_thermal_equilibrium import example, witness
from thermal_estimates import DomainError


def acid(n):
    return "C" * n + "(=O)O"


def run(operation, **inputs):
    return thermal.estimate({"operation": operation, "inputs": inputs})


def cli(operation, **inputs):
    return subprocess.run(
        [sys.executable, "-IB", "-Werror", str(HERE / "thermal.py"), "-"],
        input=json.dumps({"operation": operation, "inputs": inputs}).encode(),
        capture_output=True,
        timeout=15,
        check=False,
    )


class Placement(unittest.TestCase):
    def test_exhaustive_availability_including_holes_and_additions(self):
        kept = rescued = unavailable = additions = 0
        for n in range(6, 25, 2):
            others = sorted(set(range(6, 25, 2)) - {n}, key=lambda i: (abs(i - n), i))
            for mask in range(1 << len(others)):
                available = [i for bit, i in enumerate(others) if mask & (1 << bit)]
                # Independent enumeration in chain units, with shorter chain first on distance ties.
                options = []
                for a, b in combinations(available, 2):
                    near, far = abs(n - a) // 2, abs(n - b) // 2
                    if near in (1, 2, 3) and far <= 4 and abs(a - b) in (2, 4):
                        options.append((far, near, a, b))
                pair = crystal.nearest_pair(n, [n, *reversed(available)])
                self.assertEqual(pair, min(options)[2:] if options else None)
                if pair is None:
                    unavailable += 1
                    continue
                if tuple(available[:2]) == pair:
                    kept += 1
                else:
                    rescued += 1
                    self.assertFalse(any(option[2:] == tuple(available[:2]) for option in options))
                for extra in set(others) - set(available):
                    self.assertIsNotNone(crystal.nearest_pair(n, [*available, extra]))
                    additions += 1
        self.assertEqual((kept, rescued, unavailable, additions), (2888, 968, 1264, 15624))

    def test_selection_excludes_held_values_and_never_changes_the_formula(self):
        library = {acid(12): 314, acid(10): 302, acid(14): None, acid(16): None, "C" * 16 + "O": 320}
        other = {acid(18): 342, acid(12): 305, acid(16): False, acid(14): "hidden"}
        case = {"smiles": acid(16), "library_K": library, "supplement_K": other, "withheld": [acid(14)]}
        result = run("melting_neighbors", **case)
        # The nearest two are C18 and C12, an illegal span. C10 and C12 remain eligible.
        self.assertEqual([r["smiles"] for r in result["selected"]], [acid(12), acid(10)])
        self.assertEqual([r["source"] for r in result["selected"]], ["library", "library"])
        self.assertEqual(result["withheld"], [acid(14), acid(16)])
        explicit = thermal.melting(acid(16), {acid(12): 314, acid(10): 302})
        self.assertEqual({k: result[k] for k in explicit}, explicit)
        self.assertEqual(result, run("melting_neighbors", **(case | {"supplement_K": {}})))
        self.assertEqual(result, json.loads(cli("melting_neighbors", **case).stdout))
        self.assertFalse(result["admitted"])
        self.assertEqual(result["grants"], [])

    def test_no_temperature_shopping_or_hidden_fallback(self):
        good = {acid(12): 314, acid(16): 334, acid(18): 342}
        result = thermal.melting_neighbors(acid(14), {acid(16): 334}, supplement_K=good)
        self.assertEqual([r["source"] for r in result["selected"]], ["supplement", "library"])
        for changes in [
            {"library_K": {acid(10): 310, acid(16): 306}},
            {"library_K": good | {acid(16): None}},
            {"library_K": good | {acid(16): 314}},
            {"library_K": good | {acid(13): 316}},
            {"withheld": [acid(12), acid(16)]},
            {"withheld": [acid(12), acid(12)]},
            {"max_reference_shift_K": 0},
        ]:
            with self.subTest(changes=changes), self.assertRaises(DomainError):
                run("melting_neighbors", **({"smiles": acid(14), "library_K": good} | changes))


def record(label, low, high):
    return {"id": label, "smiles": acid(22), "span_K": [str(low), str(high)]}


def reported(low, high):
    return record("entry", low, high) | {"kind": "reported_point" if low == high else "reported_range"}


def paired():
    target = {
        "lot": "L-01",
        "assay": "GC-1",
        "phase": "form-A",
        "history": "H1",
        "protocol": "DSC-2",
        "pressure_Pa": 101325,
        "endpoint": "dsc_onset",
    }
    return {
        "basis": "matched",
        "tolerance_K": "3",
        "forecast": record("estimate", 350, 351) | {"target": target},
        "observations": [
            record("panel", 348, 349) | {"target": deepcopy(target), "kind": "measurement", "run": "scan1"}
        ],
    }


class Calculators(unittest.TestCase):
    def setUp(self):
        self.pair = [acid(14), acid(16)]
        self.spec = {
            "library_K": {acid(10): 302, acid(12): 314, acid(14): None, "C" * 16 + "O": 320},
            "supplement_K": {acid(16): False, acid(18): 342, acid(20): 349},
        }
        self.refs = [{acid(10): 302, acid(12): 314}, {acid(18): 342, acid(20): 349}]
        # Synthetic activity coefficients. Only equality of calculation paths is tested.
        self.curve = {
            "fusion_J_mol": [50000, 53000],
            "parameters": {
                "subgroups": {"CH3": ["1", 0.9, 0.8], "CH2": ["1", 0.7, 0.5], "COOH": ["20", 1.0, 1.2]},
                "interaction_K": {"1": {"20": 410}, "20": {"1": 230}},
            },
        }

    def success(self, operation, **inputs):
        p = cli(operation, **inputs)
        self.assertEqual((p.returncode, p.stderr), (0, b""), p.stdout)
        result = json.loads(p.stdout)
        self.assertEqual(result, run(operation, **inputs))
        self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
        return result

    def refusal(self, operation, **inputs):
        p = cli(operation, **inputs)
        self.assertEqual((p.returncode, p.stderr), (2, b""), p.stdout)
        result = json.loads(p.stdout)
        self.assertEqual(result["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertTrue(result["fix"])
        self.assertFalse(result["admitted"])
        self.assertTrue(result.keys().isdisjoint({"tm_K", "comparison", "tm_interval_K", "liquidus_K"}))

    def test_both_binary_paths_exclude_both_targets_before_selection(self):
        common = {"pair": self.pair, "target_x": [0, 0.5, 1]}
        clean = {"library_K": self.refs[0], "supplement_K": self.refs[1]}
        fragments = self.success("fragment_pair", **common, neighbors=self.spec)
        explicit = run("fragment_pair", **common, references_K=self.refs)
        self.assertEqual(fragments, run("fragment_pair", **common, neighbors=clean))
        for key in ("fragments", "liquidus_K", "eutectic_K", "eutectic_x_first"):
            self.assertEqual(fragments[key], explicit[key])
        curve = self.success("crystal_curve", **common, **self.curve, temperatures=[self.spec, self.spec])
        explicit = run(
            "crystal_curve", **common, **self.curve, temperatures=[{"references_K": r} for r in self.refs]
        )
        for key in ("ideal_K", "unifac_K"):
            self.assertEqual(curve[key], explicit[key])
        self.assertEqual(fragments["temperature_estimates"], curve["temperatures"])
        for item, refs in zip(curve["temperatures"], self.refs, strict=True):
            self.assertEqual(item["withheld"], self.pair)
            self.assertEqual({r["smiles"]: r["tm_K"] for r in item["selected"]}, refs)
        reverse = run("fragment_pair", pair=self.pair[::-1], target_x=[1, 0.5, 0], neighbors=self.spec)
        self.assertEqual(reverse["liquidus_K"], fragments["liquidus_K"])
        for bad in ({"melting_K": [322, 332]}, {"references_K": self.refs}):
            self.refusal("fragment_pair", **common, neighbors=self.spec, **bad)
        alternate = dict(self.spec, withheld=[acid(10)])
        backed = run("crystal_curve", **common, **self.curve, temperatures=[alternate, self.spec])
        self.assertEqual(backed["temperatures"][0]["reference_carbons"], [18, 20])
        for bad in (
            {"tm_K": 321},
            {"references_K": self.refs[0]},
            {"max_reference_shift_K": 0},
            {"withheld": [acid(10), acid(20)]},
        ):
            self.refusal("crystal_curve", **common, **self.curve, temperatures=[self.spec | bad, self.spec])

    def test_reusing_binary_inputs_cannot_relabel_a_completed_curve(self):
        pair, points = list(self.pair), [0, 0.5, 1]
        temperatures = [323, 335]
        steps = [[{"transition_K": 285, "transition_J_mol": 1200}], None]
        curve = run(
            "crystal_curve",
            pair=pair,
            target_x=points,
            temperatures=[self.spec, self.spec],
            solid_transitions=steps,
            **self.curve,
        )
        empirical = run("fragment_pair", pair=pair, target_x=points, neighbors=self.spec)
        measured = run("fragment_pair", pair=pair, target_x=points, melting_K=temperatures)
        reports = [curve, empirical, measured]
        saved = deepcopy(reports)
        pair.reverse()
        points[1] = 0.2
        temperatures.reverse()
        steps[0][0]["transition_J_mol"] = 9900
        self.curve["fusion_J_mol"].reverse()
        self.spec["library_K"].clear()
        for result, original in zip(reports, saved, strict=True):
            with self.subTest(basis=result["basis"]):
                self.assertEqual(result, original)

    def test_mixed_temperature_sources_and_measured_partner_outside_the_chain_domain(self):
        pair = ["C" * 20, "C" * 18 + "O"]
        refs = {"C" * 14 + "O": 310, "C" * 16 + "O": 320}
        params = {
            "subgroups": {"CH3": ["1", 0.9, 0.8], "CH2": ["1", 0.7, 0.5], "OH": ["5", 1.0, 1.2]},
            "interaction_K": {"1": {"5": 410}, "5": {"1": 230}},
        }
        case = {
            "pair": pair,
            "fusion_J_mol": [54000, 60000],
            "target_x": [0, 0.27, 1],
            "exploratory": True,
            "parameters": params,
        }
        measured = {"tm_K": 300}
        answers = self.success("crystal_curve", **case, temperatures=[measured, {"library_K": refs}])
        original = run("crystal_curve", **case, temperatures=[measured, {"references_K": refs}])
        self.assertEqual(answers["unifac_K"], original["unifac_K"])
        self.assertEqual(answers["temperatures"][1]["withheld"], sorted(pair))
        self.refusal("crystal_curve", **case, temperatures=[{"library_K": refs}, measured])

    def test_melting_pressure_and_report_share_the_selected_references(self):
        key = self.pair[0]
        case = dict(smiles=key, **self.spec, withheld=[self.pair[1]], reference_pressure_Pa=101000)
        constraint = witness(310)
        constraint["observations"][0]["pure_crystal"] = key
        comparison = {
            "id": "point",
            "basis": "reported",
            "tolerance_K": "3",
            "observations": [reported(327, 327) | {"smiles": key}],
        }
        args = dict(**case, liquidus_evidence=constraint, comparison=comparison)
        result = self.success("melting", **args)
        self.assertEqual(result, self.success("melting_neighbors", **args))
        explicit = run(
            "melting",
            smiles=key,
            references_K=self.refs[0],
            reference_pressure_Pa=101000,
            liquidus_evidence=constraint,
            comparison=comparison,
        )
        for field in ("tm_K", "reference_stress_K", "comparison", "liquidus_check"):
            self.assertEqual(result[field], explicit[field])
        self.assertEqual(result["comparison"]["forecast"]["span_K"], [str(result["tm_K"])] * 2)
        self.assertEqual(result["comparison"]["verdict"], "all_within")
        for bad in [
            {"references_K": self.refs[0]},
            {"phase_data": example()},
            {"reference_pressure_Pa": 1},
            {"comparison": None},
            {"comparison": dict(comparison, forecast={})},
            {"comparison": dict(comparison, span_K=["327"] * 2)},
        ]:
            self.refusal("melting", **(args | bad))
        constraint["observations"][0]["T_K"] = 330
        self.refusal("melting", **args)

    def test_chain_and_mixture_rescue_the_legal_pair_without_changing_the_heat(self):
        def card(name, t, heat):
            return {"g_mol": thermal.model.structure(name)[2], "tm_K": t, "fusion_J_mol": heat}

        library = {acid(n): card(acid(n), t, 1500 * n) for n, t in [(10, 302), (12, 314), (18, 343)]}
        case = {"smiles": acid(16), "library": library}
        baseline = run("chain", **case)
        result = self.success("chain", **case, include_crystal=True)
        self.assertEqual({k: result[k] for k in baseline}, baseline)
        self.assertEqual(result["crystal_temperature"], thermal.melting(acid(16), self.refs[0]))
        self.assertEqual(result["crystal"]["fusion_J_mol"], baseline["card"]["fusion_J_mol"])
        alcohol = "C" * 12 + "O"
        mixture = self.success(
            "mixture",
            **case,
            include_crystal=True,
            partner_smiles=alcohol,
            partner=card(alcohol, 290, 32000),
            basis="mole",
            target_fractions=[0, 0.5, 1],
        )
        self.assertEqual(mixture["pure"], result)
        self.assertEqual(mixture["curves"]["crystal"]["liquidus_K"][-1], result["crystal"]["tm_K"])

    def test_floor_and_upper_checked_before_outward_rounding(self):
        data = example()
        args = {"smiles": acid(6), "phase_data": data}
        at = self.success("melting", **args, liquidus_evidence=witness(301, 1))
        self.assertEqual(at["tm_interval_K"], [300, 300])
        just_above = witness(301, 0.9999999999999999)
        self.assertEqual(run("liquidus_constraint", smiles=acid(6), **just_above)["conditional_floor_K"], 300)
        self.refusal("melting", **args, liquidus_evidence=just_above)
        data["liquid"]["g_ref_J_mol"] = [1999.9999999999998] * 2
        self.assertEqual(run("melting", **args)["tm_interval_K"][1], 300)
        self.refusal("melting", **args, liquidus_evidence=witness(300))

    def test_comparison_preserves_the_calculators_species_domain(self):
        for n, group in ((18, ""), (11, "O")):
            molecule = "C" * n + group
            inputs = dict(smiles=molecule, exploratory=True,
                          references_K={"C" * (n-2) + group: 312, "C" * (n+2) + group: 328})
            obs = reported(320, 320) | {"smiles": molecule}
            request = dict(id="estimated", basis="reported", tolerance_K="3", observations=[obs])
            original = run("melting", **inputs)
            with_report = self.success("melting", **inputs, comparison=request)
            scored = with_report.pop("comparison")
            self.assertEqual(with_report, original)
            self.assertEqual(scored["forecast"]["span_K"], [str(original["tm_K"])] * 2)
            self.assertEqual(scored["forecast"]["smiles"], molecule)
            self.refusal("melting", **(inputs | {"exploratory": False}), comparison=request)
            self.refusal("melting_comparison", basis="reported", tolerance_K="3",
                         forecast=scored["forecast"], observations=[obs])
        self.refusal("melting", smiles=acid(15), references_K={acid(13): 312, acid(17): 328},
                     exploratory=True, comparison=request | {"observations": [obs | {"smiles": acid(15)}]})

    def test_only_resolved_equilibrium_events_are_matched(self):
        data = example()
        target = dict(
            paired()["forecast"]["target"], phase="alpha", pressure_Pa=101000, endpoint="equilibrium_fusion"
        )

        def event(**changes):
            condition = target | changes
            record = {
                "id": "scan",
                "kind": "measurement",
                "run": "r",
                "target": condition,
                "smiles": acid(6),
                "span_K": ["297", "297"],
            }
            return {
                "id": "calculated",
                "basis": "matched",
                "tolerance_K": "3",
                "target": condition,
                "observations": [record],
            }

        synthetic = {"smiles": "synthetic", "phase_data": data}
        matched = event()
        matched["observations"][0]["smiles"] = synthetic["smiles"]
        score = self.success("melting", **synthetic, comparison=matched)["comparison"]
        self.assertEqual(score["forecast"]["span_K"], ["300", "300"])
        self.assertEqual(score["verdict"], "all_within")
        self.refusal("melting", **synthetic, comparison=event())
        self.refusal("melting", smiles="unknown", phase_data=data,
                     comparison=matched | {"observations": [matched["observations"][0] | {"smiles": "unknown"}]})

        case = {"smiles": acid(6), "phase_data": data}
        result = self.success("melting", **case, comparison=event())["comparison"]
        self.assertEqual(result["forecast"]["span_K"], ["300", "300"])
        self.assertEqual(result["verdict"], "all_within")
        for bad in ({"phase": "beta"}, {"pressure_Pa": 101001}, {"endpoint": "dsc_onset"}):
            self.refusal("melting", **case, comparison=event(**bad))
        self.refusal(
            "melting",
            smiles=acid(6),
            references_K={acid(8): 290},
            reference_pressure_Pa=101000,
            comparison=event(),
        )
        data["liquid"]["g_ref_J_mol"] = [2000, 2010]
        wide = self.success("melting", **case, comparison=event())
        first, last = map(Fraction, wide["comparison"]["forecast"]["span_K"])
        self.assertEqual(first, 300)
        self.assertGreaterEqual(last, Fraction(wide["tm_interval_K"][1]))
        self.assertLess(last - Fraction(wide["tm_interval_K"][1]), Fraction("1e-18"))
        self.assertEqual(wide["comparison"]["verdict"], "unresolved")
        data["crystals"]["beta"] = data["crystals"]["alpha"]
        self.refusal("melting", **case, comparison=event())


class Events(unittest.TestCase):
    def test_verdict_keeps_the_scored_values_and_specimen_when_caller_reuses_inputs(self):
        request = paired()
        result = run("melting_comparison", **request)
        saved = deepcopy(result)
        for row in (request["forecast"], *request["observations"]):
            row["target"]["endpoint"] = "dsc_peak"
            row["span_K"][:] = ["150", "500"]
        self.assertEqual(result, saved)

    def test_endpoints_inclusive_crossing_zero_and_sub_ulp_distinctions(self):
        values = [347, 348, 349, 350, 351, 352, 353, 354]
        spans = [(a, b) for a in values for b in values if a <= b]
        for (a, b), (c, d) in product(spans, repeat=2):
            result = run(
                "melting_comparison",
                basis="reported",
                tolerance_K="3",
                forecast=record("p", a, b),
                observations=[reported(c, d)],
            )
            errors = {x - y for x in range(a, b + 1) for y in range(c, d + 1)}
            inside = {abs(v) <= 3 for v in errors}
            want = "unresolved" if len(inside) > 1 else "all_within" if True in inside else "none_within"
            self.assertEqual(result["verdict"], want)
            self.assertEqual(
                result["observations"][0]["signed_error_K"], [str(min(errors)), str(max(errors))]
            )
            self.assertEqual(Fraction(result["minimum_worst_error_K"]), Fraction(d - c, 2))
            self.assertEqual(result["point_cover_K"], [str(d - 3), str(c + 3)] if d - c <= 6 else None)
        tiny = "353.000000000000000001"
        row = run(
            "melting_comparison",
            basis="reported",
            tolerance_K="3",
            forecast=record("p", tiny, tiny),
            observations=[reported(350, 350)],
        )
        self.assertEqual(row["verdict"], "none_within")
        self.assertEqual(row["observations"][0]["signed_error_K"][0], "3.000000000000000001")

    def test_conflicting_reports_retain_both_rows_and_do_not_fill_the_gap(self):
        args = {"basis": "reported", "forecast": record("p", 350, 350), "tolerance_K": "3"}
        alt = reported(354, 354) | {"id": "alt"}
        for low, high, expected in [(346, 346, "none_within"), (347, 349, "unresolved")]:
            a = reported(low, high)
            result = run("melting_comparison", **args, observations=[a, alt, a | {"id": "another"}])
            self.assertEqual(result["verdict"], expected)
            self.assertIsNone(result["point_cover_K"])
            self.assertEqual([r["id"] for r in result["observations"]], ["entry", "alt", "another"])
        edge = run("melting_comparison", **args, observations=[reported(348, 348), alt])
        self.assertEqual(edge["point_cover_K"], ["351", "351"])

    def test_mismatches_cannot_be_scored_as_measurements(self):
        inputs = paired()
        ok = cli("melting_comparison", **inputs)
        self.assertEqual((ok.returncode, ok.stderr), (0, b""))
        result = json.loads(ok.stdout)
        self.assertEqual(result["verdict"], "all_within")
        self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
        row = inputs["observations"][0]
        changes = [
            {"kind": "reported_range"},
            {"smiles": acid(20)},
            {"id": "estimate"},
            {"run": ""},
            {"target": None},
            {"extra": 1},
        ]
        for key, value in row["target"].items():
            alternative = {"endpoint": "dsc_peak", "pressure_Pa": 100000}.get(key, f"{value}-2")
            for change in (None, alternative):
                changes.append({"target": row["target"] | {key: change}})
        for change in changes:
            with self.subTest(change=change), self.assertRaises(DomainError):
                run("melting_comparison", **(inputs | {"observations": [row | change]}))
        for change in ({"id": "other"}, {"run": "other"}):
            with self.assertRaises(DomainError):
                run("melting_comparison", **(inputs | {"observations": [row, row | change]}))
        for key, bad in (("pressure_Pa", True), ("phase", "unknown"), ("endpoint", "fusion?")):
            bad_inputs = paired()
            bad_inputs["forecast"]["target"][key] = bad
            bad_inputs["observations"][0]["target"][key] = bad
            with self.assertRaises(DomainError):
                run("melting_comparison", **bad_inputs)
        inputs["observations"] = [reported(348, 350)]
        refused = cli("melting_comparison", **inputs)
        self.assertEqual((refused.returncode, refused.stderr), (2, b""))
        detail = json.loads(refused.stdout)
        self.assertEqual(detail["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertIn("endpoint", detail["fix"])
        self.assertFalse(detail["admitted"])

    def test_no_invalid_temperature_or_source_can_change_the_denominator(self):
        args = {"basis": "reported", "forecast": record("p", 350, 350), "tolerance_K": "3"}
        for span in [
            [350, 350],
            ["NaN", "NaN"],
            ["1e2", "355"],
            ["355", "351"],
            ["0", "350"],
            ["350", "501"],
            [None, None],
            ["350"],
            "350",
            ["350.0", "350.0"],
        ]:
            with self.subTest(span=span), self.assertRaises(DomainError):
                run("melting_comparison", **args, observations=[reported(348, 350) | {"span_K": span}])
        for records in ([], [reported(348, 350)] * 2, [reported(348, 350) | {"kind": "measurement"}]):
            with self.assertRaises(DomainError):
                run("melting_comparison", **args, observations=records)
        for tol in ("-3", True, 3.0, "3e0", "351", "3.0000000000000000001"):
            with self.assertRaises(DomainError):
                run("melting_comparison", **(args | {"tolerance_K": tol}), observations=[reported(350, 350)])


if __name__ == "__main__":
    unittest.main()
