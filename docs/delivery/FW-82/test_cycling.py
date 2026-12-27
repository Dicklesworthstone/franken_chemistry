"""One denominator per program. No native build or instrument records needed."""
from copy import deepcopy
from fractions import Fraction as F
from itertools import combinations
from pathlib import Path
from random import Random
import json
import runpy
import subprocess
import sys
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
PROGRAM = HERE / "cycling.py"
c = runpy.run_path(str(PROGRAM))
compare, paired, Refused = c["compare"], c["paired"], c["Refused"]
MATCH = "SYNTHETIC sister coupons, same preconditioning and scan protocol"


def determinant(x, y, z):
    return (x[0]*(y[1]*z[2] - z[1]*y[2]) + x[1]*(y[2]*z[0] - z[2]*y[0])
            + x[2]*(y[0]*z[1] - z[0]*y[1]))


def enumerate_vertices(a, b):
    """Independent LP with variables 1/a_ref, 1/b_ref and absolute error."""
    planes = [(1, 0, 0, 1/a[0][0]), (-1, 0, 0, -1/a[0][1]),
              (0, 1, 0, 1/b[0][0]), (0, -1, 0, -1/b[0][1]), (0, 0, -1, 0)]
    for (x, X), (y, Y) in zip(a[1:], b[1:], strict=True):
        planes.extend([(-X, y, -1, 0), (x, -Y, -1, 0)])
    for rows in combinations(planes, 3):
        p, q, r, z = zip(*rows, strict=True)
        det = F(determinant(p, q, r))
        if not det:
            continue
        u = determinant(z, q, r)/det
        v = determinant(p, z, r)/det
        d = determinant(p, q, z)/det
        if all(m*u + n*v + k*d <= h for m, n, k, h in planes):
            yield 100*d


def bounds(lo, hi):
    return dict(lo=str(lo), hi=str(hi))


def example(kind, shared=True):
    """Check the two worked triangular records using their three stated samples."""
    doc = tomllib.loads((HERE / f"cycling-{kind}.toml").read_text(encoding="utf8"))
    for key in ("window_k", "original_mass_mg"):
        doc[key] = bounds(*doc[key])
    doc.update(schema="fchem.pcm-retention.v1", property="pcm_latent_retention", admitted=False, grants=[],
               source_documents_verified=False, product_verdict="Indeterminate", window_K=doc.pop("window_k"),
               scan_rate_K_min=doc.pop("scan_rate_k_min"), gain_mode="shared" if shared else "per_scan",
               cycles=[])
    for n, row in doc.pop("scans").items():
        s, peak, t = row["samples"]
        assert s == ["0", "2", "2"] and t == ["40", "2", "2"] and peak[0] == "20" and peak[2] == "2"
        assert row["tail"]["indicated_mj"] == ["0", "0"] and row["sign_convention"] == "endotherm-positive"
        x, y = [20*(F(peak[1])-2) + F(error) for error in row["window_correction_mj"]]
        g, h = map(F, row["correction_gain"] if shared else ["0.94", "1.06"])
        lo, hi = (x, y) if shared else (x*g, y*h)
        if n == "0":
            reference = (lo, hi)
            r = R = F(1)
        else:
            r, R = lo/reference[1], hi/reference[0]
        row.update(cycle_index=int(n), correction_gain=bounds(g, h), full_indicated_mJ=bounds(x, y),
                   total_mJ=bounds(x*g, y*h), retention=bounds(r, R), retention_percent=bounds(100*r, 100*R))
        doc["cycles"].append(row)
    return doc


class SharedInitialScan(unittest.TestCase):
    def check_example(self, a, b):
        result = compare(a, b)
        example = result["example"]
        u = F(example["initial_thermal_mJ"])
        v = F(example["initial_mechanical_mJ"])
        self.assertTrue(a[0][0] <= u <= a[0][1] and b[0][0] <= v <= b[0][1])
        gap = F(result["minimum_max_abs_difference_pp"])
        differences = []
        for row, x, y in zip(result["observations"], a[1:], b[1:], strict=True):
            w = row["example"]
            j, k = F(w["thermal_mJ"]), F(w["mechanical_mJ"])
            self.assertTrue(x[0] <= j <= x[1] and y[0] <= k <= y[1])
            d = 100*(k/v - j/u)
            self.assertEqual((F(w["thermal_percent"]), F(w["mechanical_percent"])), (100*j/u, 100*k/v))
            self.assertEqual((F(w["difference_pp"]), w["at_maximum"]), (d, abs(d) == gap))
            lo, hi = map(F, row["mechanical_minus_thermal_pp"])
            self.assertTrue(lo <= d <= hi)
            differences.append(abs(d))
        self.assertEqual(max(differences), gap)
        self.assertEqual(result["can_agree_at_every_visit"], gap == 0)
        return gap

    def test_reciprocal_reference_vertices_and_symmetry(self):
        rng = Random(171103)
        def series(n):
            low = [rng.randint(1, 30)] + [rng.randint(0, 50) for _ in range(n)]
            return [(F(x, 13), F(x+rng.randint(0, 23), 13)) for x in low]
        for i in range(48):
            a, b = series(1+i%4), series(1+i%4)
            gap = self.check_example(a, b)
            self.assertEqual(gap, min(enumerate_vertices(a, b)))
            self.assertEqual(gap, self.check_example(b, [(13*x, 13*y) for x, y in a]))

    def test_dead_event_large_peak_plateau_and_width_limit(self):
        one, dead, high = (F(1), F(1)), (F(0), F(0)), (F(2), F(3))
        self.assertEqual(self.check_example([one, dead], [one, dead]), 0)
        self.assertEqual(self.check_example([one, dead], [one, high]), 200)
        self.assertEqual(self.check_example([one]*64, [one]+[high]*63), 100)
        self.assertEqual(self.check_example([one, high], [one, (F(3), F(4))]), 0)
        for bad in ([one], [dead, one], [(F(0), F(2)), one], [one]*65,
                    [one, (F(3), F(2))], [one, (F(-1), F(1))]):
            with self.assertRaises(Refused):
                compare(bad, bad)
        with self.assertRaises(Refused):
            compare([one]*2, [one]*3)

    def test_overlap_at_both_visits_but_no_single_explanation(self):
        result = paired(example("thermal"), example("mechanical"), MATCH)
        self.assertEqual(result["minimum_max_abs_difference_pp"], "360/49")
        self.assertFalse(result["can_agree_at_every_visit"])
        self.assertEqual(result["example"], dict(initial_thermal_mJ="100", initial_mechanical_mJ="98"))
        self.assertEqual([o["cycle_index"] for o in result["observations"]], [10, 50])
        self.assertEqual([o["example"]["difference_pp"] for o in result["observations"]], ["-360/49", "360/49"])
        for row in result["observations"]:
            lo, hi = map(F, row["mechanical_minus_thermal_pp"])
            self.assertTrue(lo < 0 < hi)
            self.assertTrue(row["example"]["at_maximum"])
        self.assertEqual(result["product_verdict"], "Indeterminate")
        self.assertFalse(result["admitted"] or result["grants"] or result["writes_to_chemdb"])

    def test_free_gain_and_mass(self):
        a, b = example("thermal", False), example("mechanical", False)
        result = paired(a, b, MATCH)
        self.assertEqual(result["minimum_max_abs_difference_pp"], "0")
        self.assertTrue(result["can_agree_at_every_visit"])
        self.assertEqual(result["heat_axis"]["thermal"], "total_mJ")
        b["original_mass_mg"] = bounds(8, 14)
        mixed = paired(example("thermal"), b, MATCH)
        self.assertEqual(mixed["heat_axis"], dict(thermal="full_indicated_mJ", mechanical="total_mJ"))
        self.assertEqual(F(mixed["minimum_max_abs_difference_pp"]), min(enumerate_vertices(
            c["heat_series"](example("thermal"))[0], c["heat_series"](b)[0])))

    def test_incompatible_programs_and_bad_native_fields(self):
        a, b = example("thermal"), example("mechanical")
        for overrides in [dict(cycle_kind="thermal"), dict(window_K=bounds(300, 304)),
                          dict(specimen=a["specimen"]), dict(origin="instrument"),
                          dict(baseline_method="different"), dict(capsule_state="core"),
                          dict(scan_rate_K_min="12"), dict(cycles=b["cycles"][:2])]:
            with self.assertRaises(Refused) as err:
                paired(a, {**b, **overrides}, MATCH)
            self.assertEqual(err.exception.code, c["POOLED"])
        for why in ("", "  ", "not\nprintable", "x"*1025):
            with self.assertRaises(Refused):
                paired(a, b, why)
        for overrides in [dict(admitted=True), dict(grants=["use"]), dict(schema="old"),
                          dict(sample="core"), dict(source_documents_verified=True),
                          dict(mass_basis="remaining"), dict(gain_mode="unknown"),
                          dict(original_mass_mg=bounds(0, 12)), dict(product_verdict="winner")]:
            with self.assertRaises(Refused):
                paired({**a, **overrides}, b, MATCH)
        for overrides in [dict(scan_id="mechanical-0"), dict(cycle_index=37), dict(cycle_index=0),
                          dict(cycle_index=True), dict(cycle_index=50), dict(gain_source="different"),
                          dict(total_mJ=bounds(0, 88)), dict(retention_percent=bounds(80, 83)),
                          dict(retention=bounds(0, 1)), dict(correction_gain=bounds(1, 1))]:
            changed = deepcopy(b)
            changed["cycles"][1].update(overrides)
            with self.assertRaises(Refused):
                paired(a, changed, MATCH)

    def test_reading_binds_the_original_bytes(self):
        raw = (HERE / "cycling-thermal.toml").read_bytes()
        digest = "b3:ea2d6974996f5035c155dae3bc69e4c4a874f113563273164f255b0bcc327dfc"
        c["check_input"]({"input_blake3": digest}, raw)
        with self.assertRaises(Refused) as err:
            c["check_input"]({"input_blake3": digest}, raw.replace(b'"6.5"', b'"6.6"'))
        self.assertEqual(err.exception.code, c["BRIDGE"])

    def test_negative_label_and_subpercent_rounding(self):
        self.assertEqual(c["span"](("-1/301", "1/301")), "[-0.01, 0.01]")
        self.assertEqual(c["span"](("-2/7", "-1/7")), "[-0.29, -0.14]")
        self.assertEqual(c["span"](("-101/100", "0")), "[-1.01, 0.00]")

    def test_usage_refused_without_build(self):
        for args in [[], ["-", "-", "--matched-by", MATCH],
                     ["x", "y", "--matched-by", MATCH, "--matched-by", MATCH],
                     ["x", "y", "--matched-by", " "], ["-", "y", "--matched-by", MATCH]]:
            cmd = [sys.executable, "-IB", str(PROGRAM), *args, "--json"]
            run = subprocess.run(cmd, input=b"", capture_output=True, timeout=30)
            self.assertEqual(run.returncode, 2, run.stderr)
            report = json.loads(run.stdout)
            self.assertEqual(report["claim_class"], "Refused")
            self.assertTrue(report["code"].startswith("FCHEM-"))
            self.assertTrue(report["next_actions"][0])
            self.assertFalse(report["admitted"] or report["grants"])


contact = c["recharged"]
schema = json.loads((HERE / "cycling-contact.json").read_bytes())


def det4(a, b, d, e):
    return (a[0]*determinant(b[1:], d[1:], e[1:]) - b[0]*determinant(a[1:], d[1:], e[1:])
            + d[0]*determinant(a[1:], b[1:], e[1:]) - e[0]*determinant(a[1:], b[1:], d[1:]))


def joint_vertices(programs, zero):
    """Independent LP in two slopes, integrated zero and extra error. Inputs are integral."""
    planes = [(0, 0, 1, 0, zero[1]), (0, 0, -1, 0, -zero[0]), (0, 0, 0, -1, 0)]
    for arm, visits in enumerate(programs.values()):
        for i, (_, (x, X), (y, Y)) in enumerate(visits):
            e = -1 if i else 0
            planes.extend([(0 if arm else x, x if arm else 0, 1, e, Y),
                           (0 if arm else -X, -X if arm else 0, -1, e, -y)])
    for rows in combinations(planes, 4):
        a, b, z, err, rhs = zip(*rows, strict=True)
        d = det4(a, b, z, err)
        if not d:
            continue
        # Use integer determinants through the feasibility check.
        sign = 1 if d > 0 else -1
        q = sign*det4(rhs, b, z, err)
        r = sign*det4(a, rhs, z, err)
        t = sign*det4(a, b, rhs, err)
        e = sign*det4(a, b, z, rhs)
        if all(h*q + j*r + k*t + l*e <= limit*abs(d) for h, j, k, l, limit in planes):
            yield F(e, abs(d))


DIGESTS = {name: c["b3_bytes"]((HERE / f"cycling-{name}.toml").read_bytes()) for name in ("thermal", "mechanical")}


def contact_report(doc):
    arms = {name: example(name) for name in ("thermal", "mechanical")}
    for name, arm in arms.items():
        arm["input_blake3"] = DIGESTS[name]
    heat = {kind: c["heat_series"](arm)[0] for kind, arm in arms.items()}
    return contact["read"](doc, arms, heat, c["bridge"]["named"], c["crossings"])


class ContactAfterRecharge(unittest.TestCase):
    def check_optimum(self, inputs, zero):
        def fractions(series):
            return [contact["Visit"](i, tuple(map(F, x)), tuple(map(F, y))) for i, x, y in series]
        data = {name: fractions(series) for name, series in inputs.items()}
        result = contact["fit"](data, tuple(map(F, zero)), F(3), c["crossings"])
        extra = F(result["minimum_extra_J_m2"])
        z = 3*F(result["example_zero_W_m2"])
        self.assertTrue(zero[0] <= z <= zero[1])
        self.assertEqual(extra, 3*F(result["minimum_extra_mean_W_m2"]))
        self.assertEqual(result["proportional_changes_possible"], extra == 0)
        changes = []
        for name, visits in data.items():
            w = result["example"][name]
            q = F(w["indicated_J_m2_per_mJ"])
            self.assertGreater(q, 0)
            for (n, (x, X), (y, Y)), point in zip(visits, w["points"], strict=True):
                area = F(point["melting_mJ"])
                target = F(point["required_indicated_J_m2"])
                actual = F(point["outside_interval_J_m2"])
                self.assertEqual(point["cycle_index"], n)
                self.assertTrue(x <= area <= X)
                self.assertEqual(target, q*area + z)
                self.assertEqual(actual, max(0, target-Y) + min(0, target-y))
                if n == 0:
                    self.assertEqual(actual, 0)
                changes.append(abs(actual))
        self.assertEqual(max(changes), extra)
        return extra

    def test_independent_four_variable_optimization(self):
        rng = Random(651718)
        for i in range(32):
            zero = (-3+i%4, 1+i%3) if i else (0, 0)
            def series():
                first = rng.randrange(1, 12)
                rows = [(0, (first, first+rng.randrange(5)), (10, 10+rng.randrange(6)))]
                for k in range(1, 2+i%3):
                    x, y = rng.randrange(12), rng.randrange(-12, 31)
                    rows.append((k, (x, x+rng.randrange(6)), (y, y+rng.randrange(9))))
                return rows
            data = {"T": series(), "M": series()}
            extra = self.check_optimum(data, zero)
            self.assertEqual(extra, min(joint_vertices(data, zero)))
            scaled = {name: [(n, (2*x, 2*X), (3*y+7, 3*Y+7)) for n, (x, X), (y, Y) in v]
                      for name, v in reversed(data.items())}
            self.assertEqual(self.check_optimum(scaled, tuple(3*t+7 for t in zero)), 3*extra)

    def test_single_meter_zero_across_programs(self):
        result = contact_report(schema)
        for kind, zero in (("thermal", "0"), ("mechanical", "10")):
            program = result["programs"][kind]
            self.assertEqual(program["alone"]["minimum_extra_J_m2"], "0")
            self.assertEqual(program["alone"]["example_zero_W_m2"], zero)
            for visit in program["observations"]:
                lo, hi = map(F, visit["front_minus_melting_pp"])
                self.assertTrue(lo <= 0 <= hi)
        joint = result["joint"]
        self.assertEqual(joint["minimum_extra_J_m2"], "1000/123")
        self.assertEqual(joint["minimum_extra_mean_W_m2"], "100/123")
        self.assertEqual(joint["example_zero_W_m2"], "250/123")
        self.assertFalse(joint["proportional_changes_possible"])
        self.assertEqual(result["programs"]["thermal"]["observations"][2]["front_percent"], ["500/9", "60"])
        relaxed = deepcopy(schema)
        for row in relaxed["visits"][1:]:
            row["residual_J_m2"] = dict(thermal=["-9", "9"], mechanical=["-9", "9"])
        self.assertTrue(contact_report(relaxed)["joint"]["proportional_changes_possible"])

    def test_signed_return_split_bins_and_gain(self):
        data = deepcopy(schema)
        data["meter"]["gain"] = ["0.8", "1.2"]
        data["visits"][0]["interval_means_W_m2"] = [["0", "10", "100", "110"]]
        result = contact_report(data)
        self.assertEqual(result["joint"], contact_report(schema)["joint"])
        data["visits"][2]["interval_means_W_m2"] = [["0", "2", "-100", "180"], ["2", "10", "5", "50"]]
        row = contact_report(data)["programs"]["thermal"]["observations"][2]
        self.assertEqual(row["indicated_J_m2"], ["-160", "-160"])
        self.assertEqual(row["front_J_m2"], ["-312", "-128"])
        self.assertEqual(row["front_percent"], ["-260/9", "-16"])
        self.assertLess(F(row["front_minus_melting_pp"][1]), 0)

    def test_zero_event_and_exact_boundary(self):
        rows = [(0, (1, 1), (10, 10)), (1, (0, 0), (3, 3))]
        self.assertEqual(self.check_optimum({"T": rows}, (-1, 3)), 0)
        self.assertEqual(self.check_optimum({"T": rows}, (0, 1)), 2)
        negative = [rows[0], (1, (0, 0), (-4, -4))]
        self.assertEqual(self.check_optimum({"T": rows, "M": negative}, (-5, 4)), F(7, 2))
        self.assertEqual(self.check_optimum({"T": rows, "M": rows}, (3, 3)), 0)

    def test_independent_identity_evidence_and_duty_required(self):
        first = schema["visits"][0]
        bins = first["interval_means_W_m2"]
        for key, value in [
            (("source",), " "), (("meter", "direction"), "into-probe"), (("meter", "gain"), ["0", "1"]),
            (("meter", "zero_W_m2"), ["0", "100"]), (("duty", "pressure_Pa"), "0"),
            (("duty", "rest_s"), -1), (("duty", "area_m2"), "1e-4"), (("duty", "initial_foam_K"), "-10"),
            (("duty", "compressive_strain"), "1"), (("duty", "resistance_m2_K_W"), "-1"),
            (("duty", "rear_boundary"), ""), (("duty", "contact_s"), "11"), (("origin",), "instrument"),
            (("programs", "thermal", "contact_coupon"), "pad-M"),
            (("programs", "mechanical", "contact_coupon"), "pair-thermal"),
            (("programs", "mechanical", "dsc_input_blake3"), "b3:" + "0"*64),
            (("programs", "mechanical", "dsc_specimen"), "pair-thermal"),
            (("programs", "thermal", "relationship"), ""), (("visits", 1, "cycle_index"), 12),
            (("visits", 0, "cycle_index"), False), (("visits",), [first]),
            (("visits", 0, "interval_means_W_m2"), [bins[1]]),
            (("visits", 0, "interval_means_W_m2"), [bins[0], *bins]),
            (("visits", 0, "residual_J_m2", "thermal"), ["2", "-1"]),
            (("visits", 0, "residual_J_m2", "mechanical"), ["-1000", "0"]),
            (("visits", 0, "extra"), 3), (("meter", "per_visit"), True)
        ]:
            doc = deepcopy(schema)
            part = doc
            for field in key[:-1]:
                part = part[field]
            part[key[-1]] = value
            with self.subTest(key=key), self.assertRaises(contact["Invalid"]) as err:
                contact_report(doc)
            self.assertTrue(err.exception.code.startswith("FCHEM-") and err.exception.action)

    def test_bin_limit_and_large_series(self):
        rows = [[str(n), str(n+1), "-1", "2"] for n in range(4096)]
        self.assertEqual(contact["integrate"](rows, 4096, 0), (-4096, 8192))
        with self.assertRaises(contact["Invalid"]):
            contact["integrate"](rows + [rows[-1]], 4096, 0)
        data = [(i, (i+1, i+1), (3*i+4, 3*i+4)) for i in range(64)]
        self.assertEqual(self.check_optimum({"T": data, "M": data}, (0, 2)), 0)


if __name__ == "__main__":
    unittest.main()
