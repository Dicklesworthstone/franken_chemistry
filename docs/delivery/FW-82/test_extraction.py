"""Synthetic mass closures. No held material or extraction records."""
import argparse
from copy import deepcopy
from fractions import Fraction as F
import json
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
FILE = HERE / "extract.json"
CMD = HERE / "extraction.py"
RECIPE = HERE.parents[2] / "data/journeys/j-b-01-network/recipes/network.toml"
DOC = json.loads(FILE.read_bytes())
ex = runpy.run_path(str(CMD))
Refused = ex["Refused"]


def pair(text):
    return [text, text]


def trial(doc=DOC, maximum=None):
    ex["protocol"](doc)
    return ex["measurement"](doc, maximum, iter(range(1500)))


def exact():
    return dict(DOC, support_mg=pair("500"), dry_gross_mg=pair("600"), applied_gross_mg=pair("601"),
                blank_gain_mg=pair("0.1"), washes=[
                    dict(dry_gross_mg=pair("598.125"), vial_gain_mg=pair("1.6")),
                    dict(dry_gross_mg=pair("597.5"), vial_gain_mg=pair("0.6"))])


def run(*args, raw=None, status=0):
    result = subprocess.run([sys.executable, "-IB", "-Werror", str(CMD), *args], input=raw,
                            capture_output=True, timeout=90)
    if result.returncode != status or result.stderr:
        raise AssertionError((result.returncode, result.stdout[:500], result.stderr[:500]))
    return json.loads(result.stdout) if "--json" in args else result.stdout.decode()


class Balance(unittest.TestCase):
    def history(self, record, result):
        def inside(val, document, key):
            lo, hi = map(F, document[key])
            self.assertLessEqual(lo, val)
            self.assertLessEqual(val, hi)

        for answer, x in zip(result["extractables_fraction"], result["endpoints"], strict=True):
            for name in ("support_mg", "dry_gross_mg", "blank_gain_mg", "spike_mg", "spiked_gain_mg"):
                inside(x[name], record, name)
            gross, tare = x["dry_gross_mg"], x["support_mg"]
            start, b, r = gross - tare, x["blank_gain_mg"], x["collection_recovery"]
            if record["applied_gross_mg"] is not None:
                inside(x["applied_gross_mg"], record, "applied_gross_mg")
                self.assertGreaterEqual(x["applied_gross_mg"], gross)
            self.assertTrue(0 < r <= 1)
            self.assertEqual(x["spiked_gain_mg"], b + r*x["spike_mg"])
            for measured, step in zip(record["washes"], x["washes"], strict=True):
                for key in ("vial_gain_mg", "dry_gross_mg"):
                    inside(step[key], measured, key)
                self.assertGreaterEqual(step["removed_mg"], 0)
                self.assertEqual(step["removed_mg"], gross - step["dry_gross_mg"])
                self.assertEqual(step["vial_gain_mg"], b + r*step["removed_mg"])
                gross = step["dry_gross_mg"]
                self.assertGreaterEqual(gross, tare)
            self.assertEqual(answer, 1 - (gross - tare)/start)

    def test_extremes_from_one_blank_not_independent_subtractions(self):
        m, _ = trial(maximum=F("0.0245"))
        # Each loss = 4 (vial - blank)/(3.30 - blank), decreasing in the blank.
        low, high = (4*(F("2.2") - 2*b)/(F("3.3") - b) for b in map(F, ("0.12", "0.08")))
        self.assertEqual(m["removed_mg"], [low, high])
        self.assertEqual(m["collection_recovery"], [F("0.795"), F("0.805")])
        self.assertEqual(m["extractables_fraction"], [low/F("100.2"), high/F("99.8")])
        self.assertEqual(m["within_trial_limit"], "none")
        self.assertEqual(trial(maximum=F("0.025"))[0]["within_trial_limit"], "mixed")
        self.history(DOC, m)

    def test_marginal_fits_do_not_establish_a_common_calibration(self):
        d = dict(exact(), blank_gain_mg=["0", "0.3"], washes=[
            dict(dry_gross_mg=pair("598"), vial_gain_mg=pair("1.65")),
            dict(dry_gross_mg=pair("597.5"), vial_gain_mg=pair("0.6"))])
        for i, blank in enumerate([0, F(3, 14)]):
            one = dict(d, dry_gross_mg=pair("598" if i else "600"), washes=[d["washes"][i]])
            m, _ = trial(one)
            self.assertEqual(m["endpoints"][0]["blank_gain_mg"], blank)
            self.history(one, m)
        with self.assertRaisesRegex(Refused, "No common"):
            trial(d)

    def test_ties_and_recovery_of_all_or_none(self):
        m, _ = trial(exact(), F(1, 40))
        self.assertEqual(m["within_trial_limit"], "all")
        self.assertEqual(m["extractables_fraction"], [F(1, 40)]*2)
        self.assertEqual(m["by_wash_mg"], [[F(15, 8)]*2, [F(5, 8)]*2])
        for gain, residue, value in [("0.1", "600", 0), ("80.1", "500", 1)]:
            d = dict(exact(), network=None, applied_gross_mg=None, washes=[
                dict(dry_gross_mg=pair(residue), vial_gain_mg=pair(gain))])
            m, _ = trial(d, F(value))
            self.assertEqual(m["extractables_fraction"], [value]*2)
            self.assertEqual(m["within_trial_limit"], "all")
            self.history(d, m)

    def test_one_dry_reference_and_one_tare(self):
        # Dry and final gross vary widely but their difference is exactly 2.5.
        d = dict(exact(), support_mg=["498", "501"], dry_gross_mg=["590", "610"],
                 applied_gross_mg=pair("605"), washes=[
                     dict(dry_gross_mg=["590", "610"], vial_gain_mg=pair("2.1"))])
        m, _ = trial(d)
        self.assertEqual(m["dry_mg"], [F("592.5")-501, 605-498])
        self.assertEqual(m["extractables_fraction"], [F("2.5")/107, F("2.5")/F("91.5")])
        self.history(d, m)

    def test_no_unjustified_negative_removal_or_unphysical_recovery(self):
        for row, change in [
            ("spiked_gain_mg", pair("4.11")), ("spike_mg", pair("0")),
            ("blank_gain_mg", pair("3.30")), ("applied_gross_mg", pair("599.9")),
            ("support_mg", pair("597.6")), ("support_mg", pair("600")),
        ]:
            with self.subTest(row=row, value=change), self.assertRaises(Refused):
                trial(dict(exact(), **{row: change}))
        for value in ("598.126", "600.01"):
            d = exact()
            d["washes"][-1]["dry_gross_mg"] = pair(value)
            with self.assertRaisesRegex(Refused, "No common"):
                trial(d)
        with self.assertRaisesRegex(Refused, "vanish"):
            trial(dict(exact(), support_mg=pair("600"),
                       washes=[dict(dry_gross_mg=pair("600"), vial_gain_mg=pair("0.1"))]))

    def test_containment_of_independently_constructed_histories(self):
        # Synthesize records forward, with independent rounding widths and 1..8 washes.
        rng = Random(3916)
        for i in range(24):
            def interval(value):
                return [f"{value - rng.randrange(21)/100:.3f}", f"{value + rng.randrange(21)/100:.3f}"]

            # All planted masses in tenths of mg, use hundredths for recovery.
            support, dry = rng.randrange(100, 700), rng.randrange(100, 250)
            b, r, spike = rng.randrange(2, 7), rng.randrange(26, 101), rng.randrange(5, 20)
            doc = dict(exact(), support_mg=interval(support), dry_gross_mg=interval(dry+support),
                       applied_gross_mg=interval(dry+support+1), blank_gain_mg=interval(b/10),
                       spike_mg=interval(spike), spiked_gain_mg=interval(b/10 + r*spike/100), washes=[])
            removed = 0
            for _ in range(1+i % 8):
                mass = rng.randrange(1, 80)
                removed += mass
                doc["washes"].append(dict(dry_gross_mg=interval(support + dry - removed/10),
                                          vial_gain_mg=interval(b/10 + r*mass/1000)))
            m, _ = trial(doc)
            for key, value in [("collection_recovery", F(r, 100)), ("removed_mg", F(removed, 10)),
                               ("extractables_fraction", F(removed, 10*dry))]:
                self.assertTrue(m[key][0] <= value <= m[key][1], (i, key))
            self.history(doc, m)

class Accounting(unittest.TestCase):
    def compare(self, doc, ideal, share=F(1)):
        _, balance = trial(doc)
        return ex["compare_mass"](doc["network"], balance, share, list(map(F, ideal)), iter(range(1500)))

    def test_different_denominators_and_unobserved_masses(self):
        # 2.5 mg removed but 101 mg applied. An inert fifth of the deposit
        # leaves 80.8 mg on the model basis, including any lost volatiles.
        report = self.compare(exact(), ["0", "0.01"], F(4, 5))
        self.assertEqual(report["comparison"], "excess_removed")
        self.assertEqual(report["applied_reactive_mg"], [F("80.8")]*2)
        self.assertEqual(report["minimum_other_mg"], F("1.692"))
        self.assertEqual(report["minimum_missed_mg"], 0)
        self.assertEqual(report["possible_initial_loose_share"], [F("2.1")/F("80.8"), F(4)/F("80.8")])
        smaller = self.compare(exact(), [F(4, 101), 1])
        self.assertEqual(smaller["comparison"], "open")
        self.assertEqual(smaller["minimum_missed_mg"], F("1.5"))
        self.assertEqual(self.compare(exact(), ["0.05", "0.08"])["comparison"], "shortfall")

    def test_shared_tare_keeps_the_ratio_sharp(self):
        # Same support h in [499,501] and wet gross 600. The dry start is
        # 599. The applied reactive mass is 600-h mg.
        d = dict(exact(), support_mg=["499", "501"], applied_gross_mg=pair("600"),
                 dry_gross_mg=pair("599"), washes=[dict(dry_gross_mg=pair("596.5"), vial_gain_mg=pair("2.1"))])
        r = self.compare(d, ["0.03", "0.03"])
        self.assertEqual(r["possible_initial_loose_share"], [F("2.1")/101, F(4, 99)])
        self.assertEqual(r["minimum_missed_mg"], F("0.47"))
        self.assertEqual(r["comparison"], "open")

    def test_open_allowances_do_not_assume_a_clean_or_exhaustive_extraction(self):
        d = exact()
        d["network"] = dict(d["network"], other_mg_max=None, missed_mg_max=None)
        for ideal in ([0, 0], [1, 1]):
            r = self.compare(d, ideal)
            self.assertEqual(r["possible_initial_loose_share"], [0, 1])
            self.assertEqual(r["comparison"], "open")
        d["network"]["missed_mg_max"] = "0"
        self.assertEqual(self.compare(d, [1, 1])["comparison"], "shortfall")
        d["network"].update(missed_mg_max=None, other_mg_max="0")
        self.assertEqual(self.compare(d, [0, 0])["comparison"], "excess_removed")

    def test_even_complete_removal_can_be_insufficient(self):
        with self.assertRaisesRegex(Refused, "all the reactive mass"):
            self.compare(exact(), [0, 1], F(1, 100))
        d = exact()
        d["network"] = dict(d["network"], other_mg_max="1.49")
        self.assertEqual(self.compare(d, [0, 1], F(1, 100))["possible_initial_loose_share"], [1, 1])

    def test_empty_budget_returns_no_ranges(self):
        with self.assertRaises(Refused) as err:
            ex["evaluate"](str(FILE), budget=0)
        self.assertEqual(err.exception.code, "FCHEM-RUNG-BUDGET")


class Reader(unittest.TestCase):
    def test_required_protocol_axes_and_uncertainty(self):
        for field in DOC["protocol"]:
            d = deepcopy(DOC)
            del d["protocol"][field]
            with self.subTest(field=field), self.assertRaisesRegex(Refused, field):
                trial(d)
        for k, v in [("origin", "measured"), ("support_g", ["1", "2"]), ("dry_gross_mg", "60"),
                     ("blank_gain_mg", [0, 1]), ("spike_mg", [True, False]),
                     ("washes", []), ("washes", DOC["washes"]*5), ("state", "  "),
                     ("network", []), ("dry_gross_mg", ["4", "1"]), ("spiked_gain_mg", ["3.3", "nan"])]:
            with self.subTest(field=k), self.assertRaises(Refused):
                trial(dict(DOC, **{k: v}))
        for k, v in [("functionality", {"one": "65"}), ("functionality", {"@filename": "4"}),
                     ("functionality", ["a", "b"]), ("water", None), ("same_batch", ""),
                     ("conversion", ["0", "1"]), ("conversion", ["0.8", "1.01"]),
                     ("other_mg_max", "-1"), ("missed_mg_max", "1g"), ("recipe_blake3", "wrong")]:
            with self.subTest(field=k), self.assertRaises(Refused):
                trial(dict(DOC, network=dict(DOC["network"], **{k: v})))

    def test_both_input_routes_are_the_same_unadmitted_measurement(self):
        args = ["--json", "--max-extracted", "0.0245"]
        a = run(str(FILE), *args)
        self.assertEqual(a, run("-", *args, raw=FILE.read_bytes()))
        self.assertEqual(a["measurement"]["removed_mg"], ["392/159", "408/161"])
        self.assertEqual(a["record_blake3"], ex["b3"](FILE.read_bytes()))
        self.assertEqual(a["record"], DOC)
        self.assertIsNone(a["network"])
        self.assertEqual(a["claim_class"], "Estimated")
        self.assertEqual(a["grants"], [])
        self.assertFalse(a["admitted"] or a["writes_to_chemdb"])
        self.assertEqual(a["product_verdict"], "Indeterminate")
        self.assertIn("2.46048 to 2.53924", run(str(FILE)))
        self.assertIn("--recipe", run("--help"))

    def test_printed_ranges_enclose_exact_json_even_at_a_nearby_limit(self):
        for threshold in ["0.024604878293", "0.024604878294", "1", "0"]:
            args = [str(FILE), "--max-extracted", threshold]
            result = run(*args, "--json")
            text = run(*args).strip()
            self.assertEqual(text, ex["summary"](result))
            cutoff = text.split("trial limit of ")[1].split("%")[0]
            self.assertEqual(F(cutoff), F(threshold)*100)
            for k, line, scale in [("dry_mg", 1, 1), ("removed_mg", 2, 1), ("extractables_fraction", 3, 100)]:
                lo, hi = map(F, result["measurement"][k])
                a, _, b, _ = text.splitlines()[line].split(": ")[1].split()
                self.assertLessEqual(F(a), lo*scale)
                self.assertGreaterEqual(F(b), hi*scale)
            if threshold.startswith("0.02"):
                expected = "none" if threshold.endswith("3") else "mixed"
                self.assertEqual(result["measurement"]["within_trial_limit"], expected)

    def test_refusals_before_any_assay_or_network_lookup(self):
        for flags, code in [
            (["--request", "chemical-sol"], ex["DOMAIN"]),
            (["--request", "product"], "FCHEM-GYM-THRESHOLD-UNSET"),
            (["--recipe", "nonexistent"], ex["SCHEMA"]),
            (["--max-extracted", "0", "--max-extracted", "1"], ex["SCHEMA"]),
            (["--max-extracted", "1.0001"], ex["DOMAIN"]),
            (["--fchem", "fchem"], ex["SCHEMA"]),
        ]:
            refusal = run("nonexistent", *flags, "--json", status=2)
            self.assertEqual(refusal["code"], code)
            self.assertTrue(refusal["next_actions"][0])
            self.assertNotIn("measurement", refusal)
        for raw in (b"[]", b'{"schema": true,"schema": "2"}', b"["*2000,
                    b'{"schema":NaN}', b"x"*65537, b"\xff"):
            self.assertEqual(run("-", "--json", raw=raw, status=2)["claim_class"], "Refused")

    def test_invalid_measurement_or_batch_stops_before_program_execution(self):
        for record, expected in [
            (dict(DOC, network=None), ex["AXIS"]), (dict(DOC, applied_gross_mg=None), ex["AXIS"]),
            (dict(DOC, dry_gross_mg=pair("100")), ex["DOMAIN"]),
            (dict(DOC, network=dict(DOC["network"], recipe_blake3="b3:"+"a"*64)), "FCHEM-ID-POOLED-METHOD"),
        ]:
            result = run("-", "--recipe", str(RECIPE), "--fchem", "nonexistent", "--json",
                         raw=json.dumps(record).encode(), status=2)
            self.assertEqual(result["code"], expected)

    def test_example_uses_the_published_recipe_and_canonical_flag_order(self):
        self.assertEqual(ex["b3"](RECIPE.read_bytes()), DOC["network"]["recipe_blake3"])
        rec = dict(DOC["network"], functionality={"a": "2", "a0": "4", "b": "5"})
        options = ex["network_options"](rec)
        self.assertEqual(options[3::2], ["a0=4", "a=2", "b=5", "bifunctional-linker"])
        args = ex["network_options"](DOC["network"])
        signature = ex["input_digest"](RECIPE.read_bytes(), args)
        self.assertNotEqual(signature, ex["input_digest"](RECIPE.read_bytes() + b" ", args))
        self.assertNotEqual(signature, ex["input_digest"](RECIPE.read_bytes(), [*args, "unused"]))


def native_cases(program):
    class Native(unittest.TestCase):
        def query(self, d, status=0):
            return run("-", "--recipe", str(RECIPE), "--fchem", program, "--json",
                       raw=json.dumps(d).encode(), status=status)

        def test_recipe_specific_challenge_and_incomplete_conversion(self):
            report = self.query(DOC)
            model = report["network"]
            self.assertEqual(model["comparison"], "excess_removed")
            self.assertEqual(model["reactive_share_applied"], "1")
            self.assertEqual(model["applied_reactive_mg"], ["2017/20", "2023/20"])
            self.assertEqual(model["excluded_slots"], [])
            self.assertEqual(model["water"], "bifunctional-linker")
            self.assertGreater(F(model["minimum_other_mg"]), F("1.79"))
            self.assertEqual(model["minimum_missed_mg"], "0")
            summary = run(str(FILE), "--recipe", str(RECIPE), "--fchem", program).strip()
            self.assertEqual(summary, ex["summary"](report))
            self.assertIn("Too much was removed", summary)
            low = summary.split("Minimum other mass needed: ")[1].split()[0]
            self.assertTrue(F("1.79") < F(low) <= F(model["minimum_other_mg"]))
            lower = self.query(dict(DOC, network=dict(DOC["network"], conversion=pair("0.90"))))
            self.assertEqual(lower["measurement"], report["measurement"])
            self.assertEqual(lower["network"]["comparison"], "open")
            self.assertNotEqual(lower["network"]["inputs_blake3"], model["inputs_blake3"])
            rank = self.query(dict(DOC, network=dict(DOC["network"], conversion=pair("0.60"))))
            self.assertEqual(rank["network"]["comparison"], "shortfall")
            self.assertEqual(rank["network"]["ideal_sol_fraction"], ["1", "1"])

        def test_measurement_with_no_mapping_and_stdin_binding(self):
            options = [str(FILE), "--recipe", "-", "--fchem", program, "--json"]
            r = run(*options, raw=RECIPE.read_bytes())
            self.assertEqual(r["network"], self.query(DOC)["network"])
            wrong = run(*options, raw=RECIPE.read_bytes() + b"\n", status=2)
            self.assertEqual(wrong["code"], "FCHEM-ID-POOLED-METHOD")
            free = self.query(dict(DOC, network=dict(DOC["network"], other_mg_max=None, missed_mg_max=None)))
            self.assertEqual(free["network"]["possible_initial_loose_share"], ["0", "1"])
            self.assertEqual(free["network"]["comparison"], "open")
            self.assertEqual(free["grants"], [])
            self.assertFalse(free["admitted"] or free["writes_to_chemdb"])

        def test_native_refuses_missing_water_and_group_counts(self):
            for patch in [dict(water="absent"), dict(functionality={"hdi_trimer": "3"})]:
                r = self.query(dict(DOC, network=dict(DOC["network"], **patch)), status=2)
                self.assertEqual(r["code"], ex["AXIS"])
                self.assertTrue(r["next_actions"][0])

    return Native


if __name__ == "__main__":
    cli = argparse.ArgumentParser(add_help=False, allow_abbrev=False)
    cli.add_argument("--fchem", help="also test the network comparison on this real executable")
    options, rest = cli.parse_known_args()
    if options.fchem is not None:
        Native = native_cases(options.fchem)
    unittest.main(argv=[__file__, *rest])
