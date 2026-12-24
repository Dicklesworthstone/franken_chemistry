"""Regression checks for CLI output and pre-analysis evidence. No fixture regeneration."""
from copy import deepcopy
import json
from pathlib import Path
import runpy
import subprocess
import sys
import unittest


HERE = Path(__file__).resolve().parent
cli = runpy.run_path(str(HERE / "FW-51/validate_envelope_v1.py"))
oed = runpy.run_path(str(HERE / "FW-53/validate_oed_schemas.py"))
codes = cli["load_registered_codes"]()
envelopes = cli["load_json"](cli["GOLDEN_PATH"])["golden"]
bundles = cli["load_json"](oed["FIXTURES_PATH"])["fixtures"]


class Envelopes(unittest.TestCase):
    def setUp(self):
        self.env = {k: v for k, v in envelopes[0].items() if k != "name"}

    def test_archived_probes(self):
        for name, expected in (("FW-52/r003_lab_e2e.jsonl", 22), ("FW-54/r004_cli_e2e.jsonl", 21)):
            lines = (HERE / name).read_text(encoding="utf-8").splitlines()
            self.assertEqual(len(lines), expected)
            for i, line in enumerate(lines, 1):
                with self.subTest(file=name, record=i):
                    self.assertEqual(cli["validate_envelope"](json.loads(line), codes), [])

    def check_stream(self, data):
        return subprocess.run([sys.executable, "-IB", "-Werror", cli["__file__"], "-"],
                              input=data, capture_output=True, timeout=15)

    def test_stream_checks_nested_numbers_and_reports_the_bad_line(self):
        # Free-form payloads still have to be JSON, just as in a saved fixture.
        encoded = json.dumps(dict(self.env, payload={"rows": [{"x": "TOKEN"}]})).encode()

        def line(value):
            return encoded.replace(b'"TOKEN"', value) + b"\n"

        good = line(b'1.25') + line(b'"NaN"') + line(b'"Infinity"') + line(b'1e300')
        result = self.check_stream(good)
        self.assertEqual((result.returncode, result.stdout, result.stderr), (0, b"PASS 4 envelopes\n", b""))
        for token in (b"NaN", b"Infinity", b"-Infinity", b"1e999", b"-1e999",
                      b'1,"x":2', b'"\xff"', b"[", b"[" * 2000 + b"NaN" + b"]" * 2000):
            with self.subTest(token=token[:20]):
                result = self.check_stream(good + line(token) + good)
                self.assertEqual(result.returncode, 1)
                message = result.stdout + result.stderr
                self.assertTrue(message.startswith(b"FAIL line 5:"), message)
                self.assertEqual(message.count(b"line "), 1)
                self.assertNotIn(b"PASS", message)
                self.assertNotIn(b"Traceback", result.stderr)

    def test_empty_stream_never_reports_success(self):
        result = self.check_stream(b"")
        self.assertEqual(result.returncode, 1)
        self.assertTrue((result.stdout + result.stderr).startswith(b"FAIL"))
        self.assertNotIn(b"PASS", result.stdout + result.stderr)

    def test_a_field_may_have_one_of_two_shapes(self):
        # `fchem tack trace` prints its work as one value, or as bounds if the exact work is too long for a fraction.
        def shape(*names):
            return dict(type="object", required=list(names), additionalProperties=False,
                        properties={name: {"type": "number"} for name in names})

        rule = dict(type="object", properties={"work": {"anyOf": [shape("value"), shape("lo", "hi")]}})
        for work, errors in (({"value": 30}, []), ({"lo": 1, "hi": 2}, []), ({"lo": 1}, ["p.work missing 'hi'"]),
                             ({"value": "30"}, ["p.work.value must have type ['number']"]),
                             (None, ["p.work must have type ['object']"])):
            with self.subTest(work=work):
                self.assertEqual(list(cli["fields"]["field_errors"](rule, {"work": work}, "p")), errors)

    def test_malformed_claims_and_nested_fields(self):
        replay = self.env["replay_handle"]
        for mutation in (
            dict(claim_class=[]), dict(inputs_blake3=self.env["inputs_blake3"] + "\n"),
            dict(claim_class="Validated", admitted=True, grants=[None]),
            dict(claim_class="Validated", admitted=True, grants=[{"grant_id": "missing scope"}]),
            dict(conservation_residuals={"mass": {"unit": "g", "value": True}}),
            dict(conservation_residuals={"mass": {"unit": "g", "value": float("inf")}}),
            dict(replay_handle=dict(replay, seed=False)), dict(replay_handle=dict(replay, argv=[])),
            dict(replay_handle=dict(replay, extra=1)), dict(replay_handle=dict(replay, frankensim_rev="bad")),
        ):
            with self.subTest(change=mutation):
                self.assertTrue(cli["validate_envelope"](dict(self.env, **mutation), codes))

    def test_usage_compared_to_declared_budget_in_correct_units(self):
        limits = self.env["budget_used"]
        for key, value in (("cores", "1"), ("peak_rss_mib", -1), ("limit_wall_s", 0),
                           ("wall_ms", False), ("cores", 2), ("peak_rss_mib", 1024.1), ("wall_ms", 60001)):
            with self.subTest(field=key, value=value):
                case = dict(self.env, budget_used={**limits, key: value})
                self.assertTrue(cli["validate_envelope"](case, codes))
        at_limit = dict(limits, wall_ms=60000, peak_rss_mib=1024)
        self.assertEqual(cli["validate_envelope"](dict(self.env, budget_used=at_limit), codes), [])

    def test_a_wrong_payload_is_compared_with_the_kind_that_it_names(self):
        golden = HERE.parents[1] / "annex/fchem-cli/tests/golden/meso-recharge.example.json"
        answer = dict(json.loads(golden.read_text().splitlines()[1]), provenance="annex:fchem", command=["meso", "recharge"],
                      claim_class="Estimated")
        self.assertEqual(cli["verb_errors"](answer), [])
        # One field short: the help of the command is one field off as well, and used to be reported.
        short = deepcopy(answer)
        del short["payload"]["grants"]
        self.assertEqual(cli["verb_errors"](short), ["PAYLOAD-SHAPE: payload missing 'grants'"])
        for schema in ("fchem.unknown.v1", None, 7):
            with self.subTest(schema=schema):
                self.assertTrue(cli["verb_errors"](dict(answer, payload=dict(answer["payload"], schema=schema))))

    def test_refusal_requires_boolean_proposed_flag(self):
        case = deepcopy(next(e for e in envelopes if e["claim_class"] == "Refused"))
        case.pop("name")
        case["refusal"].update(proposed="false", code="FCHEM-UNKNOWN-FAKE")
        errors = cli["validate_envelope"](case, codes)
        self.assertTrue(any("unregistered" in error for error in errors))


class Analysis(unittest.TestCase):
    def test_all_hash_inputs_are_required_even_if_both_ids_are_omitted(self):
        for key in oed["SEAL_FIELDS"]:
            with self.subTest(key=key):
                case = deepcopy(bundles[0])
                case["seal"].pop(key)
                self.assertTrue(oed["validate_bundle"](case, codes))
                case["seal"].pop("seal_id")
                case["receipt"].pop("seal_id")
                self.assertTrue(oed["validate_bundle"](case, codes))
        case = deepcopy(bundles[0])
        case["seal"]["seed"] += 1
        self.assertIn("SEAL-MISMATCH", str(oed["validate_bundle"](case, codes)))

    def test_postseal_order_includes_offset_and_nanoseconds(self):
        case = deepcopy(bundles[0])
        for timestamp in ("2026-12-06T20:00:00.000000001Z", "2026-12-06T15:00:00.000000001-05:00"):
            case["receipt"]["observed_at"] = timestamp
            self.assertEqual(oed["validate_bundle"](case, codes), [])
        for timestamp in (None, 1, [], "later", "2026-12-06T20:01:00", "2026-12-06T21:00:00+01:00",
                          "2026-12-06T20:00:00+00:60", "2026-02-30T20:00:00Z"):
            with self.subTest(timestamp=timestamp):
                case["receipt"]["observed_at"] = timestamp
                self.assertTrue(oed["validate_bundle"](case, codes))

    def test_outcomes_are_bound_to_sealed_mechanisms(self):
        case = deepcopy(bundles[0])
        for weights in ({"M_hyd": 1.2, "M_mig": -.2, "M_uv": 0},
                        {"M_hyd": 1, "M_mig": 0, "wrong": 0},
                        {"M_hyd": True, "M_mig": 0, "M_uv": 0},
                        {"M_hyd": float("nan"), "M_mig": 0, "M_uv": 0}):
            case["receipt"]["posterior_weights"] = weights
            self.assertIn("POSTERIOR-SIMPLEX", str(oed["validate_bundle"](case, codes)))
        case = deepcopy(bundles[0])
        mechs = case["seal"]["hypothesis_set"]["mechanisms"]
        mechs[1]["id"] = mechs[0]["id"]
        case["receipt"]["seal_id"] = case["seal"]["seal_id"] = oed["compute_seal_id"](case["seal"])
        self.assertIn("HYPOTHESIS-COUNT", str(oed["validate_bundle"](case, codes)))

    def test_nested_types_and_refusal_consistency(self):
        for key in ("hypothesis_set", "design_space", "noise_model", "stopping_rule"):
            case = deepcopy(bundles[0])
            case["seal"][key] = []
            self.assertTrue(oed["validate_bundle"](case, codes))
        for change in (dict(admitted=0), dict(claim_class="Refused"), dict(verdict="Refused"),
                       dict(verdict=[]), dict(eig_nats=-1), dict(proper_scores={}),
                       dict(seal_id=bundles[1]["seal"]["seal_id"])):
            case = deepcopy(bundles[0])
            case["receipt"].update(change)
            self.assertTrue(oed["validate_bundle"](case, codes))
        refused = deepcopy(bundles[-1])
        self.assertEqual(oed["validate_bundle"](refused, codes), [])
        refused["receipt"]["refusal"] = None
        self.assertTrue(oed["validate_bundle"](refused, codes))

    def test_optimized_check_is_read_only(self):
        path = oed["FIXTURES_PATH"]
        before = path.read_bytes(), path.stat().st_mtime_ns
        subprocess.run([sys.executable, "-IBO", "-W", "error", oed["__file__"]], check=True,
                       stdout=subprocess.PIPE, timeout=30)
        self.assertEqual((path.read_bytes(), path.stat().st_mtime_ns), before)


if __name__ == "__main__":
    unittest.main()
