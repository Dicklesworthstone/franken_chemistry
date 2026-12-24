"""FW-82.03. Tests of the exact checker for `fchem tack`, with planted faults that it must name.

No answer here comes from fchem. The builders below make one from the checker's own numbers, so that a test can damage it.
"""
from copy import deepcopy
from fractions import Fraction as F
from hashlib import sha256
from itertools import product
import json
from pathlib import Path
from random import Random
import re
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fchem_tack_cases as tack
from fchem_case_log import CaseLog
from fchem_tack_cases import OPEN, STRESS, UNITS, WORK, happens, pull, read_panel, read_trace, said, swap

# After cargo build --manifest-path annex/Cargo.toml -p fchem-durability --example probe_tack --example coating_crossing
PROGRAMS = {name: path for name in ("probe_tack", "coating_crossing")
            if (path := tack.ROOT / "annex/target/debug/examples" / name).is_file()}
LOG = CaseLog("FCHEM_TACK_LOG", "tack-oracle", "FW-82.03", {
    "single": tack.SINGLE, "schedule": tack.PLAN, **{path.stem: path for path in tack.TRACES}, "law": tack.LAW,
    "checker": Path(tack.__file__), "tests": Path(__file__), **PROGRAMS})
note, tearDownModule = LOG.note, LOG.write
EVENTS = ("first", "terminal", "persistent")
ENDS = (F(243, 22), F(275, 4)), (F(135000, 11), F(275000, 9))


def digest(text):
    return sha256(text.encode()).hexdigest()


def millionths(value, up=False):
    return float(F((value * 10**6).__ceil__() if up else (value * 10**6).__floor__(), 10**6))


def bounds(ends, unit):
    return dict(lo=millionths(ends[0]), hi=millionths(ends[1], True), unit=unit)


def text_of(values):
    return [str(value) for value in values]


def method(trace):
    return {name: trace.fields[name] if name in tack.WORDS else str(F(trace.fields[name])) for name in tack.METHOD}


def trace_answer(text):
    trace = read_trace(text)
    nominal, box = trace.at(), trace.box
    fields = {name: trace.fields.get(name) for name in (
        "origin", "specimen", "checkpoint", "trace_source", "probe_site", "exposure_protocol", "failure_mode", "residue",
        "baseline_source", "area_source")}
    ranges = box and {key: trace.range(key) for key in (STRESS, WORK)}
    long = tack.too_long(trace.samples)
    return dict(
        fields, schema="fchem.tack-trace.v1", product_verdict=OPEN, document=dict(file="t", blake3=digest(text)),
        max_stress=dict(value=millionths(nominal[STRESS]), unit="Pa"),
        work=bounds((nominal[WORK],) * 2, "J/m2") if long else dict(value=millionths(nominal[WORK]), unit="J/m2"),
        exact=dict(max_stress_pa=str(nominal[STRESS]), work_j_m2=None if long else str(nominal[WORK]), with_calibration=box and dict(
            max_stress_pa=text_of(ranges[STRESS]), work_j_m2=text_of(ranges[WORK]))),
        with_calibration=box and dict(
            max_stress=bounds(ranges[STRESS], "Pa"), work=bounds(ranges[WORK], "J/m2"), source=trace.fields["calibration_source"],
            **{name: text_of(ends) for name, ends in zip((*tack.BOX[:3], "original_area_m2"), box)}),
        original_area_m2=str(F(trace.fields["original_area_m2"])), samples=len(trace.samples), method=method(trace))


def panel_answer(plan, traces):
    panel = read_panel(plan, traces)
    fields = panel.fields
    unit, limit = UNITS[fields["endpoint"]], F(fields["threshold"])
    answers = {name: panel.outcomes(name) for name in panel.specimens}
    low, high = sum(map(min, answers.values())), sum(map(max, answers.values()))
    visits, documents = [], [dict(role="schedule", file="plan", blake3=digest(plan), specimen=None, checkpoint=None)]
    for specimen, (time, label) in product(panel.specimens, panel.checkpoints):
        filed, ends = panel.filed(specimen, label), panel.range(specimen, label)
        row = dict(specimen=specimen, checkpoint=label, time_s=str(time), counts=time <= F(fields["horizon_s"]), unit=unit)
        if filed:
            file, text, trace = filed
            documents.append(dict(role="trace", file=file, blake3=digest(text), specimen=specimen, checkpoint=label))
            row |= bounds(ends, unit) | dict(exact=text_of(ends), missing_because=None)
            row |= {name: trace.fields.get(name) for name in ("trace_source", "probe_site", "calibration_source")}
            row["state"] = "above" if ends[0] > limit else "open" if ends[1] > limit else "not above"
        else:
            row |= dict(lo=None, hi=None, exact=None, state="missing", missing_because=panel.visits[specimen, label][1],
                        trace_source=None, probe_site=None, calibration_source=None)
        visits.append(row)
    left = [dict(zip(("specimen", "checkpoint", "state", "if_clear", "if_above"), row)) for row in panel.open()]
    advice = "Nothing is open: this is known."
    if left:
        advice = f"No single visit settles specimen {left[0]['specimen']} whichever way it comes out."
        for row in left:
            if "open" not in (row["if_clear"], row["if_above"]):
                time = next(time for time, label in panel.checkpoints if label == row["checkpoint"])
                reach = "the count" if high - low == 1 else "that specimen"
                advice = f"Specimen {row['specimen']} at {row['checkpoint']} ({time} s) settles {reach} either way. It needs a trace."
                break
    return dict(
        schema="fchem.tack-panel.v1", product_verdict=OPEN, event=fields["event"],
        limit=dict(observable=fields["endpoint"], value=str(limit), unit=unit, source=fields["threshold_source"]),
        horizon_s=fields["horizon_s"], dwell_s=fields["dwell_s"] if fields["event"] == "persistent" else None,
        **{name: fields[name] for name in ("origin", "exposure_protocol", "site_sampling_premise")},
        planned_specimens=len(answers), above=dict(lo=low, hi=high),
        share=dict(lo=str(F(low, len(answers))), hi=str(F(high, len(answers)))),
        specimens=[dict(specimen=name, event=said(found)) for name, found in answers.items()],
        visits=visits, documents=documents, open=left, next=advice, method=method(next(iter(panel.traces.values()))[2]))


def counts(plan, traces):
    panel = read_panel(plan, traces)
    found = {name: [panel.outcomes(unit, name, F(10)) for unit in panel.specimens] for name in EVENTS}
    return tuple((sum(map(min, answers)), sum(map(max, answers))) for answers in found.values())


class Curves(unittest.TestCase):
    def test_a_second_way_to_the_same_work(self):
        """Work also is the sum over all forces of the width of the curve above that force."""
        draw, tried = Random(1), 0
        for _ in range(300):
            samples = read_trace(tack.write_trace(tack.draw_samples(draw))).samples
            peak, work = pull(samples)
            levels = sorted({F(0), *(force for _, force in samples if force > 0)})

            def width(level):
                total = F(0)
                for (x, f), (y, g) in zip(samples, samples[1:]):
                    low, high = sorted((f, g))
                    if low > level:
                        total += y - x
                    elif high > level:
                        total += (y - x) * (high - level) / (high - low)
                return total

            # Between two sample forces the width is linear, so its value halfway gives the exact area.
            self.assertEqual(work, sum((b - a) * width((a + b) / 2) for a, b in zip(levels, levels[1:])))
            self.assertEqual(peak, levels[-1])
            tried += work > 0
        self.assertGreater(tried, 200)
        note("random curves by two methods", 300, 300, True, with_tension=tried)

    def test_the_worked_curve_at_all_sixteen_corners(self):
        trace = read_trace(tack.signed())
        self.assertEqual(trace.at(), {STRESS: 20000, WORK: 30})
        corners = trace.corners()
        self.assertEqual(len(corners), 16)
        self.assertEqual((trace.range(WORK), trace.range(STRESS)), ENDS)
        # By hand: at -0.5 N the peak is 2.5 N, tension begins 0.75 mm in and ends 0.5 mm before the last sample.
        self.assertEqual(trace.at(offset=F(-1, 2)), {STRESS: 25000, WORK: F(5, 2) * F(375, 100000) / 2 * 10**4})
        draw, box = Random(2), trace.box
        for _ in range(500):
            values = trace.at(*(low + (high - low) * F(draw.randrange(101), 100) for low, high in box))
            for endpoint, (low, high) in zip((WORK, STRESS), ENDS):
                self.assertTrue(low <= values[endpoint] <= high)
        note("sixteen corners", text_of((*ENDS[0], *ENDS[1])), text_of((*trace.range(WORK), *trace.range(STRESS))), True, inside=500)

    def test_units_and_refinement(self):
        draw = Random(3)
        for _ in range(100):
            samples = read_trace(tack.write_trace(tack.draw_samples(draw))).samples
            peak, work = pull(samples)
            self.assertEqual(pull([(2 * x, f) for x, f in samples]), (peak, 2 * work))
            finer = [samples[0]]
            for (x, f), (y, g) in zip(samples, samples[1:]):
                at = F(draw.randrange(1, 100), 100)
                finer += [(x + at * (y - x), f + at * (g - f)), (y, g)]
            self.assertEqual(pull(finer), (peak, work))
            weaker = pull([(x, F(9, 10) * f) for x, f in samples])
            self.assertTrue(weaker[0] <= peak and weaker[1] <= work)
        note("doubled travel, added points, weaker gain", 100, 100, True)


class Histories(unittest.TestCase):
    def test_events_on_irregular_inspections(self):
        times = [F(0), F(3), F(10), F(11), F(30)]
        for history, dwell, expected in (
            ("11010", 3, True), ("11010", 4, False), ("01110", 8, True), ("01110", 9, False), ("10111", 20, True),
            ("10111", 21, False), ("00001", 1, False), ("11111", 30, True), ("11011", 20, False),
        ):
            above = [bit == "1" for bit in history]
            self.assertEqual(happens("persistent", above, times, F(dwell)), expected, (history, dwell))
            self.assertEqual((happens("first", above, times), happens("terminal", above, times)), ("1" in history, history[-1] == "1"))

    def test_one_shared_gain_leaves_four_histories(self):
        plan, traces = tack.example()
        panel = read_panel(plan, traces)
        limit = F(panel.fields["threshold"])
        [key] = [key for key, visit in panel.visits.items() if visit[0] == "missing"]
        self.assertEqual(key, ("B", "dry"))
        # A verdict changes only where the gain times a nominal work meets the limit. Test there and in between.
        nominal = [trace.at()[WORK] for _, _, trace in panel.traces.values()]
        ends = sorted({F(1), F(2), *(limit / work for work in nominal if 1 < limit / work < 2)})
        gains = ends + [(a + b) / 2 for a, b in zip(ends, ends[1:])]
        histories = {(gain > 1, filled[0]): tuple(tack.shared_gain(panel, gain, name)[filled] for name in EVENTS)
                     for gain in gains for filled in ((False,), (True,))}
        for gain in gains:
            for filled in ((False,), (True,)):
                self.assertEqual(histories[gain > 1, filled[0]], tuple(tack.shared_gain(panel, gain, name)[filled] for name in EVENTS))
        self.assertEqual(set(histories.values()), set(tack.HISTORIES.values()))
        self.assertEqual(len(set(histories.values())), 4)

        # The command states each count alone. Those bounds are tight, and four of the eight combinations never happen.
        alone = counts(plan, traces)
        self.assertEqual(alone, ((1, 2), (0, 1), (0, 1)))
        self.assertEqual(alone, tuple((min(column), max(column)) for column in zip(*histories.values())))
        never = set(product(*alone)) - set(histories.values())
        self.assertEqual(never, {(1, 1, 0), (1, 0, 1), (1, 1, 1), (2, 0, 1)})

        # B dry decides the count at the last inspection in every history. It decides neither of the other two counts, nor does B wet.
        for index, name in enumerate(EVENTS):
            for position, visit in enumerate(("B wet", "B dry")):
                decided = all(len({triple[index] for state, triple in histories.items() if state[position] == above}) == 1
                              for above in (False, True))
                self.assertEqual(decided, (name, visit) == ("terminal", "B dry"), (name, visit))
        note("histories of (first, terminal, persistent)", sorted(tack.HISTORIES.values()), sorted(set(histories.values())), True,
             bounds=alone, never=sorted(never), gains=text_of(gains))

    def test_the_four_completed_panels(self):
        for (gain, dry), expected in tack.HISTORIES.items():
            plan, traces = tack.completed(gain, dry)
            found = counts(plan, traces)
            self.assertEqual(found, tuple((count, count) for count in expected))
            self.assertEqual(counts(tack.stress(plan), traces), found)
            self.assertEqual(list(read_panel(plan, traces).open()), [])
            note(f"gain {gain}, B dry at {dry} N", expected, [low for low, _ in found], True)
        self.assertEqual(tack.example()[0], tack.PLAN.read_text(encoding="utf-8"))

    def test_only_inspections_that_can_decide_are_open(self):
        """Three inspections without a trace, 10 s apart. The rule is worked out by hand for each event."""
        plan, traces = tack.example()
        lost = "".join(f"missing=B|{label}|lost\n" for label in ("wet", "dry", "later"))
        head = re.sub(r"(visit|missing|specimen)=B.*\n", "", plan)
        plan = swap(head, ("checkpoint=20|dry", "checkpoint=20|dry\ncheckpoint=30|later"), ("horizon_s=20", "horizon_s=30"),
                    ("specimen=A\n", "specimen=A\nspecimen=B\n")).rstrip("\n") + "\nmissing=A|later|lost\n" + lost
        traces = {name: text for name, text in traces.items() if not name.startswith("b")}
        for name, dwell, expected in (("first", 0, "wet dry later"), ("terminal", 0, "later"), ("persistent", 10, "wet dry later"),
                                      ("persistent", 20, "wet dry later"), ("persistent", 21, "")):
            panel = read_panel(tack.event(plan, name, str(dwell)), traces)
            self.assertEqual(" ".join(label for unit, label, *_ in panel.open() if unit == "B"), expected, (name, dwell))
        # A was above the limit when wet and not when dry. Only its last inspection can still make the end of it "above".
        self.assertEqual([row[:2] for row in read_panel(tack.event(plan, "terminal"), traces).open()], [("A", "later"), ("B", "later")])
        # Two inspections in a row are needed, and the one in the middle was clear. So the last one cannot matter.
        self.assertEqual([row[0] for row in read_panel(tack.event(plan, "persistent"), traces).open()], ["B"] * 3)

    def test_equal_to_the_limit_is_not_above(self):
        plan, traces = tack.example()
        for limit, states in (("10", "above open"), ("30", "open not"), ("60", "not not"), ("599999/10000", "open not")):
            panel = read_panel(swap(plan, ("threshold=20\n", f"threshold={limit}\n")), traces)
            found = " ".join("open" if len(state) == 2 else "above" if state[0] else "not" for state in panel.states("A"))
            self.assertEqual(found, states, limit)

    def test_bounds_hold_every_history_with_errors_of_its_own(self):
        """Every trace gets its own errors inside its box, and every gap is filled at random."""
        draw, moved = Random(4), 0
        for _ in range(60):
            plan, traces = tack.draw_panel(draw)
            panel = read_panel(plan, traces)
            limit, endpoint = F(panel.fields["threshold"]), panel.fields["endpoint"]
            times = [time for time, _ in panel.checkpoints if time <= F(panel.fields["horizon_s"])]
            seen = {name: set() for name in panel.specimens}
            for _ in range(6):
                for name in panel.specimens:
                    above = []
                    for _, label in panel.checkpoints[:len(times)]:
                        filed = panel.filed(name, label)
                        errors = filed and [low + (high - low) * F(draw.randrange(11), 10) for low, high in filed[2].box]
                        above.append(filed[2].at(*errors)[endpoint] > limit if filed else draw.random() < 0.5)
                    seen[name].add(happens(panel.fields["event"], above, times, F(panel.fields.get("dwell_s", 1))))
            for name, found in seen.items():
                self.assertLessEqual(found, panel.outcomes(name))
                moved += len(found) == 2
        self.assertGreater(moved, 10)
        note("random panels with random errors", 60, 60, True, specimens_seen_both_ways=moved)


class Planted(unittest.TestCase):
    def rejects(self, check, payload, word):
        with self.assertRaises((ValueError, KeyError)) as caught:
            check(payload)
        self.assertIn(word, str(caught.exception))
        note(f"{self._testMethodName}: {word}", "rejected", str(caught.exception)[:300], True)

    def damaged(self, check, answer, changes):
        check(answer)
        for word, change in changes:
            payload = deepcopy(answer)
            change(payload)
            self.assertNotEqual(payload, answer, word)
            self.rejects(check, payload, word)

    def test_every_honest_answer_passes(self):
        answered = refused = 0
        for name, text, code_exit, *_ in tack.trace_questions():
            if code_exit:
                refused += 1
            else:
                tack.check_trace("t", text, trace_answer(text), digest)
                answered += 1
        for name, plan, traces, code_exit, code, prints in tack.panel_questions():
            if code_exit:
                refused += 1
                continue
            answer = panel_answer(plan, traces)
            tack.check_panel("plan", plan, traces, answer, digest)
            for low, high in (map(int, found) for words in prints for found in re.findall(r'"lo":(\d+),"hi":(\d+)', words)):
                self.assertEqual(answer["above"], dict(lo=low, hi=high), name)
            answered += 1
        self.assertGreater(refused, 12)
        note("honest answers", answered, answered, True, refusals_left_to_the_program=refused)

    def test_the_receipt_of_a_command_is_not_one_of_its_traces(self):
        plan, traces = tack.example()
        with tempfile.TemporaryDirectory() as folder:
            files = tack.panel_files(Path(folder) / "saved", plan, traces)
            answer = panel_answer(plan, {name: Path(name).read_text(encoding="utf-8") for name in files[1:]})
            answer["documents"][0]["file"] = files[0]
            tack.check_tack((*tack.PANEL, *files), answer, digest)
            tack.check_tack((*tack.PANEL, *files, "--out-receipt", str(Path(folder) / "saved.json")), answer, digest)

    def test_the_driver_passes_a_list(self):
        text = tack.signed()
        with tempfile.TemporaryDirectory() as folder:
            file = Path(folder) / "signed.tack"
            file.write_text(text, encoding="utf-8")
            answer = trace_answer(text)
            answer["document"]["file"] = str(file)
            tack.check_tack([*tack.TRACE, str(file)], answer, digest)

    def test_a_damaged_trace(self):
        text = tack.signed()

        def without_calibration(p):
            p["with_calibration"] = p["exact"]["with_calibration"] = None

        self.damaged(lambda p: tack.check_trace("t", text, p, digest), trace_answer(text), [
            ("calibration is stated", without_calibration),
            ("work with calibration exact", lambda p: p["exact"]["with_calibration"].update(work_j_m2=["30", "30"])),
            ("work with calibration high", lambda p: p["with_calibration"]["work"].update(hi=68.749999)),
            ("max_stress with calibration low", lambda p: p["with_calibration"]["max_stress"].update(lo=12272.727273)),
            ("work exact", lambda p: p["exact"].update(work_j_m2="35")),
            ("max_stress unit", lambda p: p["max_stress"].update(unit="kPa")),
            ("force_gain", lambda p: p["with_calibration"].update(force_gain=["1", "11/10"])),
            ("checkpoint", lambda p: p.update(checkpoint="wet")),
            ("method", lambda p: p["method"].update(contact_time_s="3")),
            ("product verdict", lambda p: p.update(product_verdict="Satisfied")),
        ])
        # A sum that fits may not be given as bounds, and bounds have to hold the exact work and be narrow.
        self.rejects(lambda p: tack.check_trace("t", text, p, digest), (lambda p: {**p, "exact": {**p["exact"], "work_j_m2": None}})(
            trace_answer(text)), "no exact value")
        tail = tack.noisy()
        self.damaged(lambda p: tack.check_trace("t", tail, p, digest), trace_answer(tail), [
            ("work bounds", lambda p: p["work"].update(lo=0.200098)),
            ("work bounds", lambda p: p["work"].update(hi=0.200097)),
            ("work bounds", lambda p: p["work"].update(lo=0.2)),
            ("work bounds", lambda p: p["work"].update(value=0.200097)),
            ("no exact value", lambda p: p["exact"].update(work_j_m2="1/5")),
            ("work unit", lambda p: p["work"].update(unit="J")),
        ])
        other = swap(text, ("sample=0.002,2", "sample=0.002,2.0"))
        self.rejects(lambda p: tack.check_trace("t", other, p, digest), trace_answer(text), "document")

    def test_a_damaged_panel(self):
        plan, traces = tack.example()

        def without_b(p):
            p.update(planned_specimens=1, above=dict(lo=1, hi=1), share=dict(lo="1", hi="1"), specimens=p["specimens"][:1],
                     visits=p["visits"][:2], open=[], documents=p["documents"][:3], next="Nothing is open")

        self.damaged(lambda p: tack.check_panel("plan", plan, traces, p, digest), panel_answer(plan, traces), [
            ("planned specimens", without_b),
            ("specimens", lambda p: p["specimens"][1].update(event="no")),
            ("count", lambda p: p["above"].update(lo=0)),
            # The missing visit leaves the denominator.
            ("share", lambda p: p["share"].update(lo="1", hi="1")),
            # As if two visits at 0.10 each were independent.
            ("share", lambda p: p["share"].update(lo="19/100", hi="19/100")),
            ("limit", lambda p: p["limit"].update(value="40")),
            ("event", lambda p: p.update(event="terminal")),
            ("visits", lambda p: p["visits"][0].update(checkpoint="dry")),
            ("A wet probe_site", lambda p: p["visits"][0].update(probe_site="right")),
            ("A wet state", lambda p: p["visits"][0].update(state="open")),
            ("B wet exact", lambda p: p["visits"][2].update(exact=["20", "20"])),
            ("B dry reason", lambda p: p["visits"][3].update(missing_because=None)),
            ("B dry", lambda p: p["visits"][3].update(state="not above")),
            ("open visits", lambda p: p["open"].pop()),
            ("open visits", lambda p: p["open"][0].update(if_clear="no")),
            ("advice", lambda p: p.update(next="Specimen B at dry (20 s) settles the count either way.")),
            ("product verdict", lambda p: p.update(product_verdict="Violated")),
        ])
        newer = {**traces, "b-wet.tack": swap(traces["b-wet.tack"], ("sample=0.001,2", "sample=0.001,2.0"))}
        self.rejects(lambda p: tack.check_panel("plan", plan, newer, p, digest), panel_answer(plan, traces), "documents")

    def test_damaged_advice(self):
        plan, traces = tack.example()
        last = tack.event(plan, "terminal")
        self.damaged(lambda p: tack.check_panel("plan", last, traces, p, digest), panel_answer(last, traces), [
            ("these visits settle something", lambda p: p.update(next=p["next"].replace("at dry (20 s)", "at wet (10 s)"))),
            ("time in the advice", lambda p: p.update(next=p["next"].replace("20 s", "10 s"))),
            ("reach of the advice", lambda p: p.update(next=p["next"].replace("the count", "that specimen"))),
            ("these visits settle something", lambda p: p.update(next="Nothing is open")),
        ])

    def test_the_order_of_the_traces(self):
        plan, traces = tack.example()
        answers = [panel_answer(plan, dict(items)) for items in (traces.items(), reversed(traces.items()))]
        self.assertEqual(*answers)

    def test_a_field_that_is_there_twice(self):
        with self.assertRaisesRegex(ValueError, "specimen is there twice"):
            read_trace(tack.signed() + "specimen=other\n")


def joint_law(first, second):
    """Everything that two visits with these chances of failure allow, as (lowest, highest) for each event."""
    both = max(F(0), first + second - 1), min(first, second)
    return (first + second - both[1], first + second - both[0]), (second, second), both


@unittest.skipUnless(len(PROGRAMS) == 2, "needs the examples probe_tack and coating_crossing. A skip is not evidence for FW-82.03")
class Examples(unittest.TestCase):
    """`probe_tack` and `coating_crossing` read the same documents through the library, without fchem."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.dir = Path(folder.name)

    def ask(self, program, *args):
        ran = subprocess.run([PROGRAMS[program], *args], cwd=self.dir, env={"HOME": str(self.dir)}, capture_output=True, timeout=60)
        return ran.returncode, json.loads(ran.stdout)

    def test_every_trace(self):
        questions = list(tack.trace_questions())
        self.assertLessEqual(tack.ONLY_FCHEM, {name for name, *_ in questions})
        for name, text, code_exit, code, _ in questions:
            if name in tack.ONLY_FCHEM:
                code_exit, code = 0, ""
            status, record = self.ask("probe_tack", tack.save(self.dir / f"{name}.tack", text))
            self.assertEqual((status != 0, record.get("refusal", "")), (code_exit != 0, code), name)
            if code:
                continue
            trace = read_trace(text)
            work, exact = record["probe_tack_work_j_m2"], trace.at()
            self.assertEqual(F(record["probe_tack_max_stress_pa"]), exact[STRESS], name)
            self.assertEqual(isinstance(work, list), tack.too_long(trace.samples), name)
            low, high = map(F, work if isinstance(work, list) else (work, work))
            self.assertTrue(low <= exact[WORK] <= high and high - low < F(1, 10**6), name)
            bounds = record["calibration_support"]
            self.assertEqual(bounds is None, trace.box is None, name)
            if bounds:
                self.assertEqual(tuple(map(F, bounds["max_stress_pa"])), trace.range(STRESS), name)
                self.assertEqual(tuple(map(F, bounds["work_j_m2"])), trace.range(WORK), name)
            note(f"probe_tack {name}", "the exact values", "the exact values", True)

    def test_every_panel(self):
        for name, plan, traces, code_exit, code, _ in tack.panel_questions():
            status, record = self.ask("coating_crossing", "tack-panel", *tack.panel_files(self.dir / name, plan, traces))
            self.assertEqual((status != 0, record.get("refusal", "")), (code_exit != 0, code), name)
            if code:
                continue
            panel = read_panel(plan, traces)
            answers = {unit: panel.outcomes(unit) for unit in panel.specimens}
            self.assertEqual([(row["specimen"], row["certain"], row["possible"]) for row in record["specimens"]],
                             [(unit, min(found), max(found)) for unit, found in answers.items()], name)
            found = record["certain_count"], record["possible_count"], record["specimen_count"]
            self.assertEqual(found, (sum(map(min, answers.values())), sum(map(max, answers.values())), len(answers)), name)
            for row in record["specimens"]:
                for visit in row["inspections"]:
                    bounds = visit["support"] and (F(visit["support"]["lo"]), F(visit["support"]["hi"]))
                    self.assertEqual(bounds, panel.range(row["specimen"], visit["checkpoint"]), name)
            note(f"coating_crossing {name}", list(found), list(found), True)

    def test_the_weighted_law_is_another_question(self):
        """Its limit is 40 J/m2 and its answers are chances: 0.19, 0.10 and 0.01. None of them belongs to the inspected panel."""
        law = tack.LAW.read_text(encoding="utf-8")
        paths = {bits: F(weight) for weight, bits in re.findall(r"^path=(.*),(.*)$", law, re.MULTILINE)}
        chances = [sum(weight for bits, weight in paths.items() if happens(name, [bit == "1" for bit in bits], [10, 20], 10)) for name in EVENTS]
        self.assertEqual(chances, [F(19, 100), F(1, 10), F(1, 100)])
        alone = re.sub(r"^path=.*\n", "", swap(law, ("law=weighted-inspections", "law=marginals\nprobabilities=0.1,0.1")), flags=re.MULTILINE)
        allowed = joint_law(F(1, 10), F(1, 10))
        self.assertEqual(allowed, ((F(1, 10), F(1, 5)), (F(1, 10), F(1, 10)), (F(0), F(1, 10))))
        for name, chance, support in zip(EVENTS, chances, allowed):
            for kind, text, expected in (("weighted", law, (chance, chance)), ("alone", alone, support)):
                status, record = self.ask("coating_crossing", tack.save(self.dir / f"{name}-{kind}.exposure", tack.event(text, name)))
                self.assertEqual(status, 0, record)
                found = tuple(F(record["failure_probability"][end]) for end in ("lo", "hi"))
                self.assertEqual(found, expected, (name, kind))
                note(f"coating_crossing {kind} {name}", text_of(expected), text_of(found), True)


if __name__ == "__main__":
    unittest.main()
