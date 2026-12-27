"""Independent checks on the passive frame, fixed-charge pad and their source data in BD-554."""
from contextlib import redirect_stderr, redirect_stdout
from fractions import Fraction
from hashlib import sha256
from io import StringIO
from itertools import product
import json
from math import pi, sqrt
from pathlib import Path
import runpy
import unittest
import warnings

import numpy as np
from scipy.integrate import quad
from scipy.optimize import OptimizeWarning, linprog

D = Path(__file__).resolve().parent/"actuation"
model = runpy.run_path(str(D/"replay.py"))["model"]


def receipt(name):
    return json.loads((D/(name+".json")).read_bytes())


class SourceChecks(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = model("check_sources")

    def different_build(self, digest="a"*64, revision="b"*40):
        tables = self.source["CLI_RECORDS"]
        records = {k: receipt(k) for k in tables}
        for name, key in tables.items():
            records[name]["executable_sha256"] = digest
            for row in records[name][key]:
                row["git_rev"] = revision
        records["pulls"]["product_request"]["git_rev"] = revision
        return records

    def test_compare_separates_build_from_claims(self):
        compare = self.source["compare_chemistry"]
        records = self.different_build()
        result = compare(records)
        self.assertEqual(result["comparisons"], 17)
        self.assertFalse(result["identical_build"])
        self.assertTrue(result["identical_nonbuild_fields"])
        records["pulls"]["product_request"]["refusal"]["code"] = "changed"
        with self.assertRaisesRegex(ValueError, "pulls.json"):
            compare(records)
        records = self.different_build()
        records["phase"]["cases"][0]["grants"] = ["unauthorized"]
        with self.assertRaisesRegex(ValueError, "phase.json"):
            compare(records)

    def test_source_path_and_build_mismatch(self):
        with self.assertRaisesRegex(ValueError, "need a new"):
            self.source["chemistry"](D)
        compare = self.source["compare_chemistry"]
        records = self.different_build()
        records["host"]["rows"][0]["git_rev"] = "0"*40
        with self.assertRaisesRegex(ValueError, "mixed"):
            compare(records)
        for invalid in (self.different_build(digest="?"*64), self.different_build(revision="123")):
            with self.assertRaisesRegex(ValueError, "invalid"):
                compare(invalid)

    def test_arm_path_changes_do_not_excuse_changed_samples(self):
        verify = self.source["arm_samples"]
        # The nested scene belongs to the sample. Only the top-level path may differ.
        digest = sha256(b'{"samples":[{"scene":"left","time_s":0}]}').hexdigest()
        first, second = D/"one.json", D/"two.json"
        def record(path, label="left"):
            row = {"scene": str(path), "samples": [{"time_s": 0, "scene": label}]}
            raw = json.dumps(row).encode()
            return raw, sha256(raw).hexdigest()
        for path in (first, second):
            self.assertEqual(verify(*record(path), path, digest), 1)
        with self.assertRaisesRegex(ValueError, "wrong raw arm digest"):
            verify(record(first)[0], record(second)[1], first, digest)
        with self.assertRaisesRegex(ValueError, "wrong raw scene path"):
            verify(*record(first), second, digest)
        with self.assertRaisesRegex(ValueError, "different arm"):
            verify(*record(second, "right"), second, digest)

    def test_public_forecast_references_preserve_the_originals(self):
        replay = self.source["checks"]["replay"]
        revised = {"shoulder": "SHOULDER", "frame_test": "ANNULUS", "buckling": "ANNULUS",
                   "compression_study": "COMPRESSION", "pulse_study": "PULSE"}
        for name, forecast in revised.items():
            saved = receipt(name)
            tracked = forecast+"_FORECAST.md"
            original = saved["inputs"][tracked]
            current = sha256((D/tracked).read_bytes()).hexdigest()
            self.assertNotEqual(original, current)
            ref = replay["comparison_reference"](saved)
            self.assertEqual(saved, receipt(name))
            self.assertEqual(ref, {**saved, "inputs": {**saved["inputs"], tracked: current}})
            self.assertEqual(replay["sha"](tracked), current)
            saved["inputs"][tracked] = "0"*64
            with self.assertRaisesRegex(ValueError, "archived forecast"):
                replay["comparison_reference"](saved)

    def test_other_inputs_and_scores_still_have_to_match(self):
        replay = self.source["checks"]["replay"]
        reference = replay["comparison_reference"](receipt("shoulder"))
        for key in reference["inputs"]:
            other = {**reference, "inputs": {**reference["inputs"], key: "0"*64}}
            with self.assertRaisesRegex(ValueError, "inputs"):
                replay["compare"](other, reference)
        other = replay["comparison_reference"](receipt("shoulder"))
        score = other["Q29"]["score"]
        score["peak"] = not score["peak"]
        with self.assertRaisesRegex(ValueError, "score"):
            replay["compare"](other, reference)
        with self.assertRaisesRegex(ValueError, "malformed"):
            replay["comparison_reference"]({"inputs": []})


class PassiveRing(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.b = model("buckling")
        cls.r = cls.b["m"]

    def test_linear_limit_and_free_turn(self):
        for ratio in (.16, .32, .50, .75):
            row = self.r["curve"](1., ratio, True)
            # u(R) = a R + b/R with the outer edge fixed.
            expected = -2.*(1.+3.*ratio**2)/(1.-ratio**2)
            self.assertAlmostEqual(row["derivative"][0], expected, places=8)
            self.assertAlmostEqual(row["radial"][0], 0.)
        turn = 4.**(1./6.)
        free = self.r["curve"]([1.25, turn, 1.26], 0.)
        self.assertGreater(free["v_slope"][0], 0.)
        self.assertAlmostEqual(free["v_slope"][1], 0.)
        self.assertLess(free["v_slope"][2], 0.)
        self.assertTrue((free["q_slope"] > 0.).all())

    def test_boundary_work_by_energy_differences(self):
        step = 1.e-5
        for stretch in (1.04, 1.121, 1.19):
            energies = [self.r["finite_elements"](stretch+i*step, 512)["energy"] for i in (-1, 1)]
            pull = -self.r["shoot"](stretch, fine=True)[0][0]
            self.assertAlmostEqual((energies[1]-energies[0])/(2.*step), pull, delta=1.e-5)

    def test_independent_integral_and_plate_refinement(self):
        b, a, d = self.b, 1.121, 66.e-6
        length = b["T"]-a
        # Integrate with s in [0,1], f = 16 s² (1-s)², without the modal differentiation.
        def integrand(s):
            y = a+s*length
            slope = 32.*s*(1.-s)*(1.-2.*s)/length
            curvature = 32.*(1.-6.*s+6.*s*s)/length**2
            return length*(y*curvature**2+curvature*slope+slope**2/y)
        nominal = quad(integrand, 0., 1.)[0]*(d/.004)**2/3.
        B, N, T, K = b["blocks"](b["profile"](a, 256), d, 64)
        self.assertAlmostEqual(nominal, B[0, 0], places=11)
        self.assertLess(B[0, 0]+N[0, 0], 0.)
        self.assertGreater(-N[0, 0]/nominal, 160.)
        g = receipt("frame_test")["Q209"]["rows"][2]["ring_G_kPa"]*1000.
        saved = receipt("buckling")["Q213"]["supports"][-1]
        for key, weight, scale in (("tension_N_m", T, g*d), ("foundation_N_m3", K, g*d/.004**2)):
            value = b["quotient"](-N-B, weight, 64)*scale
            self.assertAlmostEqual(value/saved[key], 1., delta=.01)

    def test_sign_brackets_and_prestretch(self):
        b = self.b
        for a, sign in [(1.0006, -1), (1.00061, 1)]:
            B, N, _, _ = b["blocks"](b["profile"](a), b["DEPTH"], 12)
            self.assertGreater(sign*(b["quotient"](-N, B, 12)-1.), 0.)
        pre = receipt("buckling")["Q214"]["rows"][2]["pre"]
        for delta in (-.0001, .0001):
            self.assertGreater(delta*b["stretched"](1.121, pre+delta)[0], 0.)
        with self.assertRaises(ValueError):
            self.r["shoot"](1.1, ratio=.85)
        with self.assertRaises(ValueError):
            b["profile"](1.3)


def residual_slope(x):
    """Integrate the assumed tensile tangents in Pa by trapezoids."""
    ax = [1., 1.1, 1.5, 2.]
    ay = [15000., 19000., 20000., 21000.]
    sections = [a for a in ax if a < x]+[x]
    return float(np.trapezoid(np.interp(sections, ax, ay), sections)-5000.*(x-x**-2))


def vertices(group):
    """Enumerate the box sliced by one plane. Derive stress from the allocated slopes."""
    cuts = np.array(group.cuts)
    widths = np.diff([residual_slope(x) for x in cuts])

    def pressure(c, shares):
        a, b = 1./sqrt(c), 1./(c*c)
        def vprime(t):
            return sum(v for s, v in zip(cuts[1:], shares, strict=True) if s <= t+1.e-12)
        return (5000.*(c**-2-c)+a**3*(residual_slope(a)-vprime(a))+vprime(b)*b/c)
    end = 1./1.121**2
    target = 8.8542e-12*3.02*(1000./66.e-6)**2/end**3
    for free in range(len(widths)):
        rest = [j for j in range(len(widths)) if j != free]
        for edges in product((0, 1), repeat=len(rest)):
            allocation = np.zeros_like(widths)
            allocation[rest] = widths[rest]*edges
            low = pressure(end, allocation)
            allocation[free] = widths[free]
            high = pressure(end, allocation)
            if low <= target <= high:
                allocation[free] *= (target-low)/(high-low)
                yield [pressure(c, allocation) for c in group.ratios]


class Compression(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.m = model("compression")
        cls.p = model("compression_pulse")

    def test_instability_at_fixed_volume(self):
        fit = receipt("frame_test")["Q211"]["fit"]
        a, b = 1.121, fit["coefficient"]
        def w(gamma):
            f = np.diag([a, a, a**-2])
            f[0, 1] = a*gamma
            C = f.T@f
            i1 = np.trace(C)
            i2 = .5*(i1**2-np.trace(C@C))
            return .5*(i1-3.)+b*max(i2-i1, 0.)**2
        self.assertGreater(fit["min_voltage_slope"], 0.)
        self.assertLess(w(.001), w(0.))
        self.assertLess(w(-.001), w(0.))
        for law in self.p["cases"]().values():
            flat = np.diag([a, a, a**-2])
            sheared = flat.copy()
            sheared[0, 1] = -.001*a
            self.assertGreater(law.energy(sheared), law.energy(flat))

    def test_tension_compression_and_rebound(self):
        law = self.m["Law"]((1., 1.078, 1.32, 1.62), (.08, .93, .21))
        stress = self.p["resistance"](law)
        for x in (1.0005, 1.06, 1.078, 1.42, 1.87):
            t = np.diag([x, 1./sqrt(x), 1./sqrt(x)])
            def w(z):
                return law.energy(np.diag([1./sqrt(z), z, 1./sqrt(z)]))
            self.assertAlmostEqual(w(x), law.energy(t), places=8)
            self.assertAlmostEqual(-stress(x), 5000.*(x-x**-2)+residual_slope(x), places=7)
            self.assertAlmostEqual(-stress(x), (w(x+1.e-6)-w(x-1.e-6))/2.e-6, delta=.002)
        for c in (.8123, .873, .957):
            self.assertAlmostEqual(stress(c), law.compression(c), places=7)

    def test_all_vertices_and_joint_decision(self):
        verdict = self.m["verdict"]
        for n, decision in ((200, "mixed"), (221, "all"), (141, "none")):
            group = self.m["Support"](n)
            results = np.array(list(vertices(group)))
            self.assertGreater(len(results), 1)
            row = group.thresholds()
            np.testing.assert_allclose(np.stack([results.min(axis=0), results.max(axis=0)], axis=1),
                                       row["resistance_Pa"], atol=1.e-6, rtol=0.)
            self.assertEqual(decision, verdict(row, 8 if n == 141 else 11))
        self.assertEqual(4620, sum(receipt("compression_study")["Q218"]["census"].values()))

    def test_direct_target_and_incompatible_reading(self):
        support = self.m["Support"]
        group = support(200)
        touch = group.ratios[0]
        cap = self.m["S"]*touch-group.demand[0]/11.
        for offset, label in ((0., "mixed"), (-101., "all"), (101., "none")):
            data = [(touch, cap+offset-100., cap+offset+100.)]
            self.assertEqual(self.m["verdict"](support(200, data).thresholds(), 11), label)
        for readings in [[(1., 1., 5.)], [(.96, 500., 650.), (.96, 700., 900.)],
                         [(.94, 1350., 1200.)], [(.975, float("nan"), 2.)]]:
            with self.assertRaises(ValueError):
                support(200, readings).thresholds()

    def test_invalid_geometry_and_law(self):
        for n in (129, 200.5, 361, True):
            with self.assertRaises(ValueError):
                self.m["Support"](n)
        for shares in [(1.2,), (float("nan"),), ()]:
            with self.assertRaises(ValueError):
                self.m["Law"]((1., 1.2), shares)
        law = self.p["cases"]()["constant"]
        with self.assertRaises(ValueError):
            law.compression(.7)
        with self.assertRaises(ValueError):
            law.energy(np.diag([1., 1., .9]))


class CompressionQuery(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cli = model("compression_query")

    def command(self, args, refused=False):
        out, error = StringIO(), StringIO()
        with redirect_stdout(out), redirect_stderr(error):
            code = self.cli["main"](args.split())
        self.assertEqual(code, 2 if refused else 0)
        self.assertEqual((out if refused else error).getvalue(), "")
        result = json.loads((error if refused else out).getvalue())
        self.assertEqual(result["status"], "Refused" if refused else "Estimated")
        self.assertFalse(result["admitted"])
        self.assertEqual(result["grants"], [])
        self.assertTrue(result["next"])
        if refused:
            self.assertEqual(result["code"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertNotIn("joint", result)
        return result

    def test_intervals_and_shared_allocations(self):
        row = self.command("")
        self.assertEqual(row["joint"], "mixed")
        self.assertAlmostEqual(row["targets"]["touch"]["ceiling_Pa"], 4684.48, delta=.001)
        for args, result in [("--bound touch 3500 3800", "all"), ("--bound touch 5400 5650", "none"),
                             ("--bound 5 1100 1300", "mixed"), ("--layers 221", "all"),
                             ("--layers 221 --gap-um 120", "mixed"), ("--layers 141 --units 8", "none")]:
            self.assertEqual(self.command(args)["joint"], result, args)
        both = self.command("--bound touch 3500 3800 --bound grip 810 830")
        self.assertEqual(both["joint"], "all")
        self.assertEqual(len(both["bounds"]), 2)

    def test_refuse_empty_constraint_set_and_missing_fields(self):
        for args in ["--bound touch 4700", "--bound 0 4700 4800", "--bound touch nan 4000",
                     "--gap-um inf", "--units 0", "--layers 200.5", "--bound 30 0 15000",
                     "--bound touch 3500 3900 --bound touch 4100 4300"]:
            self.command(args, refused=True)


def fixed_step_pair(split, two, pairs=1, gap_m=.0001):
    """Independent classical RK4 with no event finder or calls to the pad force implementation."""
    volume = .01*2.65626e-9/(3.*8.8542e-12*667.**2)*11
    height = 221.*66.e-6
    mass = .009+1000.*volume/3.
    pressure = 8.8542e-12*3.02*(1000./66.e-6)**2
    modes = [(1./(200.*pi), 4500.*101./22.), (1./(2.*pi), 4500.*101./220.)] if two else [(1./(20.*pi), 4500.)]

    def p(x):
        tensile = (15000.*(x-1.)+20000.*(x-1.)**2-18750.*max(0., x-1.1)**2
                   -250.*max(0., x-1.5)**2-1000.*max(0., x-2.)**2)
        return tensile-5000.*(x-x**-2)

    def rhs(time, state, level):
        # Store branch stress, not relaxed strain. Integrate directly in the time domain.
        x, v, y, w = state[:4]
        c = 1.-x/height
        stress = 5000.*(c**-2-c)
        if c > 1.:
            stress -= p(c)
        else:
            stress += (1.-split)*p(1./sqrt(c))/c**1.5+split*p(c**-2)/c**3
        charge = level*max(0., min(time/.02, 1., (.045-time)/.02))
        force = volume/height*(pressure*c*charge**2-stress-sum(state[4:]))
        contact = 5.*max(0., (x-y-gap_m)/.00025)**1.5
        return (v, (force-3.*v-contact)/mass, w, (contact-829.23123*y-.1*w)/.001,
                *(k*v/height-s/tau for (tau, k), s in zip(modes, state[4:], strict=True)))

    z = (0.,)*(4+len(modes))
    dt = 1.e-5
    for level in (.75, 1.)*pairs:
        peak, minimum, hits = 0., 1., 0
        last = gap_m+z[2]-z[0]
        for i in range(10000):
            t = i*dt
            def shift(derivative, interval):
                return tuple(x+interval*d for x, d in zip(z, derivative, strict=True))
            a = rhs(t, z, level)
            b = rhs(t+.5*dt, shift(a, .5*dt), level)
            c = rhs(t+.5*dt, shift(b, .5*dt), level)
            d = rhs(t+dt, shift(c, dt), level)
            z = shift(((s+2.*u+2.*v+r)/6. for s, u, v, r in zip(a, b, c, d, strict=True)), dt)
            gap = gap_m+z[2]-z[0]
            hits += int(gap < 0. <= last)
            last = gap
            peak = max(z[2], peak)
            if i >= 4499:
                minimum = min(gap, minimum)
        yield peak*1000., minimum*1.e6, hits


class RecoveryRematch(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.m = model("rematch")

    def test_ten_ms_return_on_every_common_grid_knot(self):
        step = self.m["STEP_MS"]
        self.assertEqual(step, .02)
        for end in range(2000, 4001):
            levels = [(22., (end-500)*step, end*step), (41., 30., 60.)]
            drive = self.m["command"](levels)
            self.assertEqual(drive(.085), (0., 0.))
            levels[0] = (22., (end-499)*step, end*step)
            with self.assertRaises(ValueError):
                self.m["command"](levels)
        with self.assertRaises(ValueError):
            self.m["command"]([(22., 54.01, 64.02), (41., 30., 60.)])

    def test_half_tick_projection_preserves_a_full_return(self):
        # Clipping the rise before rounding the knots independently can leave
        # just 499 ticks at the next representable value above 41.01 ms.
        end = np.nextafter(41.01, 42.)
        levels = np.array([[22., end-10., end], [41., 76., 84.]])
        self.m["snap_times"](levels)
        np.testing.assert_array_equal(levels, [[22., 31., 41.], [41., 70., 80.]])
        self.assertEqual(self.m["command"](levels)(.09), (0., 0.))

    def test_original_pulse_and_asymmetric_edge_derivatives(self):
        voltages = receipt("match")["Q59"]["soft_firm_V"]
        drive = self.m["command"]([(v, 30., 60.) for v in voltages])
        original = self.m["zero"]["pulse"](*(v/50. for v in voltages))
        for t in np.linspace(0., .8, 801):
            np.testing.assert_allclose(drive(t), original(t), rtol=1.e-10, atol=.0001)
        changed = self.m["command"]([(22., 23.12, 57.74), (41., 23.66, 56.24)])
        for t in (.012, .051, .112, .145):
            delta = 1.e-7
            numeric = (changed(t+delta)[0]-changed(t-delta)[0])/(2*delta)
            self.assertAlmostEqual(changed(t)[1]/numeric, 1., places=7)
        for t in (.06, .16, .6, .75, .8):
            self.assertEqual(changed(t), (0., 0.))
        with self.assertRaises(ValueError):
            self.m["command"]([(22., 23.11, 57.74), (41., 23.66, 56.24)])

    def test_full_contact_history_even_when_peak_and_duration_are_unchanged(self):
        ordinary = receipt("ordinary_pad")["Q58"]["groups"]["high_root"][2]
        second = receipt("ordinary_pad")["Q58"]["groups"]["high_root"][2]
        row = second["states"][2]
        for key in ("entries_ms", "departures_ms"):
            row[key][0] += .25
        errors = self.m["offsets"](second, ordinary)
        np.testing.assert_allclose(errors[2], [0., .25, .25, 0.], atol=1.e-12)
        grid = dict(ordinary=ordinary, polar=second, errors=errors)
        self.assertEqual(self.m["mismatch"](grid), "contact timing mismatch")
        row["entries_ms"].append(82.)
        row["departures_ms"].append(84.)
        self.assertIsNone(self.m["offsets"](second, ordinary))
        self.assertIsNone(self.m["recovery"](dict(grid, errors=None), grid)[0])

    def test_q58_ledger_detects_double_counted_transfer(self):
        ordinary = receipt("ordinary_pad")["Q58"]["groups"]["high_root"][2]
        port = receipt("power_loss")["Q60"]["cases"][0]["normal"]
        out = self.m["ledger"](ordinary, port)
        self.assertLess(abs(out["residual_W"]), 1.e-5)
        self.assertEqual([s["cycle"] for s in out["slots"]], [2, 3, 4, 5])
        for slot, reported in zip(out["slots"], ordinary["states"], strict=True):
            self.assertEqual(slot, {k: reported[k] for k in slot})
        with self.assertRaises(ValueError):
            self.m["ledger"](ordinary, dict(port, gross_W=port["gross_W"]+ordinary["load_W"]))

    def test_crossing_requires_both_grids_and_clean_idle(self):
        ordinary = receipt("ordinary_pad")["Q58"]["groups"]["high_root"][2]
        past = receipt("power_loss")["Q60"]["cases"][0]
        # Analytical control with the two published power ledgers and exactly equal motions.
        b = dict(past["normal"], strict=ordinary["strict"], idle=ordinary["idle"])
        grid = dict(ordinary=b, polar=past["polar"], errors=self.m["offsets"](ordinary, ordinary))
        cuts, reason = self.m["recovery"](grid, grid)
        self.assertIsNone(reason)
        self.assertAlmostEqual(cuts[0], past["crossover"])
        for changed in (dict(b, idle=False), dict(b, strict=False), dict(b, gross_W=b["gross_W"]+.00002)):
            self.assertIsNone(self.m["recovery"](grid, dict(grid, ordinary=changed))[0])

    def test_rejects_out_of_grid_conductivity(self):
        out, err = StringIO(), StringIO()
        with redirect_stderr(err), redirect_stdout(out):
            self.assertEqual(self.m["main"](["--sigma", "nan"]), 2)
        self.assertEqual(out.getvalue(), "")
        self.assertEqual(json.loads(err.getvalue())["status"], "Refused")


class Pulse(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.p = model("compression_pulse")
        cls.data = receipt("pulse_study")

    def test_identical_10hz_and_separable_20hz(self):
        for k in (1500, 4500, 12000, 30000):
            for kind in ("one", "two"):
                modes = self.p["modes"](kind, k)
                at10 = self.p["moduli"](modes, 10)
                self.assertEqual([Fraction(15000)+Fraction(k, 2), Fraction(k, 2)], at10)
                for hz in (1, 5, 10, 20, 100):
                    z = 15000.+sum(float(m)*(1j*hz*float(w))/(10.+1j*hz*float(w)) for w, m in modes)
                    a, b = self.p["moduli"](modes, hz)
                    self.assertAlmostEqual(z.real, float(a), places=8)
                    self.assertAlmostEqual(z.imag, float(b), places=8)
            self.assertTrue(all(row["rows"][3]["disjoint"] for row in self.data["Q222"]["frequencies"]))

    def test_two_spectra_independent_integration(self):
        share = receipt("compression_study")["Q216"]["constant_share"]
        for two, result in enumerate(self.data["Q220"]["pairs"][1]):
            self.assertEqual(result["meets"], bool(two))
            self.assertGreater(result["slots"][1]["peak_mm"], 1.5)
            for (travel, gap, count), slot in zip(fixed_step_pair(share, two), result["slots"], strict=True):
                self.assertAlmostEqual(travel, slot["peak_mm"], delta=.002)
                self.assertAlmostEqual(gap, slot["clearance_um"], delta=2.)
                self.assertEqual(count, slot["contacts"])
                self.assertEqual(gap > 0., bool(two))

    def test_twelve_slots_and_approach_bounce(self):
        share = receipt("compression_study")["Q216"]["constant_share"]
        data = receipt("train_study")
        trace = data["Q223"]["cases"][2]
        self.assertEqual(trace["pairs"], [True, False, False, False, False, False])
        for (peak, gap, count), slot in zip(fixed_step_pair(share, True, 6), trace["slots"], strict=True):
            self.assertAlmostEqual(peak, slot["peak_mm"], delta=1.e-5)
            self.assertAlmostEqual(gap, slot["clearance_um"], delta=.01)
            self.assertEqual(count, slot["contacts"])
            self.assertEqual(gap > 0., slot["clean"])
        wide = data["Q224"]["rows"][-1]
        self.assertFalse(wide["passes"])
        self.assertGreater(wide["clearance_um"], 10.)
        for result in wide["cases"]:
            for s in result["slots"]:
                self.assertEqual(len(s["hits_ms"]), 2)
                self.assertLess(s["hits_ms"][-1], 20.)
        for _, gap, count in fixed_step_pair(share, True, gap_m=.0002):
            self.assertEqual(count, 2)
            self.assertGreater(gap, 0.)

    def test_bracket_each_static_gap_threshold(self):
        m, data = self.p["m"], receipt("train_study")["Q225"]
        for name in ("constant", "all_splits"):
            for i, record in enumerate(data[name]):
                self.assertFalse(record["censored"])
                _, k, required = m["TASKS"][i]
                for delta in (-.01, .01):
                    gap = (record["limit_um"]+delta)/1.e6
                    law = (self.p["cases"]()["constant"] if name == "constant"
                           else m["Support"](221, gap=gap).extreme(i, True)[1])
                    achieved = m["equilibrium"](law, 221, 11, k, gap)
                    self.assertGreater((required-achieved)*delta, 0.)
        for args in (dict(gap_m=-.001), dict(pairs=7), dict(pairs=True)):
            with self.assertRaises(ValueError):
                self.p["run"](None, 221, 11, **args)

    def test_ledger_boundary_and_retained_contact(self):
        for pair in self.data["Q220"]["pairs"]:
            for row in pair:
                net = row["gross_mJ"]-row["returned_mJ"]
                accounted = sum(row[k+"_mJ"] for k in ("pad", "internal", "load", "stored"))
                self.assertAlmostEqual(net, accounted, delta=1.e-5)
                self.assertAlmostEqual(row["source95_mJ"], net+.05*row["returned_mJ"], delta=1.e-7)
                self.assertGreater(row["internal_mJ"], 0.)
                self.assertLess(row["error_J"], 1.e-7)
                self.assertLess(row["change_mm"], .002)
                self.assertEqual(row["slots"][0]["end_gap_um"], row["slots"][1]["start_gap_um"])
                self.assertEqual(len(row["samples_mm_um"]), 401)
        end = self.data["Q220"]["pairs"][-1][0]["slots"][1]
        self.assertLess(end["end_gap_um"], 0.)
        self.assertFalse(end["clean"])
        count = self.p["contacts"]
        self.assertEqual(count(-.01, .01, [20.], [10., 30.]), 2)
        self.assertEqual(count(-.01, -.01, [], []), 1)
        for args in ((.01, -.01, [], []), (.01, .01, [10., 20.], [30., 40.]), (.01, 0., [], [])):
            with self.assertRaises(ValueError):
                count(*args)

    def test_bad_spectrum_and_disagreeing_resolution(self):
        for example in (("unknown", 42), ("two", True), ("two", -1), ("one", 0), ("elastic", 1)):
            with self.assertRaises(ValueError):
                self.p["modes"](*example)
        with self.assertRaises(ValueError):
            self.p["run"](None, 141, 8, [(1., -100.)])
        with self.assertRaises(ValueError):
            self.p["run"](None, 141, 8, moving=1.1)
        x, y = self.data["Q220"]["pairs"][1]
        with self.assertRaises(ValueError):
            self.p["compare"](x, y)


def envelope_program(rows, speed, error, cutoff):
    """Independent LP on all sample heights plus a variable time and height in each rest interval."""
    times = sorted({cutoff, *(p[0] for p in rows)})
    size = len(times)
    limits = {t: (value-error, value+error) for t, value in rows}
    bounds = [limits.get(t, (None, None)) for t in times]+[(None, None)]*2
    eye = np.eye(size+2)
    z, time = eye[-2:]
    constraints = []
    for i in range(1, size):
        for sign in (-1., 1.):
            constraints.append((sign*(eye[i]-eye[i-1]), speed*(times[i]-times[i-1])))

    def solve(cost, extra):
        lhs, rhs = zip(*(constraints+extra))
        with warnings.catch_warnings():
            warnings.filterwarnings("ignore", message=r"Unrecognized options detected: .*threads.*",
                                    category=OptimizeWarning)
            result = linprog(cost, A_ub=lhs, b_ub=rhs, bounds=bounds, method="highs", options={"threads": 1})
        if not result.success:
            raise AssertionError(result.message)
        return result.x[-2]
    start = times.index(cutoff)
    highest = solve(-z, [(z-eye[i], 0.) for i in range(start, size)])
    lowest = []
    for i in range(start, size-1):
        extra = [(time, times[i+1]), (-time, -times[i])]
        for sign in (-1., 1.):
            extra.extend([(sign*(eye[i]-z)-speed*time, -speed*times[i]),
                          (sign*(eye[i+1]-z)+speed*time, speed*times[i+1])])
        lowest.append(solve(z, extra))
    return [min(lowest), highest]


class GapTrace(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.window = model("release_window")

    def test_between_sample_dip_and_an_unsampled_cutoff(self):
        fn = self.window["minimum"]
        rows = [[0, 1], [3, 1], [6, 1]]
        missed = fn(rows, 1, 0, 3)
        self.assertEqual(missed["rest_minimum_nm"], [-.5, 1])
        self.assertEqual(missed["worst_time_us"], "9/2")
        self.assertEqual(missed["rest"], "unresolved")
        self.assertEqual(fn(rows, 1, 0, 5)["rest_minimum_nm"], [0., 1])
        self.assertEqual(fn(rows, 0, 0, 2)["rest"], "clear")
        self.assertEqual(fn(rows, 0, 1, 3)["rest"], "unresolved")
        self.assertEqual(fn([[0, 0], [8, 0]], 0, 0, 3)["rest"], "nonpositive")

    def test_cross_check_with_variable_time_optimization(self):
        for rows, v, err, t0 in [
            ([[0, 5], [3, 5], [10, 8]], 3, 1, 2),
            ([[0, -7], [2, -1], [5, 2], [6, 6]], 2, 2, 2),
            ([[0, -1], [4, -4], [7, 1], [10, -2]], 2, 1, 3),
            ([[0, 9], [5, 6], [7, 6]], 0, 2, 4),
            ([[0, 10], [7, 8], [11, 14]], 1, 3, 10),
        ]:
            answer = self.window["minimum"](rows, v, err, t0)
            np.testing.assert_allclose(answer["rest_minimum_nm"], envelope_program(rows, v, err, t0),
                                       rtol=0., atol=1.e-8)

    def test_sampled_data_and_event_finder_are_different_questions(self):
        results = receipt("pulse_study")["Q220"]["pairs"][1]
        for row, count, state in zip(results, [4, 1], ["nonpositive", "unresolved"], strict=True):
            record = self.window["example"](row["spectrum"])
            result = self.window["analyze"](json.dumps(record).encode())
            self.assertEqual((result["status"], result["admitted"], result["grants"]), ("Estimated", False, []))
            self.assertEqual(result["nominal_error_nm"], 1500)
            self.assertEqual(result["contacts_at_least"], count)
            self.assertEqual(result["rest"], state)
            low, high = result["rest_minimum_nm"]
            local = 1000.*row["slots"][1]["clearance_um"]
            self.assertLessEqual(low, local)
            self.assertGreaterEqual(high, local)
        self.assertEqual(result["worst_interval_us"], [45000, 45500])
        self.assertGreater(min(gap for t, gap in record["samples"] if t >= 45000), 1500)
        self.assertLess(low, 0.)

    def test_inconsistent_and_malformed_observations(self):
        doc = self.window["example"]("two")
        for change in (dict(speed_mm_s=0), dict(time_error_us=True), dict(positive_gap="contact"),
                       dict(uncertainty_source=""), dict(samples=[[0, 5], [0, 4]]),
                       dict(samples=[[0, 0], [2000, 0]]), dict(gap_error_nm=-1), dict(extra=1)):
            with self.assertRaises(self.window["Refused"]) as exc:
                self.window["analyze"](json.dumps({**doc, **change}).encode())
            refused = exc.exception.result
            self.assertTrue(refused["code"].startswith("FCHEM-"))
            self.assertTrue(refused["next"])
            self.assertFalse(refused["admitted"])
            self.assertEqual(refused["grants"], [])
        with self.assertRaises(self.window["Refused"]):
            self.window["analyze"](b'{"schema":1,"schema":2}')


if __name__ == "__main__":
    unittest.main()
