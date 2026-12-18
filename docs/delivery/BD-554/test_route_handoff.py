"""Exercise both locks and attack the intake before any scoring."""

import sys
import unittest
from copy import deepcopy
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_handoff as h
from route_handoff import c


class Handoff(unittest.TestCase):
    def test_blank_and_redaction(self):
        blank = h.blank()
        self.assertEqual(len(blank["manifests"]), 4)
        for page in blank["manifests"].values():
            self.assertEqual(set(page.values()), {None})
        self.assertEqual(blank["refusal"], c.NO_HOLDER)
        r = h.example()
        self.assertEqual(r["joined"], r["assigned"])
        self.assertEqual(r["joined"], 18)
        self.assertEqual(r["authority"], "none")
        self.assertFalse(r["admitted"])
        self.assertEqual(
            set(r),
            {
                "colour",
                "admitted",
                "grants",
                "scope",
                "authority",
                "owner",
                "real_scoring",
                "groups",
                "assigned",
                "joined",
                "physical_observations",
            },
        )

    def test_disqualifications(self):
        for field, value, reason in (
            ("abstract_exposed", True, c.EXPOSED),
            ("withdrawals", ["A"], c.CHANGE),
            ("ticks", [1, 2, 2, 4, 5], c.ORDER),
            ("ticks", [True, 2, 3, 4, 5], c.ORDER),
            ("rights", "publication", c.NO_HOLDER),
            ("scope", "independent transfer", c.NO_HOLDER),
            ("holder", None, c.NO_HOLDER),
            ("phase", "A", c.LEAK),
        ):
            with self.subTest(field=field), self.assertRaises(c.DomainError) as ctx:
                h.open_panel(dict(h.fixture(), **{field: value}), c.synthetic_grid(), set())
            self.assertEqual(ctx.exception.detail["refusal"], reason)
        for field in c.group("A"):
            intake = h.fixture()
            intake["roster"][0][field] = intake["roster"][1][field]
            with self.assertRaisesRegex(c.DomainError, "reused"):
                h.open_panel(intake, c.synthetic_grid(), set())
        for exposed in (c.first.DOI, c.second.DOI, "https://doi.org/" + c.first.DOI.upper(), c.first.SOURCE):
            intake = h.fixture()
            intake["roster"][0]["publication"] = exposed
            with self.assertRaisesRegex(c.DomainError, "old source"):
                h.open_panel(intake, c.synthetic_grid(), set())

    def test_lock_and_exposure(self):
        for fault in ("ticks", "repinned", "actor", "outcomes", "pin", "absent"):
            with self.subTest(fault=fault):
                spent = set()
                holder, p = h.open_panel(h.fixture(), c.synthetic_grid(), spent)
                altered, pin = deepcopy(p), c.digest(p)
                reason = "handoff changed"
                if fault in ("ticks", "repinned"):
                    altered["receipt"]["ticks"][4] += 1
                    if fault == "repinned":
                        pin = c.digest(altered)
                elif fault == "pin":
                    pin = "0" * 64
                elif fault == "absent":
                    altered = None
                elif fault == "actor":
                    reason = "unauthorized"
                else:
                    reason = "outcome commitment"
                actor = "predictor" if fault == "actor" else "holder"
                answers = {} if fault == "outcomes" else c.synthetic_outcomes()
                with self.assertRaisesRegex(c.DomainError, reason):
                    h.release(holder, altered, pin, answers, actor)
                with self.assertRaisesRegex(c.DomainError, "no accepted"):
                    holder.manifest()
                with self.assertRaisesRegex(c.DomainError, "premature"):
                    h.release(holder, p, c.digest(p), c.synthetic_outcomes())
                with self.assertRaisesRegex(c.DomainError, "reused"):
                    h.open_panel(h.fixture(), c.synthetic_grid(), spent)


if __name__ == "__main__":
    unittest.main()
