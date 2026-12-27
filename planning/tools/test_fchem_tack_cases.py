"""FW-82.03. Offline tests of the exact checker for `fchem tack`, with planted faults that it must name.

No answer here comes from fchem. The builders below make one from the checker's own numbers, so that a test can damage it.
Built-binary checks of the `probe_tack` and `coating_crossing` Rust examples live in `fchem_tack_examples.py` so the
offline suite never skips when local Rust binaries are absent (fc-bd-001-v1t6g).
"""
from copy import deepcopy
from fractions import Fraction as F
from hashlib import sha256
from itertools import product
import os
from pathlib import Path
from random import Random
import re
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fchem_tack_cases as tack
import fchem_tack_examples as tack_examples
from fchem_case_log import CaseLog
from fchem_tack_cases import OPEN, STRESS, UNITS, WORK, happens, pull, read_panel, read_trace, said, swap

LOG = CaseLog("FCHEM_TACK_LOG", "tack-oracle", "FW-82.03", {
    "single": tack.SINGLE, "schedule": tack.PLAN, **{path.stem: path for path in tack.TRACES}, "law": tack.LAW,
    "checker": Path(tack.__file__), "tests": Path(__file__), "examples": Path(tack_examples.__file__)})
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
    ranges = box and {key: trace.reported_range(key) for key in (STRESS, WORK)}
    long = tack.too_long(trace.samples)
    return dict(
        fields, schema="fchem.tack-trace.v1", product_verdict=OPEN, document=dict(file="t", blake3=digest(text)),
        limitations=["Work rounded outwards"] if trace.rounded_work() else [],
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
        limitations=["Work rounded outwards"] if panel.rounded_work() else [],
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

    def test_work_may_round_before_the_final_cancellation(self):
        # Both areas reduce to small fractions. Only one sum fits before cancelling the common factor.
        exact = F(1336500000000000000000, 1000000000000000009)
        for half, area in [(False, exact), (True, exact / 2)]:
            text = tack.crossing_sum(half)
            samples = read_trace(text).samples
            self.assertEqual(pull(samples)[1], area)
            low, high = tack.work_limits(samples)
            self.assertLessEqual(low, area)
            self.assertLessEqual(area, high)
            self.assertEqual(high - low, 0 if half else F(2, 2**53))
            answer = trace_answer(text)
            tack.check_trace("t", text, answer, digest)
            answer["limitations"] = ["Work rounded outwards"] if half else []
            with self.assertRaisesRegex(ValueError, "work rounding disclosure"):
                tack.check_trace("t", text, answer, digest)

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

    def assert_valid_trace_domain(self, trace, name):
        self.assertGreaterEqual(len(trace.samples), 2, name)
        for (x, _), (y, _) in zip(trace.samples, trace.samples[1:]):
            self.assertLess(x, y, name)
        low_offset = F(0)
        if trace.box:
            offsets, forces, travels, areas = trace.box
            self.assertTrue(offsets[0] <= 0 <= offsets[1], name)
            self.assertTrue(0 < forces[0] <= 1 <= forces[1], name)
            self.assertTrue(0 < travels[0] <= 1 <= travels[1], name)
            self.assertTrue(0 < areas[0] <= F(trace.fields["original_area_m2"]) <= areas[1], name)
            low_offset = offsets[0]
        self.assertLessEqual(trace.samples[0][1], low_offset, name)
        self.assertLessEqual(trace.samples[-1][1], low_offset, name)

    def test_every_honest_answer_passes(self):
        answered = refused = 0
        for name, text, code_exit, *_ in tack.trace_questions():
            if code_exit:
                refused += 1
            else:
                self.assert_valid_trace_domain(read_trace(text), name)
                tack.check_trace("t", text, trace_answer(text), digest)
                answered += 1
        for name, plan, traces, code_exit, code, prints in tack.panel_questions():
            if code_exit:
                refused += 1
                continue
            for file, text in traces.items():
                self.assert_valid_trace_domain(read_trace(text), f"{name}/{file}")
            answer = panel_answer(plan, traces)
            tack.check_panel("plan", plan, traces, answer, digest)
            for low, high in (map(int, found) for words in prints for found in re.findall(r'"lo":(\d+),"hi":(\d+)', words)):
                self.assertEqual(answer["above"], dict(lo=low, hi=high), name)
            answered += 1
        self.assertGreater(refused, 12)
        note("honest answers", answered, answered, True, refusals_left_to_the_program=refused)

    def test_gain_bands_and_conditioned_counts_are_checked_against_the_original_files(self):
        plan = tack.PLAN.read_text(encoding="utf-8")
        traces = {str(path): path.read_text(encoding="utf-8") for path in tack.TRACES}
        answer = panel_answer(plan, traces)
        answer["documents"][0]["file"] = str(tack.PLAN)
        # At gain one B is exactly on the wet limit. Above one it exceeds the limit.
        # Both cases still admit either answer to the missing dry visit.
        one, higher = [[1, 0, 0], [2, 1, 0]], [[2, 0, 0], [2, 1, 1]]
        answer["joint"] = dict(
            scope="Assume one force gain for every pull. Count a specimen in ever if over at either visit, "
                  "final if over at the second, both if over at both. Missing readings can fall on either side. "
                  "The counts say nothing about the time between visits.",
            force_gain=["1", "2"], order=["ever", "final", "both"], triples=sorted(one + higher),
            by_gain=[dict(low="1", high="1", include_low=True, include_high=True, triples=one),
                     dict(low="1", high="2", include_low=False, include_high=True, triples=higher)],
            questions=[
                dict(specimen="B", checkpoint="wet", action="resolve gain", decides=[],
                     if_clear=dict(ever=[1, 2], final=[0, 1], both=[0, 0]),
                     if_over=dict(ever=[2, 2], final=[0, 1], both=[0, 1])),
                dict(specimen="B", checkpoint="dry", action="recover visit", decides=["final"],
                     if_clear=dict(ever=[1, 2], final=[0, 0], both=[0, 0]),
                     if_over=dict(ever=[2, 2], final=[1, 1], both=[0, 1])),
            ])
        args = [*tack.PANEL, str(tack.PLAN), *traces]
        self.rejects(lambda p: tack.check_tack(args, p, digest), answer, "requested shared gain")
        tack.check_tack([*args, "--shared-force-gain"], answer, digest)

        def check(payload):
            tack.check_tack((*tack.PANEL, "--out-receipt", "saved.json", "--shared-force-gain", *args[2:]),
                            payload, digest)

        self.damaged(check, answer, [
            ("requested shared gain", lambda p: p.pop("joint")),
            ("joint scope", lambda p: p["joint"].update(scope="Continuous monitoring")),
            ("joint gain", lambda p: p["joint"].update(force_gain=["1", "3"])),
            ("joint order", lambda p: p["joint"]["order"].reverse()),
            ("joint triples", lambda p: p["joint"]["triples"].append([1, 0, 1])),
            ("gain bands", lambda p: p["joint"]["by_gain"][1].update(include_low=True)),
            ("joint questions", lambda p: p["joint"]["questions"][0].update(decides=["ever"])),
            ("joint questions", lambda p: p["joint"]["questions"][1]["if_over"].update(both=[1, 1])),
        ])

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

    def test_rounding_at_only_the_lower_baseline_changes_the_equality_case(self):
        text = tack.offset_rounding()
        trace = read_trace(text)
        self.assertEqual(trace.at()[WORK], 0)
        self.assertFalse(tack.too_long(trace.samples))
        low, high = trace.range(WORK)
        # The triangular portions meet at the middle sample. Only the descent crosses zero.
        height = F("0.499999999999")
        true_work = height * (F("0.0000123") + F("0.0000111") * height / F("0.5123456789")) / 2
        self.assertEqual((low, high), (0, true_work * 10000))
        bound = trace.reported_range(WORK)[1]
        self.assertGreater(bound, high)
        self.assertLess(bound - high, F(20000, 2**53))
        self.assertEqual((bound / 10000 * 2**53).denominator, 1)
        self.damaged(lambda p: tack.check_trace("t", text, p, digest), trace_answer(text), [
            ("rounding disclosure", lambda p: p.update(limitations=[])),
            ("work with calibration exact", lambda p: p["exact"]["with_calibration"].update(work_j_m2=["0", str(high)])),
            ("work with calibration exact", lambda p: p["exact"]["with_calibration"].update(work_j_m2=["0", str(bound + 1)])),
        ])
        cases = {name: (plan, traces) for name, plan, traces, *_ in tack.panel_questions() if name.startswith("rounded-offset-")}
        plan, traces = cases["rounded-offset-work"]
        answer = panel_answer(plan, traces)
        self.assertEqual(F(answer["limit"]["value"]), high)
        self.assertEqual(answer["visits"][0]["state"], "open")
        self.assertEqual(answer["above"], {"lo": 1, "hi": 2})
        self.damaged(lambda p: tack.check_panel("plan", plan, traces, p, digest), answer, [
            ("rounding disclosure", lambda p: p.update(limitations=[])),
            ("A wet state", lambda p: p["visits"][0].update(state="not above")),
            ("count", lambda p: p["above"].update(hi=1)),
        ])
        plan, traces = cases["rounded-offset-stress"]
        self.damaged(lambda p: tack.check_panel("plan", plan, traces, p, digest), panel_answer(plan, traces), [
            ("rounding disclosure", lambda p: p.update(limitations=["Work rounded outwards"])),
        ])

    def test_only_the_nominal_trace_needs_a_disclosure(self):
        text = tack.nominal_rounding()
        trace = read_trace(text)
        self.assert_valid_trace_domain(trace, "rounded-nominal")
        self.assertTrue(tack.too_long(trace.samples))
        expected_high = F(10695601852617, 62500000000000)
        self.assertEqual(trace.calibrated_work(), ((F(0), expected_high), False))
        self.assertEqual(trace.calibrated_work(), (trace.range(WORK), False))
        self.damaged(lambda p: tack.check_trace("t", text, p, digest), trace_answer(text), [
            ("rounding disclosure", lambda p: p.update(limitations=[])),
        ])
        plan, traces = tack.example()
        traces["a-wet.tack"] = text
        self.damaged(lambda p: tack.check_panel("plan", plan, traces, p, digest), panel_answer(plan, traces), [
            ("rounding disclosure", lambda p: p.update(limitations=["Work rounded outwards"])),
        ])

    def test_large_fraction_in_compression_does_not_change_peak_or_add_work(self):
        for only in (False, True):
            trace = read_trace(tack.compression_offset(only))
            self.assert_valid_trace_domain(trace, "compression offset")
            offset = trace.box[0][0]
            force = trace.samples[int(only)][1]
            self.assertLess(force, offset)
            self.assertFalse(tack.fits_i128(force - offset))
            if only:
                self.assertEqual(trace.range(STRESS), (0, 0))
                self.assertEqual(trace.calibrated_work(), ((0, 0), False))
            else:
                self.assertEqual(trace.range(STRESS), (30000, (3 - offset) * 20000))
                self.assertTrue(trace.calibrated_work()[1])

    def test_short_crossing_encloses_one_long_fraction_in_either_direction(self):
        h = F("1.0000000000001")
        piece = h**2 / (2 * (h + 1) * 10**12)
        self.assertFalse(tack.fits_i128(piece))
        self.assertEqual(piece.denominator, 400000000000020000000000000000000000000)
        expected = F(2251799815936, 2**53), F(2251799815938, 2**53)
        for rising in (False, True):
            text = tack.short_crossing(rising)
            trace = read_trace(text)
            self.assert_valid_trace_domain(trace, "short crossing")
            peak, work = pull(trace.samples)
            self.assertEqual(peak, h)
            self.assertEqual(work, (10**9 + 1) * piece)
            self.assertEqual(tack.work_limits(trace.samples), expected)
            self.assertLess(expected[0], work)
            self.assertGreater(expected[1], work)
            self.assertTrue(trace.rounded_work())
            self.assertEqual(trace.range(STRESS), (10000 * h, 20000 * h))
            (lo, hi), rounded = trace.calibrated_work()
            self.assertTrue(rounded)
            self.assertEqual((lo, hi), (10000 * expected[0], 20000 * expected[1]))

    def test_separation_can_cancel_an_oversized_force_product(self):
        largest = F(2**127 - 1)
        self.assertFalse(tack.fits_i128(largest * 3))
        self.assertEqual(tack.scale_work_bound(largest, F(3), F(1, 3), True), (largest, False))
        with self.assertRaises(OverflowError):
            tack.scale_work_bound(largest, F(3), F(1), True)

    def test_scaling_overflow_rounds_raw_work_outwards_and_discloses(self):
        text = tack.scaling_rounding()
        trace = read_trace(text)
        self.assert_valid_trace_domain(trace, "rounded-scaling")
        # Raw work fits 10^24 without integration rounding, while scaling overflows signed i128.
        raw_work = F(312500015000000225000001, 750000012500000050000000)
        self.assertEqual(pull(trace.samples)[1], raw_work)
        self.assertEqual(tack.work_limits(trace.samples), (raw_work, raw_work))
        self.assertFalse(tack.too_long(trace.samples))
        self.assertTrue(trace.rounded_work())

        corners = trace.corners()
        self.assertEqual(len(corners), 16)
        exact_low, exact_high = min(c[WORK] for c in corners), max(c[WORK] for c in corners)
        self.assertEqual((exact_low, exact_high), trace.range(WORK))
        self.assertFalse(tack.fits_i128(exact_low))
        self.assertFalse(tack.fits_i128(exact_high))

        (low, high), rounded = trace.calibrated_work()
        self.assertTrue(rounded)
        self.assertTrue(tack.fits_i128(low) and tack.fits_i128(high))
        self.assertLess(low, exact_low)
        self.assertGreater(high, exact_high)
        scale = 2**53
        expected_low = F((raw_work * scale).__floor__(), scale) * F("0.99999997")**2 / F("0.0001")
        expected_high = F((raw_work * scale).__ceil__(), scale) * F("1.00000003")**2 / F("0.0001")
        self.assertEqual((low, high), (expected_low, expected_high))
        slack = F(2 * (len(trace.samples) - 1), scale) * F("1.00000003")**2 / F("0.0001")
        self.assertLessEqual(exact_low - low, slack)
        self.assertLessEqual(high - exact_high, slack)

        self.damaged(lambda p: tack.check_trace("t", text, p, digest), trace_answer(text), [
            ("rounding disclosure", lambda p: p.update(limitations=[])),
            ("work with calibration exact", lambda p: p["exact"]["with_calibration"].update(work_j_m2=[str(exact_low), str(high)])),
            ("work with calibration exact", lambda p: p["exact"]["with_calibration"].update(work_j_m2=[str(low), str(exact_high)])),
        ])
        plan, traces = tack.example()
        scaling = {**traces, "a-wet.tack": text}
        self.damaged(lambda p: tack.check_panel("plan", plan, scaling, p, digest), panel_answer(plan, scaling), [
            ("rounding disclosure", lambda p: p.update(limitations=[])),
        ])
        stress_plan = tack.stress(plan)
        self.damaged(lambda p: tack.check_panel("plan", stress_plan, scaling, p, digest), panel_answer(stress_plan, scaling), [
            ("rounding disclosure", lambda p: p.update(limitations=["Work rounded outwards"])),
        ])

        # Unit-gain control scales cleanly without rounding; one-sided gain rounds only the overflowing end.
        unit = read_trace(tack.scaling_rounding("1,1"))
        self.assertFalse(unit.rounded_work())
        self.assertEqual(unit.calibrated_work(), (unit.range(WORK), False))
        one_sided = read_trace(tack.scaling_rounding("1,1.00000003"))
        (one_low, one_high), one_rounded = one_sided.calibrated_work()
        self.assertTrue(one_rounded)
        self.assertEqual(one_low, one_sided.range(WORK)[0])
        self.assertEqual(one_high, expected_high)
        # Scaling that still overflows after 2^-53 rounding preserves OverflowError refusal.
        huge = F(10**20 + 3, 10**20)
        with self.assertRaises(OverflowError):
            tack.scale_work_bound(F(1, 3), huge * 10**4, huge, True)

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


class ExampleRunner(unittest.TestCase):
    """Offline checks for `fchem_tack_examples.py` (fc-bd-001-v1t6g): Fréchet bounds and fail-loud binary resolution."""

    def test_joint_law_matches_exact_frechet_bounds_and_weighted_fixture(self):
        self.assertEqual(tack_examples.joint_law(F(1, 10), F(1, 10)),
                         ((F(1, 10), F(1, 5)), (F(1, 10), F(1, 10)), (F(0), F(1, 10))))
        self.assertEqual(tack_examples.joint_law(F(0), F(0)), ((F(0), F(0)), (F(0), F(0)), (F(0), F(0))))
        self.assertEqual(tack_examples.joint_law(F(1), F(1)), ((F(1), F(1)), (F(1), F(1)), (F(1), F(1))))
        self.assertEqual(tack_examples.joint_law(F(3, 4), F(3, 4)),
                         ((F(3, 4), F(1)), (F(3, 4), F(3, 4)), (F(1, 2), F(3, 4))))
        law = tack.LAW.read_text(encoding="utf-8")
        paths = {bits: F(weight) for weight, bits in re.findall(r"^path=(.*),(.*)$", law, re.MULTILINE)}
        chances = [sum(weight for bits, weight in paths.items()
                       if happens(name, [bit == "1" for bit in bits], [10, 20], 10)) for name in EVENTS]
        self.assertEqual(chances, [F(19, 100), F(1, 10), F(1, 100)])

    def test_require_programs_resolves_one_complete_directory_without_mixing_builds(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            override = root / "override"
            target = root / "cargo-target"
            target_examples = target / "debug/examples"
            partial = root / "partial"
            override.mkdir()
            target_examples.mkdir(parents=True)
            partial.mkdir()
            for name in tack_examples.REQUIRED_PROGRAMS:
                (override / name).write_text("", encoding="utf-8")
                (target_examples / name).write_text("", encoding="utf-8")
            (partial / "probe_tack").write_text("", encoding="utf-8")

            resolved = tack_examples.require_programs(env={"FCHEM_TACK_EXAMPLES_DIR": str(override)})
            self.assertEqual(resolved, {name: override.resolve() / name for name in tack_examples.REQUIRED_PROGRAMS})

            resolved_target = tack_examples.require_programs(env={"CARGO_TARGET_DIR": os.path.relpath(target)})
            self.assertEqual(resolved_target, {name: target_examples.resolve() / name
                                               for name in tack_examples.REQUIRED_PROGRAMS})

            with self.assertRaisesRegex(FileNotFoundError, "coating_crossing"):
                tack_examples.require_programs(env={"FCHEM_TACK_EXAMPLES_DIR": str(partial),
                                                    "CARGO_TARGET_DIR": str(target)})

            # A complete default build must not hide a missing or incomplete requested build.
            with patch.object(tack, "ROOT", root):
                default = root / "annex/target/debug/examples"
                default.mkdir(parents=True)
                for name in tack_examples.REQUIRED_PROGRAMS:
                    (default / name).touch()
                self.assertEqual(tack_examples.require_programs(env={}),
                                 {name: default.resolve() / name for name in tack_examples.REQUIRED_PROGRAMS})
                with self.assertRaisesRegex(FileNotFoundError, "coating_crossing"):
                    tack_examples.require_programs(env={"CARGO_TARGET_DIR": str(root / "missing")})

    def test_missing_example_binaries_fail_loudly_instead_of_skipping(self):
        with tempfile.TemporaryDirectory() as folder:
            empty = Path(folder) / "empty"
            empty.mkdir()
            log_path = Path(folder) / "should-not-write.jsonl"
            ran = subprocess.run(
                [sys.executable, "-IB", "-Werror", str(Path(tack_examples.__file__).resolve())],
                env={"HOME": folder, "FCHEM_TACK_EXAMPLES_DIR": str(empty), "FCHEM_TACK_LOG": str(log_path)},
                capture_output=True, text=True, timeout=30, check=False,
            )
            self.assertNotEqual(ran.returncode, 0, ran.stderr)
            self.assertNotIn("skipped", ran.stderr.lower())
            self.assertIn("probe_tack", ran.stderr)
            self.assertIn("coating_crossing", ran.stderr)
            self.assertIn(tack_examples.BUILD_HINT, ran.stderr)
            self.assertFalse(log_path.exists())


if __name__ == "__main__":
    unittest.main()
