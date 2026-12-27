"""T-015. Compare two complete commands with independent unloaded controls on the same fixture."""
from copy import deepcopy
from fractions import Fraction
import hashlib
import json
import os
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import tempfile
import unittest

D = Path(__file__).resolve().parent/"actuation"
TOOL = D/"contact_trace.py"
EXAMPLE = D/"contact_drift.example.json"
contact = runpy.run_path(str(TOOL))
drift = runpy.run_path(str(D/"mount_drift.py"))
reader = contact["gap"]["reader"]
REFUSED = contact["Refused"]


def encoded(doc):
    return (json.dumps(doc, ensure_ascii=False, indent=2)+"\n").encode()


def examples():
    return contact["example"]("fresh"), contact["example"]("aged"), json.loads(EXAMPLE.read_bytes())


def compare(a, b, controls):
    return contact["with_drift"]([encoded(a), encoded(b), encoded(controls)])


def bind(doc, key, trace):
    doc[key].update(input_sha256=hashlib.sha256(encoded(trace)).hexdigest(), state=trace["state"])


def random_trace(rng, mount, state):
    """Construct a bounded continuous path first, then perturb the two measurement channels."""
    doc = contact["example"](state)
    speed = rng.randint(1, 3)
    doc.update(speed_mm_s=speed, mount_nm=12, cutoff_us=2, shutdown_us=5, zero_rail_us=7)
    e = doc["absolute_bounds"]
    e.update(mount_nm=3, gap_nm=rng.randint(0, 4), pad_nm=rng.randint(0, 3),
             receiver_nm=rng.randint(0, 1), time_us=rng.randint(0, 1))
    body = e["pad_nm"] + e["receiver_nm"]
    gap, previous = rng.randint(-4, 6), 0
    doc["samples"] = []
    for t in sorted({0, 2, 5, 7, 12, rng.randint(1, 11), rng.randint(1, 11)}):
        step = speed*(t-previous)
        gap += rng.randint(-step, step)
        pad = mount-gap+rng.randint(-body, body)
        meter = gap+rng.randint(-e["gap_nm"], e["gap_nm"])
        doc["samples"].append([t, pad, 0, meter, 0, 0, 0])
        previous = t
    return doc


def direct(doc):
    """Independent enumeration of raw cones, without a forward/backward pass or a turning-point rule.

    With integer readings and speed v, opposing cones meet on the 1/(2v) microsecond
    grid. Work entirely in twice-nanometres. All paths use the whole trace.
    """
    v, e = doc["speed_mm_s"], doc["absolute_bounds"]
    body = e["pad_nm"]+e["receiver_nm"]
    allowance = v*e["time_us"]
    by_mount = {}
    for m in range(doc["mount_nm"]-e["mount_nm"], doc["mount_nm"]+e["mount_nm"]+1):
        boxes = []
        for t, pad, receiver, meter, *_ in doc["samples"]:
            lo = max(meter-e["gap_nm"], m+receiver-pad-body)
            hi = min(meter+e["gap_nm"], m+receiver-pad+body)
            if lo > hi:
                break
            boxes.append((2*v*t, 2*(lo-allowance), 2*(hi+allowance)))
        else:
            lower = [max(l-abs(u-s) for s, l, _ in boxes) for u in range(boxes[-1][0]+1)]
            upper = [min(h+abs(u-s) for s, _, h in boxes) for u in range(boxes[-1][0]+1)]
            if all(lo <= hi for lo, hi in zip(lower, upper, strict=True)):
                by_mount[m] = [(min(lower[2*v*t:]), min(upper[2*v*t:]), lower) for t in (2, 5, 7)]
    return by_mount


class SurfaceChange(unittest.TestCase):
    def test_smaller_true_gap_despite_larger_relative_motion(self):
        a, b, doc = examples()
        result = compare(a, b, doc)
        self.assertEqual((result["status"], result["admitted"], result["grants"]), ("Estimated", False, []))
        self.assertEqual(result["schema"], "quiet.contact.drift.result.v1")
        self.assertNotIn("common_mount_nm", result)
        for key, original in (("reference", a), ("challenge", b)):
            self.assertEqual(result[key], contact["analyze"](encoded(original)))
        c = result["calibration"]
        self.assertEqual(c["gauge_zero_nm"], (-30, 11))
        self.assertEqual(c["operating_change_nm"], (-32, -28))
        self.assertEqual(c["return_change_nm"], (8, 12))
        self.assertEqual(c["return_minus_recession_nm"], (-4, 4))
        self.assertEqual(c["differential_operating_minus_return_nm"], (-44, -36))
        self.assertTrue(c["recession_alone_compatible"])
        fixed = contact["compare"](encoded(a), encoded(b))["challenge_minus_reference"]["idle"]
        self.assertEqual(fixed["minimum_change_nm"], [5, 25])
        idle = result["challenge_minus_reference"]["idle"]
        self.assertEqual(idle["minimum_change_nm"], [-27, -3])
        self.assertEqual(idle["relative_to_unloaded"]["minimum_change_nm"], [5, 25])
        self.assertEqual(idle["result"], "smaller")
        doc["challenge"]["operating_nm"] = [84, 86]
        doc["face_recession_nm"] = [14, 15]
        other = compare(a, b, doc)
        self.assertEqual(other["challenge_minus_reference"]["idle"]["minimum_change_nm"], [-12, 12])
        self.assertEqual(other["challenge_minus_reference"]["idle"]["result"], "unresolved")
        self.assertFalse(other["calibration"]["recession_alone_compatible"])
        self.assertEqual(other["calibration"]["return_minus_recession_nm"], (-7, -2))

    def test_shared_zero_and_disjoint_mounted_positions(self):
        a, b, doc = examples()
        for k in ("reference", "challenge"):
            doc[k]["operating_nm"] = [100, 100]
        doc["zero_nm"] = [-40, 40]
        fixed = contact["compare"](encoded(a), encoded(b))["challenge_minus_reference"]
        corrected = compare(a, b, doc)["challenge_minus_reference"]
        for name in ("after_command", "after_request", "idle"):
            self.assertEqual(fixed[name]["minimum_change_nm"], corrected[name]["minimum_change_nm"])
            self.assertEqual(fixed[name]["minimum_change_nm"], corrected[name]["relative_to_unloaded"]["minimum_change_nm"])
        a["absolute_bounds"]["mount_nm"] = b["absolute_bounds"]["mount_nm"] = 2
        b["mount_nm"] = 70
        bind(doc, "reference", a)
        bind(doc, "challenge", b)
        with self.assertRaisesRegex(REFUSED, "common mounting"):
            contact["compare"](encoded(a), encoded(b))
        with self.assertRaisesRegex(REFUSED, "common gauge"):
            compare(a, b, doc)
        doc["challenge"]["operating_nm"] = [70, 70]
        self.assertEqual(compare(a, b, doc)["calibration"]["operating_change_nm"], (-30, -30))

    def test_raw_cones_and_every_common_zero_in_both_directions(self):
        rng = Random(7515009)
        fractional = interior = 0
        for trial in range(256):
            m, n, z = rng.randint(9, 15), rng.randint(9, 15), rng.randint(-3, 3)
            a, b = random_trace(rng, m, "fresh"), random_trace(rng, n, "aged")
            x = [m+z-rng.randrange(4), m+z+rng.randrange(4)]
            y = [n+z-rng.randrange(4), n+z+rng.randrange(4)]
            aa, bb = direct(a), direct(b)
            for first, second, left, right, p, q in ((a, b, aa, bb, x, y), (b, a, bb, aa, y, x)):
                possible = {(i, j, k) for i in left for j in right for k in range(-3, 4)
                            if p[0] <= i+k <= p[1] and q[0] <= j+k <= q[1]}
                self.assertTrue(possible, trial)
                u, v = (contact["fit_mount"](t, [r[0] for r in t["samples"]]) for t in (first, second))
                box = drift["feasible"](u.mount, v.mount, p, q, [-3, 3], reader)
                for expected, values in ((box.reference, [i for i, _, _ in possible]),
                                         (box.challenge, [j for _, j, _ in possible]),
                                         (box.zero, [k for _, _, k in possible]),
                                         (box.change, [j-i for i, j, _ in possible])):
                    self.assertEqual(expected, (min(values), max(values)), trial)
                for tail, t in enumerate((2, 5, 7)):
                    for relative in (False, True):
                        ans = contact["clearance_change"](u, u.t.index(t), v, v.t.index(t), None,
                                                          drift=box, relative=relative)
                        values = [right[j][tail][side]-left[i][tail][1-side] - (2*(j-i) if relative else 0)
                                  for i, j, _ in possible for side in (0, 1)]
                        self.assertEqual([2*x for x in ans["minimum_change_nm"]], [min(values), max(values)], trial)
                        fractional += min(values) % 2
                        for side, key in enumerate(("lower", "upper")):
                            witness = ans[key]
                            i, j = witness["mount_nm"], witness["challenge_mount_nm"]
                            for k in witness["gauge_zero_nm"]:
                                self.assertIn((i, j, k), possible)
                            ia, ib = left[i][tail], right[j][tail]
                            self.assertEqual(2*witness["reference_minimum_nm"], ia[1-side])
                            self.assertEqual(2*witness["challenge_minimum_nm"], ib[side])
                            self.assertEqual(witness["change_nm"], ans["minimum_change_nm"][side])
                            low, speed = (ia, u.speed) if side else (ib, v.speed)
                            where = Fraction(witness["time_us"])
                            index = 2*speed*where
                            self.assertEqual(index.denominator, 1)
                            self.assertGreaterEqual(where, t)
                            self.assertEqual(low[2][int(index)], low[0])
                            interior += int(i not in box.at(j-i))
        self.assertGreater(fractional, 0)
        self.assertGreater(interior, 0)


    def test_reject_mismatched_measurements_and_unsupported_attribution(self):
        a, b, doc = examples()
        for key, value in (
                ("source", "external"), ("schema", "other"), ("normal", "down"), ("specimen", "other"),
                ("calibration", " "), ("temperature_source", ""), ("profile_source", ""),
                ("uncertainty_source", ""), ("match_mK", True), ("match_mK", 199),
                ("profile_temperature_mK", [292800, 293100]), ("zero_nm", [0, False]),
                ("reference.input_sha256", doc["challenge"]["input_sha256"]), ("reference.state", "aged"),
                ("reference.operating_us", -1), ("reference.return_us", 1000160),
                ("challenge.operating_us", 2000000), ("challenge.command_us", 3600000000),
                ("challenge.operating_mK", [312000, 312999]), ("challenge.trace_mK", [313050, 313251]),
                ("challenge.return_mK", [300000, 300000]), ("reference.return_nm", [9, 10]),
                ("face_recession_nm", [10, 9]), ("challenge.operating_nm", [1, 2])):
            changed = deepcopy(doc)
            target, field = (changed, key) if "." not in key else (changed[key.split(".")[0]], key.split(".")[1])
            target[field] = value
            with self.subTest(key=key, value=value), self.assertRaises(REFUSED) as error:
                compare(a, b, changed)
            self.assertTrue(error.exception.result["next"])
        unknown = deepcopy(doc)
        del unknown["reference"]["operating_mK"]
        for bad in (unknown, doc | {"wear_mechanism": "known"}):
            with self.assertRaises(REFUSED):
                compare(a, b, bad)
        with self.assertRaisesRegex(REFUSED, "repeated trace"):
            compare(a, a, doc)
        with self.assertRaisesRegex(REFUSED, "unbound reference"):
            contact["with_drift"]([encoded(a)+b" ", encoded(b), encoded(doc)])
        b["samples"][0][-1] += 1
        bind(doc, "challenge", b)
        with self.assertRaisesRegex(REFUSED, "different rails"):
            compare(a, b, doc)

    def test_external_bounds_and_common_mechanics(self):
        a, b, doc = examples()
        doc["source"] = "external"
        for key, trace in (("reference", a), ("challenge", b)):
            trace["source"] = "external"
            for name, n in trace["absolute_bounds"].items():
                trace["absolute_bounds"][name] = max(1, n)
            bind(doc, key, trace)
        out = compare(a, b, doc)
        self.assertEqual(out["source"], "external")
        for key, value in (("operating_us", 999999), ("return_us", 1000161)):
            bad = deepcopy(doc)
            bad["reference"][key] = value
            with self.assertRaisesRegex(REFUSED, "clock"):
                compare(a, b, bad)
        self.assertFalse(out["admitted"])
        for key in ("face_recession_nm", "zero_nm", "profile_temperature_mK"):
            with self.assertRaises(REFUSED):
                compare(a, b, doc | {key: [doc[key][0]]*2})
        for key in ("trace_mK", "return_nm", "operating_nm"):
            bad = deepcopy(doc)
            bad["reference"][key] = [bad["reference"][key][0]]*2
            with self.assertRaises(REFUSED):
                compare(a, b, bad)
        for key, value in (("spring_mN_m", [1, 2]), ("receiver_mass_mg", [1, 2]),
                           ("protocol", "another"), ("mounting", "other")):
            other, controls = b | {key: value}, deepcopy(doc)
            bind(controls, "challenge", other)
            with self.assertRaises(REFUSED):
                compare(a, other, controls)

    def test_real_command_and_exact_bytes(self):
        def run(*args, stdin=b"", status=0):
            result = subprocess.run([sys.executable, "-IB", "-Werror", str(TOOL), *args], input=stdin,
                                    capture_output=True, timeout=60, check=False)
            self.assertEqual(result.returncode, status, result.stderr[:300])
            self.assertFalse(result.stdout if status else result.stderr)
            return result.stderr if status else result.stdout

        a = run("--example", "fresh", "--show-input")
        b = run("--example", "aged", "--show-input")
        self.assertEqual((a, b), tuple(encoded(t) for t in examples()[:2]))
        scratch = Path(tempfile.mkdtemp(prefix="contact-drift-", dir=os.getenv("BIG_SCRATCH") or os.getenv("TMPDIR")))
        first, second = scratch/"first", scratch/"second"
        for path, content in ((first, a), (second, b)):
            with path.open("xb") as out:
                out.write(content)
        direct = run("--drift", str(first), str(second), str(EXAMPLE))
        self.assertEqual(direct, run("--drift", "-", str(second), str(EXAMPLE), stdin=a))
        self.assertEqual(direct, run("--drift", str(first), "-", str(EXAMPLE), stdin=b))
        self.assertEqual(direct, run("--drift", str(first), str(second), "-", stdin=EXAMPLE.read_bytes()))
        result = json.loads(direct)
        self.assertEqual(result["challenge_minus_reference"]["idle"]["minimum_change_nm"], [-27, -3])
        self.assertEqual(result["calibration"]["input_sha256"], hashlib.sha256(EXAMPLE.read_bytes()).hexdigest())
        self.assertEqual(result["reference"]["input_sha256"], hashlib.sha256(a).hexdigest())
        for bad in (b"{", b"[]", b'{"source":1,"source":2}', b" "*(reader["LIMIT"]+1)):
            rejected = run("--drift", str(first), str(second), "-", stdin=bad, status=2)
            self.assertEqual(json.loads(rejected)["status"], "Refused")
        # No reusable input file can silently stand in for two different controls.
        for args in (("--drift", "-", "-", str(EXAMPLE)), ("--drift", str(EXAMPLE), "-", str(EXAMPLE)),
                     ("--drift", "-", "second", "controls", "--show-input"),
                     ("--drift", "-", "second", "controls", "--against", "other")):
            refusal = json.loads(run(*args, status=2))
            self.assertEqual(refusal["status"], "Refused")
            self.assertIn("FCHEM-", refusal["code"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
