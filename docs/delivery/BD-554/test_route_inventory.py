"""No specimens required. The integer arithmetic oracle is independent of mass_feed."""

import json
import subprocess
import sys
import unittest
from fractions import Fraction
from hashlib import sha256
from io import BytesIO
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_inventory as route
from thermal_estimates import DomainError


class TestInventory(unittest.TestCase):
    def test_issued_and_hypothetical_are_distinct(self):
        result = route.inventory((Fraction(1, 3), Fraction(1, 6)))
        a, b = result["issued"]["separate"], result["issued"]["mix"]
        self.assertNotEqual(a["candidate_design_id"], b["candidate_design_id"])
        self.assertNotEqual(a["route_id"], b["route_id"])
        self.assertEqual(a["ingredient_ids"], b["ingredient_ids"])
        self.assertFalse(a["input"]["source_documents_verified"])
        self.assertFalse(b["input"]["source_documents_verified"])
        self.assertEqual(result["issued_split"]["carrier_fraction"],
                         {"menthol_bed": "794/6473", "thymol_bed": "5679/6473", "isolated": "0"})
        self.assertEqual(result["active_fill_g"], "100")
        self.assertEqual(Fraction(result["menthol_g"]) + Fraction(result["thymol_g"])
                         + Fraction(result["total_carrier_g"]), 100)
        for name, arm in result["hypothetical"].items():
            self.assertEqual(set(arm), {"carrier_fraction", "carrier_g"})
            self.assertEqual(sum(map(Fraction, arm["carrier_g"].values())), Fraction(12946, 1000))
            if name == "custom":
                self.assertEqual(arm["carrier_fraction"]["isolated"], "1/2")
            else:
                slot = {"all_M": "menthol_bed", "all_T": "thymol_bed", "isolated": "isolated"}[name]
                self.assertEqual(arm["carrier_fraction"][slot], "1")

    def test_integer_milligram_oracle(self):
        for k in range(12947):
            grams = route.allocation(Fraction("12.946"), Fraction(k, 12946),
                                     Fraction(12946 - k, 12946))["carrier_g"]
            self.assertEqual(Fraction(grams["menthol_bed"]) * 1000, k)
            self.assertEqual(Fraction(grams["thymol_bed"]) * 1000, 12946 - k)
            self.assertEqual(grams["isolated"], "0")

    def test_impossible_or_inexact_input(self):
        for args in [(0, 0, 0), (1, -1, 1), (1, 1, Fraction(1, 10**30)), (1, 0.0, 0), (1, True, 0)]:
            with self.subTest(args=args), self.assertRaises(DomainError):
                route.allocation(*args)

    def test_corrupted_archive_refuses_before_use(self):
        source = (route.trial.HERE / "clearing_recipes.json").read_bytes()
        for fault in ("missing", "order", "duplicate", "basis", "substitution", "mass"):
            records = json.loads(source)
            slots = records[1]["slots"]
            if fault == "missing":
                records = records[:1]
            elif fault == "order":
                records.reverse()
            elif fault == "duplicate":
                slots.append(slots[0])
            elif fault == "basis":
                records[1]["entry_basis"]["kind"] = "mole"
            elif fault == "substitution":
                slots[0]["ingredient"] = slots[1]["ingredient"]
            else:
                slots[0]["commanded_amount"]["value"] = "2"
            with (
                self.subTest(fault=fault),
                patch.object(Path, "read_bytes", return_value=json.dumps(records).encode()),
                self.assertRaisesRegex(DomainError, "issued recipe reports changed"),
            ):
                route.inventory()

    def test_ambiguous_reports_cannot_hide_a_changed_field(self):
        source = (route.trial.HERE / "clearing_recipes.json").read_bytes()
        dup = source.replace(b'"ok": true', b'"ok": false, "ok": true', 1)
        self.assertNotEqual(source, dup)
        for raw in (dup, b"[", b"[" * 2048):
            with (
                patch.object(Path, "read_bytes", return_value=raw),
                patch.object(route.trial, "issue") as run,
                self.assertRaisesRegex(DomainError, "invalid recipe report JSON"),
            ):
                route.inventory(live=True)
            run.assert_not_called()

    def test_document_substitution(self):
        original = Path.read_bytes

        def altered(path):
            return original(path) + (b" " if path.name == "clearing_mix.toml" else b"")

        with patch.object(Path, "read_bytes", altered), patch.object(route.trial, "issue") as run:
            for live in (False, True):
                with self.subTest(live=live), self.assertRaisesRegex(DomainError, "archived command"):
                    route.inventory(live=live)
            run.assert_not_called()

    def test_fresh_reissue_verifies_documents_first(self):
        trial = route.trial
        offline = route.inventory()
        self.assertNotIn("reissue", offline)
        records = json.loads((trial.HERE / "clearing_recipes.json").read_bytes())
        with (
            patch.object(trial, "issue", return_value=records) as run,
            patch.object(trial, "_document_hash", wraps=trial._document_hash) as digest,
        ):
            verified = route.inventory(live=True)
            self.assertEqual(digest.call_count, 2)
            run.assert_called_once_with([trial.recipe(route.COMMAND_MG, mix) for mix in (False, True)])
            proof = verified.pop("reissue")
            self.assertEqual(proof["wasm_sha256"], trial.ENGINE)
            self.assertEqual(proof["matched_reports"], 2)
            self.assertEqual(verified, offline)
            records[1]["candidate_design_id"] = records[0]["candidate_design_id"]
            with self.assertRaisesRegex(DomainError, "reissued recipe reports differ"):
                route.inventory(live=True)
            run.reset_mock()
            with self.assertRaisesRegex(DomainError, "command differs"):
                trial.issued(dict(route.COMMAND_MG, B_carrier=11359), live=True)
            with patch.object(Path, "read_bytes", return_value=b"[]"), self.assertRaisesRegex(DomainError, "reports"):
                route.inventory(live=True)
            run.assert_not_called()

    def test_archive_lookup_is_local_and_byte_exact(self):
        trial = route.trial
        with patch.object(trial, "WEB", Path(__file__)), self.assertRaisesRegex(DomainError, "missing or changed"):
            trial._archived_engine()
        with patch.object(Path, "is_file", return_value=True):
            for bad in (b"wrong", b"", b"x" * 1261819):
                with (
                    self.subTest(size=len(bad)),
                    patch.object(Path, "open", side_effect=lambda *args: BytesIO(bad)),
                    self.assertRaisesRegex(DomainError, "missing or changed"),
                ):
                    trial._archived_engine()
            with patch.object(Path, "open", side_effect=OSError), self.assertRaisesRegex(DomainError, "missing"):
                trial._archived_engine()
            source = b"snapshot"
            digest = sha256(source).hexdigest()
            for good in (digest[:8] + ".wasm", "engine.wasm"):
                seen = []

                def read(path, mode):
                    self.assertEqual(mode, "rb")
                    seen.append(path.name)
                    return BytesIO(source if path.name == good else source + b"!")

                with patch.object(trial, "ENGINE", digest), patch.object(Path, "open", read):
                    self.assertEqual(trial._archived_engine(), source)
                    self.assertEqual(seen[0], digest[:8] + ".wasm")
                    self.assertEqual(seen[-1], good)

    def test_bridge_failure_is_a_refusal(self):
        with patch.object(route.trial, "_archived_engine", return_value=b"snapshot"):
            for error in (FileNotFoundError(), subprocess.TimeoutExpired("bun", 30)):
                with patch.object(subprocess, "run", side_effect=error), self.assertRaisesRegex(DomainError, "reissue"):
                    route.trial.issue([])

    def test_cli(self):
        def run(*args):
            return subprocess.run([sys.executable, "-IB", "-Werror", route.__file__, *args],
                                  capture_output=True, timeout=15, check=False)

        first = run()
        self.assertEqual(first.returncode, 0, first.stderr)
        self.assertEqual(first.stdout, run().stdout)
        self.assertEqual(json.loads(first.stdout), route.inventory())
        self.assertEqual(json.loads(run("1/2", "1/4").stdout)["hypothetical"]["custom"]
                         ["carrier_fraction"]["isolated"], "1/4")
        for args in [("2", "1"), ("1/0", "0"), ("1",), ("--live-wasm", "0"),
                     ("--live-wasm", "--live-wasm", "0"), ("0", "--live-wasm")]:
            bad = run(*args)
            self.assertEqual(bad.returncode, 2)
            r = json.loads(bad.stdout)
            self.assertEqual(r["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertTrue(r["fix"])
            self.assertFalse(r["admitted"])
            self.assertEqual(r["grants"], [])


if __name__ == "__main__":
    unittest.main()
