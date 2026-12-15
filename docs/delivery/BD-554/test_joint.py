"""Conditional finite-sample arithmetic and full thermal and network predictions."""
from copy import deepcopy
from fractions import Fraction
from itertools import product
import json
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).parent
network = runpy.run_path(str(HERE / "test_reversible.py"))
probe = runpy.run_path(str(HERE / "test_cycles.py"))
materials = runpy.run_path(str(HERE / "test_coexist.py"))
Empirical = runpy.run_path(str(HERE / "joint.py"))["Empirical"]


def fixture():
    recipe, sample = materials["fixture"]()
    # First draw = (8, 8), second = (12, 8). Intentionally unequal totals.
    p = sample["reports"][0]["balance_point"]
    p["corrected_total_g"] = "16"
    p["slots"][1].update(indicated_g="8", corrected_g="8")
    for slot in p["slots"]:
        slot["fraction"] = "1/2"
    return recipe, dict(sample=sample, counts={"row--2": 1, "row-2": 3}, source="synthetic counts")


def bind(recipe, receipt):
    return Empirical(receipt, recipe, materials["m"]["mass_feed"](recipe)[0], materials["c"])


def run_contact(record, counted, **options):
    test = dict(cells=3, thickness_m=.004, k_W_mK=.12, resistance_before=.01,
                hot_K=355, initial_K=300, times_s=[0, 3, 10], step_s=.5,
                grid_K=.25, active_mass_fraction=.3, rho_kg_m3=120, cp_J_kgK=1400)
    protocol = probe["protocol"](probe=dict(probe["unit"], k_W_mK=.5, rho_kg_m3=1000),
                                 loaded_k_W_mK={"article": .12})
    protocol.pop("contact_resistance")
    cards = {k: vars(materials[k]) for k in "ab"}
    return probe["c"]["sample"](record, cards, test, protocol, 3, counted, counted=True, **options)


def finished():
    recipe, receipt = fixture()

    def span(lo, hi, unit="g"):
        return dict(lo=str(lo), hi=str(hi), unit=unit)

    for row, mass, active in zip(receipt["sample"]["reports"], (13, 16), (8, 12), strict=True):
        row["article"] = dict(basis="whole-finished-article", admitted=False, source="conditioned",
                              method="shared-calibration-loss-and-retention-extrema", residual_gap="0",
                              feed_source="synthetic", calibration_source="test", indicated=span(13, 16),
                              corrected_mass=span(13, 16), unassigned_net_loss=span(0, 11),
                              retained=[dict(slot="a", retention_source="intact",
                                             fraction_projection=span("1/2", "12/13", "1"))],
                              remainder_fraction_projection=span("1/13", "1/2", "1"))
        row["balance_point"]["article"] = dict(
            indicated_g=str(mass), corrected_g=str(mass), unassigned_net_loss_g=str(8+active-mass),
            retained=[dict(slot="a", fraction=f"{active}/{mass}")], remainder_fraction=f"{mass-active}/{mass}")
    return recipe, receipt


def partial_article(*, first=Fraction(1, 2), article_range=(59, 60)):
    """Derive support independently from all 128 corners of a synthetic common-balance experiment."""
    folder = HERE / "counted"
    recipe = json.loads((folder / "recipe.json").read_bytes())
    receipt = json.loads((folder / "finished-observations.json").read_bytes())
    sample = receipt["sample"]
    sample["weighing_record_blake3"] = "e" * 64
    model = sample["reports"][0]
    names = [s["slot"] for s in model["slots"]]
    factors = {"A_decanoic": first, "A_dodecanoic": Fraction(1), "B_decanoic": Fraction(1, 2)}

    def balance(scale, offset, raw, indications):
        mass = raw*scale + offset
        feed = {name: x*scale + offset for name, x in zip(names, indications, strict=True)}
        kept = {k: feed[k]*q for k, q in factors.items()}
        lost = {k: feed[k]-v for k, v in kept.items()}
        net = sum(feed.values()) - mass
        return dict(raw=raw, mass=mass, net=net, unassigned=net-sum(lost.values()),
                    kept=kept, lost=lost, remainder=(mass-sum(kept.values()))/mass)

    def ends(interval):
        return (Fraction(interval["lo"]), Fraction(interval["hi"]))

    cal = model["calibration"]
    corners = [balance(a, d, g, xs) for a, d, g, *xs in product(
        ends(cal["scale"]), ends(cal["offset"]), article_range, *(ends(s["indicated"]) for s in model["slots"]))]

    def span(fn, unit="g"):
        values = [fn(c) for c in corners]
        return dict(lo=str(min(values)), hi=str(max(values)), unit=unit)

    for row, g in zip(sample["reports"], article_range, strict=True):
        row["weighing_record_blake3"] = sample["weighing_record_blake3"]
        article = row["article"]
        article.update(source="synthetic selective loss", indicated=span(lambda c: c["raw"]),
                       corrected_mass=span(lambda c: c["mass"]), net_loss=span(lambda c: c["net"]),
                       unassigned_net_loss=span(lambda c: c["unassigned"]),
                       remainder_fraction_projection=span(lambda c: c["remainder"], "1"))
        for part in article["retained"]:
            k = part["slot"]
            part["fraction_projection"] = span(lambda c: c["kept"][k]/c["mass"], "1")
            if factors[k] != 1:
                part.update(retention_source="synthetic declared retention", conditional=True,
                            retained_input_fraction=str(factors[k]),
                            retained_mass_projection=span(lambda c: c["kept"][k]),
                            outgoing_mass_projection=span(lambda c: c["lost"][k]))
        p = row["balance_point"]
        raw = {s["slot"]: Fraction(s["indicated_g"]) for s in p["slots"]}
        c = balance(Fraction(p["scale"]), Fraction(p["offset_g"]), g, [raw[k] for k in names])
        p["article"] = dict(indicated_g=str(g), corrected_g=str(c["mass"]), net_loss_g=str(c["net"]),
                            unassigned_net_loss_g=str(c["unassigned"]), remainder_fraction=str(c["remainder"]),
                            retained=[dict(slot=k, fraction=str(v/c["mass"]), retained_mass_g=str(v),
                                           outgoing_mass_g=str(c["lost"][k])) for k, v in c["kept"].items()])
    return recipe, receipt


class FinishedTests(unittest.TestCase):
    def test_partial_retention_changes_composition_and_closes_the_counted_balance(self):
        recipe, receipt = partial_article()
        folder = HERE / "counted"
        cmd = [sys.executable, "-IB", "-Werror", HERE / "cycles.py", "blend", folder / "recipe.json",
               folder / "synthetic-cards.json", folder / "finished.json", folder / "protocol.json",
               "--freeze-shift-K", "4", "--empirical", "-"]
        output = subprocess.run(cmd, input=json.dumps(receipt).encode(), stdout=subprocess.PIPE, timeout=30)
        report = json.loads(output.stdout)
        self.assertEqual(output.returncode, 0, report.get("reason"))
        means = report["empirical"]["article"]
        self.assertEqual(means, bind(recipe, receipt).summary["article"])
        self.assertFalse(report["admitted"])
        self.assertEqual(report["grants"], [])
        net = assigned = Fraction(0)
        m = materials["m"]
        cards = m["read"](folder / "synthetic-cards.json")
        for row in receipt["sample"]["reports"]:
            p = row["balance_point"]
            count = receipt["counts"][p["source"]]
            draw = report["draws"][p["source"]]
            dispensed = {s["slot"]: Fraction(s["corrected_g"]) for s in p["slots"]}
            kept = {s["slot"]: Fraction(s["retained_mass_g"]) for s in p["article"]["retained"]}
            finished_mass = Fraction(p["article"]["corrected_g"])
            net += count*(sum(dispensed.values())-finished_mass)
            assigned += count*sum(dispensed[k]-v for k, v in kept.items())
            self.assertEqual(draw["dispensed_masses_g"], {k: float(v) for k, v in dispensed.items()})
            self.assertEqual(Fraction(draw["active_mass_g"]), sum(kept.values()))
            self.assertEqual(draw["conditional_retention"]["A_decanoic"], "1/2")
            # Compare with the retained active blend on its own mass basis, then
            # dilute by the independently calculated finished article loading.
            active = set(kept)
            amounts, _, cells, _ = m["prepare"](recipe, cards, active_slots=active)
            def heat(weights):
                masses = [float(weights.get(k, 0)) for k in amounts]
                result = m["window"](cells, masses, 295.15, 307.15)
                return result["window_J_g"]*float(sum(kept.values())/finished_mass)
            final = draw["layers"][0]["melt"][-1][1]
            self.assertAlmostEqual(final, heat(kept))
            self.assertGreater(abs(final-heat({k: dispensed[k] for k in active})), .01)
        total = sum(receipt["counts"].values())
        self.assertEqual(Fraction(means["mean_net_loss_g"]), net/total)
        self.assertEqual(Fraction(means["mean_assigned_outgoing_g"]), assigned/total)
        self.assertEqual(Fraction(means["mean_unassigned_net_loss_g"]), (net-assigned)/total)

    def test_zero_retention_is_valid_for_balance_but_cannot_supply_transition_heat(self):
        recipe, receipt = partial_article(first=Fraction(0), article_range=(42, 43))
        summary = bind(recipe, receipt).summary["article"]
        self.assertEqual(summary["mean_retained_fraction"]["A_decanoic"], "0")
        folder = HERE / "counted"
        cards = json.loads((folder / "synthetic-cards.json").read_bytes())
        test = json.loads((folder / "finished.json").read_bytes())
        row = receipt["sample"]["reports"][0]
        blend_input = probe["c"]["ex"]["blend_input"]
        with self.assertRaisesRegex(ValueError, "positive retention"):
            blend_input(recipe, cards, test, row)
        test["retained_pcm"]["slots"].remove("A_decanoic")
        _, source = blend_input(recipe, cards, test, row)
        self.assertNotIn("A_decanoic", source["compartments"][0])

    def test_partial_loss_uses_the_signed_offset_coefficient(self):
        # One 16 g reading less a declared half loss, against an 8 g article.
        # Offset d enters the unassigned balance as -d/2. The article can gain
        # mass at d=1 even though both ends show a positive total loss of 8 g.
        def span(lo, hi, unit="g"):
            return dict(lo=str(lo), hi=str(hi), unit=unit)

        part = dict(slot="a", retention_source="synthetic", conditional=True, retained_input_fraction="1/2",
                    retained_mass_projection=span(8, "17/2"), outgoing_mass_projection=span(8, "17/2"),
                    fraction_projection=span("17/18", 1, "1"))
        article = dict(basis="whole-finished-article", admitted=False, residual_gap="0",
                       method="shared-calibration-loss-and-retention-extrema", source="test",
                       feed_source="feed", calibration_source="common", indicated=span(8, 8),
                       corrected_mass=span(8, 9), net_loss=span(8, 8), unassigned_net_loss=span("-1/2", 0),
                       retained=[part], remainder_fraction_projection=span(0, "1/18", "1"))
        weighing = dict(article=article, source="feed", calibration=dict(source="common"))
        with self.assertRaisesRegex(ValueError, "mass gain"):
            materials["m"]["check_article"](weighing, {"a": (16, 16)}, (1, 1), (0, 1))

    def test_partial_support_and_selected_loss_must_both_reconcile(self):
        recipe, receipt = partial_article()
        for mutate in (
            lambda a, p: a.pop("net_loss"),
            lambda a, p: a["net_loss"].update(lo="0"),
            lambda a, p: a["unassigned_net_loss"].update(lo="0"),
            lambda a, p: a["retained"][0].update(conditional=1),
            lambda a, p: a["retained"][0].update(retained_input_fraction="3/2"),
            lambda a, p: a["retained"][0]["outgoing_mass_projection"].update(hi="0"),
            lambda a, p: a["retained"][0]["retained_mass_projection"].update(lo="0"),
            lambda a, p: p["retained"][0].update(outgoing_mass_g="0"),
            lambda a, p: p["retained"][1].update(retained_mass_g="0"),
            lambda a, p: p.update(net_loss_g=p["unassigned_net_loss_g"]),
            lambda a, p: p.update(unassigned_net_loss_g=p["net_loss_g"]),
        ):
            altered = deepcopy(receipt)
            for row in altered["sample"]["reports"]:
                mutate(row["article"], row["balance_point"]["article"])
            with self.subTest(line=mutate.__code__.co_firstlineno), self.assertRaises(ValueError):
                bind(recipe, altered)

    def test_regular_contacts_with_one_remaining_pure_compartment(self):
        folder = HERE / "counted"
        command = [sys.executable, "-IB", "-W", "error", HERE / "cycles.py", "blend",
                   folder / "recipe.json", folder / "synthetic-cards.json", folder / "finished.json",
                   folder / "protocol.json", "--freeze-shift-K", "4", "--activity", folder / "regular.json",
                   "--empirical", folder / "finished-observations.json"]
        result = subprocess.run(command, check=True, stdout=subprocess.PIPE, timeout=30)
        streamed = subprocess.run([*command[:-1], "-"], input=command[-1].read_bytes(),
                                  check=True, stdout=subprocess.PIPE, timeout=30)
        self.assertEqual(streamed.stdout, result.stdout)
        report = json.loads(result.stdout)
        self.assertEqual(len(report["draws"]), 2)
        for draw in report["draws"].values():
            self.assertEqual(draw["solid_model"], "regular")
            # A is already liquid. Only pure B_decanoic in the retained B compartment
            # melts here, at 303 K. Normalize by finished mass including the inert portion.
            finished = float(Fraction(draw["article"]["corrected_g"]))
            expected = draw["dispensed_masses_g"]["B_decanoic"] * (30000/175) / finished
            chart = draw["layers"][0]["melt"]
            before, after = [q for t, q in chart if t == 303]
            self.assertAlmostEqual(before, 0.)
            self.assertAlmostEqual(after, expected)
            self.assertAlmostEqual(chart[-1][1], expected)
            self.assertEqual(len(draw["sessions"]), 2)

    def test_loss_crossing_zero_uses_one_shared_calibration(self):
        recipe, receipt = finished()
        report = receipt["sample"]["reports"][0]
        report.pop("balance_point")
        report["calibration"]["scale"].update(hi="2")
        report["calibration"]["offset"].update(lo="1", hi="2")
        report["corrected_total"].update(lo="18", hi="52")
        a = report["article"]
        a["indicated"].update(hi="33/2")
        a["corrected_mass"].update(lo="14", hi="35")
        a["retained"][0]["fraction_projection"].update(hi="14/15")
        a["remainder_fraction_projection"].update(lo="1/15")
        # At the minimum, scale=2 and offset=1. Two 8 g indications then
        # weigh exactly as much as a single 16.5 g indication (34 g).
        a["unassigned_net_loss"].update(hi="24")
        m = materials["m"]
        amounts = m["mass_feed"](recipe)[0]
        m["bind"](recipe, report, amounts)
        a["unassigned_net_loss"].update(lo="1/2")
        with self.assertRaisesRegex(ValueError, "net loss"):
            m["bind"](recipe, report, amounts)
        a["indicated"].update(hi="17")
        a["corrected_mass"].update(hi="36")
        a["unassigned_net_loss"].update(lo="-1")
        with self.assertRaisesRegex(ValueError, "mass gain"):
            m["bind"](recipe, report, amounts)

    def test_final_fractions_use_the_same_draw_in_both_denominators(self):
        recipe, receipt = finished()
        summary = bind(recipe, receipt).summary
        article = summary["article"]
        self.assertEqual(summary["mean_feed_fraction"]["a"], "23/40")
        self.assertEqual(article["mean_finished_g"], "61/4")
        self.assertEqual(article["mean_net_loss_g"], "15/4")
        mean = Fraction(article["mean_retained_fraction"]["a"])
        self.assertEqual(mean, (Fraction(8, 13) + 3*Fraction(12, 16))/4)
        self.assertNotEqual(mean, Fraction(44, 61))
        self.assertEqual(mean + Fraction(article["mean_remainder_fraction"]), 1)
        self.assertEqual(article["retention_sources"], {"a": "intact"})
        receipt["sample"]["reports"].reverse()
        self.assertEqual(summary, bind(recipe, receipt).summary)

    def test_missing_or_inconsistent_article_cannot_enter_any_sample(self):
        recipe, receipt = finished()
        for change in (
            lambda a, p: a.update(admitted=True),
            lambda a, p: a.update(feed_source="wrong"),
            lambda a, p: a.update(calibration_source="wrong"),
            lambda a, p: a["corrected_mass"].update(unit="kg"),
            lambda a, p: a["unassigned_net_loss"].update(hi="10"),
            lambda a, p: a["indicated"].update(hi="17"),
            lambda a, p: a["retained"][0].update(retention_source=" "),
            lambda a, p: a["retained"][0]["fraction_projection"].update(lo="0"),
            lambda a, p: a["remainder_fraction_projection"].update(hi="1"),
            lambda a, p: a["retained"].append(a["retained"][0]),
            lambda a, p: p.update(admitted=True),
            lambda a, p: p["retained"][0].update(source="unbound"),
            lambda a, p: p.update(indicated_g="17"),
            lambda a, p: p.update(corrected_g="-10"),
            lambda a, p: p.update(unassigned_net_loss_g="0"),
            lambda a, p: p.update(remainder_fraction="0"),
            lambda a, p: p["retained"][0].update(fraction="1/2"),
            lambda a, p: p.update(retained=[]),
        ):
            edited = deepcopy(receipt)
            # Corrupt all copies, so equality between supports cannot hide a bad projection.
            for row in edited["sample"]["reports"]:
                change(row["article"], row["balance_point"]["article"])
            with self.subTest(line=change.__code__.co_firstlineno), self.assertRaises(ValueError):
                bind(recipe, edited)
        for key in ("support", "point", "mixed"):
            edited = deepcopy(receipt)
            row = edited["sample"]["reports"][-1]
            if key == "support":
                row.pop("article")
            elif key == "point":
                row["balance_point"].pop("article")
            else:
                row["article"]["source"] = "another checkpoint"
            with self.subTest(key=key), self.assertRaises(ValueError):
                materials["c"]["samples"](edited["sample"], recipe, {"a": 10, "b": 10})

    def test_thermal_mass_and_whole_chart_equal_direct_single_component_control(self):
        recipe, receipt = finished()
        model = dict(slots=["a"], area_m2=.05, source="synthetic inert remainder")
        test = dict(cells=3, thickness_m=.004, k_W_mK=.12, resistance_before=.01,
                    hot_K=355, initial_K=300, times_s=[0, 3, 10], step_s=.5, grid_K=.25,
                    retained_pcm=model, cp_J_kgK=1400)
        protocol = probe["protocol"](probe=dict(probe["unit"], k_W_mK=.5, rho_kg_m3=1000),
                                     loaded_k_W_mK={"article": .12})
        protocol.pop("contact_resistance")
        # Only A participates. Its independently specified fusion heat is 200 J/g.
        cards = dict(a=dict(g_mol=100, tm_K=330, fusion_J_mol=20000))
        c = probe["c"]
        report = c["sample"](recipe, cards, test, protocol, 0, receipt, counted=True)
        unweighted = c["sample"](recipe, cards, test, protocol, 0, receipt["sample"])
        self.assertEqual(unweighted["draws"], report["draws"])
        self.assertNotIn("empirical", unweighted)
        single = c["ex"]["blend"](recipe, cards, test, receipt["sample"]["reports"][0])
        # One-sided heating puts contact resistance on the first layer.
        # Repeated use puts it on the probe interface during contact only.
        first = report["draws"]["row--2"]
        self.assertEqual(first["layers"][0]["resistance_before"], 0.)
        self.assertEqual(first["protocol"]["contact_resistance"], .01)
        self.assertEqual(single["layers"], [dict(first["layers"][0], resistance_before=.01)])
        for label, mass, active in (("row--2", 13, 8), ("row-2", 16, 12)):
            result = report["draws"][label]
            self.assertEqual(result["active_mass_g"], str(active))
            self.assertEqual(result["dispensed_masses_g"], {"a": active, "b": 8})
            self.assertNotIn("masses_g", result)
            self.assertAlmostEqual(result["active_mass_fraction"], active/mass)
            density = mass/1000/.05/.004
            self.assertAlmostEqual(result["layers"][0]["rho_kg_m3"], density)
            latent = 200*active/mass
            layer = dict(name="article", cells=3, thickness_m=.004, k_W_mK=.12,
                         resistance_before=0., initial_K=300, cp_J_kgK=1400, rho_kg_m3=density,
                         melt=[[300, 0], [330, 0], [330, latent], [355, latent]])
            direct = c["compare"]([layer], 355, test["times_s"], .5, dict(protocol, contact_resistance=.01))
            for trial, control in zip(result["sessions"], direct["sessions"], strict=True):
                for r, ref in zip(trial["contact"], control["contact"], strict=True):
                    self.assertAlmostEqual(r["inventory_J_m2"] + r["remaining_chart_J_m2"], 200*active/.05)
                    self.assertAlmostEqual(r["residual_J_m2"], 0., delta=1e-6)
                    for field in ("front_J_m2", "sensible_control_front_J_m2", "transition_J_m2"):
                        self.assertAlmostEqual(r[field], ref[field], delta=1e-6)
        for update in (dict(retained_pcm=dict(model, slots=["b"])), dict(retained_pcm=dict(model, slots=["a", "a"])),
                       dict(retained_pcm=dict(model, area_m2=True)), dict(retained_pcm=dict(model, source="")),
                       dict(rho_kg_m3=50), dict(active_mass_fraction=.5), dict(front_to_back=["a"])):
            with self.subTest(update=update), self.assertRaises(ValueError):
                c["sample"](recipe, dict(cards, b=cards["a"]), dict(test, **update), protocol, 0, receipt, counted=True)
        with self.assertRaisesRegex(ValueError, "finished article"):
            c["blend"](recipe, cards, test, protocol, 0)
        with self.assertRaisesRegex(ValueError, "finished article"):
            run_contact(recipe, receipt)

    def test_cli_replays_common_nonzero_offset_at_both_checkpoints(self):
        folder = HERE / "counted"
        command = [sys.executable, "-IB", "-W", "error", HERE / "cycles.py", "blend",
                   folder / "recipe.json", folder / "synthetic-cards.json", folder / "finished.json",
                   folder / "protocol.json", "--freeze-shift-K", "4", "--relaxation",
                   HERE.parents[1] / "lab-notebook/cooling-rate/rates.json", "--empirical",
                   folder / "finished-observations.json"]
        result = subprocess.run(command, check=True, stdout=subprocess.PIPE, timeout=30)
        report = json.loads(result.stdout)
        self.assertFalse(report["admitted"])
        self.assertEqual((report["colour"], report["grants"]), ("Estimated", []))
        summary = report["empirical"]
        self.assertEqual(summary["article"]["mean_finished_g"], "3828887/40000")
        self.assertEqual(summary["article"]["mean_net_loss_g"], "172953/40000")
        for i, mean in enumerate(summary["front_J_m2"]["mean_by_use"]):
            expected = sum(n*report["draws"][k]["sessions"][i]["contact"][-1]["front_J_m2"]
                           for k, n in summary["counts"].items())/4
            self.assertAlmostEqual(mean, expected)
        bad = [folder / "article.json" if arg == folder / "finished.json" else arg for arg in command]
        failed = subprocess.run(bad, stdout=subprocess.PIPE, timeout=30)
        self.assertEqual(failed.returncode, 2)
        refusal = json.loads(failed.stdout)
        self.assertIn("retained_pcm", refusal["reason"])
        self.assertNotIn("draws", refusal)


class RecoveryTests(unittest.TestCase):
    def setUp(self):
        self.folder = HERE / "counted"
        self.rates = HERE.parents[1] / "lab-notebook/cooling-rate/rates.json"
        self.solver = probe["c"]["sample"]
        self.recipe = self.read("recipe")
        self.cards = self.read("synthetic-cards")
        self.test = self.read("finished")
        self.protocol = self.read("protocol")
        self.receipt = self.read("finished-observations")

    def read(self, name):
        return json.loads((self.folder / (name + ".json")).read_bytes())

    def test_heat_and_transition_success_must_belong_to_the_same_finished_article(self):
        report = self.solver(self.recipe, self.cards, self.test, self.protocol, 4, self.receipt,
                             counted=True, relaxation=json.loads(self.rates.read_bytes()), rests=[1200],
                             retain_fraction=.962, minimum_transition=11900)
        row, = report["schedules"]
        self.assertEqual(row["heat_passing_fraction"], "3/4")
        self.assertEqual(row["phase"]["passing_fraction"], "1/4")
        self.assertEqual(row["passing_fraction"], "0")
        self.assertIsNone(report["shortest_sampled_rest_s"])
        for key, passed in row["heat_passes_by_point"].items():
            self.assertNotEqual(passed, row["phase"]["passes_by_point"][key])

    def test_finished_search_checks_recharge_independently_on_both_grids(self):
        report = self.solver(self.recipe, self.cards, self.test, self.protocol, 4, self.receipt,
                             counted=True, relaxation=json.loads(self.rates.read_bytes()), rests=[1200, 2400],
                             minimum_gain=9500, retain_fraction=.95, minimum_transition=11500,
                             recharge_fraction=.95, refine_by=2)
        self.assertEqual(report["refinement"]["shortest_on_both_s"], 2400)
        for grid in (report, report["refinement"]):
            short, long = grid["schedules"]
            self.assertEqual(short["heat_passing_fraction"], "1")
            self.assertEqual(short["passing_fraction"], "0")
            self.assertLess(short["phase"]["minimum_recharge_fraction"], .9)
            self.assertGreater(short["phase"]["minimum_transition_J_m2"], 11500)
            self.assertEqual(long["passing_fraction"], "1")
            self.assertEqual(grid["shortest_sampled_rest_s"], 2400)
            for first, last in short["phase"]["by_point_and_use"].values():
                self.assertAlmostEqual(last["start_inventory_J_m2"], first["after_rest_inventory_J_m2"])
                self.assertAlmostEqual(first["recharged_J_m2"], -first["rest"]["transition_J_m2"])

    def test_rate_lag_and_matched_pool_are_scored_separately(self):
        other = self.read("pooled-recipe"), self.read("pooled-observations")
        other[1]["sample"]["reports"].reverse()
        result = self.solver(self.recipe, self.cards, self.read("article"), self.protocol, 4,
                             self.read("observations"), counted=True, pooled=other,
                             relaxation=json.loads(self.rates.read_bytes()), rests=[120, 600],
                             minimum_gain=90, retain_fraction=.5, minimum_transition=100, recharge_fraction=.05)
        early, late = result["schedules"]
        self.assertEqual(early["heat_passing_fraction"], "1")
        self.assertLess(early["phase"]["minimum_recharge_fraction"], 0.)
        self.assertEqual(early["passing_fraction"], "0")
        self.assertEqual(late["passing_fraction"], "7/10")
        self.assertEqual(result["pooled_control"]["schedules"][1]["phase"]["passing_fraction"], "0")
        self.assertIsNone(result["shortest_sampled_rest_s"])

    def test_joint_success_is_per_history_and_counted_once(self):
        record, receipt = fixture()
        receipt["counts"]["row-2"] = 2**32-1
        law = bind(record, receipt)
        score = probe["c"]["recovery_score"]

        def end(heat, gain):
            return dict(front_J_m2=heat, incremental_front_J_m2=gain, cell_scale_unresolved=False)

        # Every use has a success and the average gain exceeds 5, but no
        # observation meets both targets on every use. Equality fails for gain.
        rows = {"row--2": [end(20, 5), end(16, 10)], "row-2": [end(10, 9), end(7, 6)]}
        result = score(law, 300, rows, 5, .8)
        self.assertEqual(result["passing_fraction"], "0")
        self.assertEqual((result["limiting_point"], result["limiting_use"]), ("row--2", 1))
        self.assertEqual((result["fraction_limiting_point"], result["fraction_limiting_use"]), ("row-2", 2))
        rows["row-2"][1] = end(8, 6)  # equality succeeds for retention
        result = score(law, 300, rows, 5, .8)
        self.assertEqual(result["passing_fraction"], "4294967295/4294967296")
        self.assertFalse(result["meets_targets"])
        for change in (dict(cell_scale_unresolved=True), dict(front_J_m2=0),
                       dict(incremental_front_J_m2=float("nan"))):
            with self.subTest(change=change), self.assertRaises(ValueError):
                score(law, 300, dict(rows, **{"row-2": [dict(end(10, 9), **change), end(9, 7)]}), 5, .8)
        with self.assertRaises(ValueError):
            score(law, 300, {"row-2": rows["row-2"]}, 5, .8)

    def test_finished_pipe_matches_individual_rest_runs_and_keeps_both_limits(self):
        inputs = [self.folder / "recipe.json", self.folder / "synthetic-cards.json",
                  self.folder / "finished.json", self.folder / "protocol.json", "--freeze-shift-K", "4",
                  "--relaxation", self.rates]
        targets = ["--empirical", "-", "--minimum-gain-J-m2", "9500", "--retain-fraction", ".95"]
        payload = json.dumps(self.receipt).encode()

        def launch(*options, check=True):
            return subprocess.run([sys.executable, "-IB", "-W", "error", HERE / "cycles.py", "blend",
                                   *inputs, *options], input=payload, stdout=subprocess.PIPE,
                                  check=check, timeout=30)

        run = launch(*targets, "--rest-grid-s", "1800", "900", "1200")
        result = json.loads(run.stdout)
        self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
        self.assertEqual(result["shortest_sampled_rest_s"], 1200)
        self.assertEqual(result["empirical"]["article"]["mean_finished_g"], "3828887/40000")
        self.assertEqual([s["passing_fraction"] for s in result["schedules"]], ["0", "1", "1"])
        chosen = result["schedules"][1]
        self.assertEqual(chosen["limiting_point"], "illustrative-joint-4")
        self.assertEqual(chosen["fraction_limiting_point"], "illustrative-joint-0")
        for row in result["schedules"]:
            fixed = self.solver(self.recipe, self.cards, self.test, dict(self.protocol, rest_s=row["rest_s"]),
                                4, self.receipt, counted=True, relaxation=json.loads(self.rates.read_bytes()))
            for label, draw in fixed["draws"].items():
                history = row["by_point_and_use"][label]
                for actual, session in zip(history, draw["sessions"], strict=True):
                    last = session["contact"][-1]
                    self.assertEqual(actual["front_J_m2"], last["front_J_m2"])
                    self.assertEqual(actual["incremental_front_J_m2"],
                                     last["front_J_m2"]-last["sensible_control_front_J_m2"])
        for options in (targets, [*targets, "--rest-grid-s", "1200", "1200"],
                        [*targets, "--rest-grid-s", "300", "nan"], ["--refine-by", "2"],
                        ["--sample", "-", "--rest-grid-s", "900"]):
            with self.subTest(options=options):
                failed = launch(*options, check=False)
                self.assertEqual(failed.returncode, 2)
                refusal = json.loads(failed.stdout)
                self.assertEqual(refusal["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertEqual((refusal["admitted"], refusal["grants"]), (False, []))
                self.assertNotIn("schedules", refusal)

    def test_pooled_route_pairs_by_label_and_longer_rest_can_fail(self):
        other = self.read("pooled-recipe"), self.read("pooled-observations")
        other[1]["sample"]["reports"].reverse()
        args = self.recipe, self.cards, self.read("article"), self.protocol, 4, self.read("observations")
        options = dict(counted=True, pooled=other, relaxation=json.loads(self.rates.read_bytes()))
        result = self.solver(*args, **options, rests=[120, 300, 600, 900], minimum_gain=75, retain_fraction=.5)
        self.assertEqual(result["shortest_sampled_rest_s"], 120)
        self.assertIsNone(result["pooled_control"]["shortest_sampled_rest_s"])
        self.assertEqual([s["passing_fraction"] for s in result["schedules"]], ["1", "3/10", "9/10", "1"])
        fixed = self.solver(*args[:3], dict(self.protocol, rest_s=300), *args[4:], **options)
        self.assertEqual(result["schedules"][1]["split_minus_pooled_front_J_m2"],
                         fixed["split_minus_pooled_front_J_m2"])
        other[1]["counts"]["illustrative-joint-0"] += 1
        with self.assertRaisesRegex(ValueError, "pair the same"):
            self.solver(*args, **options, rests=[120])

    def test_refinement_exposes_a_reversal_and_keeps_both_routes(self):
        article = self.read("article")
        result = self.solver(self.recipe, self.cards, article, self.protocol, 4, self.read("observations"),
                             counted=True, pooled=(self.read("pooled-recipe"), self.read("pooled-observations")),
                             relaxation=json.loads(self.rates.read_bytes()), rests=[900, 120],
                             minimum_gain=90, retain_fraction=.5, refine_by=3)
        self.assertEqual((article, self.protocol), (self.read("article"), self.read("protocol")))
        fine = result["refinement"]
        self.assertEqual(fine["article"], dict(article, cells=30, step_s=1, grid_K=.1/3))
        self.assertEqual(fine["base_protocol"], dict(self.protocol, rest_step_s=5,
                                                      probe=dict(self.protocol["probe"], cells=18)))
        self.assertEqual(result["shortest_sampled_rest_s"], 120)
        self.assertEqual(fine["shortest_sampled_rest_s"], 900)
        self.assertEqual(fine["shortest_on_both_s"], 900)
        self.assertIsNone(fine["pooled_control"]["shortest_on_both_s"])
        self.assertEqual(fine["schedules"][0]["changed_points"], sorted(result["empirical"]["counts"]))
        self.assertEqual(fine["schedules"][1]["changed_points"], [])
        self.assertEqual([s["passing_fraction_on_both"] for s in fine["schedules"]], ["0", "1"])
        for i, row in enumerate(fine["schedules"]):
            other = fine["pooled_control"]["schedules"][i]
            for k, contacts in row["by_point_and_use"].items():
                expected = [x["front_J_m2"]-y["front_J_m2"]
                            for x, y in zip(contacts, other["by_point_and_use"][k], strict=True)]
                self.assertEqual(row["split_minus_pooled_front_J_m2"]["by_point_and_use"][k], expected)

    def test_identical_frequencies_do_not_imply_same_successes(self):
        record, receipt = fixture()
        receipt["counts"]["row-2"] = 1
        law = bind(record, receipt)

        def selection(point):
            events = {k: k == point for k in law.counts}
            return dict(schedules=[dict(rest_s=300, passes_by_point=events, passing_fraction=law.frequency(events))])

        original, finer = selection("row--2"), selection("row-2")
        compare = probe["c"]["compare_resolution"]
        compare(law, original, finer)
        self.assertEqual(original["schedules"][0]["passing_fraction"], "1/2")
        self.assertEqual(finer["schedules"][0]["passing_fraction"], "1/2")
        self.assertEqual(finer["schedules"][0]["passing_fraction_on_both"], "0")
        self.assertEqual(finer["schedules"][0]["changed_points"], sorted(law.counts))
        finer["schedules"][0]["rest_s"] += 1
        with self.assertRaisesRegex(ValueError, "align"):
            compare(law, original, finer)

    def test_limits_apply_to_whole_grid_before_thermal_solve(self):
        for options in (dict(rests=[]), dict(rests=[True]), dict(rests=list(range(1, 66))),
                        dict(recharge_fraction=.5), dict(minimum_transition=1),
                        dict(rests=[30], minimum_transition=True), dict(rests=[30], recharge_fraction=-.1),
                        dict(refine_by=2), dict(rests=[1], refine_by=5), dict(rests=[1], refine_by=2.5),
                        dict(rests=[1], minimum_gain=-1), dict(rests=[1], retain_fraction=1.1)):
            with self.subTest(options=options), self.assertRaises(ValueError):
                self.solver(self.recipe, self.cards, self.test, self.protocol, 4, self.receipt,
                            counted=True, **options)
        with self.assertRaisesRegex(ValueError, "at least two"):
            self.solver(self.recipe, self.cards, self.test, dict(self.protocol, cycles=1), 4,
                        self.receipt, counted=True, rests=[120])
        # Each rest fits alone. The combined grid must fail before the invalid
        # temperature schedule can enter a solver.
        with self.assertRaisesRegex(ValueError, "reduce the joint"):
            self.solver(self.recipe, self.cards, self.test, self.protocol, 1000, self.receipt,
                        counted=True, rests=list(range(30000, 30030)))
        # 100,000 and 200,000 steps plus contacts. Only their sum exceeds the budget.
        with self.assertRaisesRegex(ValueError, "reduce the joint"):
            self.solver(self.recipe, self.cards, self.test, self.protocol, 1000, self.receipt,
                        counted=True, rests=[187500], refine_by=2)


class JointTests(unittest.TestCase):
    def test_pipe_requires_one_complete_bounded_observation_document(self):
        folder = HERE / "counted"
        cmd = [sys.executable, "-IB", "-W", "error", HERE / "cycles.py", "blend",
               folder / "recipe.json", folder / "synthetic-cards.json", folder / "finished.json",
               folder / "protocol.json", "--freeze-shift-K", "4", "--empirical", "-"]
        valid = (folder / "finished-observations.json").read_bytes()
        duplicate = valid.replace(b"{", b'{"counts":{},', 1)
        for data in (b"", b"\xff", valid[:-4], valid + valid, duplicate,
                     b'{"ok":false}', valid.ljust(16 * 1024 * 1024 + 1)):
            with self.subTest(size=len(data)):
                run = subprocess.run(cmd, input=data, stdout=subprocess.PIPE, timeout=30)
                self.assertEqual(run.returncode, 2)
                refusal = json.loads(run.stdout)
                self.assertEqual(refusal["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertFalse(refusal["admitted"])
                self.assertEqual(refusal["grants"], [])
                self.assertNotIn("draws", refusal)
                if len(data) > 16 * 1024 * 1024:
                    self.assertIn("16 MiB", refusal["reason"])

    def test_portable_example_from_cli_preserves_unexpanded_draws(self):
        folder = HERE / "counted"
        cmd = [sys.executable, "-IB", "-W", "error", HERE / "cycles.py", "blend",
               folder / "recipe.json", folder / "synthetic-cards.json", folder / "article.json",
               folder / "protocol.json", "--freeze-shift-K", "4", "--relaxation",
               HERE.parents[1] / "lab-notebook/cooling-rate/rates.json", "--empirical"]
        run = subprocess.run([*cmd, folder / "observations.json"], check=True, stdout=subprocess.PIPE, timeout=30)
        report = json.loads(run.stdout)
        law = report["empirical"]
        self.assertEqual((len(report["draws"]), law["count"]), (5, 10))
        self.assertEqual(law["origin"], "illustrative")
        self.assertEqual(sum(map(Fraction, law["mean_feed_fraction"].values())), 1)
        self.assertFalse(report["admitted"])
        means = law["front_J_m2"]["mean_by_use"]
        self.assertGreater(means[0], means[1])
        self.assertAlmostEqual(sum(means), law["front_J_m2"]["mean_total"])
        self.assertLess(law["rate_effect_front_J_m2"]["mean_total"], 0.)
        paired = subprocess.run([*cmd, folder / "observations.json", "--pooled-control",
                                 folder / "pooled-recipe.json", folder / "pooled-observations.json"],
                                check=True, stdout=subprocess.PIPE, timeout=30)
        comparison = json.loads(paired.stdout)
        pooled = comparison.pop("pooled_control")
        difference = comparison.pop("split_minus_pooled_front_J_m2")
        self.assertEqual(comparison, report)
        self.assertFalse(pooled["admitted"])
        self.assertAlmostEqual(difference["mean_total"], law["front_J_m2"]["mean_total"]
                               - pooled["empirical"]["front_J_m2"]["mean_total"])
        self.assertEqual(difference["positive_every_use_fraction"], "1")
        bad = subprocess.run([*cmd, folder / "protocol.json"], stdout=subprocess.PIPE, timeout=30)
        self.assertEqual(bad.returncode, 2)
        refused = json.loads(bad.stdout)
        self.assertIn("refusal", refused)
        self.assertNotIn("draws", refused)

    def test_pool_requires_matched_routes_observations_and_counts_before_solving(self):
        def read(name):
            return json.loads((HERE / "counted" / (name + ".json")).read_bytes())

        recipe, receipt = read("recipe"), read("observations")
        control, observations = read("pooled-recipe"), read("pooled-observations")
        test, protocol, cards = read("article"), read("protocol"), read("synthetic-cards")

        def compare(other, counts):
            return probe["c"]["sample"](recipe, cards, test, protocol, 4, receipt,
                                        counted=True, pooled=(other, counts))

        rows = observations["sample"]["reports"]
        rows.reverse()
        report = compare(control, observations)
        deltas = report["split_minus_pooled_front_J_m2"]["by_point_and_use"]
        for label in receipt["counts"]:
            a = report["draws"][label]["sessions"]
            b = report["pooled_control"]["draws"][label]["sessions"]
            self.assertEqual(deltas[label], [s["contact"][-1]["front_J_m2"] - t["contact"][-1]["front_J_m2"]
                                             for s, t in zip(a, b, strict=True)])
        with self.assertRaisesRegex(ValueError, "final mix"):
            compare(recipe, receipt)
        with self.assertRaisesRegex(ValueError, "pair the same"):
            compare(control, dict(observations, source="unrelated batch"))
        mismatched = deepcopy(observations)
        mismatched["counts"][rows[0]["balance_point"]["source"]] += 1
        with self.assertRaisesRegex(ValueError, "pair the same"):
            compare(control, mismatched)
        # Exchange labels between valid selections. The set of labels and counts is unchanged.
        x, y = rows[0]["balance_point"], rows[-1]["balance_point"]
        x["source"], y["source"] = y["source"], x["source"]
        with self.assertRaisesRegex(ValueError, "pair the same"):
            compare(control, observations)
        with self.assertRaisesRegex(ValueError, "counted sample"):
            probe["c"]["sample"](recipe, cards, test, protocol, 4, receipt["sample"],
                                  pooled=(control, observations))

    def test_average_of_fractions_preserves_closure_and_is_not_pooled(self):
        record, receipt = fixture()
        expected = {"a": "23/40", "b": "17/40"}
        law = bind(record, receipt)
        self.assertEqual(law.total, 4)
        self.assertEqual(law.summary["mean_feed_fraction"], expected)
        self.assertNotEqual(Fraction(expected["a"]), Fraction(8+3*12, 16+3*20))
        receipt["sample"]["reports"].reverse()
        self.assertEqual(bind(record, receipt).summary, law.summary)
        receipt["counts"]["row-2"] = 2**32 - 1
        self.assertEqual(bind(record, receipt).total, 2**32)

    def test_counts_are_explicit_complete_and_bound_to_the_observations(self):
        record, receipt = fixture()
        for n in (0, -1, 2**32, True, "1", .5, None):
            with self.subTest(n=n), self.assertRaises(ValueError):
                bind(record, dict(receipt, counts={"row--2": n, "row-2": 3}))
        for change in (dict(counts={"row--2": 1}), dict(counts=dict(receipt["counts"], invented=1)),
                       dict(source=" "), dict(source="a\nb"), dict(admitted=True)):
            with self.assertRaises(ValueError):
                bind(record, dict(receipt, **change))
        for mutate in (lambda r: r["calibration"].update(source="different"),
                       lambda r: r["balance_point"].update(source="row--2"),
                       lambda r: r["balance_point"].update(scale="2"),
                       lambda r: r["balance_point"]["slots"].pop(),
                       lambda r: r["balance_point"]["slots"][0].update(fraction="0"),
                       lambda r: r.update(formulation_id="unrelated")):
            bad = deepcopy(receipt)
            mutate(bad["sample"]["reports"][1])
            with self.assertRaises(ValueError):
                bind(record, bad)

    def test_recompute_selected_group_at_actual_draw_not_interval(self):
        record, support = network["normalization"]()
        _, receipt = fixture()
        for row in receipt["sample"]["reports"]:
            p = row["balance_point"]
            p["groups"] = [dict(group="part", corrected_g=p["slots"][0]["corrected_g"],
                                feed_fraction=p["slots"][0]["fraction"])]
            row.update(deepcopy(support))
        self.assertEqual(bind(record, receipt).total, 4)
        report = receipt["sample"]["reports"][0]
        sample = receipt["sample"]
        cards = {k: vars(materials[k]) for k in "ab"}
        inputs = dict(initial_K=300, hot_K=355, grid_K=.25, active_mass_fraction=.3)
        window = materials["m"]["simulate"]
        exposure = probe["c"]["ex"]["blend_input"]
        self.assertIn("selected", window(record, cards, 300, 355, report))
        self.assertEqual(exposure(record, cards, inputs, report)[1]["masses_g"], {"a": 8., "b": 8.})
        callers = {
            "window": lambda: window(record, cards, 300, 355, report),
            "exposure": lambda: exposure(record, cards, inputs, report),
            "coexistence": lambda: materials["c"]["simulate"](record, cards, 300, 355, sample=sample),
            "coating": lambda: network["simulate"](network["binary"](), record, sample=sample),
            "contact": lambda: run_contact(record, receipt),
        }
        point = deepcopy(report["balance_point"])
        mutations = {
            "fraction": lambda p: p["groups"][0].update(feed_fraction="3/5"),
            "exact mass": lambda p: p["groups"][0].update(corrected_g="80000000000000001/10000000000000000"),
            "empty": lambda p: p["groups"].clear(),
            "missing": lambda p: p.pop("groups"),
            "duplicate": lambda p: p["groups"].append(p["groups"][0]),
        }
        for defect, mutate in mutations.items():
            report["balance_point"] = deepcopy(point)
            mutate(report["balance_point"])
            for name, call in callers.items():
                message = "duplicate" if defect == "duplicate" else "group"
                with self.subTest(path=name, defect=defect), self.assertRaisesRegex(ValueError, message):
                    call()
        report["balance_point"] = point
        report.pop("normalization")
        for name, call in callers.items():
            with self.subTest(path=name), self.assertRaisesRegex(ValueError, "group"):
                call()

    def test_window_rejects_unidentified_or_admitted_selections(self):
        record, receipt = fixture()
        cards = {k: vars(materials[k]) for k in "ab"}
        for change in (dict(source=" "), dict(conditional=False), dict(admitted=True)):
            report = deepcopy(receipt["sample"]["reports"][0])
            report["balance_point"].update(change)
            with self.subTest(change=change), self.assertRaisesRegex(ValueError, "conditional"):
                materials["m"]["simulate"](record, cards, 300, 355, report)

    def test_support_and_selection_require_the_same_weighing_identity(self):
        record, receipt = fixture()
        cards = {k: vars(materials[k]) for k in "ab"}
        selected = receipt["sample"]["reports"][0]
        support = {k: v for k, v in selected.items() if k != "balance_point"}
        for row in (support, selected):
            for change in (dict(origin="unknown"), dict(weighing_record_blake3="bogus")):
                with self.subTest(change=change, point="balance_point" in row), self.assertRaisesRegex(
                    ValueError, "origin or digest"
                ):
                    materials["m"]["simulate"](record, cards, 300, 355, dict(row, **change))

    def test_crossing_trajectories_count_all_uses_within_one_draw(self):
        def trajectory(values):
            return dict(sessions=[dict(contact=[dict(front_J_m2=v, incremental_front_J_m2=v)])
                                  for v in values])
        labels = {"row--2": trajectory([10, -1]), "row-2": trajectory([-1, 10])}
        result = probe["c"]["counted_contacts"](bind(*fixture()), labels, False)
        self.assertEqual(result["front_J_m2"]["positive_total_fraction"], "1")
        self.assertEqual(result["front_J_m2"]["positive_every_use_fraction"], "0")
        self.assertEqual(result["front_J_m2"]["mean_by_use"], [1.75, 7.25])
        self.assertEqual(result["front_J_m2"]["mean_total"], 9)

    def test_contacts_with_kinetic_and_sensible_controls(self):
        for rates in (None, {"article": dict(melt_s=1, freeze_s=10, source="synthetic")}):
            report = run_contact(*fixture(), relaxation=rates)
            law = report["empirical"]
            self.assertEqual(report["grants"], [])
            self.assertIs(report["admitted"], False)
            self.assertEqual("rate_effect_front_J_m2" in law, rates is not None)
            fields = ["front_J_m2", "incremental_front_J_m2"] + (["rate_effect_front_J_m2"] if rates else [])
            for field in fields:
                values = [[s["contact"][-1][field] for s in report["draws"][name]["sessions"]]
                          for name in ("row--2", "row-2")]
                for i, (a, b) in enumerate(zip(*values, strict=True)):
                    self.assertAlmostEqual(law[field]["mean_by_use"][i], (a+3*b)/4)
                self.assertAlmostEqual(law[field]["mean_total"], (sum(values[0])+3*sum(values[1]))/4)
        record, receipt = fixture()
        record["slots"][0]["ingredient"]["id"] = "absent"
        with self.assertRaisesRegex(ValueError, "missing pure-component cards.*absent"):
            run_contact(record, receipt)

    def test_reversible_network_uses_matched_final_knot_at_each_loss(self):
        record, receipt = fixture()
        v = network["binary"]()
        simulate = network["simulate"]
        out = simulate(v, record, empirical=receipt)
        base = simulate(v, record, sample=receipt["sample"])
        self.assertNotIn("empirical", base)
        self.assertEqual(base["command"], out["command"])
        self.assertEqual(base["draws"], out["draws"])
        for i, row in enumerate(out["empirical"]["layered"]):
            self.assertEqual(row["ineffective"], v["ineffective"][i])
            films = [base["draws"][key]["layered"]["cases"][i]["layers"]["film"]
                     for key in ("row--2", "row-2", "row-2", "row-2")]
            result = row["layers"]["film"]
            self.assertAlmostEqual(result["mean_gel_mass_fraction"],
                                   sum(f["gel_mass_fraction_at_knots"][-1] for f in films)/4)
            changes = sum(f["network_at_knots"][-1]["all_cells_have_strands"]
                          and not f["surviving_network_at_knots"][-1]["all_cells_have_strands"]
                          for f in films)
            self.assertEqual(Fraction(result["connected_without_original_fraction"]), Fraction(changes,4))
        with self.assertRaises(ValueError):
            simulate(v, record, sample=receipt["sample"], empirical=receipt)


if __name__ == "__main__":
    unittest.main()
