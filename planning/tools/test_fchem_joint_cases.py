"""FW-81.05. Tests of the exact checker for `fchem decide touch joint`, with planted faults that it must name.

No answer here comes from fchem. `answer` builds one from the checker's own numbers, so that a test can damage it.
"""
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from copy import deepcopy
from fractions import Fraction as F
from importlib.util import find_spec
from itertools import combinations, product
import json
import math
import os
from pathlib import Path
from random import Random
import runpy
import sys
import tempfile
import tomllib
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fchem_joint_cases as joint
from fchem_case_log import CaseLog
from fchem_joint_cases import NO, OPEN, YES, Foams, Outside, Sweep, Table, Value, record

OLD_GRID = joint.ROOT / "docs/delivery/FW-73/result.json"
LOG = CaseLog("FCHEM_JOINT_LOG", "joint-oracle", "FW-81.05", dict(
    table=joint.GRID, scenario=joint.SCENARIO, example=joint.EXAMPLE, old_table=OLD_GRID, checker=Path(joint.__file__),
    slab=joint.ROOT / "docs/delivery/BD-554/slab.py", layer=joint.ROOT / "docs/delivery/FW-73/accuracy.py", tests=Path(__file__)))
note, tearDownModule = LOG.note, LOG.write


def answer(text, study):
    """An honest answer in the shape that the command prints, from the exact calculation."""
    questions, planned = joint.read_record(text)
    out = dict(schema="fchem.decide-touch-joint.v1", product_verdict=OPEN, opposed=[], not_told_apart=[],
               margins=[], witnesses=[], search=[], alternatives=[], settled_by=[], inputs=[])
    verdicts = {}
    for name, foams in questions.items():
        verdicts[name], each, ranges = Sweep(foams, study).decide()
        out["search"].append(dict(alternative=name, open=0))
        if name:
            out["alternatives"].append(dict(alternative=name, verdict=verdicts[name]))
        for duty, (low, high) in ranges.items():
            out["margins"].append(dict(alternative=name, duty=duty, verdict=each[duty], lo=float(low) - 1e-9, hi=float(high) + 1e-9,
                                       exact_lo=str(low), exact_hi=str(high)))
        shown = set()
        slots = [slot for slot in ("melting", "fusion", "cold", "frozen", "old_melting", "old_fusion") if getattr(foams, slot)]
        out["inputs"] += [dict(alternative=name, role=role, property=key, exact=str(value.center), half_width=float(value.error),
                               errors=[dict(shared=value.shared)])
                          for (role, key), slot in joint.SLOTS.items() if (value := getattr(foams, slot)) and (foams.seconds or role == "rival")]
        ties = {slot: getattr(foams, slot).shared or slot for slot in slots}
        for places in product((0, -1, 1), repeat=len(set(ties.values()))):
            place = dict(zip(dict.fromkeys(ties.values()), places))
            state = {slot: getattr(foams, slot).center + place[ties[slot]] * getattr(foams, slot).error for slot in slots}
            freezing = state["melting"] - state["cold"] if foams.cold else state.get("frozen")
            if freezing is not None and freezing > state["melting"]:
                continue
            found = joint.at_state(foams, state, study)
            kind = joint.shows(found)
            if kind not in shown:
                shown.add(kind)
                out["witnesses"].append(dict(
                    alternative=name, shows=kind, melting_C=str(state["melting"]), fusion_J_g=str(state["fusion"]),
                    freezing_C=None if freezing is None else str(freezing),
                    reference_melting_C=str(state["old_melting"]), reference_fusion_J_g=str(state["old_fusion"]),
                    margins=[dict(duty=duty, lo=float(low) - 1e-9, hi=float(high) + 1e-9) for duty, (low, high) in found.items()]))
        if verdicts[name] == OPEN:
            out["settled_by"] += [dict(alternative=name, by="better values", together=names) for names in joint.settling(foams, study)]
    opposed = [pair for pair in combinations(questions, 2) if {verdicts[n] for n in pair} == {YES, NO}]
    out["opposed"] = [dict(one=a, other=b) for a, b in opposed]

    def left(names):
        return [pair for pair in opposed if joint.common_reading(*(questions[n] for n in pair), [planned[n] for n in names])]

    out["not_told_apart"] = [dict(one=a, other=b) for a, b in left(planned)]
    sets = [names for size in range(1, len(planned) + 1) for names in combinations(sorted(planned), size) if opposed and not left(names)]
    out["settled_by"] += [dict(alternative=None, by="planned measurements", together=list(names)) for names in sets if len(names) == len(sets[0])]
    out["verdict"] = joint.together(verdicts.values())
    better = ", or ".join(" with ".join(row["together"]) for row in out["settled_by"])
    out["next"] = f"To settle it: {better}." if out["verdict"] == OPEN else "Nothing inside the declared ranges changes this verdict."
    return out


class Exact(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.study = joint.read_study()

    def ask(self, **values):
        [foams] = joint.read_record(record(**values))[0].values()
        return Sweep(foams, self.study).decide()

    def test_two_lines_meet_where_a_hand_calculation_says(self):
        def line(at_0, at_1):
            return [[F(at_0)] * 2, [F(at_1)] * 2]

        # x - a and 1 - x - a are both zero at x = 1/2 for a = 1/2, inside the cell and at no corner.
        self.assertTrue(joint.meet(line("-0.5", "0.5"), line("0.5", "-0.5")))
        self.assertFalse(joint.meet(line("-0.501", "0.5"), line("0.5", "-0.501")))
        self.assertTrue(joint.meet(line(1, 1), line(-1, 0)))
        self.assertFalse(joint.meet(line(1, 1), line(-2, -1)))
        self.assertTrue(joint.meet(line(0, 0), line(0, 0)))
        # x y - 1/4 and 1 - x - y touch only at (1/2, 1/2). A slightly larger product is out of reach.
        self.assertTrue(joint.meet([[F(-1, 4), F(-1, 4)], [F(-1, 4), F(3, 4)]], [[F(1), F(0)], [F(0), F(-1)]]))
        self.assertFalse(joint.meet([[F(-13, 50), F(-13, 50)], [F(-13, 50), F(37, 50)]], [[F(1), F(0)], [F(0), F(-1)]]))
        # x (1 - y) - 1/9 and y (1 - x) - 1/9 have an irrational crossing.
        self.assertTrue(joint.meet([[F(-1, 9), F(-1, 9)], [F(8, 9), F(-1, 9)]], [[F(-1, 9), F(8, 9)], [F(-1, 9), F(-1, 9)]]))

    def test_a_cell_agrees_with_many_points_inside_it(self):
        draw, found = Random(81), Counter()
        steps = [F(i, 24) for i in range(25)]
        for _ in range(400):
            cells = [[[F(draw.randrange(-9, 7)) for _ in range(2)] for _ in range(2)] for _ in range(2)]

            def at(c, x, y):
                return (1 - x) * ((1 - y) * c[0][0] + y * c[0][1]) + x * ((1 - y) * c[1][0] + y * c[1][1])

            seen = any(all(at(c, x, y) >= 0 for c in cells) for x in steps for y in steps)
            said = joint.meet(*cells)
            self.assertFalse(seen and not said, cells)
            if said and not seen:  # a small region that the points miss: look at it closely
                fine = [F(i, 480) for i in range(481)]
                self.assertTrue(any(max(min(at(c, x, y) for c in cells) for x in steps + fine[::7]) >= F(-1, 4) for y in fine[::3]), cells)
            found[said, seen] += 1
        self.assertGreater(min(found[True, True], found[False, False]), 60, found)

    def test_all_small_sets_of_states(self):
        states = list(product((-1, 0, 1), repeat=2))
        count, both, common, strict = Counter(), 0, 0, 0
        for size in (1, 2, 3):
            for states_now in combinations(states, size):
                signs = [YES if min(s) > 0 else NO if min(s) < 0 else OPEN for s in states_now]
                verdict = joint.together(signs)
                self.assertEqual(verdict, joint.together(signs[::-1] * 2))
                count[verdict] += 1
                if all(any(s[i] > 0 for s in states_now) for i in (0, 1)):
                    both += 1
                    common += YES in signs
                    strict += verdict == NO
        found, expected = (count[YES], count[NO], count[OPEN], both, common, strict), (1, 25, 103, 61, 37, 4)
        note("129 sets of states", expected, found, found == expected, sets=sum(count.values()))
        self.assertEqual(found, expected)

    def test_the_worked_questions(self):
        for name, (values, expected) in joint.WORKED.items():
            with self.subTest(name):
                found = self.ask(**values)[0]
                note(name, expected, found, found == expected)
                self.assertEqual(found, expected)
        # Each half of the range excludes one duty.
        fixed = dict(fusion=("113.4", "0"), cold=("4", "0"))
        below, above = self.ask(melting=("26.375", "0.375"), **fixed), self.ask(melting=("27.125", "0.375"), **fixed)
        self.assertEqual(below[2]["overnight"][1], F("-0.12181136"))
        self.assertEqual(above[2]["sitting-down"][1], F("-0.24522224"))
        note("disjoint halves", ["-0.12181136", "-0.24522224"], [float(below[2]["overnight"][1]), float(above[2]["sitting-down"][1])], True)
        self.assertEqual(self.ask(melting=("26.75", "0.75"), **fixed)[1], {"overnight": OPEN, "sitting-down": OPEN})

    def test_a_wider_error_never_turns_a_verdict(self):
        draw, kept = Random(5), Counter()
        for _ in range(60):
            def value(low, high, most):
                return str(F(draw.randrange(low, high), 100)), F(draw.randrange(most), 100)

            plain = dict(melting=value(2500, 2800, 30), fusion=value(8000, 17000, 300), cold=value(150, 350, 40))
            wide = {key: (center, half + F(draw.randrange(30), 100)) for key, (center, half) in plain.items()}
            narrow, more = (self.ask(**{k: (c, str(h)) for k, (c, h) in v.items()})[0] for v in (plain, wide))
            self.assertIn(more, (narrow, OPEN))
            kept[narrow, more] += 1
        self.assertGreater(min(kept[YES, YES], kept[NO, NO], kept[NO, OPEN] + kept[YES, OPEN]), 3, kept)

    def test_units_change_nothing(self):
        for values in (dict(), dict(melting=("26.19", "0.2", "s"), old_melting=("25.69", "0.1", "s"))):
            self.assertEqual(joint.read_record(record(**values)), joint.read_record(record(other_units=True, **values)))
        self.assertEqual(joint.read_record(record()), joint.read_record(joint.other_order(record())))
        self.assertNotEqual(joint.read_record(record()), joint.read_record(record().replace('unit = "J/g"\nstatus', 'unit = "J/kg"\nstatus', 1)))

    def test_what_the_table_does_not_cover_has_no_answer(self):
        for values in (dict(melting=("22", "0"), cold=("4", "0")), dict(melting=("32.686", "0"), cold=("8", "0")),
                       dict(cold=("0.3", "0.5")), dict(cold=("7.8", "0.5")), dict(fusion=("249", "2")), dict(old_fusion=("51", "2"))):
            with self.subTest(values), self.assertRaises(Outside):
                self.ask(**values)
        self.assertEqual(self.ask(melting=("32.685", "0"), cold=("8", "0"))[1]["overnight"], YES)
        # Each of the two foams is inside the table. One with the melting point of the first and the supercooling of the other is not.
        [text] = [q[1] for q in joint.questions() if q[0] == "no-mixture"]
        self.assertEqual([Sweep(f, self.study).decide()[0] for f in joint.read_record(text)[0].values()], [NO, YES])

    def test_the_reader_refuses_what_it_does_not_check(self):
        for text in (record(cold=None), record(omit=("current-melting",)), record() + "\n[transfer.a]\n",
                     record().replace('means = "range"', 'means = "standard-deviation"', 1),
                     record().replace("foam-duty.v1", "foam-duty.v2"),
                     record() + record(cold=None, target=None).split("\n\n", 4)[4].replace("[evidence.new-melting]", "[evidence.again]").split("\n\n")[0]):
            with self.assertRaises((ValueError, KeyError)):
                joint.read_record(text)
        with self.assertRaises(tomllib.TOMLDecodeError):
            joint.read_record(record().replace('value = "200"', 'value = "200"\nvalue = "200"'))
        with self.assertRaises(ValueError):  # neither error includes the rival's own value
            self.ask(old_melting=("25.69", "0.1", "scale"), cold=("2", "0.5", "scale"))
        data = json.loads(joint.GRID.read_text(encoding="utf-8"))
        cells = data["contact"]["1800"]["heat_kJ_m2_by_melting_point_and_fusion_heat"]
        for change in (lambda: cells.pop(), lambda: cells.append(cells[0][:-1]), lambda: cells.__setitem__(-1, cells[100][::-1])):
            change()
            with tempfile.TemporaryDirectory() as folder, self.assertRaises(ValueError):
                path = Path(folder, "grid.json")
                path.write_text(json.dumps(data), encoding="utf-8")
                joint.read_study(path)

    def test_the_chain_from_a_screen(self):
        self.assertAlmostEqual(float(joint.dodecanol()), 300.8748906386702, places=9)  # from docs/delivery/FW-73/neighbour.py
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            cases = list(joint.chain(folder))
            decided = [case.args for case in cases if case.args[:3] == joint.JOINT and "--screen" in case.args and not case.code]
            verdicts = [Sweep(joint.read_record(joint.question(args))[0][None], self.study).decide()[0] for args in decided]
            self.assertEqual(verdicts, [YES, OPEN, NO])
            # Every file that a case reads was written before it, by this module or by an earlier case.
            there = {str(path) for path in folder.iterdir()} | {str(joint.WATER)}
            changed = []
            for case in cases:
                args = list(case.args)
                if "--out-receipt" in args:
                    new = args.pop(args.index("--out-receipt") + 1)
                    self.assertNotIn(new, there)
                    self.assertLessEqual({a for a in args if a.startswith("/")}, there)
                    there.add(new)
                self.assertLessEqual({a for a in args if a.startswith("/")}, there)
                # Stand in for the program: the saved file holds what the steps after it change.
                for new in there - {str(path) for path in folder.iterdir()} - {str(joint.WATER)}:
                    Path(new).write_text(f'"tm_K_exact":"{joint.dodecanol()}","verdict":"{NO}"', encoding="utf-8")
                before = {path: path.read_text(encoding="utf-8") for path in folder.iterdir()}
                if case.after:
                    case.after()
                    now = {path: path.read_text(encoding="utf-8") for path in folder.iterdir()}
                    changed += [path.name for path in now if now[path] != before.get(path)]
                    there |= {str(path) for path in now}
            self.assertEqual(sorted(changed), ["joint-chain-cold-altered.json", "joint-chain-cold.toml", "joint-chain-screen-altered.json"])
            self.assertIn(f'"verdict":"{YES}"', (folder / "joint-chain-cold-altered.json").read_text(encoding="utf-8"))

    def test_two_measurements_separate_what_neither_does_alone(self):
        for radius, apart in (("0.49", True), ("0.5", False)):
            foams, planned = joint.read_record(joint.readings(radius))
            pairs = [(foams[a], foams[b]) for a in "ab" for b in "cd"]
            rows = list(planned.values())
            found = not any(joint.common_reading(*pair, rows) for pair in pairs)
            note(f"both measurements at {radius}", apart, found, found == apart)
            self.assertEqual(found, apart)
            for row in rows:
                self.assertTrue(any(joint.common_reading(*pair, [row]) for pair in pairs))
                note(f"{row['property']} alone at {radius}", False, False, True)
        # At 0.5 one result fits a (27.0 °C, 200 J/g) and c (27.0 °C, 204 J/g).
        self.assertEqual(200 + F("0.5") * 4, 204 - F("0.5") * 4)
        # With one scale for both readings, two differences that point the same way can come from the scale. Opposite ones cannot.
        ties = [dict(property=p, error=[dict(half_width="1", shared="scale")]) for p in ("melting", "fusion-heat")]
        first, same, opposite = (Foams(Value(F(t)), Value(F(h))) for t, h in ((25, 100), (26, 101), (26, 99)))
        self.assertTrue(joint.common_reading(first, same, ties))
        self.assertFalse(joint.common_reading(first, opposite, ties))


    def test_no_state_freezes_above_its_melting_point(self):
        """Both temperatures measured: the verdict against states on a grid, leaving out those that cannot be."""
        draw, seen, cut = Random(12), Counter(), 0
        steps = [F(i, 6) for i in range(-6, 7)]
        for i in range(60):
            m, f = F(draw.randrange(2320, 2520), 100), F(draw.randrange(2260, 2520), 100)
            dm, df, h = F(draw.randrange(5, 90), 100), F(draw.randrange(5, 90), 100), F(draw.randrange(120, 240))
            tie = ("scale",) if i % 3 == 0 else ()
            values = dict(melting=(str(m), str(dm), *tie), frozen=(str(f), str(df), *tie), fusion=(str(h), "2"), target="0.9")
            states = [(m + a * dm, h + b * 2, f + c * df) for a in steps for b in (-1, 0, 1) for c in ([a] if tie else steps)]
            possible = [s for s in states if s[2] <= s[0]]
            try:
                verdict = self.ask(**values)[0]
            except Outside as why:
                self.assertTrue(not possible or "above" not in str(why), values)
                continue
            [foams] = joint.read_record(record(**values))[0].values()
            kinds = {joint.shows(joint.at_state(foams, dict(melting=a, fusion=b, frozen=c, old_melting=F("25.69"), old_fusion=F("103.4")),
                                                self.study)) for a, b, c in possible}
            cut += len(possible) < len(states)
            seen[verdict] += 1
            allowed = {YES: {"holds"}, NO: {"fails"}, OPEN: {"holds", "fails", "unclear"}}[verdict]
            self.assertLessEqual(kinds, allowed, (values, verdict))
        self.assertTrue(cut > 20 and min(seen[YES], seen[NO], seen[OPEN]) >= 3, (cut, seen))
        note("measured freezing against a grid of states", 60, 60, True, with_impossible_states=cut, verdicts=dict(seen))

    def test_two_temperatures_give_their_difference(self):
        questions, planned = joint.read_record(joint.by_difference())
        pair = questions["deep"], questions["mild"]
        self.assertEqual([Sweep(foams, self.study).decide()[0] for foams in pair], [NO, YES])
        for names, same in ((["cooling"], True), (["heating"], True), (["cooling", "heating"], False)):
            self.assertEqual(joint.common_reading(*pair, [planned[name] for name in names]), same, names)

    def test_readings_against_errors_on_a_grid(self):
        """If errors on a grid give one reading for both foams, the exact answer has to say so. If it says so, a point of the
        grid must come close."""
        draw, found = Random(13), Counter()
        ends = [F(i, 2) for i in range(-4, 5)]
        for _ in range(150):
            melting, cold = F(draw.randrange(1, 12), 10), F(draw.randrange(1, 12), 10)
            tie = draw.choice((None, "scale"))
            one, other = (Foams(Value(F(draw.randrange(250, 280), 10), melting, tie), Value(F(200)), Value(F(draw.randrange(10, 60), 10), cold, tie))
                          for _ in range(2))
            plan = [(name, F(draw.randrange(1, 12), 10), draw.choice(("", "s"))) for name in draw.sample(("melting", "freezing", "supercooling"), 2)]
            rows = [dict(property=name, error=[dict(half_width=str(half)) | (dict(shared=s) if s else {})]) for name, half, s in plan]
            dm, dc = one.melting.center - other.melting.center, one.cold.center - other.cold.center

            def fits(more):
                for a in ends:
                    for b in [a] if tie else ends:
                        m, c = dm + a * melting, dc + b * cold
                        gaps = dict(melting=m, supercooling=c, freezing=m - c)
                        if any(all(abs(gaps[name] + (s * half if shared else 0)) <= (0 if shared else 2 * half) + more for name, half, shared in plan)
                               for s in ends):
                            return True
                return False

            said, seen = joint.common_reading(one, other, rows), fits(F(0))
            self.assertFalse(seen and not said, (one, other, plan))
            self.assertFalse(said and not fits(F(1)), (one, other, plan))
            found[said, seen] += 1
        self.assertGreater(min(found[True, True], found[False, False]), 20, found)


class Planted(unittest.TestCase):
    """Each fault has an honest answer beside it that passes."""

    @classmethod
    def setUpClass(cls):
        cls.study = joint.read_study()

    def rejects(self, text, payload, word):
        with self.assertRaises(ValueError) as caught:
            joint.check_joint(text, payload, self.study)
        note(f"{self._testMethodName} {word}".strip(), "rejected", str(caught.exception), word in str(caught.exception))
        self.assertIn(word, str(caught.exception))

    def honest(self, text):
        payload = answer(text, self.study)
        joint.check_joint(text, payload, self.study)
        return payload

    def test_every_honest_answer_passes(self):
        seen = Counter()
        for name, text, _, code, _ in joint.questions():
            if not code:
                with self.subTest(name):
                    seen[self.honest(text)["verdict"]] += 1
        self.assertGreater(min(seen[YES], seen[NO], seen[OPEN]), 8, seen)

    def test_the_older_table_turned_a_verdict(self):
        old = joint.read_study(OLD_GRID)
        text = record(**joint.WORKED["refined-table"][0])
        self.assertEqual(self.honest(text)["verdict"], YES)
        stale = answer(text, old)
        self.assertEqual(stale["verdict"], NO)
        self.rejects(text, stale, "verdict")

    def test_a_dropped_error(self):
        full = dict(joint.WORKED["both-errors"][0])
        text = record(**full)
        self.honest(text)
        for key in ("melting", "fusion"):
            self.rejects(text, answer(record(**full | {key: (full[key][0], "0")}), self.study), "verdict")

    def test_each_duty_with_a_state_of_its_own(self):
        text = record(**joint.WORKED["never-both"][0])
        split = self.honest(text)
        self.assertEqual({row["verdict"] for row in split["margins"]}, {OPEN})
        split["verdict"] = OPEN
        self.rejects(text, split, "verdict")

    def test_a_shared_error_at_two_places(self):
        text = record(**joint.WORKED["one-scale"][0])
        honest = self.honest(text)
        self.assertEqual([row["shows"] for row in honest["witnesses"]], ["holds"])
        # The rival at the warm end of the scale and the reference at the cold end: inside both ranges, and impossible.
        state = honest["witnesses"][0]
        state.update(melting_C="26.69", reference_melting_C="25.19")
        self.rejects(text, honest, "two places at once")
        # The verdict that follows from two separate errors.
        self.rejects(text, answer(record(**joint.WORKED["two-scales"][0]), self.study), "verdict")

    def test_a_state_that_freezes_above_its_melting_point(self):
        text = record(**joint.WORKED["freezing-near-melting"][0])
        honest = self.honest(text)
        self.assertEqual((honest["verdict"], [row["shows"] for row in honest["witnesses"]]), (NO, ["fails"]))
        # 23.5 °C for freezing would give enough back, and 23.3 °C for melting would take up more than the reference.
        state = dict(honest["witnesses"][0], shows="holds", melting_C="23.3", freezing_C="23.5")
        self.rejects(text, deepcopy(honest) | dict(verdict=OPEN), "verdict")
        self.rejects(text, deepcopy(honest) | dict(witnesses=[state]), "freezes above")

    def test_measurements_that_do_not_separate(self):
        text = joint.by_difference()
        honest = self.honest(text)
        [row] = [row for row in honest["settled_by"] if row["by"] == "planned measurements"]
        self.assertEqual(row["together"], ["cooling", "heating"])
        self.rejects(text, deepcopy(honest) | dict(settled_by=[dict(row, together=["cooling"])]), "smallest sets")
        # The program may miss a pair that shares a scale. It may not claim one too many.
        shared = record(melting=("27", "1"), fusion=("200", "0"), cold=("2.4", "0"), seconds=None, more=joint.alternative("mild", melting="27", cold="2.4")
                        + joint.alternative("deep", melting="27", cold="5.2") + joint.measurement("cooling", "freezing", "5", "dsc")
                        + joint.measurement("heating", "melting", "5", "dsc"))
        apart = self.honest(shared)
        self.assertEqual([row["together"] for row in apart["settled_by"]], [["cooling", "heating"]])
        joint.check_joint(shared, deepcopy(apart) | dict(settled_by=[], not_told_apart=apart["opposed"]), self.study)
        self.rejects(shared, deepcopy(apart) | dict(settled_by=[dict(row, together=["heating"])]), "can read the same")

    def test_equality_is_not_satisfied(self):
        text = record(**joint.WORKED["tie"][0])
        tie = self.honest(text)
        tie["verdict"] = tie["margins"][0]["verdict"] = YES
        self.rejects(text, tie, "verdict")

    def test_an_answer_to_another_file(self):
        text = record()
        self.honest(text)
        for other in (dict(melting=("27.1", "0.3")), dict(fusion=("200", "9")), dict(cold=("2.1", "0.5")), dict(target="0.95"),
                      dict(seconds="60"), dict(old_melting=("25.7", "0")), dict(old_fusion=("103.5", "0"))):
            with self.subTest(other):
                self.rejects(text, answer(record(**other), self.study), "")

    def test_an_answer_where_a_refusal_belongs(self):
        payload = self.honest(record())
        for text, word in ((record(cold=None), "supercooling"), (record(melting=("22", "0"), cold=("4", "0")), "outside"),
                           (record(omit=("new-fusion-heat",)), "")):
            with self.subTest(word), self.assertRaises((ValueError, KeyError)) as caught:
                joint.check_joint(text, payload, self.study)
            note(f"an answer to a question without one: {word or 'fusion heat'}", "rejected", str(caught.exception), True)
            self.assertIn(word, str(caught.exception))

    def test_claims_states_and_ranges(self):
        text = record(melting=("26.19", "0.2"), fusion=("113.4", "2"), cold=("2", "0"))
        honest = self.honest(text)

        def damaged(change):
            payload = deepcopy(honest)
            change(payload)
            return payload

        for word, change in (
            ("product verdict", lambda p: p.update(product_verdict=YES)),
            ("half-width", lambda p: p["inputs"][0].update(half_width=0.1)),
            ("inputs", lambda p: p["inputs"][0].update(exact="26.2")),
            ("schema", lambda p: p.update(schema="fchem.decide-touch-joint.v2")),
            ("duties", lambda p: p["margins"].pop()),
            ("the command gives", lambda p: p["margins"][0].update(exact_lo=str(F(p["margins"][0]["exact_lo"]) + F("0.003")))),
            ("narrower", lambda p: p["margins"][0].update(lo=p["margins"][0]["lo"] + 0.001)),
            ("outside", lambda p: p["witnesses"][0].update(melting_C="27")),
            ("said to be", lambda p: p["witnesses"][0].update(shows="unclear")),
            ("a state shows", lambda p: p["witnesses"][0]["margins"][0].update(lo=0.2)),
            ("shows only", lambda p: p["witnesses"].pop()),
            ("better values", lambda p: p["settled_by"].pop()),
            ("advice leaves out", lambda p: p.update(next="Measure something.")),
            ("advice says", lambda p: p.update(next="Nothing inside the declared ranges changes this verdict.")),
        ):
            with self.subTest(word):
                self.rejects(text, damaged(change), word)
        # A search that gave up may leave a question open. It may not then decide it the other way.
        text = record()
        stopped = self.honest(text)
        stopped["search"][0]["open"], stopped["verdict"] = 3, NO
        self.rejects(text, stopped, "verdict")

    def test_advice_about_measurements(self):
        for radius in ("0.49", "0.5"):
            text = joint.readings(radius)
            honest = self.honest(text)
            for change in (lambda p: p["settled_by"].clear() if p["settled_by"] else p["settled_by"].append(
                               dict(alternative=None, by="planned measurements", together=["heat", "melt"])),
                           lambda p: p["not_told_apart"].clear() if p["not_told_apart"] else p["not_told_apart"].append(dict(one="a", other="c")),
                           lambda p: p["opposed"].pop()):
                payload = deepcopy(honest)
                change(payload)
                self.rejects(text, payload, "")
        # A set with a measurement too many separates the pairs and is not the smallest.
        text = joint.readings("0.49") + joint.measurement("spare", "supercooling", "0.1")
        self.assertEqual([row["together"] for row in self.honest(text)["settled_by"]], [["spare"]])
        payload = answer(text, self.study)
        payload["settled_by"][0]["together"] = ["melt", "heat"]
        payload["next"] = "To settle it: melt with heat."
        self.rejects(text, payload, "smallest sets")


def check_stage(history, times, start, capacity, heat_capacity):
    """One insulated layer. Recover the balance in J/m² independently at each forcing knot.

    The column resets its heat ledger at every transfer, but carries its actual temperature and latent inventory.
    Compare against the preceding stage, not against whatever the new column calls its own starting state.
    """
    if not math.isfinite(capacity) or capacity <= 0 or not math.isfinite(heat_capacity) or heat_capacity <= 0:
        raise ValueError("a positive latent and sensible capacity is required")
    if not history or len(times) < 2 or times[0] != 0 or any(b <= a for a, b in zip(times, times[1:])):
        raise ValueError("missing or unordered forcing knots")
    initial_k, stored = start
    if not math.isfinite(initial_k) or initial_k <= 0 or not 0 <= stored <= capacity * (1 + 1e-10):
        raise ValueError("invalid initial state")
    worst = 0.0
    for time, row in zip(times, history, strict=True):
        foam = row["layers"]["foam"]
        inventory, mean = float(foam["inventory_J_m2"]), float(foam["mean_K"])
        if row["time_s"] != time or not math.isfinite(time):
            raise ValueError("a forcing knot is missing or out of order")
        if not math.isclose(foam["full_transition_J_m2"], capacity, rel_tol=1e-10):
            raise ValueError(f"at {time} s the latent capacity differs from the mass of PCM times its heat of fusion")
        if not 0 <= inventory <= capacity * (1 + 1e-10) or not math.isfinite(mean) or mean <= 0:
            raise ValueError(f"invalid heat inventory or temperature at {time} s")
        if time == 0 and (abs(inventory - stored) > 1e-7 or abs(mean - initial_k) > 1e-9):
            raise ValueError("the stage did not carry the preceding inventory and temperature")
        latent, sensible = inventory - stored, (mean - initial_k) * heat_capacity
        for ledger in (row, foam):
            errors = (ledger["residual_J_m2"], ledger["rear_J_m2"], ledger["front_J_m2"] - sensible - latent,
                      ledger["transition_J_m2"] - latent, ledger["sensible_J_m2"] - sensible)
            if any(not math.isfinite(error) or abs(error) >= 1e-2 for error in errors):
                raise ValueError(f"energy balance disagrees at {time} s: {errors} J/m²")
            worst = max(worst, *(abs(float(error)) for error in errors))
    return (mean, inventory), worst


class StageBalance(unittest.TestCase):
    """A layer already storing 10 J/m² takes 2 J/m² per kelvin and melts by another 3 J/m² per step."""

    def test_carry_capacity_and_conservation_at_every_knot(self):
        history = []
        for i in range(3):
            ledger = dict(front_J_m2=5*i, rear_J_m2=0, sensible_J_m2=2*i, transition_J_m2=3*i, residual_J_m2=0)
            foam = dict(ledger, mean_K=295+i, inventory_J_m2=10+3*i, full_transition_J_m2=20)
            history.append(dict(ledger, time_s=i, layers={"foam": foam}))

        def check(rows, capacity=20):
            return check_stage(rows, [0, 1, 2], (295, 10), capacity, 2)

        self.assertEqual(check(history), ((297, 16), 0))
        with self.assertRaises(ValueError):
            check(history, 0)
        with self.assertRaises(ValueError):
            check(history[::2])
        scaled = deepcopy(history)
        for row in scaled:
            for field in ("inventory_J_m2", "full_transition_J_m2"):
                row["layers"]["foam"][field] *= 2
        with self.assertRaisesRegex(ValueError, "latent capacity"):
            check(scaled)
        for i, layer, key, wrong in [
            (0, True, "inventory_J_m2", 0), (0, True, "mean_K", 296),
            (1, True, "inventory_J_m2", math.nan), (1, True, "mean_K", 295),
            (1, False, "residual_J_m2", 1), (1, False, "front_J_m2", 4),
            (1, True, "transition_J_m2", 5), (1, False, "sensible_J_m2", 4),
            (2, True, "rear_J_m2", 1), (2, False, "time_s", 3),
        ]:
            damaged = deepcopy(history)
            row = damaged[i]["layers"]["foam"] if layer else damaged[i]
            row[key] = wrong
            with self.subTest(i=i, layer=layer, key=key), self.assertRaises(ValueError):
                check(damaged)


def two_contacts(job):
    """Heat into one layer in each of two contacts of 1800 s, with 8 h in the room between them, and the worst energy error."""
    tm, fusion, shift, cells = job
    model = runpy.run_path(str(joint.ROOT / "docs/delivery/FW-73/accuracy.py"), run_name="accuracy")
    scene, slab = model["flatten"](tomllib.loads(joint.SCENARIO.read_text(encoding="utf-8"))), model["slab"]
    kelvin, before, heats, shares, residual = 273.15, None, [], [], 0.0
    mass = scene["foam.thickness_m"] * scene["foam.density_kg_m3"]
    capacity = mass * scene["foam.pcm_mass_fraction"] * fusion * 1000  # kg/m² × J/g → J/m²
    heat_capacity = mass * scene["foam.specific_heat_J_kgK"]
    # All three exposed fixtures start below the melting interval, with no heat of fusion stored.
    if 22.0 >= tm - scene["foam.melting_width_K"] / 2:
        raise ValueError("the two-contact control assumes an initially solid foam")
    start = (22 + kelvin, 0.0)
    skin = [[t, 34 + kelvin, 34 + kelvin] for t in model["knots"]([1800])]
    room = [[t, 22 + kelvin, 22 + kelvin] for t in (0.0, 28800.0)]
    for forcing, resistance in ((skin, 0.03), (room, 0.10), (skin, 0.03)):
        spec = model["layer"](scene, tm, fusion, 22.0, shift, cells) | {"resistance_before": resistance}
        column = slab["Column"]([spec], None)
        if before is not None:
            column.carry(before, ["foam"])
        history = slab["drive"](column, forcing, 60.0)["history"]
        start, worst = check_stage(history, [knot[0] for knot in forcing], start, capacity, heat_capacity)
        heats.append(float(history[-1]["front_J_m2"]) / 1e3)
        shares.append(start[1] / capacity)
        residual = max(residual, worst)
        before = column
    return heats[0], heats[2], shares, residual


@unittest.skipUnless(find_spec("scipy"), "needs numpy and scipy. A skip is not evidence for FW-81.05")
class Restart(unittest.TestCase):
    """Why two answers from fresh starts are not a cycle. The solver is the one behind the table; nothing here was measured."""

    def test_the_second_contact_can_reverse_the_first(self):
        old, same, deep = (25.69, 103.4, 2.0), (26.19, 113.4, 2.0), (26.19, 113.4, 4.0)
        jobs = [(*foam, cells) for cells in (100, 200) for foam in (old, same, deep)]
        with ProcessPoolExecutor(min(3, os.cpu_count() or 1)) as pool:
            found = dict(zip(jobs, pool.map(two_contacts, jobs)))
        for cells in (100, 200):
            first, second, old_shares, old_residual = found[*old, cells]
            for foam, expected in ((same, 0.459), (deep, -6.023)):
                one, two, shares, residual = found[*foam, cells]
                recharge = abs(shares[1] - 0.432) <= 0.005 if foam == deep else shares[1] < 1e-6
                passed = abs(one - first - 0.459) < 0.01 and abs(two - second - expected) < 0.01 and recharge
                note(f"two contacts, {foam[2]:g} K, {cells} cells", [0.459, expected], [round(one - first, 3), round(two - second, 3)],
                     passed, inventory=shares, reference_inventory=old_shares, residual_J_m2=residual, reference_residual_J_m2=old_residual)
                self.assertAlmostEqual(one - first, 0.459, delta=0.01)
                self.assertAlmostEqual(two - second, expected, delta=0.01)
                self.assertTrue(all(0 <= share <= 1 for share in shares + old_shares), (shares, old_shares))
                self.assertLess(max(residual, old_residual), 1e-2)
            # The rest leaves 43 % of the deeper one's capacity molten, so the second contact has less to melt.
            self.assertAlmostEqual(found[*deep, cells][2][1], 0.432, delta=0.005)
            self.assertLess(found[*same, cells][2][1], 1e-6)


if __name__ == "__main__":
    unittest.main()
