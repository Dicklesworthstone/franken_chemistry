"""Joint outcomes, including boundary equality, from the two-inspection example."""
import io
import json
import runpy
import subprocess
import sys
import unittest
from contextlib import redirect_stdout
from copy import deepcopy
from fractions import Fraction as F
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
INPUT = ROOT / "annex/fchem-durability/examples/inputs/tack-panel"
TOOL = HERE / "inspections.py"
m = runpy.run_path(str(TOOL))
PANEL = (INPUT / "panel.exposure").read_text()
TRACES = [(INPUT / filename).read_text() for filename in ("a-wet.tack", "a-dry.tack", "b-wet.tack")]
DIRECT = "--seconds 10 20 --limit 20 J/m2 --gain 1 2 --coupon A 30 10 --coupon B 20 missing"
FILES = ["--gain", "1", "2", "--files", str(INPUT / "panel.exposure"), *map(str, sorted(INPUT.glob("*.tack")))]
EXPECTED = [(1, 0, 0), (2, 0, 0), (2, 1, 0), (2, 1, 1)]


def solve(command):
    panel, conditions, _ = m["parse"](command.split() if isinstance(command, str) else command)
    return m["solve"](panel, conditions)


def command(*args, data=None):
    return subprocess.run([sys.executable, "-IB", "-Werror", str(TOOL), *args],
                          cwd=ROOT.parent, input=data, text=True, capture_output=True, timeout=60)


def exported(event="first"):
    """Hand-constructed schema control from the Rust example and its published assertions."""
    rows = []
    for who, wet, dry in (("A", ("30", "60"), ("10", "20")), ("B", ("20", "40"), None)):
        inspections = []
        for k, t, pair in (("wet", "10", wet), ("dry", "20", dry)):
            support = None if pair is None else dict(lo=pair[0], hi=pair[1])
            inspections.append(dict(checkpoint=k, time_s=t, support=support))
        rows.append(dict(specimen=who, certain=who == "A" and event == "first",
                         possible=who == "B" or event == "first", inspections=inspections))
    first = event == "first"
    decl = "persistent\ndwell_s=10" if event == "persistent" else event
    return dict(protocol="PROT-TACK-01", estimand="instrumental tack in inspected panel",
                origin="synthetic-control", endpoint="probe_tack_work", failure_if="strictly-above", threshold="20",
                unit="J/m2", event=event, horizon_s="20", specimen_count=2,
                certain_count=1 if first else 0, possible_count=2 if first else 1,
                panel_fraction={"lo": "1/2", "hi": "1"} if first else {"lo": "0", "hi": "1/2"},
                specimens=rows, admitted=False, grants=[], panel_document=PANEL.replace("event=first", "event=" + decl),
                withdrawal_documents=TRACES.copy())


def parse_projection(doc):
    p = m["from_documents"](doc.pop("panel_document"), doc.pop("withdrawal_documents"), (F(1), F(2)))
    m["check_export"](doc, p)
    return m["solve"](p, {})


class Counts(unittest.TestCase):
    def test_joint_cases_and_which_visit_guarantees_a_decision(self):
        raw = solve(FILES)
        direct = solve(DIRECT)
        self.assertEqual(raw["origin"], "synthetic-control")
        self.assertEqual(direct["origin"], "hypothetical")
        for key in ("triples", "order", "questions", "ranges", "by_gain"):
            self.assertEqual(raw[key], direct[key])
        self.assertEqual(raw["triples"], EXPECTED)
        self.assertNotIn((1, 0, 1), raw["triples"])
        self.assertEqual(raw["ranges"], dict(ever=(1, 2), final=(0, 1), both=(0, 1)))
        self.assertEqual([s["triples"] for s in raw["by_gain"]], [EXPECTED[::2], EXPECTED[1::2]])
        self.assertEqual(raw["specimen_count"], 2)
        wet, dry = raw["questions"]
        self.assertEqual((wet["specimen"], wet["checkpoint"], wet["decides"]), ("B", "wet", []))
        self.assertEqual((dry["specimen"], dry["checkpoint"], dry["decides"]), ("B", "dry", ["final"]))
        self.assertEqual(dry["if_clear"], dict(ever=(1, 2), final=(0, 0), both=(0, 0)))
        self.assertEqual(dry["if_over"], dict(ever=(2, 2), final=(1, 1), both=(0, 1)))
        self.assertIn("unavailable", raw["visits"][-1]["missing_reason"])
        self.assertFalse(raw["admitted"])
        self.assertFalse(raw["grants"])
        self.assertEqual(raw["colour"], "Estimated")
        self.assertIn("intervening", raw["scope"])

    def test_equality_belongs_to_clear_and_shared_scale_cannot_split_ties(self):
        one = solve(DIRECT + " --if B wet clear")
        self.assertEqual(one["triples"], [(1, 0, 0), (2, 1, 0)])
        first, = one["by_gain"]
        self.assertEqual([first[k] for k in ("low", "high", "include_low", "include_high")], [1, 1, True, True])
        self.assertEqual(solve(DIRECT + " --if B wet over --if B dry clear")["triples"], [(2, 0, 0)])
        tied = DIRECT.replace("30 10", "16 0").replace("20 missing", "0 16")
        answer = solve(tied)
        self.assertEqual(answer["triples"], [(0, 0, 0), (2, 1, 0)])
        self.assertEqual(answer["by_gain"][0]["high"], F("1.25"))
        self.assertFalse(answer["by_gain"][1]["include_low"])
        self.assertEqual(solve(tied + " --if A wet clear")["triples"], [(0, 0, 0)])
        with self.assertRaisesRegex(ValueError, "different force gains"):
            solve(tied + " --if A wet clear --if B dry over")

    def test_all_two_coupon_panels_against_direct_binary_histories(self):
        # All crossings for 0, 1, 2 and 3 at threshold 2 occur on this twelfths grid.
        # Inspect every grid value including ties and points strictly inside the open ranges.
        visits = [("A", "wet"), ("A", "dry"), ("B", "wet"), ("B", "dry")]
        events = ("ever", "final", "both")
        tested = 0
        for values in product([None, 0, 1, 2, 3], repeat=4):
            if all(v is None for v in values):
                continue
            p = dict(readings={"A": values[:2], "B": values[2:]}, names=("wet", "dry"), times=(10, 20),
                     gain=(F(1, 2), F(2)), limit=F(2), unit="Pa", reasons={}, context={}, origin="hypothetical")
            result = m["solve"](p, {})
            histories = {}
            for gain in range(6, 25):
                possible = set()
                for states in product(*[(0, 1) if v is None else (int(gain * v > 24),) for v in values]):
                    a, b, c, d = states
                    triple = (max(a, b) + max(c, d), b + d, a * b + c * d)
                    histories[states] = triple
                    possible.add(triple)
                matches = [s for s in result["by_gain"]
                           if (12 * s["low"] < gain or s["include_low"] and 12 * s["low"] == gain)
                           and gain <= 12 * s["high"] and s["include_high"]]
                self.assertEqual(len(matches), 1)
                self.assertEqual(matches[0]["triples"], sorted(possible), (values, gain))
            self.assertEqual(result["triples"], sorted(set(histories.values())))
            open_visits = [k for i, k in enumerate(visits) if len({h[i] for h in histories}) == 2]
            self.assertEqual([(q["specimen"], q["checkpoint"]) for q in result["questions"]], open_visits)
            for key, q in zip(open_visits, result["questions"]):
                for status, field in enumerate(("if_clear", "if_over")):
                    subset = [out for h, out in histories.items() if h[visits.index(key)] == status]
                    for k, col in zip(events, zip(*subset)):
                        self.assertEqual(q[field][k], (min(col), max(col)), (key, values, field))
                guaranteed = [ev for j, ev in enumerate(events)
                              if len({out[j] for out in histories.values()}) > 1
                              and all(len({out[j] for h, out in histories.items() if h[visits.index(key)] == state})
                                      == 1 for state in (0, 1))]
                self.assertEqual(q["decides"], guaranteed)
            tested += 1
        self.assertEqual(tested, 624)

    def test_many_missing_visits_retain_the_roster_and_do_not_enumerate_full_paths(self):
        cmd = "--gain 1 1 --limit 0 Pa --seconds 0 1 --coupon K 0 0"
        cmd += "".join(f" --coupon u{i} missing missing" for i in range(15))
        report = solve(cmd)
        self.assertEqual(report["specimen_count"], 16)
        self.assertEqual(report["triples"], sorted((x, y, z) for x in range(16)
                                                  for y in range(x + 1) for z in range(y + 1)))
        self.assertEqual(len(report["questions"]), 30)
        with self.assertRaises(ValueError):
            solve(cmd + " --coupon u15 missing missing")


class Panel(unittest.TestCase):
    def test_export_matches_each_original_event_projection(self):
        for event in ("first", "terminal", "persistent"):
            answer = parse_projection(exported(event))
            self.assertEqual(answer["triples"], EXPECTED)
            self.assertEqual(answer["context"]["method"]["temperature_k"], 298)
        panel = PANEL.replace("probe_tack_work", "probe_tack_max_stress").replace("J/m2", "Pa")
        panel = panel.replace("threshold=20", "threshold=20000")
        via_peak = m["from_documents"](panel, TRACES, (F(1), F(2)))
        self.assertEqual(via_peak["readings"]["A"], (30000, 10000))
        self.assertEqual(m["solve"](via_peak, {})["triples"], EXPECTED)

    def test_positive_tension_only_and_no_negative_peak(self):
        def measure(samples, endpoint):
            data = m["fields"](TRACES[0], "sample")
            for key in ("origin", "probe_site", "exposure_protocol", "trace_source", "specimen", "checkpoint"):
                data.pop(key)
            data["sample"] = samples
            return m["on_trace"](data, endpoint, (F(1), F(2)))[0]

        for endpoint, expected in (("probe_tack_work", 30), ("probe_tack_max_stress", 20000)):
            self.assertEqual(measure(["0,-2", "0.002,2", "0.005,-1"], endpoint), expected)
            self.assertEqual(measure(["0,-2", "0.005,-1"], endpoint), 0)
        # Constant plateau between two triangular ramps.
        self.assertEqual(measure(["0,0", ".001,2", ".004,2", ".005,0"], "probe_tack_work"), 80)

    def test_peak_stress_does_not_need_an_exact_work_integral(self):
        # Distinct baseline crossings exhaust the exact work budget. The
        # peak is still 3 N on the original 1/10000 m², at a gain of 1 to 2.
        samples = ["sample=1/100000,3"]
        for i in range(2, 180):
            force = "1" if i % 2 else f"-{i + 1}/1000"
            samples.append(f"sample={i}/100000,{force}")
        noisy = TRACES[0].replace("sample=0.001,3", "\n".join(samples))
        traces = [noisy, *TRACES[1:]]
        gain = (F(1), F(2))
        with self.assertRaisesRegex(ValueError, "work exceeds"):
            m["from_documents"](PANEL, traces, gain)

        doc = exported()
        doc["withdrawal_documents"] = traces
        peak = PANEL.replace("probe_tack_work", "probe_tack_max_stress").replace("J/m2", "Pa")
        doc["panel_document"] = peak.replace("threshold=20", "threshold=20000")
        doc.update(endpoint="probe_tack_max_stress", threshold="20000", unit="Pa")
        for row in doc["specimens"]:
            for visit in row["inspections"]:
                if visit["support"]:
                    visit["support"] = {k: str(1000 * int(v)) for k, v in visit["support"].items()}
        raw = m["from_documents"](doc["panel_document"], traces, gain)
        self.assertEqual(m["solve"](raw, {})["triples"], EXPECTED)
        result = command("--gain", "1", "2", "--panel", "-", "--json", data=json.dumps(doc))
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(json.loads(result.stdout)["triples"], [list(t) for t in EXPECTED])
        traces[0] = noisy.replace("sample=2/100000", "sample=1/100000")
        with self.assertRaisesRegex(ValueError, "increasing"):
            m["from_documents"](doc["panel_document"], traces, gain)

    def test_trace_powers_of_ten_match_native_and_keep_guardrails(self):
        # Exact parser boundaries for .tack scientific notation (-30..=30).
        for text, expected in (
            ("0.00E+00", F(0)),
            ("-2.0e0", F(-2)),
            ("2.0E-03", F(1, 500)),
            ("0.2E1", F(2)),
            ("5e-3", F(1, 200)),
            ("-1000E-3", F(-1)),
            ("1.25E-03", F(1, 800)),
            ("+1.25e+03", F(1250)),
            ("1e-003", F(1, 1000)),
            ("1e-00000003", F(1, 1000)),
            ("0." + "0" * 37 + "1e+30", F(1, 10**8)),
            ("-0.1" + "0" * 40 + "e1", F(-1)),
            (f"-{2**127}e0", F(-(2**127))),
            ("1e+30", F(10**30)),
            ("1e-30", F(1, 10**30)),
            (f"3{'0' * 30}e-30", F(3)),
            (f"0.{'0' * 23}1e+30", F(10**6)),
        ):
            with self.subTest(ok=text):
                self.assertEqual(m["number"](text, scientific=True), expected)
                with self.assertRaises(ValueError):
                    m["number"](text)

        for bad in (
            "2e", "2E+", "2e-", "e-3", "+e-3", "2e0.5", "2e1/2", "1/5e2", "1/5E-3", "1e2/5",
            "2e31", "2E+31", "2e-31", "1e309", "1e1000000", "1e-1000000",
            "1e+" + "0" * 5000 + "31", "0." + "0" * 38 + "1e30", "0" * 256 + "1e0",
            f"{2**127}e-1", "1" * 38 + "e30", "0." + "1" * 19 + "e-30",
            "2e-3e1", "2 e-3", "2e -3", ".5e-3", "2.e-3", "1e1_0", "1_0e2", "1einf", "1enan",
        ):
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError):
                    m["number"](bad, scientific=True)

        def trace_with(replacements):
            data = m["fields"](TRACES[0], "sample")
            for key in ("origin", "probe_site", "exposure_protocol", "trace_source", "specimen", "checkpoint"):
                data.pop(key)
            data.update(replacements)
            return data

        # Native machines_write_powers_of_ten sample encoding matches plain values for work and peak stress.
        sci_samples = ["0.00E+00,-2.0e0", "2.0E-03,0.2E1", "5e-3,-1000E-3"]
        for endpoint, expected in (("probe_tack_work", 30), ("probe_tack_max_stress", 20000)):
            self.assertEqual(m["on_trace"](trace_with({"sample": sci_samples}), endpoint, (F(1), F(2)))[0], expected)

        # Full scientific-notation .tack trace passes --files (stdin) and --panel - with unchanged counts.
        sci_wet = TRACES[0]
        for old, new in (
            ("original_area_m2=1/10000", "original_area_m2=1.0E-04"),
            ("contact_time_s=2", "contact_time_s=2.0E+00"),
            ("contact_pressure_pa=10000", "contact_pressure_pa=1.0E+04"),
            ("debond_rate_m_s=1/1000", "debond_rate_m_s=1e-3"),
            ("temperature_k=298", "temperature_k=2.98E+02"),
            ("relative_humidity=1/2", "relative_humidity=5E-01"),
            ("film_thickness_m=1/10000", "film_thickness_m=1.0E-04"),
            ("sample=0,0", "sample=0.00E+00,0e0"),
            ("sample=0.001,3", f"sample=1{'0' * 27}e-30,3.0E+00"),
            ("sample=0.002,0", "sample=2.0E-03,0.0E+00"),
            ("baseline_offset_n=0,0", "baseline_offset_n=0.0E+00,-0e0"),
            ("force_gain=1,2", "force_gain=1e0,2.0E+00"),
            ("separation_gain=1,1", "separation_gain=1E0,1.0e+00"),
            ("area_support_m2=0.0001,0.0001", "area_support_m2=1e-4,1.0E-04"),
        ):
            self.assertIn(old, sci_wet)
            sci_wet = sci_wet.replace(old, new, 1)

        files = ["-" if p == str(INPUT / "a-wet.tack") else p for p in FILES]
        doc = exported()
        doc["withdrawal_documents"][0] = sci_wet
        for args, stdin in (
            ([*files, "--json"], sci_wet),
            (["--gain", "1", "2", "--panel", "-", "--json"], json.dumps(doc)),
        ):
            with self.subTest(route=args[3]):
                reply = command(*args, data=stdin)
                self.assertEqual(reply.returncode, 0, reply.stdout)
                self.assertEqual(json.loads(reply.stdout)["triples"], [list(t) for t in EXPECTED])

        # Exact +30 boundary inside a trace field (10^-24 * 10^30 = 1e6 Pa) and schedule refusal.
        self.assertEqual(
            m["on_trace"](trace_with({"contact_pressure_pa": f"0.{'0' * 23}1e+30"}),
                          "probe_tack_work", (F(1), F(2)))[0],
            30,
        )
        for old, new in (("threshold=20", "threshold=2e1"), ("horizon_s=20", "horizon_s=2e1"),
                         ("checkpoint=10|wet", "checkpoint=1e1|wet")):
            with self.subTest(panel_field=new), self.assertRaises(ValueError):
                m["from_documents"](PANEL.replace(old, new, 1), TRACES, (F(1), F(2)))

        # Unit caps, force-sign screen and exponent/fraction-power refusals stay enforced.
        for label, patch, exc_type in (
            ("force-cap", {"sample": ["0e0,0e0", "1e-3,5.01e2", "2e-3,0e0"]}, m["TraceUnitError"]),
            ("sep-cap", {"sample": ["0e0,0e0", "2.5e-1,3e0", "5.1e-1,0e0"]}, m["TraceUnitError"]),
            ("area-cap", {"original_area_m2": "2e-1", "area_support_m2": "2e-1,2e-1"}, m["TraceUnitError"]),
            ("temp-cap", {"temperature_k": "2.5e1"}, m["TraceUnitError"]),
            ("sign-nonpos", {"sample": ["0e0,0e0", "1e-3,-3e0", "2e-3,0e0"]}, m["ForceSignError"]),
            ("sign-noisy", {"sample": ["0e0,0e0", "5e-4,1e-3", "1e-3,-3e0", "2e-3,0e0"]}, m["ForceSignError"]),
        ):
            with self.subTest(guardrail=label), self.assertRaises(exc_type):
                m["on_trace"](trace_with(patch), "probe_tack_work", (F(1), F(2)))
        for label, patch in (
            ("exp-too-large", {"sample": ["0e0,0e0", "1e-31,3e0", "2e-3,0e0"]}),
            ("fraction-power", {"original_area_m2": "1/10000e0", "area_support_m2": "1e-4,1e-4"}),
        ):
            with self.subTest(bad_trace=label), self.assertRaisesRegex(ValueError, "expected a bounded"):
                m["on_trace"](trace_with(patch), "probe_tack_work", (F(1), F(2)))

        bad_doc = exported()
        bad_doc["withdrawal_documents"][0] = TRACES[0].replace("sample=0.001,3", "sample=1e-31,3", 1)
        reply = command("--gain", "1", "2", "--panel", "-", "--json", data=json.dumps(bad_doc))
        self.assertEqual(reply.returncode, 2, reply.stdout)
        self.assertEqual(json.loads(reply.stdout)["refusal"], m["REFUSAL"])

    def test_reversed_force_never_clears_a_visit_even_in_a_consistent_export(self):
        inverted = TRACES[0].replace("sample=0.001,3", "sample=0.001,-3")
        files = ["-" if p == str(INPUT/"a-wet.tack") else p for p in FILES]
        # The old integral, the strict threshold and every count agree on
        # this false zero. Rechecking the exported numbers alone misses it.
        doc = exported()
        doc["withdrawal_documents"][0] = inverted
        a = doc["specimens"][0]
        a["inspections"][0]["support"] = dict(lo="0", hi="0")
        a.update(certain=False, possible=False)
        doc.update(certain_count=0, possible_count=1, panel_fraction=dict(lo="0", hi="1/2"))
        panel = ["--gain", "1", "2", "--panel", "-", "--json"]
        for args, stdin in ((files, inverted), (panel, json.dumps(doc))):
            with self.subTest(route=args[3]):
                reply = command(*args, data=stdin)
                self.assertEqual(reply.returncode, 2, reply.stdout[:160])
                self.assertEqual(reply.stderr, "")
                msg = json.loads(reply.stdout)
                self.assertEqual(msg["refusal"], "FCHEM-PROT-EXTRACT-UNDEFINED")
                self.assertIn("A/wet", msg["reason"])
                self.assertIn("sign", msg["next_measurement"])
                self.assertIs(msg["admitted"], False)
                self.assertEqual(msg["grants"], [])
                self.assertEqual(set(msg), {"refusal", "reason", "admitted", "grants", "next_measurement"})

        # The very same support and counts are possible for an unloaded probe.
        doc["withdrawal_documents"][0] = inverted.replace("sample=0.001,-3", "sample=0.001,0")
        answer = command(*panel, data=json.dumps(doc))
        self.assertEqual(answer.returncode, 0, answer.stdout)
        result = json.loads(answer.stdout)
        self.assertEqual(result["ranges"]["ever"], [0, 1])
        self.assertEqual(result["visits"][0]["nominal"], "0")
        self.assertIn("No positive tension", result["visits"][0]["limitation"])
        self.assertFalse(any("limitation" in v for v in result["visits"][1:]))
        self.assertNotIn("limitation", solve(DIRECT.replace("A 30", "A 0"))["visits"][0])
        human = command(*files, data=doc["withdrawal_documents"][0])
        self.assertEqual(human.returncode, 0, human.stdout)
        self.assertIn("No positive tension", human.stdout)

        # A 1 mN positive sample before the reversed -3 N pull must not clear A/wet on
        # either --files (stdin) or a self-consistent --panel export (work or peak stress).
        noisy_inverted = TRACES[0].replace(
            "sample=0.001,3", "sample=0.0005,0.001\nsample=0.001,-3"
        )
        work_doc = exported()
        work_doc["withdrawal_documents"][0] = noisy_inverted
        work_doc["specimens"][0]["inspections"][0]["support"] = dict(lo="1501/600200", hi="1501/300100")
        work_doc["specimens"][0].update(certain=False, possible=False)
        work_doc.update(certain_count=0, possible_count=1, panel_fraction=dict(lo="0", hi="1/2"))

        stress_doc = deepcopy(work_doc)
        stress_doc["panel_document"] = (
            PANEL.replace("probe_tack_work", "probe_tack_max_stress")
            .replace("J/m2", "Pa")
            .replace("threshold=20", "threshold=20000")
        )
        stress_doc.update(endpoint="probe_tack_max_stress", threshold="20000", unit="Pa")
        stress_doc["specimens"][0]["inspections"][0]["support"] = dict(lo="10", hi="20")
        stress_doc["specimens"][0]["inspections"][1]["support"] = dict(lo="10000", hi="20000")
        stress_doc["specimens"][1]["inspections"][0]["support"] = dict(lo="20000", hi="40000")

        for tag, args, stdin in (
            ("work-files", files, noisy_inverted),
            ("work-panel", panel, json.dumps(work_doc)),
            ("stress-panel", panel, json.dumps(stress_doc)),
        ):
            with self.subTest(case=tag):
                reply = command(*args, data=stdin)
                self.assertEqual(reply.returncode, 2, reply.stdout[:160])
                self.assertEqual(reply.stderr, "")
                msg = json.loads(reply.stdout)
                self.assertEqual(msg["refusal"], "FCHEM-PROT-EXTRACT-UNDEFINED")
                self.assertIn("A/wet", msg["reason"])
                self.assertIn("sign", msg["next_measurement"])
                self.assertIs(msg["admitted"], False)
                self.assertEqual(msg["grants"], [])
                self.assertEqual(set(msg), {"refusal", "reason", "admitted", "grants", "next_measurement"})

    def test_sign_screen_uses_the_start_and_nominal_contact_load(self):
        def inspect(first, later, pressure=10000, area="1/10000", peak=False):
            doc = PANEL.replace("probe_tack_work", "probe_tack_max_stress").replace("J/m2", "Pa") if peak else PANEL
            wet = TRACES[0].replace("sample=0,0", f"sample=0,{first}")
            wet = wet.replace("sample=0.001,3", f"sample=0.001,{later}")
            wet = wet.replace("original_area_m2=1/10000", f"original_area_m2={area}")
            wet = wet.replace("area_support_m2=0.0001,0.0001", f"area_support_m2={area},{area}")
            traces = [s.replace("contact_pressure_pa=10000", f"contact_pressure_pa={pressure}")
                      for s in [wet, *TRACES[1:]]]
            return m["from_documents"](doc, traces, (F(1), F(2)))["readings"]["A"][0]

        def inspect_samples(samples, pressure=10000, peak=False, gain=(F(1), F(2))):
            doc = (
                PANEL.replace("probe_tack_work", "probe_tack_max_stress")
                .replace("J/m2", "Pa")
                .replace("threshold=20", "threshold=20000")
                if peak else PANEL
            )
            gain_text = f"{gain[0]},{gain[1]}"
            wet = TRACES[0].replace(
                "sample=0,0\nsample=0.001,3\nsample=0.002,0",
                "\n".join(f"sample={row}" for row in samples),
            )
            traces = [
                s.replace("contact_pressure_pa=10000", f"contact_pressure_pa={pressure}")
                 .replace("force_gain=1,2", f"force_gain={gain_text}")
                for s in [wet, *TRACES[1:]]
            ]
            return m["from_documents"](doc, traces, gain)["readings"]["A"][0]

        for peak in (False, True):
            for first, later in ((0, "-0.1"), ("-0.02", "-0.12"), ("-0.01", "-0.11"), (-1, "-0.5"), (0, "-0.001")):
                self.assertEqual(inspect(first, later, peak=peak), 0)
            self.assertEqual(inspect(0, 0, 0, peak=peak), 0)
            self.assertEqual(inspect(0, "-0.15", 20000, peak=peak), 0)
            self.assertEqual(inspect(0, "-0.15", area="1/5000", peak=peak), 0)
            self.assertGreater(inspect("-1", "0.001", peak=peak), 0)
            for first, later, pressure, area in ((0, "-0.10001", 10000, "1/10000"),
                                                 ("-0.02", "-0.12001", 10000, "1/10000"),
                                                 ("-0.01", "-0.11001", 10000, "1/10000"),
                                                 (0, "-0.08", 5000, "1/10000"),
                                                 (0, "-0.08", 10000, "1/20000"),
                                                 (0, "-0.001", 0, "1/10000")):
                with self.subTest(peak=peak, start=first, end=later, pressure=pressure, area=area):
                    with self.assertRaisesRegex(ValueError, "A/wet"):
                        inspect(first, later, pressure, area, peak)

            # Positive-sample branch uses native sign_turned (with its 1,000 Pa floor).
            for label, samples, pressure, gain in (
                ("normal-half-2-gain", ["0,0", "0.001,3", "0.002,0"], 10000, (F(1, 2), F(2))),
                ("undershoot", ["0,0", "0.001,3", "0.0015,-0.5", "0.002,0"], 10000, (F(1), F(2))),
                ("preload-pull", ["0,-2", "0.002,2", "0.005,-1"], 10000, (F(1), F(2))),
                ("depth-at-noise", ["0,0", "0.0005,0.001", "0.001,-0.1", "0.002,0"], 10000, (F(1), F(2))),
                ("zero-pressure-at-floor", ["0,0", "0.0005,0.001", "0.001,-0.01", "0.002,0"], 0, (F(1), F(2))),
                ("low-pressure-at-floor", ["0,0", "0.0005,0.001", "0.001,-0.01", "0.002,0"], 500, (F(1), F(2))),
                ("start-below-tenth", ["0,-0.30001", "0.0005,0.001", "0.001,-3", "0.002,0"], 10000, (F(1), F(2))),
                ("peak-above-half", ["0,0", "0.0005,1500001/1000000", "0.001,-3", "0.002,0"], 10000, (F(1), F(2))),
                ("zero-pressure-above-half", ["0,0", "0.0005,0.006", "0.001,-0.011", "0.002,0"], 0, (F(1), F(2))),
            ):
                with self.subTest(peak=peak, ok=label):
                    self.assertGreater(inspect_samples(samples, pressure=pressure, peak=peak, gain=gain), 0)

            for label, samples, pressure, gain in (
                ("drifted-inverted", ["0,0", "0.0005,0.001", "0.001,-3", "0.002,0"], 10000, (F(1), F(2))),
                ("drifted-half-2-gain", ["0,0", "0.0005,0.001", "0.001,-3", "0.002,0"], 10000, (F(1, 2), F(2))),
                ("noisy-start-inverted", ["0,-0.01", "0.0005,0.001", "0.001,-3", "0.002,0"], 10000, (F(1), F(2))),
                ("depth-over-noise", ["0,0", "0.0005,0.001", "0.001,-0.10001", "0.002,0"], 10000, (F(1), F(2))),
                ("zero-pressure-over-floor", ["0,0", "0.0005,0.001", "0.001,-0.01001", "0.002,0"], 0, (F(1), F(2))),
                ("low-pressure-over-floor", ["0,0", "0.0005,0.001", "0.001,-0.01001", "0.002,0"], 500, (F(1), F(2))),
                ("start-at-tenth", ["0,-0.3", "0.0005,0.001", "0.001,-3", "0.002,0"], 10000, (F(1), F(2))),
                ("peak-at-half", ["0,0", "0.0005,3/2", "0.001,-3", "0.002,0"], 10000, (F(1), F(2))),
            ):
                with self.subTest(peak=peak, refused=label):
                    with self.assertRaisesRegex(m["ForceSignError"], "A/wet"):
                        inspect_samples(samples, pressure=pressure, peak=peak, gain=gain)

    def test_machine_unit_traces_are_refused_on_files_and_panel_with_exact_limits(self):
        # Boundary values at the inclusive limits remain valid answers.
        def check_single(replacements):
            data = m["fields"](TRACES[0], "sample")
            for key in ("origin", "probe_site", "exposure_protocol", "trace_source", "specimen", "checkpoint"):
                data.pop(key)
            for k, v in replacements.items():
                data[k] = v
            return m["on_trace"](data, "probe_tack_work", (F(1), F(2)), acquisition="A at wet (A/wet)")[0]

        for label, ok_patch, bad_patch, needle in (
            ("sep", {"sample": ["0,0", "0.25,3", "0.5,0"]}, {"sample": ["0,0", "0.25,3", "0.500001,0"]}, "separation"),
            ("sep-mm", {"sample": ["0,0", "0.001,3", "0.002,0"]}, {"sample": ["0,0", "1,3", "2,0"]}, "separation"),
            ("force+", {"sample": ["0,0", "0.001,500", "0.002,0"]}, {"sample": ["0,0", "0.001,500.000001", "0.002,0"]}, "force"),
            ("force-mN", {"sample": ["0,0", "0.001,3", "0.002,0"]}, {"sample": ["0,0", "0.001,3000", "0.002,0"]}, "force"),
            ("force-", {"sample": ["0,-500", "0.001,0"]}, {"sample": ["0,-500.000001", "0.001,0"]}, "force"),
            ("area", {"original_area_m2": "0.1", "area_support_m2": "0.1,0.1"},
             {"original_area_m2": "0.100001", "area_support_m2": "0.100001,0.100001"}, "original_area_m2"),
            ("area-mm2", {"original_area_m2": "1/10000", "area_support_m2": "0.0001,0.0001"},
             {"original_area_m2": "100", "area_support_m2": "100,100"}, "original_area_m2"),
            ("film", {"film_thickness_m": "0.1"}, {"film_thickness_m": "0.100001"}, "film_thickness_m"),
            ("film-um", {"film_thickness_m": "1/10000"}, {"film_thickness_m": "100"}, "film_thickness_m"),
            ("rate", {"debond_rate_m_s": "0.5"}, {"debond_rate_m_s": "0.500001"}, "debond_rate_m_s"),
            ("rate-mms", {"debond_rate_m_s": "1/1000"}, {"debond_rate_m_s": "1"}, "debond_rate_m_s"),
            ("temp", {"temperature_k": "100"}, {"temperature_k": "99.999999"}, "temperature_k"),
            ("temp-C", {"temperature_k": "298"}, {"temperature_k": "25"}, "temperature_k"),
        ):
            with self.subTest(case=label):
                self.assertGreaterEqual(check_single(ok_patch), 0)
                with self.assertRaisesRegex(m["TraceUnitError"], needle):
                    check_single(bad_patch)

        # CLI refusal on both --files and a self-consistent --panel export (mm separation -> 30,000 J/m2).
        mm_trace = TRACES[0].replace("sample=0.001,3\nsample=0.002,0", "sample=1,3\nsample=2,0")
        files = ["-" if p == str(INPUT / "a-wet.tack") else p for p in FILES]
        doc = exported()
        doc["withdrawal_documents"][0] = mm_trace
        doc["specimens"][0]["inspections"][0]["support"] = dict(lo="30000", hi="60000")
        panel = ["--gain", "1", "2", "--panel", "-", "--json"]
        for args, stdin in ((files, mm_trace), (panel, json.dumps(doc))):
            with self.subTest(route=args[3]):
                reply = command(*args, data=stdin)
                self.assertEqual(reply.returncode, 2, reply.stdout[:160])
                self.assertEqual(reply.stderr, "")
                msg = json.loads(reply.stdout)
                self.assertEqual(msg["refusal"], "FCHEM-PROT-EXTRACT-UNDEFINED")
                self.assertIn("A/wet", msg["reason"])
                self.assertIn("separation", msg["reason"])
                self.assertIn("metres", msg["next_measurement"])
                self.assertIs(msg["admitted"], False)
                self.assertEqual(msg["grants"], [])
                self.assertNotIn("triples", msg)

    def test_relative_humidity_refusal_identifies_the_visit_and_fraction(self):
        field = "relative_humidity=1/2"
        for value, expected in (("0", F(0)), ("1", F(1)), ("1/3", F(1, 3)), ("5e-1", F(1, 2))):
            traces = [t.replace(field, "relative_humidity=" + value) for t in TRACES]
            panel = m["from_documents"](PANEL, traces, (F(1), F(2)))
            self.assertEqual(panel["context"]["method"]["relative_humidity"], expected)

        files = ["-" if p == str(INPUT / "a-wet.tack") else p for p in FILES]
        for value in ("50", "50%", "1.00001", "-1/10", "0%", "1e2"):
            trace = TRACES[0].replace(field, "relative_humidity=" + value)
            doc = exported()
            doc["withdrawal_documents"][0] = trace
            for args, data in ((files, trace), (["--gain", "1", "2", "--panel", "-"], json.dumps(doc))):
                with self.subTest(value=value, route=args[3]):
                    reply = command(*args, data=data)
                    self.assertEqual(reply.returncode, 2, reply.stdout[:160])
                    msg = json.loads(reply.stdout)
                    self.assertEqual(msg["refusal"], "FCHEM-PROT-EXTRACT-UNDEFINED")
                    self.assertIn("A/wet", msg["reason"])
                    self.assertIn("relative_humidity", msg["reason"])
                    self.assertIn("0.5", msg["next_measurement"])
                    self.assertIs(msg["admitted"], False)
                    self.assertEqual(msg["grants"], [])
                    self.assertNotIn("triples", msg)

    def test_mutated_export_cannot_change_support_scope_or_claims(self):
        valid = exported()
        for key, value in dict(event="terminal", failure_if="at-least", origin="declared-measurement", unit="Pa",
                               threshold="30", horizon_s="10", specimen_count=1, certain_count=True,
                               possible_count=1, admitted=0, other="ignored", grants=["calibrated"],
                               protocol="PROT-AGE-01", estimand="population", panel_fraction={"lo": "1", "hi": "1"},
                               specimens=valid["specimens"][:1], withdrawal_documents=TRACES[:-1]).items():
            with self.subTest(key=key), self.assertRaises(ValueError):
                parse_projection({**valid, key: value})
        for who, when, value in ((0, 0, None), (1, 1, {"lo": "0", "hi": "0"}), (0, 1, {"lo": "10", "hi": "19"})):
            altered = deepcopy(valid)
            altered["specimens"][who]["inspections"][when]["support"] = value
            with self.assertRaises(ValueError):
                parse_projection(altered)
        actual = command("--gain", "1", "2", "--panel", "-", "--json", data=json.dumps(valid))
        self.assertEqual(actual.returncode, 0, actual.stdout)
        self.assertEqual(json.loads(actual.stdout)["triples"], [list(t) for t in EXPECTED])
        for data in ('{"origin":true,' + json.dumps(valid)[1:], '{"panel_document":0}', "[]", "{", "a" * 1048577):
            reply = command("--gain", "1", "2", "--panel", "-", data=data)
            self.assertEqual(reply.returncode, 2, reply.stderr)
            self.assertEqual(json.loads(reply.stdout)["refusal"], m["REFUSAL"])

    def test_inconsistent_document_or_correlation_is_refused(self):
        for old, new in (("origin=synthetic-control", "origin=declared-measurement"),
                         ("|right|", "|left|"), ("horizon_s=20", "horizon_s=10"),
                         ("20|dry", "10|dry"), ("unit=J/m2", "unit=Pa"),
                         ("specimen=B", "specimen=A"), ("specimen=B", ""),
                         ("missing=B", "#missing=B"), ("missing=B", "missing=A"),
                         ("event=first", "event=persistent\ndwell_s=12"), ("A/dry", "A/wet"),
                         ("threshold=20", "threshold=20\nthreshold=20")):
            with self.subTest(change=old), self.assertRaises((KeyError, ValueError)):
                m["from_documents"](PANEL.replace(old, new), TRACES, (F(1), F(2)))
        for old, new in (("probe_site=right", "probe_site=left"), ("probe_site=right", ""),
                         ("relative_humidity=1/2", "relative_humidity=0.1"), ("followed by", "then"),
                         ("synthetic shared", "other"), ("checkpoint=dry", "checkpoint=wet"),
                         ("calibration_source=", "new="), ("area_support_m2=0.0001,", "area_support_m2=0.00009,"),
                         ("separation_gain=1,1", "separation_gain=1,2"), ("sample=0,0", "sample=0,1"),
                         ("sample=0.001,1", "sample=0.0015,2"), ("sample=0.001,1", "sample=0,1"),
                         ("baseline_offset_n=0,0", "baseline_offset_n=-1,0"), ("force_gain=1,2", "force_gain=1,3"),
                         ("specimen=A", "specimen=B"), ("original_area_m2=1/10000", "original_area_m2=0")):
            with self.subTest(change=(old, new)), self.assertRaises((KeyError, ValueError)):
                d = exported()
                d["withdrawal_documents"][1] = TRACES[1].replace(old, new)
                parse_projection(d)
        with self.assertRaises(ValueError):
            m["from_documents"](PANEL, TRACES + TRACES[:1], (F(1), F(2)))

    def test_direct_invalid_input_returns_typed_refusal_without_counts(self):
        for bad in ("", "--gain 1 2 --panel /no-such-input --coupon A 2 1", DIRECT + " --gain 1 1",
                    DIRECT.replace("J/m2", "mJ"), DIRECT.replace("1 2 --coupon", "2 3 --coupon"),
                    DIRECT.replace("1 2 --coupon", "0 1 --coupon"), DIRECT.replace("B 20", "A 20"),
                    DIRECT.replace("A 30", "A nan"), DIRECT.replace("A 30", "A 1e6"), DIRECT.replace("A 30", "A -3"),
                    DIRECT.replace("A 30", "A 3/0"), DIRECT.replace("B 20", "B -1"),
                    DIRECT.replace("10 20 --limit", "20 20 --limit"), DIRECT + " --if B after over",
                    DIRECT + " --if C wet over", DIRECT + " --if B wet over --if B wet clear",
                    DIRECT + " --if A wet clear", DIRECT + " --if B dry absent", DIRECT + " --probability",
                    DIRECT.replace("A 30 10", "A missing missing").replace("B 20", "B missing")):
            with self.subTest(bad=bad), redirect_stdout(io.StringIO()) as buf:
                self.assertEqual(m["main"](bad.split()), 2)
                msg = json.loads(buf.getvalue())
                self.assertEqual(msg["refusal"], "FCHEM-DUR-PATH-LAW-UNDECLARED")
                self.assertNotIn("triples", msg)
                self.assertEqual(msg["grants"], [])
                self.assertFalse(msg["admitted"])
                self.assertTrue(msg["next_measurement"])

    def test_worked_example_from_other_directory(self):
        text = command(*FILES)
        self.assertEqual(text.returncode, 0, text.stderr)
        for fragment in ("Common gain {1}", "Common gain (1, 2]", "Either result settles final.",
                         "No admission", "synthetic-control"):
            self.assertIn(fragment, text.stdout)
        conditional = command(*FILES, "--if", "B", "dry", "clear", "--json")
        self.assertEqual(conditional.returncode, 0, conditional.stderr)
        answer = json.loads(conditional.stdout)
        self.assertEqual(answer["triples"], [[1, 0, 0], [2, 0, 0]])
        self.assertTrue(answer["visits"][-1]["assumed"])
        self.assertIsNone(answer["visits"][-1]["nominal"])


if __name__ == "__main__":
    unittest.main()
