"""Thermal readers accept only the matching staged command and its complete result."""
from copy import deepcopy
import json
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
loader = runpy.run_path(str(HERE / "issued.py"))
issued = loader["issued"]


def fixture(kind):
    """Use real command payloads and a synthetic unadmitted envelope for mutation tests."""
    command = loader["COMMANDS"][kind]
    model = kind == "recharge"
    golden = HERE.parents[2] / "annex/fchem-cli/tests/golden" / ("-".join(command) + ".example.json")
    meta, result = map(json.loads, golden.read_text(encoding="utf8").splitlines())
    doc = json.loads((HERE.parent / "FW-51/golden_envelopes.json").read_bytes())["golden"][0]
    doc.pop("name")
    digest = "b3:" + meta["blake3"]
    if kind == "empirical":
        result["payload"] = json.loads((HERE / "counted/split-observations.json").read_bytes())
    doc.update(command=command[:], payload=result["payload"], inputs_blake3=digest,
               provenance="annex:fchem", claim_class=meta["claim_class"])
    doc["replay_handle"].update(argv=["fchem", *meta["args"]], inputs_blake3=digest)
    doc["passport"] = dict(
        schema="fchem.passport.v1", value=None, provenance=digest, policy=None, guarantee=None,
        authority=dict(declared="Estimated" if model else None, admitted=None), grants=[], promote=[],
        blockers=["NoAdmissionPath{annex:fchem}"], selection="exploratory: selection not covered",
        domain="inside-declared" if model else "not-applicable", form="Absolute" if model else None,
        properties=dict(numerical="EmpiricalEstimate" if model else "CertifiedEnclosure",
                        replay="same-isa" if model else "cross-isa"))
    return doc


class Issued(unittest.TestCase):
    def test_commands_pass_the_same_payload_and_only_their_own_payload(self):
        for kind in loader["COMMANDS"]:
            with self.subTest(kind=kind):
                doc = fixture(kind)
                before = deepcopy(doc)
                self.assertIs(issued(doc, kind), doc["payload"])
                self.assertIs(issued(doc["payload"], kind), doc["payload"])
                self.assertEqual(before, doc)
                for other in {*loader["COMMANDS"], "sample"} - {kind}:
                    with self.assertRaises(ValueError):
                        issued(doc, other)
        self.assertIsNone(issued(None, "weighed"))

    def test_a_counted_selection_never_becomes_an_unweighted_draw(self):
        doc = fixture("empirical")
        self.assertEqual(issued(doc, "empirical")["counts"], {"lower-acid": 1, "higher-acid": 3})
        with self.assertRaisesRegex(ValueError, "--empirical"):
            issued(doc, "sample")
        for key, value in (("grants", ["x"]), ("admitted", True), ("ok", False)):
            bad = deepcopy(doc)
            bad["payload"]["sample"]["reports"][-1][key] = value
            with self.assertRaises(ValueError):
                issued(bad, "empirical")
        doc["payload"]["schema"] = "fchem.weighed-feed.v1"
        with self.assertRaises(ValueError):
            issued(doc, "empirical")

    def test_receiver_history_must_match_the_native_article_and_nested_claim(self):
        controls = runpy.run_path(str(HERE / "test_receiver.py"))
        individual, _ = controls["twice"]()
        sample, _ = controls["sample"]()
        recipe, _, _ = controls["fixtures"]["Recharged"]().recipe_article()
        controls["contact"](recipe)
        # The direct single-article fixtures omit the full command's sourcing fields.
        # Test their discriminator separately. The counted control also exercises FW-51.
        doc = dict(fixture("recharge"), payload=sample)
        self.assertIs(issued(doc, "recharge"), sample)
        for report in (individual, recipe, sample):
            self.assertTrue(loader["matches"]("recharge", report))
            self.assertFalse(loader["matches"]("recharge", dict(report, coupled={})))
            native = sample["observations"][0]["report"] if report is sample else report
            native["finite_bath"]["admitted"] = True
            self.assertFalse(loader["matches"]("recharge", report))
        with self.assertRaises(ValueError):
            issued(doc, "recharge")

    def test_neither_command_nor_admission_can_be_changed(self):
        original = fixture("recharge")
        issued(original, "recharge")
        for path, value in (
            ("schema", "fchem.weighed-feed.v1"), ("schema", None), ("command", ["formulate", "recipe"]),
            ("claim_class", "NoClaim"), ("claim_class", "Verified"), ("writes_to_chemdb", True),
            ("provenance", "workspace:fchem"), ("admitted", True), ("grants", ["x"]),
            ("passport.authority.admitted", "Estimated"), ("passport.authority.declared", None),
            ("passport.grants", ["x"]), ("passport", None), ("passport.provenance", "b3:" + "c"*64),
            ("replay_handle.inputs_blake3", "b3:" + "a"*64),
            ("replay_handle.argv", ["fchem", "formulate", "recipe", "meso", "foam-coupled-recharge"]),
            ("budget_used.cores", 9), ("payload.admitted", True), ("payload.ok", False),
            ("payload.grants", ["x"]), ("payload.authority", "measured"), ("payload.model_status", "Verified"),
            ("payload.schema", "fchem.recipe-finite-bath-recharge.v1"), ("payload", None),
            ("payload", original), ("refusal", {"code": "FCHEM-IO-BRIDGE"})):
            doc = deepcopy(original)
            obj = doc
            *parents, leaf = path.split(".")
            for parent in parents:
                obj = obj[parent]
            obj[leaf] = value
            with self.subTest(path=path), self.assertRaises(ValueError):
                issued(doc, "recharge")

    def test_global_flags_can_precede_or_separate_command_words(self):
        doc = fixture("recipe")
        doc["replay_handle"]["argv"] = ["fchem", "--out-receipt", "unused", "--quiet", "--format", "json",
                                        "formulate", "--json", "--seed", "42", "--budget-wall-s", "20",
                                        "--", "recipe", "unused.toml"]
        self.assertIs(issued(doc, "recipe"), doc["payload"])

    def test_recharge_rechecks_energy_and_identity_after_unpacking(self):
        api = runpy.run_path(str(HERE / "exposure.py"))
        config = json.loads((HERE / "counted/reheat.json").read_bytes())
        config.pop("weighing_record_blake3")
        config.update(capsule_slot="mpcm", melt_fraction=[[300, 0], [305, 1]], times_s=[0, 1], cells=2)
        doc = fixture("recharge")
        direct = api["recharge"](doc["payload"], config)
        self.assertEqual(api["recharge"](issued(doc, "recharge"), config), direct)
        self.assertEqual(direct["grants"], [])
        with self.assertRaises(ValueError):
            api["recharge"](issued(doc, "recharge"), dict(config, recipe_blake3="0"*64))
        doc["payload"]["coupled"]["stages"][0]["temperature_k"] += .1
        with self.assertRaises(ValueError):
            api["recharge"](issued(doc, "recharge"), config)

    def test_piped_extraction_and_invalid_responses(self):
        def extract(raw, expected):
            command = [sys.executable, "-IB", str(HERE / "issued.py"), "recipe", "-"]
            proc = subprocess.run(command, input=raw, capture_output=True, text=True, timeout=40)
            self.assertEqual(proc.returncode, expected, proc.stderr or proc.stdout[:200])
            self.assertEqual(proc.stderr, "")
            out = json.loads(proc.stdout)
            self.assertIs(out["admitted"], False)
            return out

        doc = fixture("recipe")
        text = json.dumps(doc)
        self.assertEqual(extract(text, 0), doc["payload"])
        for malformed in (text[:-1], '{"payload": {},' + text[1:], json.dumps(doc["payload"])):
            with self.subTest(start=malformed[:20]):
                self.assertEqual(extract(malformed, 2)["refusal"], "FCHEM-IO-BRIDGE")


if __name__ == "__main__":
    unittest.main()
