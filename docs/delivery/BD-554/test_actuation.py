"""Independent limits, adverse records and cross-checks for the quiet-muscles study."""
from itertools import product
import json
import math
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

D = Path(__file__).resolve().parent / "actuation"
replay = runpy.run_path(str(D/"replay.py"))
model = replay["model"]

import numpy as np
from scipy.linalg import expm
from scipy.special import softmax


def data(filename):
    return json.loads((D/filename).read_bytes())


class Trace(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.module = model("cycle")
        cls.raw = (D/"synthetic_cycle.json").read_bytes()

    def refusal(self, raw, code):
        with self.assertRaises(self.module["Refused"]) as err:
            self.module["analyze"](raw)
        result = err.exception.result
        self.assertFalse(result["admitted"])
        self.assertEqual([], result["grants"])
        self.assertEqual(self.module[code], result["code"])
        self.assertTrue(result["next"])

    def test_linear_crossings(self):
        split = self.module["split"]
        # (t-1/4)(t-3/4) has negative area 1/48 on [1/4,3/4] and net 1/48.
        delivered, returned = split(-.25, -.75, .75, .25, 1.)
        self.assertAlmostEqual(delivered, 1/24, places=13)
        self.assertAlmostEqual(returned, 1/48, places=13)
        self.assertEqual((0., 0.), split(0., -10., 0., 10., 2.))

    def test_energy_and_separate_ports(self):
        r = self.module["analyze"](self.raw)
        self.assertEqual((r["status"], r["grants"], r["admitted"]), ("Estimated", [], False))
        self.assertAlmostEqual(r["net_mechanical_J"], (1.-.2)*.001)
        self.assertAlmostEqual(r["returned_J"], .0008+.00005)
        self.assertAlmostEqual(r["gross_J"], .002+.00005)
        self.assertAlmostEqual(r["source_J"], .0012+.05*.00085)
        self.assertAlmostEqual(r["residual_J"], .0004)
        self.assertEqual(r["release_transitions"], 1)
        self.assertTrue(r["positive_beyond_storage"])
        doc = json.loads(self.raw)
        doc["absolute_bounds"]["unresolved_storage_J"] = .001
        self.assertFalse(self.module["analyze"](json.dumps(doc).encode())["positive_beyond_storage"])

    def test_provenance_and_format_refusals(self):
        self.refusal(b'{"extra":0,"extra":1}', "CONVENTION")
        self.refusal(b'\x80', "CONVENTION")
        self.refusal(b"x"*(self.module["LIMIT"]+1), "BUDGET")
        for key, value, code in [("uncertainty_source", "", "UNCERTAIN"), ("recovery", True, "BOX"),
                                 ("positive_current", "out", "CONVENTION"), ("recovery", 1.1, "BOX")]:
            doc = json.loads(self.raw)
            doc[key] = value
            self.refusal(json.dumps(doc).encode(), code)
        doc = json.loads(self.raw)
        doc["source"] = "external"
        doc["absolute_bounds"]["current_A"] = 0.
        self.refusal(json.dumps(doc).encode(), "UNCERTAIN")
        del doc["absolute_bounds"]["current_A"]
        self.refusal(json.dumps(doc).encode(), "UNCERTAIN")

    def test_unreturned_or_impossible_cycle(self):
        for index, column, new, code in [(-1, -1, 1, "EXTRACT"), (-1, 3, 299., "EXTRACT"),
                                         (2, 0, .01, "CONVENTION"), (1, 1, math.nan, "CONVENTION"),
                                         (2, 2, -1., "BOX"), (3, 2, True, "CONVENTION")]:
            doc = json.loads(self.raw)
            doc["samples"][index][column] = new
            self.refusal(json.dumps(doc).encode(), code)
        doc = json.loads(self.raw)
        for row in doc["samples"]:
            row[5] = row[7] = 0.
        self.refusal(json.dumps(doc).encode(), "EXTRACT")

    def test_cli(self):
        for name, code in [("synthetic_cycle.json", 0), ("phase.json", 2)]:
            proc = subprocess.run([sys.executable, "-IB", "-Werror", D/"cycle.py", D/name],
                                  capture_output=True, timeout=30)
            self.assertEqual(proc.returncode, code, proc.stderr)
            self.assertEqual(json.loads(proc.stdout)["status"], "Refused" if code else "Estimated")


class Chemistry(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rotors, cls.relax, cls.packing = replay["linked"]()
        cls.main = cls.packing["records"][0]
        cls.pair = next(p for p in cls.main["pairs"] if p["axis"] == "v" and p["spacing_A"] == 10.)

    def test_digest_rosters_and_authority(self):
        for saved in ("results.json", "challenge.json"):
            result = replay["envelope"](saved)
            for file, digest in result["inputs"].items():
                self.assertEqual(digest, replay["sha"](file), file)
        for now, saved in [([1], [True]), ({"a": 2}, {}), ([], [1]), (float("nan"), 0.)]:
            with self.assertRaises(ValueError):
                replay["compare"](now, saved)

    def test_dimer_controls(self):
        study = model("dimers")["study"]
        raw, ids = [(D/name).read_bytes() for name in ("dimers.jsonl", "identities.json")]
        r = study(raw, ids)
        self.assertLess(r["audit"]["neutral_slide_eA"], 1.e-13)
        self.assertLess(r["audit"]["direct_delta_D"], .001)
        self.assertEqual(r["primary"]["combined_crossings"], 1)
        self.assertEqual(r["diffuse"]["combined_crossings"], 0)
        for broken in [(raw, ids+b" "), (raw.split(b"\n", 1)[0], ids)]:
            with self.assertRaises(ValueError):
                study(*broken)

    def test_marker_and_symmetry_controls(self):
        pick = model("pickup")
        r = self.rotors["records"][4]
        fwd = pick["project"](r, angle=45.)["free"]
        rev = pick["project"](r, angle=-45.)["free"]
        self.assertGreater(fwd, .007)
        self.assertAlmostEqual(fwd, -rev, places=10)
        self.assertAlmostEqual(pick["project"](r, angle=0.)["free"], 0., places=10)
        self.assertEqual(pick["project"](r, on_axis=True)["free"], 0.)
        self.assertLess(abs(pick["project"](self.rotors["records"][5])["free"]), .001)
        broken = json.loads(json.dumps(self.relax["records"][0]))
        for t in broken["points"][1]["trials"]:
            t["converged"] = False
        with self.assertRaises(ValueError):
            pick["profile"](broken)

    def test_electronic_receipts(self):
        raw = (D/"electronic.jsonl").read_bytes()
        screen = model("challenge")["electronic"]
        r = screen(raw, self.relax)
        head, ref, flat, *_ = [json.loads(line) for line in raw.splitlines()]
        self.assertAlmostEqual(r["contrast"][ref["name"]]["RHF_D"], abs(ref["dipole_D"][2])*math.sqrt(2))
        expected = ((flat["Eh"]+flat["corr_Eh"])-(ref["Eh"]+ref["corr_Eh"]))*head["hartree_kJ_mol"]
        self.assertAlmostEqual(r["endpoints"][0]["MP2_kJ_mol"], expected, places=8)
        with self.assertRaises(ValueError):
            screen(raw.replace(b'"admitted":false', b'"admitted":true'), self.relax)

    def test_oriented_pairs_against_enumeration(self):
        u = np.array([.2, -.1, .7])
        pair = np.array([[.1, -.7, 1.], [.25, .55, -.6], [-2., .3, .1]])
        for n in (1, 2, 4):
            states = np.array(list(product(range(len(u)), repeat=n)))
            logw = -u[states].sum(axis=1)-pair[states[:, :-1], states[:, 1:]].sum(axis=1)
            z, prob, bonds = model("rows")["distribution"](u, pair, n)
            self.assertAlmostEqual(math.log(np.exp(logw).sum()), z, places=12)
            weights = softmax(logw)
            for i in range(n):
                p = np.bincount(states[:, i], weights)
                np.testing.assert_allclose(p, prob[i], rtol=1.e-12)
                if i:
                    joint = np.zeros_like(pair)
                    np.add.at(joint, (states[:, i-1], states[:, i]), weights)
                    np.testing.assert_allclose(joint, bonds[i-1], rtol=1.e-12)

    def test_independent_three_equals_one(self):
        cluster = model("cluster")
        x = cluster["response"](self.main, self.pair, mode="none", n=1)
        y = cluster["response"](self.main, self.pair, mode="none", n=3)
        for key in ("static_pm_V", "d_pm_V", "output_J_m3", "net_J_m3"):
            np.testing.assert_allclose(x[key], y[key], rtol=1.e-9)
        with self.assertRaises(ValueError):
            cluster["response"](self.main, self.pair, n=4)

    def test_nonlinear_passive_balance(self):
        periodic = model("periodic")
        linear = periodic["cluster"]["response"](self.main, self.pair)
        refined = periodic["nonlinear"](self.main, self.pair, linear, 8, 49)
        self.assertGreater(refined["min_tension_kPa"], 0)
        self.assertGreater(refined["net_J_m3"], refined["output_J_m3"])
        self.assertAlmostEqual(refined["gross_J_m3"]-refined["returned_J_m3"], refined["net_J_m3"])
        self.assertAlmostEqual(refined["output_J_m3"], data("results.json")["Q11"]["finite_trimer"]["output_J_m3"],
                               places=5)

    def test_volumetric_budget(self):
        m = model("tasks")
        r = m["size"](self.main, self.pair, 3)
        for key in ("pad", "knuckle"):
            t = r[key]
            self.assertAlmostEqual(t["min_cm3"], t["best_length_mm"]*t["best_section_mm2"]/1000)
            self.assertAlmostEqual(t["min_cm3"]*1.e-6*r["capacity_J_m3"], t["force_N"]*t["travel_mm"]*.001/t["eta"])
        self.assertEqual(m["budget"](conversion=.3)["phantom_scale_MPa"], 0.)
        with self.assertRaises(ValueError):
            m["budget"](loading=4.)

    def test_host_nonidentifiability(self):
        m = model("matrix")
        stable, unstable = m["phase_check"](data("phase.json"))
        self.assertGreater(stable["global_min_curvature"], 0.)
        self.assertGreater(unstable["curvature"], 0.)
        self.assertLess(unstable["distance"], 0.)
        soft, stiff = m["shear"]()["fits"]
        self.assertLess(soft["relaxation_60s_Pa"], 500000.)
        self.assertGreater(stiff["relaxation_60s_Pa"], 500000.)


class Mechanics(unittest.TestCase):
    def test_glauber_independent(self):
        m = model("switching")
        for n in (2, 3, 5):
            r = m["cycle"](0., n=n, tau_ms=35.)
            self.assertAlmostEqual(r["periodic_du"], r["static_du"]*math.tanh(50./70.), places=12)
            self.assertAlmostEqual(r["input_kJ_m3"], r["heat_switch_kJ_m3"]+r["reversible_load_kJ_m3"])
            self.assertLess(r["delivered_kJ_m3"], r["reversible_load_kJ_m3"])

    def test_diffusion_matrix_exponential(self):
        m = model("angular")
        u = np.array([.3, 2., .2, -.8, 1.])
        for closed in (False, True):
            eq, step = m["step"](u, .7, .18, 1.7, closed)
            q = np.zeros_like(step)
            for i in range(len(u)-int(not closed)):
                j = (i+1) % len(u)
                jump = u[j]-u[i]
                q[i, j] = jump/math.expm1(jump)
                q[j, i] = -jump/math.expm1(-jump)
            q -= np.diag(q.sum(axis=1))
            np.testing.assert_allclose(expm(q*.18*1.7/.7**2), step, atol=1.e-12)
            np.testing.assert_allclose(eq@step, eq, atol=1.e-12)

    def test_orientation_and_charge(self):
        rods = model("strip")["Rods"]
        for symmetric in (rods(cone=True), rods(forward=.5)):
            self.assertAlmostEqual(symmetric.span(10., 5.), symmetric.span(-10., 5.))
            self.assertEqual(symmetric.slope(), 0.)
        self.assertAlmostEqual(rods().slope(), -rods(forward=0.).slope())
        self.assertGreater(rods().stroke(5., False)["range_mm"], rods().stroke(5., True)["range_mm"])
        with self.assertRaises(ValueError):
            rods(forward=1.1)

    def test_lap_modal_and_spatial(self):
        m = model("hold")
        self.assertEqual(m["modes"](1., 1., 60.)[:2], m["factors"](1.))
        end = m["lap"](1.6, .5, 60.)
        independent = m["finite_check"](256, 256)
        self.assertLess(abs(independent["margin_um"]-end["margin_um"]), .004)
        self.assertLess(abs(independent["edge_MPa"]-end["edge_MPa"]), .0001)
        self.assertGreater(end["margin_um"], 0.)
        self.assertLess(m["lap"](1.6, .5, 70.)["margin_um"], 0.)
        r = m["retention"]()
        self.assertAlmostEqual(math.exp(-2*60./r["min_keep_tau_s"]), .90)
        self.assertAlmostEqual(math.exp(-2*.05/r["max_erase_tau_s"]), .05)

    def test_release_and_detached_energy(self):
        r = model("release")
        source = data("fixture.json")["cases"][2]
        ideal = r["run"](source)
        self.assertEqual(ideal["count"], 10)
        self.assertAlmostEqual(ideal["detached_mJ"], 10*500*r["CONTACT"]*r["TARGET"]**2)
        self.assertLess(abs(ideal["residual_J"]), 1.e-10)
        self.assertEqual(r["run"](source, gap=50.e-6)["count"], 0)
        with self.assertRaises(ValueError):
            r["run"](source, gap=-1.e-6)

    def test_surface_gradient_and_history(self):
        m = model("contact")
        for delta in (-25.e-6, -11.e-6, 3.e-6):
            def surface(x, v):
                return m["surface"](x, v, .5e-6, .5e-6, 20.e-6)
            h = 1.e-10
            gradient = (surface(delta+h, 0)[1]-surface(delta-h, 0)[1])/(2*h)
            self.assertAlmostEqual(surface(delta, 0)[0], gradient, places=8)
            self.assertGreaterEqual(surface(delta, -.02)[2], 0.)
            self.assertEqual(surface(delta, .02)[2], 0.)
        trap = model("trap")
        self.assertEqual(trap["classify"](m["pulses"](1.))["outcome"], "trapped")
        self.assertEqual(trap["classify"](m["pulses"](1., loss_uJ=0.))["outcome"], "excluded")
        threshold = trap["wells"](.5, 20.)["critical_uJ"]
        with self.assertRaises(ValueError):
            trap["wells"](threshold, 20.)

    def test_optical_cancellation_has_conditions(self):
        witness = model("contact")["witness"]
        self.assertGreater(abs(witness()["single_error_N"]), 15.)
        self.assertAlmostEqual(witness()["paired_error_N"], 0.)
        self.assertTrue(witness(split=.5)["phase_unresolved"])
        self.assertGreater(abs(witness(swelling_um=.25)["paired_error_N"]), 5.)


class SignedMotion(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.anchor = model("anchor")
        cls.record = cls.anchor["load"]()["N2-45"]
        cls.grid = cls.record["grids"][0]

    def test_chord_covariance_against_oriented_reweighting(self):
        from scipy.constants import Boltzmann
        for h in (0., 3., -3.):
            _, energy, strain, moment = self.anchor["coordinates"](self.grid, h)
            def extension(field):
                return strain@softmax(-energy+field*moment/(298.15*Boltzmann))
            fd = 1.e12*(extension(10000.)-extension(-10000.))/20000.
            r = self.anchor["case"](self.record, h)
            self.assertAlmostEqual(fd, r["zero_pm_V"], places=5)
            self.assertAlmostEqual(fd, math.copysign(1., h)*self.anchor["case"](self.record, abs(h))["zero_pm_V"],
                                   places=5)
        with self.assertRaises(ValueError):
            self.anchor["coordinates"](self.grid, math.nan)

    def test_electronic_correction_and_geometry_refusal(self):
        m = model("chord")
        raw = (D/"chord_scan.jsonl").read_bytes()
        rows, factor = m["read"](raw)
        corrected = m["profiles"](rows, factor)["MP2"]
        energies = np.array([r["Eh"]+r["corr_Eh"] for r in rows])
        np.testing.assert_allclose(energies*factor-(energies*factor).min(), corrected, atol=1.e-8)
        a = m["law"](rows, corrected, "dipole_D")
        central = self.anchor["case"](a, 0.)
        self.assertLess(abs(central["zero_pm_V"]), 1.e-8)
        lines = raw.splitlines()
        rows[0]["ends_A"][1][2] += .01
        lines[1] = json.dumps(rows[0]).encode()
        with self.assertRaises(ValueError):
            m["read"](b"\n".join(lines))

    def test_mirrored_layers_require_wiring(self):
        m = model("film")
        def case(f, reverse=False):
            return m["mixture"](self.grid, 11.e6, m["mean_span"](self.grid), f, reverse)
        self.assertAlmostEqual(case(.5, True)["output_J_m3"], case(1.)["output_J_m3"], places=7)
        self.assertLess(case(.5)["output_J_m3"], .001)
        with self.assertRaises(ValueError):
            case(.5, 1)

    def test_director_field_reversal_and_energy(self):
        run = model("director")["motion"]
        a, b = (run(fraction=f, bins=2048, settle=1.e-12) for f in (0., 1.))
        np.testing.assert_allclose(a["first_complex"], -np.array(b["first_complex"]), atol=1.e-9)
        self.assertAlmostEqual(a["delivered_J_m3"], b["delivered_J_m3"], places=5)
        self.assertAlmostEqual(a["net_J_m3"]-a["angular_heat_J_m3"], a["delivered_J_m3"], places=4)
        self.assertGreater(a["min_tension_kPa"], 0.)
        with self.assertRaises(ValueError):
            run(fraction=1.1)

    def test_electrostatic_boundary_and_torque(self):
        m = model("compare")
        for d in (0, 5, 50):
            ratio = m["series"](d)
            for applied in (-1.e7, 1.e7):
                r = m["tilted"](.05, ratio, applied, 8.e4)
                t = math.radians(r["theta_deg"])
                field, charge, _, de, g = m["director_state"](t, applied, ratio, .05)
                self.assertAlmostEqual(field+ratio*charge/m["EPS"], applied, places=6)
                self.assertAlmostEqual(g+8.e4*de, 0., places=6)
                # Eliminate charge by minimization at fixed voltage.
                def potential(x):
                    e, q, strain, _, _ = m["director_state"](x, applied, ratio, .05)
                    electric = .5*(e*(q-.05*math.sin(x))+ratio*q*q/m["EPS"])-applied*q
                    return electric+.5*m["K"]*math.sin(x-m["TILT"])**2+8.e4*strain
                self.assertGreater(potential(t+1.e-4), potential(t))
                self.assertGreater(potential(t-1.e-4), potential(t))

    def test_pad_contact_does_not_imply_free_reset(self):
        m = model("pad")
        for surface, exits in (((0., 0.), True), ((.5, .5), False)):
            r = m["simulate"](surface=surface, span=3)
            end = r["cycles"][-1]
            self.assertTrue(end["leaves_ms"])
            self.assertEqual(exits, bool(end["exits_range_ms"]))
            self.assertGreater(end["load_heat_mJ"], 0.)
            self.assertLess(abs(end["balance_J"]), 1.e-9)
        with self.assertRaises(ValueError):
            m["simulate"](span=1)


class Interfaces(unittest.TestCase):
    def test_transfer_normalization_and_discretization(self):
        m = model("clutch")
        for k in (0., 1.e-9, math.pi/10, math.pi):
            for depth in (0., 2.5):
                exact = m["transfer"](k, .25, depth)
                self.assertLess(abs(m["finite"](k, .25, depth)/exact-1), .001)
        self.assertAlmostEqual(m["transfer"](0., .25), 2/3)
        self.assertAlmostEqual(m["transfer"](1.e-10, .25), 2/3)
        self.assertEqual(m["transfer"](math.pi, .25, 5.), 0.)
        self.assertEqual(m["transfer"](1000., 5.), 0.)
        self.assertAlmostEqual(m["sheet"](2., source_mC_m2=2.)["shear_kPa"], 4*m["sheet"](2.)["shear_kPa"])
        with self.assertRaises(ValueError):
            m["transfer"](1., .25, 6.)

    def test_slab_against_spatial_approach(self):
        m = model("slab")
        for f in (.01, .05, .125, 1., 50.):
            self.assertLess(abs(m["finite"](f)-m["swing"](f)), .0001)
        with self.assertRaises(ValueError):
            m["swing"](.001, modes=1)

    def test_tack_equal_trace_different_release(self):
        from fractions import Fraction as F
        m = model("tack")
        values = m["read"]()
        self.assertEqual(values["A"][1], values["B"][1])
        self.assertNotEqual(values["A"][0], values["B"][0])
        self.assertLess(m["pair"](values["A"], F(1, 4))["W_uJ"], m["critical"])
        self.assertGreater(m["pair"](values["B"], F(4))["W_uJ"], m["critical"])
        self.assertEqual(m["interval"](values["B"], F(1, 50))["verdict"], "unresolved")
        a, b = data("dwell.json")["Q22"]["refinement"]
        self.assertTrue(a["final_inside"])
        self.assertTrue(b["cannot_return"])
        self.assertGreater(b["last_exit_ms"], 200.)

    def test_charge_impulse_and_recontact(self):
        m = model("contact")
        def impulse(name):
            t, f = m["command"](name)
            return sum((b-a)*(x*x+x*y+y*y)/3 for a, b, x, y in zip(t, t[1:], f, f[1:]))
        self.assertAlmostEqual(impulse("shoulder"), impulse("scaled"), places=8)
        self.assertGreater(impulse("hold"), impulse("scaled"))
        def test(w):
            return m["pulses"](1., w, w, profile="shoulder", details=True)["pulses"][1]
        self.assertAlmostEqual(test(0.)["min_clearance_um"], 22.25, delta=.03)
        self.assertTrue(test(.5)["inside_at_end"])
        self.assertGreater(test(.5)["post_charge_contacts"], 0)

    def test_common_time_bound_and_relaxation_support(self):
        from scipy.integrate import quad
        from scipy.optimize import brentq
        m = model("handoff")
        a = m["shaped"]()
        t = brentq(lambda t: m["step"](t)-m["step"](t-.05), .115, .164, xtol=1.e-15)
        self.assertAlmostEqual(t, a["peak_ms"]*.001, delta=1.e-9)
        pulse = m["step"](t-np.linspace(0., .05, 201))*m["EQUILIBRIUM"]
        self.assertAlmostEqual(pulse.min(), a["lower_deg"], places=11)
        self.assertAlmostEqual(pulse[0], pulse[-1], places=11)
        lower = m["lower"](.12)
        for z in (.0001, .01, .05, .3, .6, .95, 1.):
            actual = quad(lambda h: m["impulse"](.12-h)*(1.-z**(h/.05)), 0., .12)[0]
            self.assertGreaterEqual(actual, lower["intercept"]-z*lower["slope"]-1.e-12)
        self.assertGreater(lower["lower_deg"], .2)
        self.assertGreater(a["lower_deg"], .2)
        with self.assertRaises(ValueError):
            m["shaped"](.2)

    def test_taper_integrals_and_native_arm(self):
        from scipy.integrate import quad
        m = model("taper")
        s = m["schedule"]()
        t = .146
        integral = quad(lambda h: m["arm"]["impulse"](t-h)*m["released"](h, s),
                        0., t, points=[i for seg in s for i in seg[:2]])[0]
        self.assertAlmostEqual(m["response"](t, s), integral, places=10)
        self.assertAlmostEqual(float(m["released"](.05, s)), .952)
        arm = model("arm_bridge")
        reference = data("arm.json")
        arm["verify"](reference)
        reference["runs"][1]["cases"][0]["peak_deg"] = .201
        with self.assertRaises(ValueError):
            arm["verify"](reference)

    def test_study_receipts(self):
        m = model("check")
        _, scores = m["inventory"]()
        self.assertEqual(tuple(scores), tuple(f"Q{i}" for i in range(1, 226)))
        for text in ('{"x":true,"x":false}', '{"bad":NaN}', '{"bad":-1e999}'):
            with self.assertRaises(ValueError):
                m["load"](text)


class PolarChemistry(unittest.TestCase):
    def test_shared_mass_budget(self):
        inv = model("inventory")
        row = data("inventory.json")["Q31"]["nominal"]
        m, x = row["masses_kg_mol"]
        result = inv["budget"]((m, x), density=row["min_density"], fraction=row["balanced_fraction"])
        self.assertAlmostEqual(result["P_C_m2"], .05)
        self.assertAlmostEqual(result["target_Y_MPa"], result["Y_MPa"])
        for p in (.7, .85, 1.):
            q = inv["budget"]((m, x), order=p)
            self.assertAlmostEqual(q["P_C_m2"]/(3.33564e-30*11.8*p*6.02214076e23)*m+
                                   q["Y_MPa"]*1.e6*x/(3*inv["TEMP"]*inv["R"]), 1200., places=9)
            self.assertFalse(q["simultaneous"])
        for f in (-.1, 1., math.nan):
            with self.assertRaises(ValueError):
                inv["budget"]((m, x), fraction=f)

    def test_conformers_are_neutral_and_reference_is_locked(self):
        inv = model("inventory")
        r = inv["read"]()["RFM-5"]
        charges = np.array(r["charges_e"])
        points = np.array(r["batches"][0]["xyz_A"])
        np.testing.assert_allclose(charges@points, charges@(points + [1.3, 2., -5.1]), rtol=0., atol=1.e-8)
        r["charges_e"][0][0] += .0001
        with self.assertRaises(ValueError):
            inv["inspect"](r)
        m = model("dipoles")
        raw = (D/"dipoles.jsonl").read_bytes()
        read = m["analyze"](raw)
        self.assertAlmostEqual(read["geometry_D"]+read["separate_decrease_D"], read["fixed_decrease_D"])
        lines = raw.splitlines()
        for key, value in (("converged", False), ("seed", -1), ("population", 0.), ("dipole_D", [1, 2])):
            altered = json.loads(lines[1]) | {key: value}
            with self.assertRaises(ValueError):
                m["analyze"](b"\n".join([lines[0], json.dumps(altered).encode(), *lines[2:]]))

    def test_free_ring_and_parity(self):
        m = model("planar")
        g = m["read"]()["N2-35"]["grids"][0]
        _, u, s, even = m["features"](g)
        _, _, _, odd = m["features"](g, 90.)
        _, _, _, other = m["features"](g, 180.)
        np.testing.assert_allclose(even, even[::-1], atol=1.e-40)
        np.testing.assert_allclose(-odd, odd[::-1], atol=1.e-40)
        np.testing.assert_allclose(-even, other, atol=1.e-40)
        def slope(mom):
            w = softmax(-u)
            return ((s-w@s)*w)@(mom-w@mom)/m["KT"]*1.e12
        self.assertAlmostEqual(slope(odd), 0., places=8)
        self.assertLess(slope(even), -350.)

    def test_axial_projection_has_rigid_body_symmetry(self):
        m = model("swivel")
        xyz = np.array([[[0., 0., 0.], [4., -3., 2.]], [[1., -2., 3.], [-3., 2., 6.]]])
        mu = np.array([[1., 5., -3.], [-4., 0., 1.]])
        rot = np.array([[0., 1., 0.], [0., 0., 1.], [1., 0., 0.]])
        base = m["split"](xyz, mu)
        np.testing.assert_allclose(base, m["split"](xyz@rot+[5., 7., -9.], mu@rot))
        np.testing.assert_allclose([base[0], -base[1], base[2]], m["split"](xyz[:, ::-1], mu))
        with self.assertRaises(ValueError):
            m["split"](xyz*0., mu)
        with self.assertRaises(ValueError):
            m["split"](xyz, [[1, 2, math.nan], [0, 0, 1]])

    def test_swivel_under_load_against_azimuth_quadrature(self):
        m = model("swivel")
        g = m["geometry"]("N2-35")
        slope, mean = m["distribution"](g, 45., .75)
        self.assertAlmostEqual(slope*1.e12, .5*math.sqrt(.5)*m["distribution"](g)[0]*1.e12)
        phi = np.linspace(0., math.tau, 127, endpoint=False)
        mu = (g["axial"][:, None]+g["side"][:, None]*np.cos(phi))*math.sqrt(.5)
        for field in (-m["AMP"], 0., m["AMP"]):
            for stress in (0., 50.e3):
                u = g["u"] + stress*m["CELL"]*g["strain"]/m["KT"]
                def avg(sign):
                    q = softmax(-u[:, None]+sign*field*mu/m["KT"], axis=None)
                    return np.sum(q*g["strain"][:, None])
                self.assertAlmostEqual(.75*avg(1.)+.25*avg(-1.), mean(field, stress), places=13)
        for angle, fraction in ((90., 1.), (0., .5)):
            self.assertIsNone(m["static"](g, angle, fraction)["rating"])
        with self.assertRaises(ValueError):
            m["projections"](g, 45., True)

    def test_trace_energy_and_stress(self):
        m = model("network_shear")
        G = 1.7e6
        for t, g, r in product((-.21, 0., .19), (-.22, 0., .32), (1., 1.15, 1.8)):
            w, stress, torque = m["energy"](t, g, r, G)
            def trace(x, y):
                return m["trace"](x, y, r, G)
            h = 2.e-6
            self.assertAlmostEqual(w, trace(t, g), delta=1.e-8)
            self.assertAlmostEqual(stress, (trace(t, g+h)-trace(t, g-h))/(2*h), delta=.001)
            self.assertAlmostEqual(torque, (trace(t+h, g)-trace(t-h, g))/(2*h), delta=.001)
            if r == 1:
                self.assertEqual(torque, 0.)
                self.assertAlmostEqual(w, .5*G*g*g)
        x = m["source"]()[.32]
        self.assertIsNone(m["rating"](x, 1.)["min_cm3"])
        params = m["specimen"](x, 1.5, d_nm=5.)
        a, b = (m["state"](**params, applied=f, stress=0.) for f in (-m["AMP"], m["AMP"]))
        self.assertAlmostEqual(a["shear"], -b["shear"], places=11)
        with self.assertRaises(ValueError):
            m["specimen"](x, 1.5, order=1.01)

    def test_finite_interactions_and_repeat_events(self):
        m = model("clearance")
        cycle = dict(peak_mm=1.7, min_gap_um=-20., max_gap_um=45.,
                     enters_range_ms=[.5], enters_ms=[1.], leaves_ms=[89.], exits_range_ms=[93.])
        def test(mid):
            return m["events"]([cycle, mid, cycle])[0]
        self.assertTrue(test(cycle)["clean"])
        self.assertEqual(test(cycle)["clear_ms"], [7.5])
        for event in (dict(enters_ms=[1., 50.], leaves_ms=[40., 89.]), dict(exits_range_ms=[]),
                      dict(exits_range_ms=[96.])):
            self.assertFalse(test(cycle | event)["clean"])
        bound = model("skin")["radius"]
        self.assertEqual(bound(-9., 0.), 9.)
        self.assertGreater(bound(0., .01), 10.)
        with self.assertRaises(ValueError):
            bound(0., math.inf)

    def test_commands_and_reference_state(self):
        m = model("zero")
        old = m["graded"]["pulse"](60.)
        new = m["pulse"]()
        end = model("off")["command"](True)
        amp = m["net"]["AMP"]
        for i, a in enumerate((.5625, 1.)*3):
            t = .1*i+.03
            self.assertAlmostEqual(new(t)[0]/amp, a)
            self.assertAlmostEqual(old(t)[0]/amp, 2*a-1.)
            for point in (.1*i+.013, .1*i+.047, .1*i+.089):
                h = 1.e-7
                for signal in (old, new):
                    derivative = (signal(point+h)[0]-signal(point-h)[0])/(2.*h)
                    self.assertAlmostEqual(derivative/amp, signal(point)[1]/amp, places=6)
        self.assertAlmostEqual(end(.61)[0]/amp, -.5)
        self.assertEqual(end(.62), (0., 0.))
        self.assertEqual(new(.61), (0., 0.))
        with self.assertRaises(ValueError):
            m["graded"]["pad"]["simulate"](rest=0.)
        with self.assertRaises(ValueError):
            m["micro"]["run"](m["net"]["source"]()[.32], "B", .1, rest=0.)

    def test_passive_field_heat_and_units(self):
        m = model("stack")
        self.assertAlmostEqual(m["series"](5., 3.), m["series"](50., 30.))
        rows = data("stack.json")["Q48"]["cases"]
        for case in rows:
            self.assertAlmostEqual(case["layer"]["peak_MVm"]*case["kappa"], rows[0]["layer"]["peak_MVm"]*3.)
            self.assertAlmostEqual(case["peak_pressure_kPa"]*case["kappa"], rows[0]["peak_pressure_kPa"]*3.)
        one = m["cooling"](.015, 1.e-4, .2)
        double = m["cooling"](.030, 1.e-4, .4)
        self.assertAlmostEqual(double["rise_K"], 4.*one["finite_K"])
        self.assertIsNone(double["boundary_for_10K_W_m2K"])
        with self.assertRaises(ValueError):
            m["cooling"](.015, 1.e-4, .2, cells=11)

    def test_stored_charge_and_conductivity_scaling(self):
        cases = data("leakage.json")["Q50"]["cases"]
        for key in ("angular_W", "peak_mm", "source95_W", "active_W", "passive_W"):
            self.assertAlmostEqual(cases["equal"][key], cases["thick_fast"][key], delta=1.e-7)
        self.assertEqual(cases["zero"]["q_history"], [0.]*6)
        self.assertLess(cases["active"]["q_history"][-1], 0.)
        self.assertGreater(cases["passive"]["q_history"][-1], 0.)
        self.assertFalse(cases["fast"]["strict"])
        self.assertLess(max(max(v["total_charge_error_C_m2"]) for v in cases.values()), 3.e-7)

    def test_idle_contact_and_static_pose(self):
        m = model("off")
        results = data("off.json")["Q51"]
        self.assertEqual(results["control"]["hits_ms"], [])
        for r in results["ideal"]+results["conducting"]:
            self.assertTrue(r["pre_strict"])
            self.assertEqual(len(r["hits_ms"]), 1)
            self.assertAlmostEqual(r["final_mm"]*.001*m["pad"]["KL"], r["final_N"], delta=.0001)
            if r["static_mm"] is not None:
                self.assertAlmostEqual(r["static_mm"], r["final_mm"], delta=.00001)
        zero = data("zero.json")["Q52"]
        self.assertEqual(zero["large"]["layers"], 9000)
        self.assertFalse(zero["full"]["strict"])
        self.assertTrue(all(not r["strict"] for r in zero["small"]))
        for r in sum(zero["groups"].values(), []):
            self.assertTrue(r["strict"] and r["idle"])
            for item in r["tail"]:
                self.assertEqual(item["gross_mJ"]+item["returned_mJ"], 0.)
                self.assertGreater(item["min_gap_um"], 20.)
                total = sum(item.get(key, 0.) for key in ("angular_mJ","viscous_mJ","opening_mJ",
                            "active_mJ","passive_mJ","stored_mJ"))+.001*item["compression_uJ"]
                self.assertAlmostEqual(total, 0., delta=1.e-5)


class FilmReadout(unittest.TestCase):
    def test_direct_converse_static_and_isotropic_limit(self):
        m = model("reciprocal")
        r = m["net"]["source"]()[.32]
        f = m["constants"](r)
        g, e, k = m["harmonic"](f, 0.)
        self.assertGreater(g.real, 0.)
        self.assertGreater((k+e**2/g).real, k.real)
        # At fixed charge the active field is -P*theta/epsilon. Passive layers then see zero field.
        isolated = f["A"]-f["B"]**2/(f["C"]+f["P"]**2/f["ea"])
        self.assertAlmostEqual((g+m["nodes"](e, k, 0., False, stray=0.)).real, isolated, delta=1.e-6)
        for hz in (0., 1., 10., 200.):
            g, e, k = m["harmonic"](m["constants"](r, r=1.), hz)
            self.assertEqual(e, 0.)
            self.assertEqual(g.imag, 0.)
            self.assertEqual(m["nodes"](e, k, hz, False), 0.)
        with self.assertRaises(ValueError):
            m["harmonic"](f, 0., 1.e-10)
        with self.assertRaises(ValueError):
            m["nodes"](.001, k, 0., True, shunt=True)

    def test_noncommuting_leakage_and_storage_sign(self):
        m = model("reciprocal")
        r = data("reciprocal.json")["Q53"]
        self.assertLess(max(map(max, r["time_error"])), 1.e-6)
        for row in r["cases"]:
            self.assertLess(row["max_null_Pa"], 1.e-6)
            bank = row["networks_MPa"]
            for circuit in bank.values():
                self.assertEqual(circuit["same_cross"], circuit["opposite_like"])
                self.assertEqual(circuit["opposite_cross"]["magnitude"], 0.)
                for node in circuit.values():
                    self.assertGreaterEqual(row["modulus_MPa"]["imag"]+node["imag"], -1.e-7)
        self.assertLess(r["cases"][3]["networks_MPa"]["open"]["separate"]["real"], 0.)
        self.assertAlmostEqual(m["benchmark"]()["separate"], .586, delta=.0006)

    def test_passive_equivalent_and_power_minimum(self):
        m = model("cancellation")
        r = m["reciprocal"]
        c = r["constants"](r["net"]["source"]()[.32])
        for freq in (4., 75., 837.):
            for order in (.05, .6, .91):
                a = m["source"](freq, reversed_fraction=(1.-order)/2.)
                b = m["components"](c, freq, order)
                np.testing.assert_allclose(a, b, atol=1.e-18, rtol=1.e-9)
                optimum = m["residual"](b)
                self.assertAlmostEqual(optimum["remainder"], 1.-order**2, places=11)
                for shift in (-2000., 2000., 4000.j):
                    self.assertGreater(m["cycle_work"](b, optimum["field_V_m"]+shift), optimum["minimum_J_m3"])

    def test_signed_coefficient_error_boxes(self):
        m = model("cancellation")
        check = m["tests"]
        raw = (D/"synthetic_film.json").read_bytes()
        result = check["analyze"](raw)
        self.assertTrue(result["extra_loss_required"])
        self.assertLess(result["passive_residual"][0], .36)
        self.assertGreater(result["passive_residual"][1], .36)
        aligned = check["solve"](m["simulated"](0., .02))
        self.assertTrue(aligned["intersects_nonpassive"])
        self.assertLess(aligned["passive_residual"][1], result["passive_residual"][0])
        self.assertFalse(aligned["extra_loss_required"])
        for name in ("phase", "active", "undetermined", "convention", "external", "missing"):
            q = m["simulated"](.1, .02)
            if name == "phase":
                q["values"]["converse_Pa_m_V"][1] *= -1.
            elif name == "active":
                q["values"]["G_Pa"][1] *= .3
            elif name == "undetermined":
                q["absolute_bounds"]["clamped_F_m"][1] = .01
            elif name == "convention":
                q["convention"] = "negative current"
            elif name == "external":
                q["source"] = "external"
                q["absolute_bounds"]["G_Pa"][0] = 0.
            else:
                q.pop("uncertainty_source")
            with self.assertRaises(check["Refused"]) as ex:
                check["analyze"](json.dumps(q).encode())
            self.assertFalse(ex.exception.result["admitted"])
            self.assertTrue(ex.exception.result["next"])

    def test_loss_command_line(self):
        cmd = [sys.executable, "-IB", str(D/"film_null.py"), "-"]
        p = subprocess.run(cmd, input=(D/"synthetic_film.json").read_bytes(), capture_output=True, timeout=20)
        self.assertEqual(p.returncode, 0)
        self.assertEqual(json.loads(p.stdout)["grants"], [])
        for raw in (b'{"source":"a","source":"b"}', b"\x81", b"["*5000, b" "*32769):
            p = subprocess.run(cmd, input=raw, capture_output=True, timeout=20)
            self.assertEqual(p.returncode, 2)
            self.assertEqual(json.loads(p.stderr)["status"], "Refused")


class DryDielectric(unittest.TestCase):
    def test_neo_hookean_force_and_minimum(self):
        m = model("ordinary")
        for y in m["MODULI"]:
            for pre in (0., m["PRE"]):
                c = m["specimen"](y, 3., pre)
                initial = c["stretch"]
                self.assertAlmostEqual(m["pressure"](c, initial, 0., 0.), 0., delta=1.e-6)
                for s in (0., .04, .15):
                    for u in (0., 1.e7, 3.e7):
                        h = 2.e-6
                        grad = (m["potential"](c, s+h, u)-m["potential"](c, s-h, u))/(2*h)
                        f = m["pressure"](c, initial-s, s, u)
                        self.assertAlmostEqual(grad, -f, delta=.005)
                        df = (m["pressure"](c, initial-s-h, s+h, u)-
                              m["pressure"](c, initial-s+h, s-h, u))/(2*h)
                        self.assertAlmostEqual(m["tangent"](c, initial-s, u), -df, delta=.01)
        for row in data("ordinary.json")["Q57"]["cases"]:
            self.assertLessEqual(row["best"]["applied_MVm"], row["fixed"]["applied_MVm"])
            self.assertGreater(row["best"]["applied_MVm"], row["lower_MVm"])
            self.assertGreater(row["lower_MVm"], 10.)

    def test_pressure_wave_and_receiver(self):
        m = model("ordinary_pad")
        for trial in (0, 1, 4, 5):
            for t in (.003, .019, .03, .049):
                v, rate = m["command"](trial, t, 1., True)
                a, b = m["command"](trial, t, 1., False)
                self.assertAlmostEqual(a, v*v)
                self.assertAlmostEqual(b, 2*v*rate)
        for pair in ((7, .04), (2, .07)):
            with self.assertRaises(ValueError):
                m["command"](*pair, 1., True)
        trial = data("ordinary_pad.json")["Q58"]["groups"]
        self.assertFalse(any(c["strict"] for c in trial["low_root"]+trial["high"]))
        self.assertTrue(all(c["strict"] for c in trial["high_root"][:3]))
        self.assertFalse(trial["high_root"][3]["strict"])
        for r in sum(trial.values(), []):
            self.assertLess(r["max_balance_J"], 1.e-8)
            self.assertLess(r["max_loop_error_J"], 3.e-6)
            self.assertLess(r["force_error_N"], 1.e-7)
            for s in r["states"]:
                self.assertAlmostEqual(s["gross_mJ"]-s["returned_mJ"],
                    s["branch_mJ"]+s["viscous_mJ"]+s["opening_mJ"]+s["compression_uJ"]*.001+s["stored_mJ"],
                    delta=1.e-5)

    def test_power_exchange_and_limit(self):
        q = data("match.json")["Q59"]
        for r in q["rows"]:
            p, d, alpha = r["polar"], r["ordinary"], r["crossover"]
            self.assertLess(r["mismatch_mm"], .002)
            self.assertLess(p["gross_W"], d["gross_W"])
            self.assertGreater(p["net_W"], d["net_W"])
            self.assertAlmostEqual(p["gross_W"]-alpha*p["returned_W"],
                                   d["gross_W"]-alpha*d["returned_W"])
            for x in (p, d):
                self.assertAlmostEqual(x["power_W"][95], x["source95_W"])
                self.assertTrue(all(a > b for a, b in zip(x["power_W"], x["power_W"][1:])))
        self.assertLessEqual(q["thin"]["peak_V"], 50.)
        self.assertGreater(q["thin"]["peak_V"]*q["thin"]["layers"]/(q["thin"]["layers"]-1), 50.)

    def test_equal_relaxation_time_and_resistive_loss(self):
        m = model("power_loss")
        q = data("power_loss.json")["Q60"]
        for row in q["cases"]:
            a, b = row["normal"], row["high_k"]
            self.assertAlmostEqual(3*a["joule_W"], 8*b["joule_W"], places=8)
            self.assertAlmostEqual(a["net_W"], q["cases"][0]["normal"]["net_W"]+a["joule_W"])
            for k in ("polar", "normal", "high_k"):
                self.assertAlmostEqual(row[k]["bills_W"][0], row[k]["gross_W"])
                self.assertAlmostEqual(row[k]["bills_W"][-1], row[k]["net_W"])
        self.assertIsNone(q["cases"][-1]["crossover"])
        self.assertGreater(q["cases"][-1]["polar"]["mismatch_mm"], .002)
        with self.assertRaises(ValueError):
            m["loss"]({}, -.01)


class MultiArm(unittest.TestCase):
    def test_electronic_geometry_and_convergence_are_locked(self):
        j = model("junction")
        cases = (D/"junction_scan.jsonl").read_text().splitlines()
        r = j["analyze"]("\n".join(cases))
        self.assertGreater(r["rows"][1]["axial_D"], r["rows"][0]["axial_D"])
        for q, x in [("converged", False), ("shift_error_D", .001), ("population", 1.)]:
            record = json.loads(cases[1])
            record[q] = x
            with self.assertRaises(ValueError):
                j["analyze"]("\n".join([cases[0], json.dumps(record), cases[2]]))
        with self.assertRaises(ValueError):
            j["analyze"]("\n".join(cases[:-1]))

    def test_functionality_and_common_mass(self):
        m = model("junction_budget")
        for q in (.1, .5, .8, 1.):
            self.assertAlmostEqual(m["equivalents"](2, q, .75), .75*q*q)
            self.assertAlmostEqual(m["equivalents"](3, q, 1.), 3*q*q-q**3)
        masses, moments = m["inventory"]("hi")
        ref = data("junction_budget.json")["Q56"]["sets"]["hi"]["ideal"]["rows"]
        for k in ("J2", "J3"):
            for control in ("PETA", "HDDA"):
                x = ref[k]["match_order"][control]
                r = m["recipe"](k, masses, moments, ref[k]["target_G_MPa"]*1.e6, order=x)
                self.assertAlmostEqual(r["P_C_m2"], ref[control]["P_C_m2"], places=10)
        with self.assertRaises(ValueError):
            m["equivalents"](2, 1.1, .75)
        bad = m["recipe"]("J2", masses, moments, ref["J2"]["target_G_MPa"]*1.e6, q=.9, efficiency=.8)
        self.assertFalse(bad["feasible"])
        self.assertNotIn("P_C_m2", bad)

    def test_force_work_and_extra_constraints(self):
        mod = model("pinned")
        raw = data("pins.json")
        a, b = mod["analyze"](raw)
        self.assertEqual(24, sum(len(r["modes"]) for r in a["rows"]))
        for x, y in zip(a["rows"], b["rows"], strict=True):
            for alt in x["modes"][1:]:
                self.assertGreaterEqual(x["modes"][0]["soft"], alt["soft"])
            for alt in y["modes"][1:]:
                for q in ("mmff", "alternate"):
                    self.assertLessEqual(y["modes"][0][q]["mean_D_per_MV_m"], alt[q]["mean_D_per_MV_m"])
        for key in ("scale", "eigen", "order", "charge"):
            x = data("pins.json")
            s = x["rows"][0]["grid"][0]["cases"][0]
            if key == "scale":
                s["tests"][0][1] *= 2
            elif key == "eigen":
                s["min_eig"] = -1.
            elif key == "order":
                s["held"][0] = 9
            else:
                x["rows"][0]["axial_eA"][0] += .01
            with self.assertRaises(ValueError):
                mod["analyze"](x)

    def test_dipole_moving_frame_and_azimuth(self):
        values = data("support.json")["Q64"]
        for x in values["rows"]:
            for r in x["cases"]:
                for q in ("mmff", "alternate"):
                    v = r[q]
                    self.assertAlmostEqual(v["e_mC_m2"]+v["polarization_mC_m2"], v["raw_transpose_mC_m2"])
                    self.assertAlmostEqual(v["e_mC_m2"], .5*sum(v["range_mC_m2"]))
        m = model("support")
        x = data("support_scan.json")
        a, b, target, _ = m["system"](x["rows"][0]["grid"][1])
        y, work = m["solve"](a, b, target, .1)
        # An orthogonal change of rigid coordinates cannot alter the molecular response.
        z = np.linalg.qr(np.random.default_rng(71).normal(size=(6, 6)))[0]
        r, cost = m["solve"](a@z, b, target, .1)
        np.testing.assert_allclose(y, r, atol=1.e-9)
        np.testing.assert_allclose(work, cost, atol=1.e-9)
        x["rows"][0]["grid"][1]["projected"][6:9] = x["rows"][0]["grid"][1]["projected"][0:3]
        with self.assertRaises(ValueError):
            m["analyze"](x)

    def test_zero_support_and_loaded_disagreement_refuse(self):
        m = model("support")
        raw = data("support_scan.json")
        u, d, target, _ = m["system"](raw["rows"][1]["grid"][0])
        with self.assertRaises(ValueError):
            m["solve"](u, d, target, 0.)
        raw["rows"][1]["grid"][1]["reference"][1]["energy_curvature"][1][0] += .1
        with self.assertRaises(ValueError):
            m["analyze"](raw)


class ThermalDomains(unittest.TestCase):
    def test_bound_reachable_and_order_limit(self):
        m = model("domains")
        for t in (True, False):
            val = m["needed"](.32, .9, t, "clamped")
            n = val["minimum"]
            self.assertLess((n-1)*val["independent_ceiling_relative"], val["target_relative"])
            self.assertGreaterEqual(n*val["independent_ceiling_relative"], val["target_relative"])
            for q in ([n, n, n], [1, 2, n]):
                w = m["witness"](q, .9, t)
                self.assertAlmostEqual(w["derivative"], val["variance_limit"]*sum(i*i for i in q)/sum(q))
            self.assertIsNone(m["needed"](.32, 1., t, "free")["minimum"])
        for p in (0., -1., 1.01):
            with self.assertRaises(ValueError):
                m["needed"](.32, p, True, "clamped")

    def test_active_partition_and_energy_gradients(self):
        m = model("domains")
        # Independent quadrature in azimuth and in the polar coordinate at zero strain and field.
        from scipy.integrate import quad
        c = m["material"]()
        for n in (1, 16, 256):
            scale = c["rt"]/n
            def weight(x):
                return math.exp(-(m["K"]*(1.-x)+.5*(c["C"]-m["K"])*(1.-x*x))/scale)
            def mean(f):
                return quad(lambda x: f(x)*weight(x), -1., 1., epsabs=1.e-12)[0]/quad(weight, -1., 1.)[0]
            row = m["average"]("polar", n, 0., 0.)
            self.assertAlmostEqual(mean(lambda x: x), row["x"], places=9)
            self.assertAlmostEqual(mean(lambda x: .5*x*(1.-x*x))*c["P"]*c["B"]/scale, row["e"], places=9)
        for law in m["LAWS"]:
            def energy(g, e):
                return m["average"](law, 32, g, e)["potential"]
            e, g = 4.e6, .025
            q = m["average"](law, 32, g, e)
            self.assertAlmostEqual((energy(g+1.e-5, e)-energy(g-1.e-5, e))/2.e-5, q["stress"], delta=.01)
            self.assertAlmostEqual((energy(g, e+2)-energy(g, e-2))/4., -q["D"], places=8)
            opposite = m["average"](law, 32, -g, -e)
            self.assertAlmostEqual(q["stress"], -opposite["stress"], places=6)
            self.assertAlmostEqual(q["D"], -opposite["D"], places=9)

    def test_static_contact_derivative_and_interlayers(self):
        m = model("domain_pad")
        for stroke in (.00001, .0002, .00026, .0008, .002):
            force, tangent, y = m["reaction"](stroke)
            dx = 1.e-10
            deriv = (m["reaction"](stroke+dx)[0]-m["reaction"](stroke-dx)[0])/(2*dx)
            self.assertAlmostEqual(tangent/deriv, 1., places=6)
            self.assertAlmostEqual(force, m["KP"]*(stroke-force/m["S"])+m["KL"]*y)
            if y > 0.:
                self.assertAlmostEqual(m["app"]["force_point"](y)["travel_m"], stroke)
        for name, group in data("domain_pad.json")["Q67"]["groups"].items():
            for x in group["cases"]:
                line = x["path"]
                for v in line:
                    self.assertAlmostEqual(v["field_MVm"]+1.e-6*m["z"]*v["charge"], v["u_MVm"], places=7)
                    self.assertGreater(v["tangent_MPa"], 0.)
        with self.assertRaises(ValueError):
            m["path"]("polar", 5, 9.946, 55., 64, 12)

    def test_exact_free_rotor_modes_and_headless_control(self):
        m = model("dispersion")
        sp = m["spectrum"]("free", 1, 12, 64)
        c = m["d"]["material"]()
        for hz in (0., 1., 63., 1000.):
            w = 2j*math.pi*hz
            a, b, e = m["response"](sp, hz, False)
            self.assertAlmostEqual(abs(b), 0., places=10)
            thermal = c["rt"]
            m1 = c["P"]**2/(3.*thermal)/(1.+w*c["eta"]/(2.*thermal))
            m2 = c["B"]**2/(15.*thermal)/(1.+w*c["eta"]/(6.*thermal))
            dielectric = m["EPS"]*(3.+5./3.)+m1
            self.assertAlmostEqual(abs(e*(1.+m["Z"]*dielectric)/dielectric-1.), 0., places=9)
            self.assertAlmostEqual(abs((a+m2)/sp["A"]-1.), 0., places=9)
        # Increasing drag at fixed size rescales frequency without changing equilibrium.
        for law in ("polar", "headless"):
            sp = m["spectrum"](law, 64)
            np.testing.assert_allclose(m["response"](sp, 10., True), m["response"](sp, 40., False), atol=1.e-12)
        with self.assertRaises(ValueError):
            m["spectrum"]("sector", 32)

    def test_receipt_powers_and_self_contained_viewer(self):
        builder = model("workbench")
        html = builder["content"]()
        self.assertEqual((D/"workbench.html").read_text(), html)
        self.assertNotIn("@@INPUTS@@", html)
        self.assertNotIn("<script src", html)
        self.assertEqual(html.count('data-tab="'), 15)
        data = json.loads(html.split('id="inputs">', 1)[1].split("</script>", 1)[0])
        self.assertEqual(len(data["near"]["cases"]), 96)
        self.assertEqual(len(data["cages"]), 8)
        self.assertEqual(len(data["cages"]["CN"]["elements"]), 18)
        self.assertEqual(len(data["crystal"]["rows"]), 8)
        self.assertTrue(all(t["harmonic"] < 0. for t in data["crystal"]["rows"]))
        self.assertEqual([sum(t["valid"].count(2) for t in g["rows"]) for g in data["mounts"]],
                         [866, 1758, 0, 1042])
        self.assertEqual(len(data["near"]["cases"][3]["paths"]["mmff"]["steps"]), 9)
        self.assertEqual([i for i, r in enumerate(data["near"]["cases"]) if r["paths"]], [3, 52])
        self.assertEqual(len(data["counter"]["wave"]["load_mm"]), 401)
        self.assertIsNone(data["mixture"]["stack"][2]["complete"])
        self.assertEqual(data["mixture"]["side"][0]["complete"], .992)
        for batch in data["packing"]["cases"]:
            for mode in ("parallel", "fixed", "opposite"):
                case = batch[mode]
                a, b = np.array(case["xyz"])[case["hit"]]
                self.assertAlmostEqual(np.linalg.norm(a-b), case["distance"], delta=.000002)
        self.assertEqual(len(data["probes"]["J3"]["elements"]), 52)
        self.assertEqual(len(data["probes"]["J3"]["cases"][0]["modes"]), 4)
        self.assertEqual(len(data["regions"]), 9)
        self.assertAlmostEqual(data["bills"]["cases"][0]["crossover"], .5843854, places=6)


class OpposedPopulations(unittest.TestCase):
    def test_same_moments_and_counterrotating_modes(self):
        p = model("pair")
        for hz in (0., .3, 31., 812., 1.e5):
            p0 = p["harmonic"](0., hz, "identical", "same")
            pair = p["harmonic"](0., hz)
            np.testing.assert_allclose(pair[1:], p0[1:]*[1.25, 1.], rtol=1.e-10)
            for lock in (0., .01, 24., 99.9):
                a = p["harmonic"](lock, hz)
                b = p["harmonic"](lock, hz, signs="reversed")
                np.testing.assert_allclose(a, b*[1., -1., 1.], rtol=1.e-10)
                c = p["harmonic"](lock, hz, "identical")
                self.assertLess(abs(c[1]), 1.e-15)
                for phase in (0., .2, 1., 2.9):
                    drive = np.array([.04, 9.e6*np.exp(1j*phase)])
                    matrix = np.array([[a[0], -a[1]], [-a[1], -a[2]]])
                    self.assertGreaterEqual((drive.conj()@matrix@drive).imag, -1.e-8)
        with self.assertRaises(ValueError):
            p["harmonic"](-.1, 10.)

    def test_assignment_thermal_average(self):
        p = model("pair")
        for lock in (0., 1., 5.):
            r = p["harmonic"](lock, 0.).real
            for n, sign in product((4, 250, 8192), (-1, 1)):
                s, u = .022, 8.e6*sign
                states = np.array([1., -1.])
                energies = .5*r[0]*s*s-.5*r[2]*u*u-r[1]*u*s*states
                weights = softmax(-energies*n/p["base"]["rt"])
                row = p["equilibrated"](r, n, s, u)
                self.assertAlmostEqual(row["order"], weights@states, places=12)
                self.assertAlmostEqual(row["stress"], (r[0]*s-r[1]*u*states)@weights, places=6)
                self.assertAlmostEqual(row["charge"], (r[2]*u+r[1]*s*states)@weights, places=11)
            self.assertEqual(p["equilibrated"](r, 500, .0, 1.e7)["order"], 0.)
        with self.assertRaises(ValueError):
            p["equilibrated"](r, 3, .02, 1.e6)

    def test_pair_hessian_by_directional_derivatives(self):
        m = model("pair_pad")
        x = np.array([.04, -.052, .094])
        dx = np.array([1., .7, -.91])
        u = 5.e6
        step = 1.e-6
        for lock, signs in product((0., .9, 20.), ("opposite", "same")):
            material = m["material"](lock, signs=signs)
            def f(y, v=u):
                return m["film"](material, y, v)
            val, grad, curv, active, charge = f(x)
            self.assertAlmostEqual(active+m["Z"]*charge, u, places=6)
            self.assertAlmostEqual((f(x, u+50.)[0]-f(x, u-50.)[0])/100., -charge, places=10)
            q, r = f(x+step*dx), f(x-step*dx)
            self.assertAlmostEqual((q[0]-r[0])/(2*step), grad@dx, delta=.005)
            np.testing.assert_allclose((q[1]-r[1])/(2*step), curv@dx, atol=.0005)
            reverse = m["film"](material, -x, -u)
            self.assertAlmostEqual(reverse[0], val)
            np.testing.assert_allclose(reverse[1], -grad)

    def test_pulse_velocity_and_heat_work(self):
        t = model("twin")
        mat = t["pair"]["material"](.7)
        mount = -.02
        actuator = t["actuator"](mat, mount)
        x, a, b, time = .0012, .02, -.014, .0155
        u, rate = t["command"](time, 1, t["DEFAULT"])
        da, db, force, power, heat = actuator(x, a, b, u, rate)
        g, field, charge, va, vb, res = actuator(x, a, b, u, rate, vector=True)
        np.testing.assert_allclose([da, db, 0.], [va, vb, res], atol=1.e-9)
        coords = np.array([g, a, b])
        energy, tangent, _, ef, q = t["pair"]["film"](mat, coords, u)
        self.assertAlmostEqual(charge, q)
        self.assertAlmostEqual(field, ef)
        self.assertAlmostEqual(force, t["series"]*(t["L"]*(g-mount)-x))
        self.assertAlmostEqual(heat, -t["V"]*(tangent[1]*da+tangent[2]*db), places=9)
        self.assertGreater(heat, 0.)
        def port(dt):
            return t["pair"]["film"](mat, coords+dt*np.array([0., da, db]), u+dt*rate)[-1]
        difference = (port(1.e-8)-port(-1.e-8))/.00000002
        self.assertAlmostEqual(power, u*t["V"]*difference, places=7)
        self.assertAlmostEqual(t["command"](.03, 0, t["DEFAULT"])[0]*t["H"], 28.125)
        with self.assertRaises(ValueError):
            t["solve"](mat, peaks=(30., 51.))

    def test_opposite_blend_sign_and_series(self):
        m = model("balance_roles")
        a = np.array([2.e6, .01, 1.e-10, .02])
        b = np.array([6.e6, -.02, 2.e-10, .03])
        r = m["combine"](a,b,.4)
        self.assertAlmostEqual(r["rest_mC_m2"], 0.)
        self.assertAlmostEqual(r["active_e"], 14.)
        self.assertGreater(r["rail_M"], r["active_M"])
        self.assertAlmostEqual(r["rail_e"]/r["active_e"], r["rail_relative"]/r["relative"])
        self.assertLess(m["combine"](a,b,.4,1.)["active_e"], 0.)
        with self.assertRaises(ValueError):
            m["combine"](a, b, 1.01)


class SupportTheorem(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lim = model("limit")
        cls.guide = cls.lim["g"]
        cls.sample = cls.guide["read"]()

    def test_hard_centering_and_contact_reference(self):
        g = self.guide
        iso = model("isomers")
        for src in self.sample:
            system = src["systems"][-1]
            u, d, t = system
            reference = g["aims"](src["rot"], src["pos"]+[2.,7.,-1.])
            np.testing.assert_allclose(g["centered"](reference), t, atol=1.e-8)
            low = iso["thermal"](system)[0]
            soft = []
            for scale in (.1, 10., 100., 500.):
                k = scale*g["K0"]
                h, y, w, width, drift = g["observe"](system, k*np.eye(9))
                fixed = g["su"]["solve"](u, d, t, k)
                np.testing.assert_allclose(w, fixed[1], atol=1.e-7)
                np.testing.assert_allclose(y, fixed[0][:,:4], atol=1.e-7)
                self.assertGreater(width, low)
                # Uniform translation is always free inside the molecule.
                direction = np.tile([1., 0., 0.], 3)
                self.assertAlmostEqual(k*(direction@h[:9, :9]@direction), 3., places=7)
                self.assertGreaterEqual(drift, math.sqrt(g["KT"]/(3*k))-.000001)
                soft.append(width)
            self.assertTrue(np.all(np.diff(soft) < 0.))

    def test_refuse_free_or_active_contacts(self):
        g = self.guide
        for k in (-np.eye(9), np.zeros((9,9)), np.diag([1.]*6+[0.]*3), np.triu(np.ones((9,9)))):
            with self.assertRaises(ValueError):
                g["observe"](self.sample[0]["systems"][0], k)
        with self.assertRaises(ValueError):
            self.lim["positive"](np.diag([.1, -.001]))
        with self.assertRaises(ValueError):
            g["plane"](np.zeros((9, 4)), .5, 1., 100.)

    def test_best_scalar_and_trace_for_fixed_toy(self):
        # If B, U, and theta are diagonal, each direction has its own elementary interval.
        m = self.lim
        c = dict(b=np.diag([4.,9.]), u=np.diag([1., .01]), theta=np.diag([-.2, -.4]), gain=1.45)
        np.testing.assert_allclose(m["scalar"](c), [.1,.7], atol=1.e-12)
        c["theta"] = np.diag([4.,-.2])
        self.assertEqual(m["scalar"](c), [])
        for s in self.sample:
            h = m["bound"](s["systems"][-1], 500.)
            self.assertLessEqual(m["scalar"](h)[-1], h["gain"])
            trial = m["positive"](h["b"])@m["positive"](h["u"])
            # Sum of two singular values from Frobenius norm and determinant alone.
            exact = math.sqrt(np.sum(trial**2)+2.*abs(np.linalg.det(trial)))
            self.assertAlmostEqual(2.*h["gain"]+np.trace(h["theta"]), exact, places=9)

    def test_release_reproduces_arbitrary_rotation(self):
        m = self.lim
        for s in self.sample:
            sys = s["systems"][-1]
            base = m["bound"](sys, 100.)
            a = np.array([[.23,.15],[-.035,.34]])
            k = m["spring_matrix"](s["target"], a, 100.)
            self.assertEqual(np.linalg.matrix_rank(k, tol=1.e-8),7)
            h, y, w, _, _ = self.guide["observe"](sys, k)
            t = s["target"]
            np.testing.assert_allclose(y[:9,:2], (t[:,:2]-t[:,2:])@a, atol=5.e-7)
            np.testing.assert_allclose(y[9:11,:2], -a, atol=1.e-7)
            np.testing.assert_allclose(w, 0., atol=1.e-6)
            d = a+base["theta"]
            np.testing.assert_allclose(h[9:11,9:11],base["c"]+d@np.linalg.inv(base["b"])@d.T,
                                       rtol=1.e-7,atol=2.e-7)

    def test_rule_does_not_depend_on_coordinate_labels(self):
        t = model("transfer")
        for s in self.sample:
            xyz = s["pos"]
            v = .43
            q = np.array([[math.cos(v), -math.sin(v)], [math.sin(v), math.cos(v)]])
            rotated = np.column_stack([xyz[:,0], xyz[:,1:]@q])
            np.testing.assert_allclose(t["gain"](rotated),q.T@t["gain"](xyz)@q, atol=1.e-11)
            np.testing.assert_allclose(t["gain"](xyz[[2,0,1]]),t["gain"](xyz), atol=1.e-12)
            np.testing.assert_allclose(self.guide["align"](xyz, rotated), xyz, atol=1.e-11)

    def test_superposition_keeps_handedness(self):
        fit = model("isomers")["superpose"]
        x = np.array([[0.,0.,0.],[1.,0.,0.],[.2,2.,0.],[0.,0.,1.]])
        self.assertAlmostEqual(fit(x,x[:,[2,0,1]]+[3.,-8.,1.]),0.,places=10)
        self.assertGreater(fit(x,x[:,[1,0,2]]),.1)

    def test_independent_cost_upper_bound_and_counted_failures(self):
        q = data("caps.json")
        exposed = q["Q105"]["exposed"]
        fresh = q["Q106"]["groups"]
        for group in [exposed,*fresh]:
            self.assertEqual(len(group["rows"]),48)
            for r in group["rows"]:
                for s in r.get("cases",[]):
                    if "failure" not in s:
                        # At fixed geometry the upper bound is linear in the stiffness.
                        self.assertLessEqual(s["M_MPa"],s["bound"]+1.e-7)
                        self.assertAlmostEqual(s["bound"]/s["k"],r["cases"][0]["bound"]/10.,places=7)
        self.assertEqual(sum(len(res) for res in [model("caps")["resolved"](f) for f in fresh]), 142)
        self.assertEqual(q["Q107"]["flat"]["n"]+q["Q107"]["other"]["n"],142)
        self.assertTrue(all(s["any_strict"] == 0 for s in fresh))
        raw = data("isomers.json")["Q101"]["groups"]
        self.assertEqual(sum("failure" in r for b in raw for r in b["rows"]),1)


class LoadedJunctions(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.ex = model("excursion")
        cls.lam = model("mixture")

    def test_host_thermodynamics_and_chain_rule(self):
        ex = self.ex
        for g,e in ((0.,0.), (-.035, .058), (.016, 8.), (.08,-2.3)):
            def evaluate(a,b):
                return ex["host"](a,b,.032)
            angle, w, grad, h = evaluate(g,e)
            self.assertLess(abs(angle), .5)
            for i,(a,b) in enumerate(((1.e-6, 0.), (0., 1.e-4))):
                p = evaluate(g+a,e+b)
                q = evaluate(g-a,e-b)
                self.assertAlmostEqual(grad[i],(p[1]-q[1])/(2.*(a+b)),places=8)
                np.testing.assert_allclose(h[i], (p[2]-q[2])/(2.*(a+b)),atol=1.e-8)
            self.assertAlmostEqual(evaluate(-g,-e)[1],w,places=10)

    def test_static_work_and_receiver_inversion(self):
        m = self.ex
        saved = data("excursion.json")
        for r, audit in zip(saved["Q108"]["rows"], saved["Q109"]["rows"], strict=True):
            branch = r["path"][8:17]
            self.assertEqual(len(branch),9)
            self.assertAlmostEqual(branch[-1]["receiver_mm"], 1.5)
            self.assertAlmostEqual(branch[-1]["strain"]-branch[0]["strain"], m["SHEAR"])
            self.assertTrue(np.all(np.diff([s["voltage"] for s in branch]) > 0.))
            external = 0.
            charge_work = 0.
            for a,b in zip(branch[:-1],branch[1:],strict=True):
                external += -.5*(a["stress"]+b["stress"])*1.e6*m["AREA"]*m["L"]*(b["strain"]-a["strain"])
                charge_work += .5*(a["voltage"]+b["voltage"])*(b["charge"]-a["charge"])*m["AREA"]*9000.
            self.assertAlmostEqual(external,audit["outward"]["mechanical_J"], places=10)
            self.assertAlmostEqual(charge_work,audit["outward"]["electrical_J"], places=10)
            self.assertLess(abs(audit["outward"]["trapezoid_error_J"]),7.e-6)
            self.assertLess(audit["return_A"],.0001)
            self.assertLess(audit["loop"], 1.e-6)

    def test_snapshot_corruption_is_refused(self):
        ex = self.ex
        raw = (D/"excursion_scan.jsonl").read_text().splitlines()
        first = json.loads(raw[1])
        spec = next(ex["specimens"]())
        for key, value in (("field",100.),("least",-1.),("rms_error",.01),("strain",.09)):
            row = first["path"][8]
            saved = row[key]
            row[key]=value
            with self.assertRaises(ValueError):
                ex["verify"](spec, first, 4)
            row[key]=saved
        with self.assertRaises(ValueError):
            ex["analyze"]("\n".join(raw[:-1]))

    def test_electronic_moments_and_bad_origin(self):
        p = model("projection")
        raw = (D/"selected_dipoles.jsonl").read_text().splitlines()
        n = data("selected.json")["Q110"]
        for line, recorded in zip(raw[1:],n["rows"],strict=True):
            row = json.loads(line)
            xyz = np.array(row["xyz_A"])
            v = xyz[row["ends"][1]]-xyz[row["ends"][0]]
            self.assertAlmostEqual(row["dipole_D"]@v/np.linalg.norm(v),recorded["axial_D"],places=9)
            self.assertLess(recorded["fixed_imbalance"],.05)
        bad = json.loads(raw[1])
        bad["shift_error_D"] = 1.e-4
        with self.assertRaises(ValueError):
            p["analyze"]("\n".join([raw[0],json.dumps(bad),raw[2]]),selected=True)

    def test_laminate_scalar_limits(self):
        f = self.lam["laminate"]
        stiff = np.array([1.,2.,7.])
        dielectric = np.array([.2,.1,.1])
        mat = np.array([np.diag(z) for z in zip(stiff,dielectric,strict=True)])
        w = np.array([[.2,.3,.5]])
        for x,y in ((stiff,0),(dielectric,1)):
            self.assertAlmostEqual(f(mat,w,True)[0,y,y],1./sum(w[0]/x))
            self.assertAlmostEqual(f(mat,w,False)[0,y,y],sum(w[0]*x))
        with self.assertRaises(ValueError):
            self.lam["field"](mat,w,True,0.)
        with self.assertRaises(ValueError):
            f(mat,-w,True)

    def test_electromechanical_stack_continuity(self):
        a = self.lam
        matrices = np.array([[[2.,-.01],[.01,.0003]], [[7.,-.03],[.03,.0002]]])
        weights = np.array([[1.,0.],[0.,1.],[.33,.67]])
        for extra in (0.,.5,1.):
            stack = a["field"](matrices,weights,True,extra)
            parallel = a["field"](matrices,weights,False,extra)
            np.testing.assert_allclose(stack["voltage"][:2],parallel["voltage"][:2])
            local,d = a["direct"](matrices,weights[-1],extra)
            self.assertAlmostEqual(d,stack["charge"][-1])
            for c, state in zip(matrices,local,strict=True):
                np.testing.assert_allclose(c@state,[-a["PRESSURE"]-extra*a["SHEAR"],d],atol=1.e-12)
            self.assertAlmostEqual(weights[-1]@local[:,0],a["SHEAR"])
            expected = ((weights[-1]@local[:,1])+a["Z"]*d)*1.e6*a["H"]
            self.assertAlmostEqual(expected,stack["voltage"][-1])

    def test_mixture_same_roles_and_pure_limit(self):
        a = self.lam
        selected, others = a["population"]()
        self.assertEqual(len(selected)+len(others),96)
        for key in a["MODELS"]:
            m = a["data"](selected,key)[0]
            p = a["field"](m,np.eye(2),True,0.)
            expected = [self.ex["command"](s) for s in self.ex["specimens"]() if s["name"] == key]
            np.testing.assert_allclose(p["voltage"],expected,atol=1.e-6)
            np.testing.assert_allclose(p["max_shear"],a["SHEAR"],atol=1.e-12)
            higher = a["field"](m,np.eye(2),True,1.)
            np.testing.assert_allclose(p["margin"],(50.-p["voltage"])/(higher["voltage"]-p["voltage"]))


class MolecularOrder(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.n, cls.col, cls.tilt = map(model, ("neighbors", "columns", "tilt"))
        cls.u = (np.array([-3.7, -1., 2., 3.]), np.array([.2, .5, -.3, -.4]))
        cls.v = (np.array([-1., .1, 4.]), np.array([-.1, -.4, .5]))

    def test_four_state_sign_and_reversal(self):
        n, u, v = self.n, self.u, self.v
        for s in (-3., .125, 2.7):
            row = n["states"](u, v, 6., s)
            self.assertAlmostEqual(row["J"], n["states"](v, u, 6., -s)["J"], places=12)
            self.assertAlmostEqual(-row["J"], n["states"]((-u[0], u[1]), v, 6., s)["J"], places=12)
            for a, b in product((1, -1), repeat=2):
                h = row["mean"]-a*row["h1"]-b*row["h2"]-a*b*row["J"]
                self.assertAlmostEqual(h, row[("p" if a == 1 else "m")+("p" if b == 1 else "m")])
        # The leading far lateral term is repulsive for parallel equal dipoles.
        approx = -n["C"]*(u[0]@u[1])**2
        self.assertAlmostEqual(n["states"](u, u, 7000., 0.)["J"]*7000.**3/approx, 1., places=5)

    def test_quadrature_sign_and_same_dipole_counterexample(self):
        n = self.n
        profiles = [self.u, self.v]+[n["complement"](x) for x in (.5, -.5)]
        shifts = [-2.2, 0., 1.]
        matrix = n["table"](profiles, 6., shifts)
        for i, j, k in product(range(4), range(4), range(len(shifts))):
            direct = n["states"](profiles[i], profiles[j], 6., shifts[k])["J"]
            self.assertAlmostEqual(direct, matrix[i, j, k], places=9)
        self.assertLess(float(np.linalg.eigvalsh(matrix[:, :, 1])[-1]), 1.e-10)
        self.assertGreater(matrix[2, 3, 1], 0.)
        for p in profiles[2:]:
            self.assertAlmostEqual(n["moment"](p), 10.)
        # Independent average over normally distributed offsets.
        x, w = np.polynomial.hermite.hermgauss(36)
        avg = sum(wi*n["states"](self.u, self.v, 6., t*math.sqrt(2.))["J"]
                  for t, wi in zip(x, w, strict=True))/math.sqrt(math.pi)
        self.assertAlmostEqual(avg, n["table"](profiles, 6., [0.], 1.)[0, 1, 0], places=9)

    def test_order_and_stripe_wall_count(self):
        order, walls = self.n["sign_order"], self.col["walls"]
        threshold = math.asinh(1.)/2.
        self.assertEqual(order(threshold), 0.)
        self.assertGreater(order(threshold+.001), 0.)
        self.assertAlmostEqual(order(4.), 1.)
        for width in (1, 2, 3, 7, 8):
            n = np.arange(-4*width, 4*width+1)
            signs = (np.arange(2*width)//width) % 2
            brute = [np.mean(signs != np.roll(signs, s)) for s in n]
            np.testing.assert_allclose(walls(n, width), brute, atol=1.e-15)

    def test_column_cancellation_and_form_factor(self):
        t, col, u = self.tilt, self.col, self.u
        d = np.array([6., 18., 90.])
        v = col["interactions"](u, self.v, d, 1.25)
        reference = [self.n["states"](u, self.v, r, 1.25)["pp"] for r in d]
        np.testing.assert_allclose(v, reference, atol=1.e-12)
        k, step = np.array([0., .15, .5, 1.33]), 2.e-5
        def intensity(k):
            dz = u[0][:, None]-u[0]
            return np.array([u[1]@np.cos(f*dz)@u[1] for f in k])
        f, df, ddf = t["form"](u, k)
        lo, central, hi = [intensity(k+x) for x in (-step, 0., step)]
        np.testing.assert_allclose(f, central, atol=1.e-14)
        np.testing.assert_allclose(df, (hi-lo)/(2*step), atol=1.e-7)
        np.testing.assert_allclose(ddf, (hi+lo-2*central)/step**2, atol=5.e-6)

    def test_column_curvature_and_unstable_rejection(self):
        t, p = self.tilt, 27.
        a, b = [t["direct"](self.u, p, False, 0., count) for count in (300, 600)]
        np.testing.assert_allclose((4*b-a)/3., [0., 0., t["internal"](self.u, p)], atol=2.e-8)
        for h in ([.5, 2., .5], [1., 1., 1.], [-1., 0., 1.]):
            self.assertFalse(t["response"](h, .02)["stable"])
        r = t["response"]([5., 1., 2.], .02)
        self.assertTrue(r["stable"])
        self.assertAlmostEqual(r["active_M_MPa"], 4.5)
        self.assertAlmostEqual(r["active_e_mC_m2"], 10.)

    def test_analytical_slide_minimum(self):
        opt = model("slide")["optimize"]
        k, phase = np.array([.25, .50]), 1.22
        row = opt(k, np.array([1., -.3])*np.exp(1j*phase*k))
        self.assertAlmostEqual(row["s_A"], phase+math.pi/k[0], places=11)
        self.assertAlmostEqual(row["relative"], -1.3)
        self.assertAlmostEqual(row["curvature_A2"], k[0]**2+.3*k[1]**2)
        self.assertGreater(row["gain"], 0.)


class SpatialPacking(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.ew = model("ewald")
        cls.cell = cls.ew["cell"]
        cls.geom, cls.atoms, _ = next(cls.cell["source"]())

    def test_parity_including_skipped_origin_and_ties(self):
        delta = np.array([0., 3., 3.+3.j, -16.+29.j, 7.-18.j, -3.+8.j, 5.99-.1j])
        for odd in (True, False):
            correct = np.min([abs(delta-6.*complex(i, j)) for i, j in product(range(-8, 9), repeat=2)
                              if (i or j) and (i+j) % 2 == odd], axis=0)
            np.testing.assert_allclose(self.cell["wd"]["transverse"](delta, 6., odd), correct, atol=1.e-13)

    def test_witnesses_and_box_caps(self):
        c = self.cell
        center = np.array([.379, 2.9, .354, 31.8])
        rng = np.random.default_rng(102)
        for opposite, fixed in product((True, False), (None, 8.)):
            half = np.array([.042, .07, .03, .0 if fixed else 1.1])
            low, high = c["angular_boxes"](self.geom, opposite, fixed)(tuple(center), tuple(half))
            def brute(v):
                return c["explicit"](self.geom, v, opposite, c["spacing"](v[3], fixed), self.atoms)[0]
            self.assertAlmostEqual(low, brute(center), places=12)
            for sample in center+rng.uniform(-1., 1., size=(8, 4))*half:
                self.assertLessEqual(brute(sample), high+1.e-12)
            a, b = c["coordinates"](self.geom, center, opposite)
            self.assertAlmostEqual(np.linalg.det(a[:3]-a[5]), np.linalg.det(b[:3]-b[5]), places=10)
            np.testing.assert_allclose(a@a.T, b@b.T, atol=1.e-11)

    def test_ewald_separated_lines_and_charges(self):
        e = self.ew
        z = np.array([-2., .2, 2.5])
        q = np.array([.25, .3, -.55])
        p, a = .6, 4.3
        charges = np.array([q, q])
        def points(s, sign):
            xyz = np.zeros((2, len(z), 3))
            xyz[0, :, 0] = z
            xyz[1, :, 0] = sign*z+s
            xyz[1, :, 1] = e["D"]
            return xyz
        first = e["periodic"](points(p, 1), charges)
        second = e["periodic"](points(a, -1), charges)
        self.assertAlmostEqual(second["conducting"]-first["conducting"], e["independent"]((z, q), p, a), places=8)
        self.assertAlmostEqual(second["additional"], 0.)
        self.assertGreater(first["additional"], 0.)
        scaled = e["periodic"](points(p, 1)+[1., -3., -1.], -2.*charges, alpha=.33, cut=6.)
        for name in ("conducting", "spherical", "additional"):
            self.assertAlmostEqual(4.*first[name], scaled[name], places=8)
        with self.assertRaises(ValueError):
            e["periodic"](points(p, 1), charges+.01)
        with self.assertRaises(ValueError):
            e["periodic"](np.repeat(points(p, 1)[:1], 2, axis=0), charges)

    def test_free_arcs_and_conditional_draws(self):
        gaps = model("clear_cells")["gaps"]
        centers, widths = np.array([0., 3., 4., 9.]), np.array([1., .5, 1., 1.5])
        intervals = gaps(centers, widths, 10.)
        self.assertEqual(intervals, [(1., 2.5), (5., 7.5)])
        self.assertEqual(gaps(centers, widths+5., 10.), [])
        draw = model("cell_sample")["draw"]
        arcs = [(i, -i, *ab) for i, ab in enumerate(intervals)]
        values = draw(arcs, 181)
        np.testing.assert_array_equal(values, draw(arcs[::-1][::-1], 181))
        self.assertEqual(set(values[:, 0]), {0., 1.})
        for i, j, s in values:
            self.assertEqual(i, -j)
            start, stop = intervals[int(i)]
            self.assertTrue(start <= s < stop)

    def test_cell_weights_and_field_reversal(self):
        weights, order = model("cell_sample")["weights"], model("poling")["order"]
        u = np.array([-1.2, .4, 1.5, 2.])
        q = np.exp(-2.*u)
        row = weights(u, .13)
        self.assertAlmostEqual(row["logZ"], math.log(.13*q.mean()))
        self.assertAlmostEqual(row["effective"], q.sum()**2/(q@q))
        self.assertAlmostEqual(weights(u+500., .13)["logZ"], row["logZ"]-1000.)
        for copies in (1, 5, 100):
            for delta in (-3., 0., .7):
                h = .07
                probs = softmax(copies*np.array([delta+2*h, 0., 0., delta-2*h]))
                value = order(delta, h, copies)
                self.assertAlmostEqual(value, probs[0]-probs[-1])
                self.assertAlmostEqual(value, -order(delta, -h, copies))
            self.assertAlmostEqual(order(0., .3, copies), math.tanh(.3*copies))


class StructuralControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.st = model("strips")
        cls.fill, cls.reg = cls.st["fill"], cls.st["reg"]
        cls.so, cls.pv, cls.room = cls.reg["so"], cls.reg["pv"], cls.reg["room"]
        cls.ca, cls.fa, cls.tr = cls.so["ca"], cls.so["fa"], cls.so["tr"]
        cls.raw, cls.body = cls.ca["population"]()[2][0]
        cls.item = cls.fill["selected"]()
        cls.root = cls.st["build"](cls.item)

    def test_plane_is_a_rigid_turn_only_to_first_order(self):
        n, r = self.body["n"], self.body["positions"]
        t = self.fa["around"](n, 8)[3]
        motion = np.outer(r@t, n)
        np.testing.assert_allclose(motion, np.cross(np.cross(t, n), r), atol=1.e-10)
        for f in (.04, -.04, .08):
            displaced = r+f*motion
            np.testing.assert_allclose(displaced@displaced.T-r@r.T, f*f*np.outer(r@t, r@t), atol=1.e-11)
        with self.assertRaises(ValueError):
            self.fa["direction"](np.zeros(3))

    def test_azimuth_and_absolute_moment(self):
        for dot, radial in ((0., 0.), (0., 1.), (-.5, 1.), (1., .25), (-1., 1.)):
            direct = np.mean(abs(dot+radial*np.cos(np.arange(50000)*2.*np.pi/50000)))
            self.assertAlmostEqual(self.fa["absolute"](dot, radial), direct, places=8)
        self.assertRaises(ValueError, self.ca["directions"], self.body, 8)

    def test_split_molecular_constraint_against_direct_inverse(self):
        rng = np.random.default_rng(142)
        m = rng.normal(size=(26, 26))
        h = np.linalg.inv(m.T@m+20.*np.eye(26))
        k = self.tr["K"]
        gain = self.tr["grip"](h, 1.)[0]
        stiff = np.linalg.inv(h)
        stiff[17:, 17:] += np.eye(9)*k/4.
        np.testing.assert_allclose(np.linalg.inv(stiff), gain, atol=1.e-14)
        self.assertRaises(ValueError, self.tr["grip"], h, 1.001)
        self.assertRaises(ValueError, self.ca["grip"]["shift"], h, 0.)

    def test_tripod_packed_hessian_requires_stability(self):
        ref = self.raw["grids"][1]
        self.tr["recover"](ref)
        self.assertRaises(ValueError, self.tr["recover"], dict(ref, minimum=-1.))
        self.assertRaises(ValueError, self.tr["recover"], dict(ref, h=ref["h"][:-1]))

    def test_independent_normal_and_roll_rules(self):
        h = self.tr["recover"](self.raw["grids"][1])
        k = self.ca["K"]
        mid = self.ca["grip"]["shift"](h, 2.*k)
        direct = self.ca["linear"](self.body, mid, 32)
        old = self.tr["coefficients"](self.body, mid, self.body["n"], 2., k=2.*k)[1]
        np.testing.assert_allclose(direct, old[:, :4], rtol=1.e-7, atol=1.e-16)
        self.assertTrue(np.all(direct[:, 1] < 0.))

    def test_chemical_charge_and_force_witnesses_are_bound(self):
        data0 = (D/"tripod_dipoles.jsonl").read_bytes()
        mod = model("tripod_moments")
        lines = [json.loads(t) for t in data0.splitlines()]
        lines[1]["population"] += .1
        self.assertRaises(ValueError, mod["analyze"], "\n".join(map(json.dumps, lines)))
        lines = [json.loads(t) for t in (D/"cage_primary.jsonl").read_bytes().splitlines()]
        self.ca["analyze"]("primary", "\n".join(map(json.dumps, lines)), self.body["density"])
        lines[2]["components"][0][1] += 1.
        self.assertRaises(ValueError, self.ca["analyze"], "primary", "\n".join(map(json.dumps, lines)), self.body["density"])

    def test_correlated_springs_recover_physical_stiffness(self):
        so = self.so
        r = so["grips"](self.body)
        k = np.linalg.inv(so["shells"](r, 1.5))*so["spring"](1.5)*500.
        q = so["ENDS"]
        rng = np.random.default_rng(263)
        block = rng.normal(size=(26, 26))
        bare = block.T@block+np.eye(26)
        initial = bare.copy()
        initial[np.ix_(q, q)] += so["PREVIOUS"]
        actual = so["replace"](np.linalg.inv(initial), so["PREVIOUS"], k)
        bare[np.ix_(q, q)] += k
        np.testing.assert_allclose(actual, np.linalg.inv(bare), atol=1.e-13)
        self.assertRaises(ValueError, so["replace"], np.eye(26), k, -k)
        self.assertRaises(ValueError, so["shells"], np.zeros((6, 3)), 2.)

    def test_touching_shell_law_is_continuous(self):
        x = np.zeros((6, 3))
        x[:, 0] = np.arange(6)*2.
        target = np.diag([.625, .4375, .4375])
        for step in (0., 1.e-8, -1.e-8):
            w = self.so["shells"](x, 1.+step)
            np.testing.assert_allclose(w[:3, 3:6], target, atol=1.e-8)
            np.testing.assert_allclose(w[:3, :3], np.eye(3))

    def test_rigid_turn_keeps_six_bonds_motion_free(self):
        b, r, rule, mats, shell = self.so["prepare"](self.raw, self.body)
        k = shell[1.5]*self.so["spring"](1.5)*500.
        h = self.so["replace"](mats[-1], self.ca["K"]*np.eye(18), k)
        m, p = self.reg["fr"]["rotate"](b, r, rule, h, k)
        self.assertLess(abs(m), .05)
        np.testing.assert_allclose(p[:, 0], p[:, 1], atol=1.e-9)
        self.assertGreater(self.so["response"](b, r, h, k, rule)[1][0, 0], 1.e7)

    def test_frame_tangents_from_independent_differences(self):
        fr = self.reg["fr"]
        law = (.014, 4.e-5, -1.e-5)
        def point(x, field):
            return fr["point"](law, .25, 50., x, field)
        x, e, h = -.045, 5., 1.e-5
        row = point(x, e)
        self.assertAlmostEqual((point(x+h, e)["value"]-point(x-h, e)["value"])/(2*h), row["stress"], places=8)
        self.assertAlmostEqual((point(x, e+h)["value"]-point(x, e-h)["value"])/(2*h), -row["D"], places=9)
        def fixed(z):
            c = point(z, 0.)
            f = (row["V"]-c["V"])/(point(z, 1.)["V"]-c["V"])
            return point(z, f)
        for field, key in (("stress", "M"), ("D", "slope")):
            self.assertAlmostEqual((fixed(x+h)[field]-fixed(x-h)[field])/(2*h), row[key], places=7)

    def test_full_frame_path_work(self):
        fr = self.reg["fr"]
        path = fr["trace"]((.012, 4.e-5, -1.8e-5), .5, 100., 2048)
        w = np.trapezoid(path["V"]/fr["H"], path["D"])+np.trapezoid(path["stress"], path["x"])
        self.assertAlmostEqual(w, path["energy"][-1]-path["energy"][0], places=9)
        self.assertAlmostEqual(path["V"][0], 0., places=8)
        self.assertAlmostEqual(path["travel"][-1], 1.5, places=9)

    def test_lattice_scaling_and_no_null_rotation_charge(self):
        lat = self.reg["lat"]
        q = lat["sums"](5, .25, 100.)
        np.testing.assert_allclose(lat["direct"](5, .25, 100.), q, rtol=1.e-8)
        np.testing.assert_allclose(lat["sums"](5, .50, 200.), q/2.)
        n = np.array([[0., .001, .3], [-.001, 0., .6], [-.3, -.6, 0.]])
        np.testing.assert_allclose(lat["distort"](n), [0., 0.])
        self.assertRaises(ValueError, lat["sums"], 6, .5, 100.)

    def test_disk_integral_and_sliding_derivatives(self):
        pv = self.pv
        for full in (False, True):
            q = pv["geometry"](dict(a=32., G=.25, B=50., v=.6), 1., full)
            slip = 1.e13 if full else 0.
            x, dx = .078, 1.e-5
            t = pv["mechanics"](x, q, slip)
            u = pv["distortion"](np.array([x]), full)[0]
            disk = q["Gp"]*np.pi*q["r"]**4/(4.*q["h"]*q["a"]**3)*np.sum(u*u)
            length = np.hypot(1., x)
            ref = .5*q["B"]*(length-1.)**2+disk
            if full:
                ref += .5*q["B"]*(1.-1./length)**2+.5*q["t"]*slip*1.e-15*(x/length)**2
            self.assertAlmostEqual(t[0], ref, places=11)
            other = np.subtract(pv["mechanics"](x+dx, q, slip), pv["mechanics"](x-dx, q, slip))
            np.testing.assert_allclose(other[:2]/(2.*dx), t[1:], rtol=1.e-7)

    def test_polar_wall_fields_have_the_required_sign(self):
        q = self.pv["wall"](dict(p=.04, cl=2.e-5), .7, .05)
        self.assertGreater(q["gap"], 0.)
        self.assertLess(q["solid"], 0.)
        self.assertAlmostEqual(.05*q["gap"]+.95*q["solid"], 0., places=10)
        self.assertAlmostEqual(.5*.7*.04*.95*abs(q["solid"]), q["energy"], places=10)

    def test_forbidden_disks_and_axial_period(self):
        geom = self.item["geom"]
        x = self.item["pack"]["fraction"]
        self.assertGreaterEqual(self.room["explicit"](geom, x, 1.), 1.)
        self.room["interval"](geom, x)
        invalid = dict(x, basis=(np.array(x["basis"])*.5).tolist())
        self.assertRaises(ValueError, self.room["explicit"], geom, invalid, 1.)
        self.assertRaises(ValueError, self.room["interval"], geom, invalid)
        self.assertEqual(self.room["span"](0, 0), 0.)
        self.assertAlmostEqual(self.room["span"](4, 8), 2./3.)
        self.assertLess(self.item["pack"]["flat"]["fraction"], self.room["disk"](geom)["upper"])

    def test_disk_argument_matches_hard_sphere(self):
        body = dict(xyz=np.zeros((1, 3)), radii=np.array([1.5]), volume=14., length=3., period=3.1)
        excluded = self.room["disk"](body)
        self.assertAlmostEqual(excluded["disk_A"], 3., places=6)
        self.assertAlmostEqual(excluded["upper"], 14./(13.5*np.sqrt(3.)), places=6)

    def test_ordered_electrical_response_against_full_layer_solution(self):
        unit = (np.array([.04, -.0002, .002]), np.array([[.5, -.1, .12], [-.1, 1., .2], [.12, .2, 1.2]])*1.e-5)
        a, f = self.reg["STRIP"], .73
        x = -.062
        p, eps, normal = self.reg["material"](unit, x, f)
        z = np.array([x, 0., -1.])/np.hypot(1., x)
        test = np.stack([z, [0., 0., 1.]])
        for field in (0., 4.2, 9.1):
            transverse = self.reg["lateral"](normal, field)
            disp = []
            for direction, fy in zip(test, transverse[:2]):
                e = field*direction+np.array([0., fy, 0.])
                disp.append(f*(unit[0]+unit[1]@e)+3.*self.reg["EPS"]*e)
            np.testing.assert_allclose(np.array(disp)[:, 1], transverse[2]*3.*self.reg["EPS"], atol=1.e-12)
            measured = a*np.sum(test*disp)+(1.-2.*a)*3.*self.reg["EPS"]*field
            self.assertAlmostEqual(measured, p[0]+eps[0]*field, places=11)
        dx = 1.e-5
        for j in range(2):
            high, low = [self.reg["material"](unit, u, f)[j] for u in (x+dx, x-dx)]
            np.testing.assert_allclose(np.subtract(high[:2], low[:2])/(2.*dx), (p, eps)[j][1:], atol=1.e-10)

    def test_minimum_angle_and_boundary_wrap(self):
        lr = model("loaded_roll")
        self.assertEqual(lr["longest"]([0, 1, 8, 9], 10), 4)
        self.assertEqual(lr["longest"]([], 10), 0)
        self.assertEqual(lr["longest"](list(range(10)), 10), 10)
        self.assertEqual(len(lr["possible"](self.item["tensor"])), 1440)
        self.assertRaises(ValueError, lr["longest"], [0, 0], 8)

    def test_short_head_uses_the_same_nitrile_geometry(self):
        record = self.item
        np.testing.assert_allclose(record["tensor"][0][:, 1:], 0., atol=1.e-10)
        self.assertAlmostEqual(record["ref"]["electronic_D"][0], record["ref"]["axial_D"][2])
        self.assertEqual(record["ref"]["index"], 0)
        self.assertGreater(record["ref"]["polarization"][2], record["ref"]["polarization"][1])
        self.assertFalse(data("axial.json")["Q152"]["groups"]["CN"]["success"])

    def test_population_and_adjusted_surface_rows(self):
        arrays = [self.st["array"](self.root, name) for name in self.st["CODES"]]
        for z in arrays:
            rows = self.st["rows"](self.root, z)
            self.assertEqual(z["count"], math.prod(rows.shape[:2]))
            f = z["count"]*self.item["geom"]["volume"]/(z["period"]*self.root["a"]*self.root["t"])
            self.assertAlmostEqual(2.*self.reg["STRIP"]*f, .70)
            self.assertGreater(self.st["geometry"](self.root, z)["clearance_A"], 0.)
        for z, trial in zip(arrays[::2], arrays[1::2], strict=True):
            m = int(z["code"][1:])
            self.assertAlmostEqual(z["period"]*(m-1), trial["period"]*m)
        self.assertRaises(ValueError, self.st["array"], self.root, "A41")


class InterfacialControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.el = model("elastic_scan")
        cls.s = cls.el["su"]
        cls.sc = cls.s["scan"]
        cls.st = cls.s["st"]
        cls.cases = list(cls.el["strip_data"]())

    def test_rational_cancellation_keeps_every_mth_mode(self):
        for m in (4, 43, 81):
            n = np.arange(1, m+2)
            expected = (n % m == 0).astype(float)
            np.testing.assert_array_equal(self.s["geometric"](m, m+1, m), expected)
            for k in (7, m-1, m+1, 2*m+1):
                brute = np.mean(np.exp(2.j*np.pi*np.outer(np.arange(k)*(m-1.)/m, n)), axis=0)
                np.testing.assert_allclose(brute, self.s["geometric"](k, len(n), m), atol=2.e-12)
        self.assertRaises(ValueError, self.s["geometric"], 0, 12, 2)

    def test_face_grouping_against_individual_lattice_pairs(self):
        root = self.st["build"](self.st["fill"]["selected"]())
        for a, b in self.sc["CONTACTS"][2:]:
            t = self.sc["tables"](root, a, b)
            wave = 2.*np.pi*7/t["left"]["period"]
            positions, weights = self.sc["pairs"](t, wave)
            left, right = [self.st["rows"](root, t[k]) for k in ("left", "right")]
            delta = t["atom"]
            used = []
            for p, z in zip(positions, weights, strict=True):
                # Direct accumulation over all row pairs for a few low-separation contacts.
                if len(used) == 7 or abs(z) < .01:
                    continue
                total = 0.j
                for i in range(1+int((p[0]-t["bound"])/t["left"]["normal"])):
                    ref = left[:, -1-i]
                    j = np.rint((p[0]-root["a"]+ref[:, None, 0]-right[None, :, 0, 0])/t["right"]["normal"])
                    v, w = np.nonzero((abs(j-np.rint(j)) < 1.e-8) & (j >= 0.) &
                                      (abs(right[None, :, 0, 1]-ref[:, None, 1]-p[1]) < 1.e-7))
                    test = right[w, j[v, w].astype(int)]-ref[v]
                    same = abs(test[:, 0]+root["a"]-p[0]) < 1.e-7
                    total += sum(np.exp(1.j*wave*test[same, 2]))
                self.assertAlmostEqual(abs(z-total), 0., places=7)
                used.append(p)
            self.assertGreater(len(used), 0)
            self.assertTrue(np.isfinite(delta).all())

    def test_direct_potential_transform_and_harmonic_tail(self):
        self.assertLess(self.s["kernel_check"](), 1.e-9)
        for v in self.cases:
            self.assertGreater(v["first"], 0.)
            self.assertLess(v["first"], 1.e-23)

    def test_force_and_curvature_units(self):
        r = self.s["peaks"](np.array([[.001]]), np.array([.2]))[0]
        np.testing.assert_allclose(r, [2., 2., 4.e15], rtol=1.e-12)
        coef = np.zeros((7, 2), dtype=complex)
        coef[0] = .001
        waves = np.arange(1, 8)*.2
        null = self.s["noise"](coef, waves, 7, 7, 0.)
        np.testing.assert_array_equal(null, [0., 0.])
        # Completely decorrelated phases give the single harmonic rms reduced by sqrt(N).
        noisy = self.s["noise"](coef, waves, 7, 7, 1000.)
        np.testing.assert_allclose(noisy, np.array([2., 2.])/np.sqrt(14.))

    def test_elastic_chain_translation_symmetry(self):
        for case in self.cases[::4]:
            sim = self.el["system"](case)
            n = case["m"]
            u = np.cos(np.arange(n)*.23)*.16
            y, g, h = self.el["evaluate"](sim, u, .8)
            alt = self.el["evaluate"](sim, np.roll(u, -1), .8+case["b"])
            self.assertAlmostEqual(y, alt[0], places=9)
            np.testing.assert_allclose(np.roll(g, -1), alt[1], atol=1.e-9)
            np.testing.assert_allclose(np.roll(h, (-1, -1), axis=(0, 1)), alt[2], atol=1.e-9)

    def test_elastic_chain_derivatives_at_off_equilibrium_pose(self):
        sim = self.el["system"](self.cases[0])
        u = np.sin(np.arange(len(sim["x"])))
        v = np.arange(len(u))*.01
        h = 1.e-4
        _, grad, hess = self.el["evaluate"](sim, u, .45)
        pos, neg = (self.el["evaluate"](sim, u+s*h*v, .45) for s in (1, -1))
        self.assertAlmostEqual((pos[0]-neg[0])/(2*h), v@grad, places=7)
        np.testing.assert_allclose((pos[1]-neg[1])/(2*h), hess@v, rtol=1.e-6, atol=1.e-8)

    def test_zero_corrugation_has_no_retained_load(self):
        reference = self.cases[0]
        case = dict(reference, coeff=np.zeros_like(reference["coeff"]))
        model0 = self.el["system"](case)
        u, result = self.el["relax"](model0, np.zeros(case["m"]), .75)
        np.testing.assert_array_equal(u, 0.)
        self.assertEqual(result[0], 0.)
        self.assertEqual(result[1], 0.)
        self.assertAlmostEqual(result[3], model0["elastic"], places=12)


class CrystalControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cr = model("crystal")
        cls.st = cls.cr["st"]
        cls.ps = model("prestress")
        cls.obj = cls.cr["fill"]["selected"]()
        cls.root = cls.st["build"](cls.obj)
        cls.strip = cls.st["array"](cls.root, "A42")

    def test_isotropic_sphere_and_ill_defined_responses(self):
        from scipy.stats import ncx2
        p = self.cr["sphere"]
        xyz = np.array([1., .1, -.4])
        for sigma in (.12, .9):
            expected = ncx2.cdf(1.2**2/sigma**2, df=3, nc=xyz@xyz/sigma**2)
            self.assertAlmostEqual(p(xyz, 1.2, sigma**2*np.eye(3)), expected, places=11)
        for c in (np.zeros((3, 3)), np.diag([1., 1., -1.])):
            with self.assertRaises(ValueError):
                p(xyz, 1., c)

    def test_gaussian_contact_invariant_to_rotating_covariance_and_pair(self):
        p = self.cr["sphere"]
        xyz = np.array([2.9, .3, -.5])
        c = np.array([[.3, -.06, 0.], [-.06, .2, .01], [0., .01, .05]])
        t = expm(np.array([[0., .3, .7], [-.3, 0., .22], [-.7, -.22, 0.]]))
        self.assertAlmostEqual(p(t@xyz, 2.85, t@c@t.T), p(xyz, 2.85, c), places=11)
        self.assertAlmostEqual(p(-xyz, 2.85, c), p(xyz, 2.85, c), places=11)

    def test_one_site_and_rotated_periodic_cover(self):
        f = self.cr["nearest"]
        v = np.array([[5., 0., 0.], [1., 4., 0.], [2., 2., 5.]])
        t = f(np.zeros((1, 3)), np.array([1.5]), v)
        self.assertAlmostEqual(t["gap_A"], math.sqrt(17.)-3., places=12)
        self.assertEqual(t["image"], [0, 1, 0])
        v[2] -= v[1]
        self.assertAlmostEqual(f(np.zeros((1, 3)), np.array([1.5]), v)["ratio"], math.sqrt(17.)/3.)

    def test_centered_images_and_explicit_geometry(self):
        cell = self.cr["basis"](self.root, self.strip)
        deformed = self.cr["basis"](self.root, self.strip, .017)
        self.assertAlmostEqual(np.linalg.det(cell), np.linalg.det(deformed), places=10)
        rows = self.ps["images"](cell, 21.)
        expected = [v for n in product(range(-6, 7), repeat=3) if n > (0, 0, 0)
                    and np.linalg.norm(v := n@cell) <= 21.]
        np.testing.assert_allclose(rows, expected)

    def test_lattice_energy_derivatives_by_direct_displacements(self):
        v = np.array([[4., 5., 3.], [-3., 2., 5.]])
        d = np.array([[-1., 1., 0.], [2., 0., -1.]])
        radius = np.array([2.55, 3.4])
        def energy(x):
            return .05/self.ps["KT"]*sum(((r/np.linalg.norm(w*[math.exp(-x), 1., math.exp(x)]+u))**6-1.)**2-1.
                                           for w in v for u, r in zip(d, radius, strict=True))
        exact = self.ps["pair_sum"](v, d, radius).sum(axis=0)
        h = .0003
        finite = self.ps["five"]([energy(i*h) for i in range(-2, 3)], h)
        np.testing.assert_allclose(finite, exact, atol=2.e-8, rtol=2.e-7)

    def test_prestress_from_separate_reciprocal_force_sum(self):
        # Use a much higher splitting parameter. The omitted real-space term
        # decays with erfc(alpha*r), alpha*r > 5 on every intermolecular pair.
        # Same-molecule terms have zero derivative since the geometry is fixed.
        xyz, unit = self.root["body"]["xyz"], self.ps["KTA"]
        alpha = 2.2
        for row in data("prestress.json")["Q166"]["cells"]:
            strip = self.st["array"](self.root, row["code"])
            cell = self.cr["basis"](self.root, strip)
            volume = np.linalg.det(cell)
            limit = 2.*alpha*6.
            n = np.ceil(limit*np.linalg.norm(cell, axis=1)/(2.*np.pi)).astype(int)
            self.assertLess(max(n), 50)
            # Keep positive half of the reciprocal lattice in reverse lexical order.
            i = np.indices(2*n+1).reshape(3, -1).T-n
            i = i[(i[:, 2] > 0) | ((i[:, 2] == 0) & ((i[:, 1] > 0) | ((i[:, 1] == 0) & (i[:, 0] > 0))))]
            waves = np.linalg.solve(cell, 2.*np.pi*i.T).T
            k = waves[np.linalg.norm(waves, axis=1) <= limit]
            out = np.zeros(2)
            for beg in range(0, len(k), 2048):
                w = k[beg:beg+2048]
                dw = w*[1., 0., -1.]
                d2 = np.sum(w*w, axis=1)
                phase = np.exp(1.j*(w@xyz.T))
                amp = phase@self.root["charge"].T
                derivative = (1.j*(dw@xyz.T)*phase)@self.root["charge"].T
                relative = -2.*np.sum(w*dw, axis=1)*(1./d2+.25/alpha**2)
                slope = 2.*(amp.conj()*derivative).real+relative[:, None]*abs(amp)**2
                out += (np.exp(-.25*d2/alpha**2)/d2)@slope
            pressure = 4.*np.pi*self.ps["ew"]["C"]*out*unit/volume**2
            np.testing.assert_allclose(pressure, [row[k]["electric_T"] for k in ("mmff", "alternate")],
                                       atol=1.e-4, rtol=1.e-5)

    def test_internal_stress_enters_as_shear_curvature(self):
        for t in data("prestress.json")["Q167"]["cases"]:
            def energy(g):
                q = .5*np.log1p(g*g)
                return t["shift"]*q+.5*t["C"]*q*q
            h = 2.e-5
            actual = (energy(h)-2.*energy(0.)+energy(-h))/(h*h)
            self.assertAlmostEqual(actual, t["net"][0]-t["fixed"][0], places=6)


class NeighborhoodControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.w = model("waves")
        cls.pr = cls.w["pr"]
        cls.item = cls.w["cr"]["fill"]["selected"]()
        cls.root = cls.w["st"]["build"](cls.item)

    def example(self, i):
        return self.w["reload"](self.item, self.root, data("neighborhood.json")["Q168"]["rows"][i])

    def test_buffered_dimer_and_radial_derivatives(self):
        _, _, maximum = self.pr["buffered_pairs"](self.root)
        self.assertLess(max(maximum), 1.e-7)
        r = np.linspace(2.8, 10., 9)
        for law in (False, True):
            for d in (r, np.array([3.4])):
                h = 1.e-5
                a, b, c = (self.pr["radial"](d+h*j, 3.4, .037, law) for j in (-1, 0, 1))
                np.testing.assert_allclose((c[0]-a[0])/(2.*h), b[1], rtol=1.e-7, atol=1.e-9)
                np.testing.assert_allclose((c[1]-a[1])/(2.*h), b[2], rtol=1.e-7, atol=1.e-8)

    def test_contact_switch_is_twice_smooth(self):
        for x in (14., 15., 17.999, 18.):
            a, b, c = (self.pr["switches"](x+1.e-5*i, 14., 18.) for i in (-1, 0, 1))
            self.assertAlmostEqual((c[0]-a[0])/2.e-5, b[1], places=7)
            self.assertAlmostEqual((c[1]-a[1])/2.e-5, b[2], places=5)

    def test_rigid_tangent_energy_with_geometric_term(self):
        direction = np.array([.6, -.7, .9, .2, -.4, -.5])
        step = .0007
        for i in (0, 9):
            sys0, pose, point, packed = self.example(i)
            for base in (pose, self.pr["origin"]()):
                f = self.pr["evaluate"](sys0, base)
                g = self.pr["uniform"](sys0, f)
                path = [self.pr["evaluate"](sys0, self.pr["apply_turn"](base, n*step*direction))["y"]
                        for n in range(-2, 3)]
                finite = self.w["ps"]["five"](path, step)
                self.assertAlmostEqual(finite[1], direction@f["g"], places=6)
                self.assertAlmostEqual(finite[2], direction@g@direction, places=5)
            self.assertAlmostEqual(np.linalg.norm(point["g"]), 0., places=6)

    def test_explicit_complex_three_site_curvature(self):
        sys0, pose, point, packed = self.example(1)
        wave = np.array([0., 1./3., 0.])
        h = self.pr["wave"](sys0, point, packed, wave)
        self.assertGreater(np.max(abs(h.imag)), .01)
        vector = np.array([.2+.2j, -.4-.1j, .1j, .6+.1j, .3-.2j, -.4+.4j])
        cell = np.array([[1, 0, 0], [0, 3, -1], [0, 0, 1]])@sys0["cell"]
        lo, hi = sys0["size"][:2]
        cutoff = hi+2.*(np.max(np.linalg.norm(sys0["x"], axis=1))+np.linalg.norm(sys0["cell"][1])+1.)
        shifts = self.w["ps"]["images"](cell, cutoff)
        s, e = sys0["s"], sys0["e"]
        def energy(scale):
            sites, stored = [], 0.
            for n in range(3):
                delta = scale*(vector*np.exp(2.j*np.pi*n/3.)).real
                a, b = self.pr["apply_turn"](pose, delta)
                y = sys0["x"]@a.T+b
                motion = (y-sys0["x"])[sys0["idx"]].ravel()
                stored += .5*motion@sys0["K"]@motion
                sites.append(y+sys0["cell"][1]*(n-1))
            y = np.array(sites)
            self.assertLess(np.linalg.norm(y-y.mean(axis=(0, 1)), axis=2).max()*2.+hi, cutoff)
            # Direct primitive supercell sum with no reference to lattice-wave phases.
            from scipy.spatial.distance import cdist
            def radial(z, w):
                r = cdist(z, w)
                within = r < hi
                return self.pr["radial"](r[within], s[within], e[within], True)[0]@self.pr["switches"](
                    r[within], lo, hi)[0]
            for i, z in enumerate(y):
                for j, w in enumerate(y):
                    if i < j:
                        stored += radial(z, w)
                    for shift in shifts:
                        stored += radial(z, w+shift)
            coul = self.pr["ew"]["periodic"](y, np.tile(sys0["q"], (3, 1)), cell, .29, 6.2)
            return stored/3.+coul["conducting"]
        step = .0015
        result = self.w["ps"]["five"]([energy(t*step) for t in range(-2, 3)], step)
        self.assertAlmostEqual(point["y"], result[0], places=6)
        self.assertAlmostEqual((vector.conj()@h@vector).real*.5, result[2], places=4)

    def test_conjugate_symmetry_and_no_support_translation(self):
        for i in (2, 13):
            sys0, pose, point, packed = self.example(i)
            q = np.array([.28, -.4, .16])
            f, b = [self.pr["wave"](sys0, point, packed, a) for a in (q, -q)]
            np.testing.assert_allclose(f, b.conj(), atol=1.e-9)
            g = self.pr["uniform"](sys0, point)
            np.testing.assert_allclose(g[:3], packed["support"][:3], atol=1.e-9)

    def test_doubled_cell_and_unstable_mode_refusal(self):
        cases = data("neighborhood.json")["Q168"]["rows"]
        for t in cases:
            if "direct" in t:
                self.assertLess(t["direct"]["error"], 1.e-4)
            if not t["fine"]["stable"]:
                self.assertIn("next", t["fine"]["failure"])
                self.assertNotIn("thermal", t["fine"])


class MountedStackControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.en = model("centering")
        cls.wv = cls.en["sp"]["wv"]
        cls.laws = cls.en["materials"]()

    def test_uniform_elastic_relaxation_reduces_affine_cost(self):
        for t in data("strain_path.json")["Q174"]["rows"]:
            for z in t["fine"]:
                self.assertGreater(z["derivative"]["lowest"], 0.)
                self.assertLess(z["derivative"]["schur"], 1.e-4)
                self.assertAlmostEqual(z["fixed_C"]-z["weighted_C"], z["lost_C"], places=6)

    def test_independent_wave_sum_for_relative_displacement(self):
        item = self.wv["cr"]["fill"]["selected"]()
        root = self.wv["st"]["build"](item)
        src = data("neighborhood.json")["Q168"]["rows"][1]
        sys0, pose, point, packed = self.wv["reload"](item, root, src)
        indices, matrices = self.wv["matrix_grid"](sys0, point, packed, 4, {})
        contact = src["fine"]["contact"]
        out = self.wv["blocks"](indices, matrices, contact, point["jac"])
        i, j = contact["pair"]
        n = np.array(contact["vector"])/np.linalg.norm(contact["vector"])
        temp = []
        for wave, mat in zip(indices, matrices, strict=True):
            force = (point["jac"][i]-np.exp(-2.j*np.pi*(wave@contact["image"]))*point["jac"][j]).T@n
            temp.append(force.conj()@np.linalg.solve(mat, force))
        self.assertLess(np.max(np.abs(np.imag(temp))), 1.e-9)
        self.assertAlmostEqual(np.sqrt(np.mean(np.real(temp))), out["width_A"], places=11)

    def test_displacement_stress_and_slope(self):
        for law in self.laws:
            for g in (-.04, .017):
                h = 1.e-6
                a, b, c = (self.en["energy"](law, 1.e13, g+h*i, -.09) for i in (-1, 0, 1))
                self.assertAlmostEqual((c[0]-a[0])/(2.*h), b[1], places=7)
                self.assertAlmostEqual((c[1]-a[1])/(2.*h), b[2], places=7)
            with self.assertRaises(ValueError):
                self.en["energy"](law, 0., .11)

    def test_mount_recovery_disk_and_area(self):
        m = self.en
        for law in self.laws:
            results = m["path"](law, 1.e13, 5.e-6, .075, .0385)
            self.assertTrue(results["allowed"])
            self.assertAlmostEqual(results["terminal"][0], 0., places=7)
            self.assertAlmostEqual(np.ptp(results["g"])*.075, m["STROKE"], places=11)
            peak = np.linalg.svd(m["pv"]["distortion"](results["g"], True), compute_uv=False).max()
            self.assertAlmostEqual(peak*law["case"]["r"]/law["case"]["h"], results["surface"], places=10)
            self.assertGreater(np.min(results["stability"]), 0.)

    def test_preload_and_closed_return(self):
        m = self.en
        length, volume, bias = .075, .000005, .0385
        k = m["K"]
        x = bias*1.e6*volume/(k*length)
        for law in self.laws:
            w = m["work"](law, 1.e13, volume, length, bias, 1536)
            self.assertLess(abs(w["residual"]), 1.e-5)
            self.assertAlmostEqual(w["released"], 500.*k*(x*x-(x-m["STROKE"])**2), places=9)
            self.assertAlmostEqual(w["receiver"], .5*m["app"]["KL"]*.0015**2*1000., places=9)
            self.assertGreater(w["electrical"], w["receiver"])
            self.assertLess(w["released"], w["spring_start"])


class FreeCrystalControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.fc = model("free_crystal")
        cls.pr = cls.fc["pr"]
        cls.item = cls.fc["cr"]["fill"]["selected"]()
        cls.root = cls.fc["st"]["build"](cls.item)

    def example(self, code="A42"):
        strip = self.fc["st"]["array"](self.root, code)
        return self.pr["system"](self.item, self.root, strip, "buffered", 0, self.pr["SIZES"][1], hold=0.)

    def test_full_virial_at_nonidentity_cell(self):
        for code in ("A42", "B80"):
            s = self.example(code)
            f = np.array([[1., -.02, .005], [.01, .98, .02], [.01, -.02, 1.01]])
            _, g = self.fc["value"](s, f)
            for v in np.eye(9).reshape(9, 3, 3):
                h = 3.e-6
                b, a = (self.fc["value"](s, f+i*h*v)[0] for i in (1, -1))
                self.assertAlmostEqual((b-a)*.5/h, np.sum(g*v), places=5)

    def test_pair_and_lattice_torque_balance(self):
        sys0 = self.example()
        pose = self.pr["apply_turn"](self.fc["ZERO"], np.array([1., 2., 3., .01, -.32, .35]))
        pt = self.pr["evaluate"](sys0, pose)
        self.assertLess(self.fc["torque_error"](sys0, pose, pt), 1.e-7)
        rot = pose[0]
        turned = self.fc["place"](sys0, sys0["cell"]@rot.T)
        both = self.pr["evaluate"](turned, pose)
        initial = self.pr["evaluate"](sys0, self.fc["ZERO"])
        self.assertAlmostEqual(initial["y"], both["y"], places=8)

    def test_lattice_basis_changes_leave_force_unchanged(self):
        sys0 = self.example("B81")
        matrix = np.array([[1., 0., 0.], [0., 1., -1.], [-1., 0., 1.]])
        alt = self.fc["place"](sys0, matrix@sys0["cell"])
        u, g = self.fc["value"](sys0, np.eye(3))
        v, f = self.fc["value"](alt, np.eye(3))
        self.assertAlmostEqual(u, v, places=8)
        np.testing.assert_allclose(g, f, rtol=1.e-8, atol=1.e-8)

    def test_strain_release_in_a_diagonal_solid(self):
        # At kI in the nine-dimensional gradient components, the minimum
        # of 1/2 k ||F-I||² at (Fzz-Fxx)/2=q has curvature 2k.
        v = self.fc["AXIS"].ravel()
        a = self.fc["TURN"]
        self.assertAlmostEqual(float(v@v), 2.)
        np.testing.assert_allclose(a.T@v, 0.)
        h = np.eye(9)*17.
        self.assertAlmostEqual(4./(v@np.linalg.solve(h, v)), 34.)


class DoubleCellControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.db = model("doubled")
        cls.iv = cls.db["iv"]
        cls.item = cls.iv["cr"]["fill"]["selected"]()
        cls.root = cls.iv["st"]["build"](cls.item)
        cls.example = cls.iv["a_cell"](cls.item, cls.root, 0, cls.iv["SIZES"][1])
        cls.cell, cls.p, _ = cls.iv["repeat"](cls.example, 3)

    def test_doublet_is_invariant_to_basis_choice(self):
        u = np.eye(9)
        eigen = np.r_[-1., -1., np.ones(7)]
        b = u.copy()
        b[:2, :2] = np.array([[.6, .8], [.8, -.6]])
        x, rank = self.iv["direction"](eigen, b)
        self.assertEqual(rank, 2)
        np.testing.assert_allclose(x, self.iv["direction"](eigen, u)[0], atol=1.e-14)
        self.assertAlmostEqual(np.linalg.norm(x), 1.)

    def test_inverse_and_bad_charge(self):
        trial = self.iv["inversion"](self.item, self.root)
        self.assertLess(trial["maximum"], 1.e-8)
        self.assertEqual(trial["bonds"], 35)
        self.assertAlmostEqual(np.linalg.det(trial["rotation"]), 1.)
        altered = self.root["charge"].copy()
        altered[1, 5] += .01
        altered[1, 9] -= .01
        with self.assertRaises(ValueError):
            self.iv["inversion"](self.item, dict(self.root, charge=altered))
        with self.assertRaises(ValueError):
            self.iv["repeat"](self.example, 0)

    def test_lattice_and_offset_gradient(self):
        m = self.db["value"]
        n = np.linspace(-.008, .006, 12)
        _, grad = m(self.example, self.cell, self.p, n)
        h = 1.5e-6
        for v in np.eye(12):
            a, b = (m(self.example, self.cell, self.p, n+sign*h*v)[0] for sign in (1., -1.))
            self.assertAlmostEqual((a-b)*.5/h, grad@v, places=5)

    def test_odd_rotation_and_direct_energy(self):
        e = self.db["evaluate"]
        unit = np.array([2., 1., -2.])/3.
        def value(x):
            return e(self.example, self.cell, self.p, x*unit)
        h = 1.e-4
        a, b, c = value(h), value(0.), value(-h)
        self.assertAlmostEqual(a[0], c[0], places=10)
        self.assertAlmostEqual(b[0], e(self.example, self.cell, self.p)[0], places=9)
        left, right = value(-2.*h), value(2.*h)
        reference = self.iv["ps"]["five"]([t[0] for t in (left, c, b, a, right)], h)[2]
        tangent = (8.*(a[3]-c[3])-(right[3]-left[3]))@unit/(12.*h)
        self.assertAlmostEqual(reference, tangent, places=3)
        xyz = self.iv["geometry"](self.example, np.zeros(3))
        w = self.db["Rotation"].from_rotvec(.02*unit).as_matrix()
        moved = np.stack([xyz[0]@w.T, xyz[1]@w+self.p])
        other = self.iv["direct"](self.example, moved, self.cell)
        self.assertAlmostEqual(other["total"], value(.02)[0], places=7)

    def test_equivalent_shifts_and_cell(self):
        e = self.db["evaluate"]
        u = np.array([[1., 0., 0.], [0., 1., 0.], [1., 0., 1.]])
        a = e(self.example, self.cell, self.p)
        b = e(self.example, u@self.cell, self.p-self.cell[1])
        self.assertAlmostEqual(a[0], b[0], places=9)
        np.testing.assert_allclose(a[2], b[2], atol=1.e-8)
        np.testing.assert_allclose(a[1], b[1]-np.outer(b[2], self.cell[1]), atol=1.e-8)
        with self.assertRaises(ValueError):
            self.db["reduce_basis"](np.eye(3))
        with self.assertRaises(ValueError):
            e(dict(self.example, K=np.eye(18)), self.cell, self.p)

    def test_absence_never_resolves_both_models(self):
        m = model("competition")
        a, b = m["questions"]([], [dict(positive={}, bias=.02)]*2)
        self.assertFalse(a["small"])
        self.assertFalse(b["disagree"])
        self.assertFalse(b["large"])
        self.assertFalse(b["scaling"])


class FairControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.fair = model("fair")
        cls.m = cls.fair["scan"]
        cls.case = cls.m["factory"]("buffered", 0)
        cls.cell, cls.p = cls.m["seed"](cls.case, 3)

    def test_equal_starts_and_classification(self):
        self.assertEqual(len(set(self.m["PLAN"])), 72)
        for k in (0, 1):
            for j in range(1, 10):
                a, b = (self.m["seed"](self.m["factory"](law, k), j) for law in self.m["LAWS"])
                np.testing.assert_array_equal(a[0], b[0])
                np.testing.assert_array_equal(a[1], b[1])
        classify = self.fair["alignment"]
        self.assertEqual(classify(1, np.eye(3)), (1., "polar"))
        self.assertEqual(classify(-1, np.eye(3)), (0., "compensating"))
        z = np.array([[0., 1., 0.], [-1., 0., 0.], [0., 0., 1.]])
        for s in (1, -1):
            self.assertEqual(classify(s, z)[1], "intermediate")
        with self.assertRaises(ValueError):
            classify(1, -np.eye(3))

    def test_gradient_in_nontrivial_rotation_chart(self):
        initial = self.cell, self.p+self.m["MOTION"], self.m["Rotation"].from_rotvec(self.m["TILT"]).as_matrix()
        for s in (1, -1):
            v = np.linspace(-.008, .018, 15)
            value = lambda u: self.m["value"](self.case, initial, s, u)
            g = value(v)[1]
            h = 1.e-6
            for x in np.eye(15):
                slope = (value(v+h*x)[0]-value(v-h*x)[0])*.5/h
                self.assertAlmostEqual(slope, g@x, places=5)

    def test_reference_inversion_and_exchange_symmetry(self):
        m, b, p = self.m, self.cell, self.p
        direct = m["db"]["evaluate"](self.case, b, p)
        plain = m["potential"](self.case, b, p, -1, np.eye(3))
        for left, right in zip(direct[:3], plain[:3], strict=True):
            np.testing.assert_allclose(left, right, atol=1.e-8)
        r = m["Rotation"].from_rotvec(m["TILT"]).as_matrix()
        # Exchanging the sites and rigidly rotating back to the gauge used by
        # the first is an isometry even when the two orientations differ.
        for s in (1, -1):
            forward = m["potential"](self.case, b, p, s, r)
            reverse = m["potential"](self.case, b@r, -s*p@r, s, r.T)
            self.assertAlmostEqual(forward[0], reverse[0], places=8)
            np.testing.assert_allclose(-s*forward[2]@r, reverse[2], atol=1.e-8)

    def test_missing_or_changed_point_refused(self):
        v = self.fair["validate"]
        row = json.loads((D/"fair_scan.jsonl").read_bytes().splitlines()[1])
        with self.assertRaises(ValueError):
            v(dict(row, seed=8), self.m["PLAN"][0])
        if "point" in row:
            row["point"]["direct"]["moment"] += .01
            with self.assertRaises(ValueError):
                v(row, self.m["PLAN"][0])


class ThermalCellControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.v = model("vibration")
        cls.m = cls.v["lp"]
        cls.samples = list(cls.m["selected"]())
        cls.s = cls.samples[1]
        cls.parts = cls.m["fixed"](cls.s)

    def test_complex_waves_and_changing_the_basis_site_image(self):
        m, sample, packed = self.m, self.s, self.parts
        q = np.array([.25, -.4, 1./3.])
        a = m["wave"](sample, packed, q)
        b = m["wave"](sample, packed, -q)
        self.assertGreater(np.max(abs(a.imag)), .001)
        np.testing.assert_allclose(a, b.conj(), atol=1.e-8)
        translation = sample["cell"][0]
        alt = dict(sample, p=sample["p"]+translation)
        alt["xyz"] = np.stack((sample["xyz"][0], sample["xyz"][1]+translation))
        moved = m["wave"](alt, m["fixed"](alt), q)
        phase = np.diag(np.r_[np.ones(6), np.ones(6)*np.exp(2.j*np.pi*q[0])])
        np.testing.assert_allclose(moved, phase@a@phase.T.conj(), atol=1.e-7)

    def test_uniform_second_variation(self):
        m, sample, packed = self.m, self.s, self.parts
        h = m["projected"](sample, packed)
        for step in (np.arange(9), np.arange(8, -1, -1)):
            v = step/np.linalg.norm(step)
            displacement = (m["B"]@v).reshape(2, 6)
            def energy(amplitude):
                sites = []
                for j, u in enumerate(amplitude*displacement):
                    rot = m["Rotation"].from_rotvec(u[3:]/m["scale"]).as_matrix()
                    y = packed["relative"][j]@rot.T+sample["xyz"][j].mean(axis=0)+u[:3]
                    sites.append(y)
                return 2.*m["iv"]["direct"](sample["model"], np.stack(sites), sample["cell"])["total"]
            a = .001
            response = m["ps"]["five"]([energy(i*a) for i in range(-2, 3)], a)
            self.assertAlmostEqual(response[2], v@h@v, places=5)

    def test_null_translations_and_zero_order(self):
        m = self.m
        p = m["B"]
        np.testing.assert_allclose(p.T@p, np.eye(9), atol=1.e-12)
        h = m["wave"](self.s, self.parts, np.zeros(3))
        np.testing.assert_allclose(h[:, :3]+h[:, 6:9], 0., atol=1.e-8)
        result = self.v["rocking"](self.s, np.eye(12)*.09)
        self.assertLess(result["corrected"], 1.e-7)
        self.assertAlmostEqual(result["maximum"], .1)
        np.testing.assert_allclose(result["loss"], .01, atol=1.e-8)
        with self.assertRaises(ValueError):
            self.v["electric"](self.s, self.parts, -np.eye(9))

    def test_energy_gradient_for_uniform_torque(self):
        m = self.m
        mu = m["projected_dipole"](self.s, self.parts)
        h = m["projected"](self.s, self.parts)
        response = self.v["electric"](self.s, self.parts, h)
        expected = np.asarray(response["tensor"])*self.v["EPS"]*np.linalg.det(self.s["cell"])*1.e-30
        field = np.array([.5, -.2, .6])*1.e7
        f = self.v["EA"]*mu.T@field/self.v["KT"]
        y = np.linalg.solve(h, f)
        gain = (f@y-.5*y@h@y)*self.v["KT"]
        self.assertAlmostEqual(2.*gain/(field@expected@field), 1., places=9)


class PiezoControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.m = model("piezoelectric")
        cls.sample = next(cls.m["lp"]["selected"]())
        cls.system = cls.m["problem"](cls.sample)

    def test_reduced_charge_and_field_gradients(self):
        m = self.m
        u = np.linspace(-.01, .02, 15)
        drive = np.array([-.3, .6, .7])*1.e7
        p = m["flux"](self.system, u)
        g = m["electric"](self.system, u, drive)[1]
        h = 1.e-6
        for j, v in enumerate(np.eye(15)):
            a, b = (u+s*h*v for s in (1., -1.))
            direct = (m["flux"](self.system, a)[0]-m["flux"](self.system, b)[0])*(.5/h)
            np.testing.assert_allclose(direct, p[1][:, j], atol=1.e-9)
            y, z = [m["electric"](self.system, r, drive)[0] for r in (a, b)]
            self.assertAlmostEqual((y-z)*.5/h, g[j], delta=.0002)

    def test_affine_charge_cloud_has_zero_proper_response(self):
        # Turn off rigidity just for this geometric electrode control.
        m = self.m
        mu = m["flux"](self.system, m["ZERO"])[0]
        f = np.array([[.82, .4, .06], [-.09, 1.2, .1], [.01, -.23, .93]])
        now = f@mu/np.linalg.det(f)
        self.assertGreater(np.linalg.norm(now-mu), .001)
        np.testing.assert_allclose(np.linalg.det(f)*np.linalg.solve(f, now), mu, atol=1.e-12)
        np.testing.assert_allclose(m["Q"].T@m["Q"], np.eye(15), atol=1.e-12)

    def test_reciprocity_and_exact_mechanical_bound(self):
        m = self.m
        h, _ = m["curvature"](self.system, m["ZERO"], np.zeros(3), .5e-5)
        t = m["operators"](self.system, h)
        np.testing.assert_allclose(t["c"]@t["d"], t["e"].T, atol=1.e-11)
        e, w = t["e"], t["strain_release"]
        electric = np.array([.2, -.7, .3])*1.e7
        optimum = t["d"]@electric
        self.assertAlmostEqual(optimum@t["c"]@optimum, electric@w@electric, places=8)
        self.assertAlmostEqual(optimum@t["c"]@optimum, electric@e@optimum, places=8)
        field = t["direction"]
        self.assertAlmostEqual(np.linalg.norm(t["d"]@field)*1.e12, m["spectrum"](t["d"])[0]*1.e12, places=8)

    def test_quadratic_background_even_and_linear_term_odd(self):
        m = self.m
        u = np.linspace(-.005, .008, 15)
        field = np.array([.3, -.7, .1])*1.e7
        a, b = (m["electric"](self.system, u, s*field) for s in (1., -1.))
        flux, j = m["flux"](self.system, u)
        self.assertAlmostEqual(.5*(a[0]-b[0]), -flux@field, places=8)
        np.testing.assert_allclose(.5*(a[1]-b[1]), -j.T@field, atol=1.e-9)
        np.testing.assert_allclose(.5*(a[1]+b[1])[9:], 0., atol=1.e-12)


class TappedControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.score = model("taps")
        cls.t = cls.score["t"]
        cls.rows, cls.challenges = cls.score["read"]()

    def test_zero_voltage_balance_and_charge(self):
        t = self.t
        for i, c in enumerate(t["cases"]()):
            g = c["mount"]
            state = np.zeros(13)
            state[4:6] = g
            rates = t["evolution"](c, .25, 0., 0.)(state, 0., 0.)
            np.testing.assert_allclose(rates, 0., atol=1.e-14)
            report = t["evaluate"](c, .25, state[:, None], np.zeros(1))
            self.assertLess(report["error"], 1.e-8)
            self.assertGreater(report["passive"], 0.)
            expected = t["en"]["path"](c["law"], c["slip"], c["volume"], c["length"], c["bias"])
            self.assertAlmostEqual(t["static"](c, 1.5), float(expected["voltage"]), places=7)
            self.assertAlmostEqual(report["q"][0]*5.e-6/c["volume"], expected["D"][0], places=10)
            self.assertEqual(i, self.rows[i]["params"]["index"])

    def test_differentiated_constraint_and_current(self):
        t = self.t
        for c in t["cases"]()[::3]:
            rate = 212.
            u = 3.
            y = np.array([.001, .07, .0004, -.001, .0043, -.0012]+[0.]*7)
            rhs = np.array(t["evolution"](c, .25, 0., 0.)(y, u, rate))
            def point(h):
                x, _, _, _, g, lag = (y+h*rhs)[:6]
                p, cap, _ = t["reg"]["material"](c["law"]["unit"], g, c["law"]["case"]["phi"])
                e = (u+h*rate-t["Z"]*p[0])/(1.+t["Z"]*cap[0])
                q = p[0]+cap[0]*e
                stress = t["en"]["energy"](c["law"], c["slip"], g)[1]-p[1]*e-.5*cap[1]*e**2+.25*(g-lag)
                force = stress*1.e6*c["area"]+(t["K"]+t["series"])*g*c["length"]-t["series"]*x
                return np.array([force, q])
            h = 1.e-7
            f, q = (point(h)-point(-h))/(2.*h)
            self.assertAlmostEqual(f, 0., delta=1.e-5)
            self.assertAlmostEqual(q*c["volume"]*1.e6*u, rhs[10]-rhs[11], delta=1.e-8)

    def test_held_commands_with_loss_replay(self):
        saved = self.challenges[0][5]
        trial = self.t["solve"](0, saved["levels"], .25)
        self.t["compare"](trial, saved)
        self.assertGreater(trial["angular_W"], .001)
        self.assertLess(abs(trial["spring_drift_mJ"]), 1.e-5)
        self.assertTrue(trial["passes"])
        self.assertFalse(trial["match"])
        self.assertFalse(self.challenges[0][3]["strict"])

    def test_inconsistent_decisions_and_bad_rails_refuse(self):
        row = self.rows[0]["tuned"]
        for bad in (dict(row, match=False), dict(row, source95_W=0.), dict(row, missed=[0, 1]),
                    dict(row, states=[dict(row["states"][0], end_m_s=.1)]+row["states"][1:])):
            with self.assertRaises(ValueError):
                self.score["validated"](bad)
        for levels in ([4., 50.2], [40., 30.], [0., 30.], [math.nan, 38.]):
            with self.assertRaises(ValueError):
                self.t["solve"](0, levels)


class LossControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.m = model("debit")
        cls.raw = cls.m["raw"]
        cls.t = cls.raw["t"]
        cls.rows = cls.m["read"]()

    def test_hysteresis_and_slide_count_rise_and_return(self):
        c = self.t["cases"]()[0]
        g = .02
        out = self.raw["variation"](c, np.array([0., g, 0., -g, 0.]), .04)
        vol = c["volume"]
        self.assertAlmostEqual(out["variation_W"]*.4, abs(c["law"]["T"])*vol*1.e6*2.*math.log1p(g*g))
        length = c["law"]["case"]["a"]*1.e-9
        self.assertAlmostEqual(out["speed_m3_s"]*.4/out["area_m2"]*1.e9, 4.e9*length*g/math.hypot(1., g))
        with self.assertRaises(ValueError):
            self.raw["variation"](c, np.zeros(4), .05)

    def test_held_charge_dynamics(self):
        m = self.t
        c = m["cases"]()[0]
        state = np.zeros(18)
        state[4:6] = c["mount"]
        for salt in (0., .0001, -.0001):
            state[13] = salt
            rhs = np.array(m["evolution"](c, .25, 0., 0., 1.e-10)(state, 1.5, -23.))
            self.assertAlmostEqual(rhs[13], rhs[16]-rhs[17], places=13)
            a, b = rhs[16]/1.e-4, rhs[17]/1.e-3
            self.assertAlmostEqual(a+.02*b, 1.5, places=10)
            self.assertAlmostEqual(rhs[14]+rhs[15], c["volume"]*100.*(a*a+.2*b*b), places=11)
            def charge(step):
                g, z = (state+step*rhs)[[4, 13]]
                p, cap, _ = m["reg"]["material"](c["law"]["unit"], g, c["law"]["case"]["phi"])
                e = (1.5-23.*step-m["Z"]*(p[0]+z))/(1.+m["Z"]*cap[0])
                return p[0]+cap[0]*e+z
            h = 1.e-6
            j = (charge(h)-charge(-h))/(2.*h)+rhs[17]
            self.assertAlmostEqual(j*1.5*c["volume"]*1.e6, rhs[10]-rhs[11], places=9)

    def test_refusal_and_no_credit_for_bad_release(self):
        test = next(r for r in self.rows if r["plan"] == ["conduct", 0, 1.e-10])
        bad = dict(test, refined=dict(test["refined"], free_mC_m2=[0.]*9))
        with self.assertRaises(ValueError):
            self.m["audit"](bad, tuple(test["plan"]))
        failed = [r["refined"] for r in self.rows if r["plan"][2] == .30]
        self.assertEqual(len(failed), 2)
        for r in failed:
            self.assertLess(r["mismatch"], .002)
            self.assertFalse(r["idle"])
            self.assertFalse(r["match"])
            self.assertEqual(r["states"][2]["ends_ms"], [])

    def test_corrected_ordinary_still_satisfies_the_port(self):
        r = next(x for x in self.rows if x["plan"][0] == "elastic")
        y = self.raw["elastic"](r["refined"]["levels"], False)
        self.t["skin"]["resolved"](y, r["refined"])
        self.assertAlmostEqual(y["source95_W"], r["account"]["source95_W"], places=6)
        self.assertAlmostEqual(y["leakage"]["net_W"]-y["leakage"]["joule_W"], r["account"]["net_W"], places=6)
        with self.assertRaises(ValueError):
            self.t["app"]["command"](1, .01, 1.e6, True, -1.)


if __name__ == "__main__":
    unittest.main()
