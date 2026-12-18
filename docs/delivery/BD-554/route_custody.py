"""BD-554 .8. Deterministic synthetic handoff only. See ROUTE_CUSTODY.md."""

import inspect
import json
import sys
import tomllib
from copy import deepcopy
from hashlib import sha256
from hmac import compare_digest
from math import log
from pathlib import Path
from threading import Lock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import clearing_score as first
import clearing_transfer as second
from lipid_trial import encode
from thermal_estimates import DomainError, report

EXPOSED = "FCHEM-CLM-EXPOSED-BENCHMARK"
REUSE = "FCHEM-GYM-CLUSTER-REUSE"
ORDER = "FCHEM-GYM-SEALED-READ"
CHANGE = "FCHEM-GYM-UNCOMMITTED-REQUEST"
LEAK = "FCHEM-GYM-BASELINE-INPUT-LEAK"
NO_HOLDER = "FCHEM-GYM-ACQUISITION-UNWITNESSED"
# Holder-side pins. Neither the outcomes nor their low-entropy digest go to the predictor.
GRID = "f604b7e31bc5ea98fab29c8262ddbc850fab93c879258d0ff0d1fdccf15a0695"
OUTCOMES = "c90d923e3c805ae1f2414a4cdd5a8085c0ec565aa15bc503449bbd48d9bc86b4"
ACTION = (
    "Obtain an independent custodian's rights-cleared, unopened publication or disjoint specimen lots, "
    "witness both locks and then release matched phase, temperature and blank-corrected heat records."
)


def require(condition, code, cause):
    if not condition:
        error = DomainError(cause, ACTION)
        error.detail.update(refusal=code, real_scoring="pending")
        raise error


def digest(value):
    return sha256(encode(value)).hexdigest()


def matches(pin, actual):
    """Reject malformed lock data before comparing the two SHA-256 digests."""
    return all(
        isinstance(v, str) and len(v) == 64 and v.isascii() for v in (pin, actual)
    ) and compare_digest(pin, actual)


def exposures():
    try:
        return exposure_inventory()
    except DomainError:
        raise
    except (OSError, KeyError, TypeError, ValueError, RecursionError) as exc:
        error = DomainError("unreadable exposure inventory",
                            "Restore the pinned notebook index and thermal forecast locks.")
        error.detail.update(refusal=CHANGE, real_scoring="pending")
        raise error from exc


def exposure_inventory():
    """Only public identifiers and digests. Never load historical raw studies or outcomes."""
    clearing = {
        first.DOI: [first.SOURCE, first.INPUT, first.FORECAST],
        second.DOI: [
            second.SOURCE,
            second.PURE,
            second.MINIMA,
            second.INPUT,
            second.CURVES,
        ],
    }
    require(
        matches(
            "720128b0a26f47db9221ab0d149cf889a264af53a75c3e47ccd9068ad7dff342",
            digest(clearing),
        ),
        CHANGE,
        "archived clearing locks changed",
    )
    book = HERE.parents[1] / "lab-notebook"
    trials = tomllib.loads((book / "FREEZES.toml").read_text(encoding="utf8"))["trial"]
    notebook = {t["id"]: t["prediction"]["sha256"] for t in trials}
    require(len(trials) == len(notebook), CHANGE, "duplicate notebook study")
    def unique_fields(pairs):
        require(len(pairs) == len(dict(pairs)), CHANGE, "ambiguous thermal lock")
        return dict(pairs)

    thermal = {}
    for name, filename, key in (
        ("primary", "lock", "prediction"),
        ("transfer", "transfer-lock", "predictions"),
    ):
        path = book / "thermal-memory" / (filename + ".json")
        lock = json.loads(path.read_bytes(), object_pairs_hook=unique_fields)
        require(
            matches(lock[key], notebook["thermal-memory/" + name]),
            CHANGE,
            "thermal-memory locks disagree",
        )
        thermal[name] = lock["sources"]
    return {
        "clearing": clearing,
        "notebook": notebook,
        "thermal_sources": thermal,
        "prior_units": [group("pilot"), group("pitch-28")],
        "excluded": ["all BD-554 and notebook studies", "pilots", ".28 selected pitch"],
    }


def group(tag):
    """One independent unit per synthetic article. Row and device names are aliases only."""
    keys = (
        "family",
        "publication",
        "preparation",
        "lot",
        "unit",
        "row_alias",
        "device_alias",
    )
    return {
        **{key: f"synthetic-{key}-{tag}" for key in keys},
        "source_sha256": digest(["synthetic", tag]),
    }


def eligible(roster, history, spent):
    require(type(roster) is list and type(spent) is set, LEAK, "missing roster or exposure ledger")
    permitted = {g["unit"]: g for g in map(group, ("A", "B"))}
    blocked = set(history["notebook"]) | set(history["notebook"].values())
    for doi, hashes in history["clearing"].items():
        blocked.update((doi, *hashes))
    for sources in history["thermal_sources"].values():
        blocked.update(sources.values())
    seen = set(spent).union(*(g.values() for g in history["prior_units"]))
    for row in roster:
        require(
            type(row) is dict
            and row.keys() == group("A").keys()
            and all(type(v) is str for v in row.values()),
            LEAK,
            "unapproved intake metadata",
        )
        values = set(row.values())
        require(
            not blocked.intersection(
                v.lower().removeprefix("https://doi.org/") for v in values
            ),
            EXPOSED,
            "old source or forecast replay",
        )
        require(
            len(values) == len(row) and values.isdisjoint(seen),
            REUSE,
            "reused group, pilot or alias",
        )
        seen.update(values)
    require(
        len(roster) == len(permitted)
        and all(permitted.get(r["unit"]) == r for r in roster),
        EXPOSED,
        "unregistered source or swapped alias",
    )
    return sorted(deepcopy(roster), key=lambda r: r["unit"])


def branches(cards, x, omega):
    """Toy binary, constant heats and symmetric regular solution. Units K, J/mol."""
    return [
        (h + omega * (1 - z) ** 2) / (h / tm - 8.31446261815324 * log(z))
        for (tm, h), z in zip(cards, (x, 1 - x), strict=True)
    ]


def minimum(cards, omega):
    lo, hi = 0.0, 1.0
    for _ in range(48):
        x = (lo + hi) / 2
        a, b = branches(cards, x, omega)
        if a > b:
            hi = x
        else:
            lo = x
    require(abs(a - b) < 1e-7, CHANGE, "unresolved synthetic crossing")
    return {"x_A": round(x, 8), "K": round(a, 6)}


def predict(cards, x_pct, protocol):
    x = x_pct / 100
    ta, tb = (card[0] for card in cards)
    def winner(a, b):
        # An exact tie cannot identify a unique last crystal.
        return None if a == b else "A" if a > b else "B"

    phase = {"majority": winner((x_pct, ta), (100 - x_pct, tb))}
    temp = {"linear": round(x * ta + (1 - x) * tb, 6)}
    for name, omega in protocol["omega_J_mol"].items():
        a, b = branches(cards, x, omega)
        phase[name] = winner(a, b)
        temp[name] = round(max(a, b), 6)
    hard = (
        len(set(phase.values())) > 1
        or max(temp.values()) - min(temp.values()) >= protocol["spread_K"]
    )
    return {"phase": phase, "liquidus_K": temp, "high_disagreement": hard}


def design():
    """No grid, source ordering, group aliases, response hashes or outcomes are inputs."""
    cards = [[[300, 15000], [320, 20000]], [[315, 18000], [290, 14000]]]
    omega = {"ideal": 0, "regular": 500}
    return {
        "version": "synthetic-2",
        "prediction_code_sha256": sha256(
            "".join(
                inspect.getsource(f)
                for f in (branches, minimum, predict, design, forecast)
            ).encode()
        ).hexdigest(),
        "scoring_code_sha256": sha256(
            (inspect.getsource(record) + inspect.getsource(score)).encode()
        ).hexdigest(),
        "approved": [
            "synthetic pure [Tm_K, fusion_J_mol]",
            "x_A_mol_pct after minima lock",
        ],
        "cards": cards,
        "omega_J_mol": omega,
        "pressure_kPa": 101,
        "minima": [{m: minimum(pair, w) for m, w in omega.items()} for pair in cards],
        "method": "pure crystals, constant fusion heat, symmetric regular liquid, linear Tm, majority then higher Tm",
        "spread_K": 15,
        "loss": "absolute error or phase mismatch, keep unavailable attempts",
        "margin": {
            "minimum_K": 3,
            "liquidus_K": 3,
            "phase": 0,
            "q60_J_g": 1,
            "qeq_J_g": 1,
        },
        "stop": "one complete release, no exclusions, substitutions, refits or second use",
        "targets": ["minimum", "x1", "x2", "x3", "heat"],
        "route_controls": "fixed synthetic sensible-only and instantly pooled uptake per g active fill",
        "access": {
            name: {
                "sealed_unit": unit,
                "release_by": "holder",
                "after": "all response-blind forecasts",
            }
            for name, unit in (
                ("minimum_K", "pair before grid"),
                ("phase", "unit + slot"),
                ("liquidus_K", "unit + slot"),
                ("q60_J_g", "whole device"),
                ("qeq_J_g", "whole device"),
            )
        },
    }


def forecast(protocol, coordinates):
    panel = []
    for i, grid in enumerate(coordinates):
        minimum_k = {m: row["K"] for m, row in protocol["minima"][i].items()}
        panel.append(
            {
                "minimum": {"minimum_K": minimum_k, "high_disagreement": False},
                **{
                    f"x{j}": predict(protocol["cards"][i], x, protocol)
                    for j, x in enumerate(grid, 1)
                },
                "heat": {
                    "q60_J_g": {"sensible": 4, "pooled": 10},
                    "qeq_J_g": {"sensible": 6, "pooled": 14},
                    "high_disagreement": False,
                },
            }
        )
    return panel


def record(methods, method, slot, loss, margin, answer):
    count = methods.setdefault(
        method,
        {"attempted": 0, "scored": 0, "loss_sum": 0, "misses": [], "unavailable": {}},
    )
    count["attempted"] += 1
    if loss is None:
        count["unavailable"][slot] = answer
        return
    count["loss_sum"] = round(count["loss_sum"] + loss, 6)
    count["scored"] += 1
    if loss > margin:
        count["misses"].append(slot)


def score(panel, outcomes, margin):
    """Exercise the join and denominator only. No inference about independent populations."""
    totals = {"full": [], "high_disagreement": []}
    require(
        type(outcomes) is list and len(outcomes) == len(panel),
        CHANGE,
        "incomplete release",
    )
    for predictions, answers in zip(panel, outcomes, strict=True):
        require(
            type(answers) is dict and answers.keys() == predictions.keys(),
            CHANGE,
            "missing or extra target",
        )
        for groups in totals.values():
            groups.append({})
        for slot, row in predictions.items():
            require(
                type(answers[slot]) is dict
                and answers[slot].keys() == row.keys() - {"high_disagreement"},
                CHANGE,
                "endpoint mismatch",
            )
            for endpoint, answer in answers[slot].items():
                unavailable = answer in ("censored", "failed", "missing")
                valid = (
                    answer in ("A", "B")
                    if endpoint == "phase"
                    else type(answer) is int and 0 <= answer <= 500
                )
                require(unavailable or valid, CHANGE, "invalid synthetic answer")
                for method, value in row[endpoint].items():
                    loss = None
                    if not unavailable and value is not None:
                        loss = (
                            int(value != answer)
                            if endpoint == "phase"
                            else abs(value - answer)
                        )
                    for name, groups in totals.items():
                        if name != "full" and not row["high_disagreement"]:
                            continue
                        record(
                            groups[-1].setdefault(endpoint, {}),
                            method,
                            slot,
                            loss,
                            margin[endpoint],
                            answer if unavailable or value is not None else "abstained",
                        )
    return totals


class Custody:
    """Cooperative, one-shot fixture. The holder owns the private state and exposure ledger."""

    _ledger_lock = Lock()

    def __init__(self, roster, spent):
        self.history = exposures()
        self.roster = eligible(roster, self.history, spent)
        self.spent = spent
        self._identities = frozenset(v for g in self.roster for v in g.values())
        self.state = "eligible"

    def preimage(self):
        # A digest of the stored plan alone cannot detect a replaced implementation.
        try:
            current = design()
        except (OSError, TypeError) as exc:
            raise DomainError("unreadable method source", ACTION) from exc
        require(self.plan == current and self.history == exposures(), CHANGE,
                "active protocol, implementation or exposure inventory changed")
        return digest([self.plan, self.roster, self.history, GRID, OUTCOMES])

    def pregrid(self):
        require(self.state == "eligible", ORDER, "minima must precede grid access")
        require(self.history == exposures(), CHANGE, "exposure inventory changed")
        self.roster = eligible(self.roster, self.history, self.spent)
        self.plan = design()
        self.pre = self.preimage()
        self.state = "minima_locked"
        return self.pre

    def open_grid(self, actor, lock, grid):
        require(
            self.state == "minima_locked" and actor == "holder",
            ORDER,
            "premature or unauthorized grid",
        )
        require(
            matches(lock, self.pre) and matches(self.pre, self.preimage()),
            CHANGE,
            "pre-grid lock changed",
        )
        eligible(self.roster, self.history, self.spent)
        require(type(grid) is list and len(grid) == 6, CHANGE, "incomplete grid")
        for r in grid:
            require(
                type(r) is dict
                and r.keys() == {"unit", "x_A_mol_pct"}
                and type(r["x_A_mol_pct"]) is int
                and 0 < r["x_A_mol_pct"] < 100,
                LEAK,
                "unapproved grid covariate",
            )
        coordinates = [
            sorted(r["x_A_mol_pct"] for r in grid if r["unit"] == g["unit"])
            for g in self.roster
        ]
        require(
            all(len(x) == len(set(x)) == 3 for x in coordinates),
            REUSE,
            "repeated or unmatched coordinate",
        )
        require(matches(GRID, digest(coordinates)), CHANGE, "grid substitution")
        self.coordinates = coordinates
        self.state = "grid_open"

    def lock(self):
        require(self.state == "grid_open", ORDER, "forecasts require a released grid")
        require(
            matches(self.pre, self.preimage()) and matches(GRID, digest(self.coordinates)),
            CHANGE,
            "design or coordinates changed",
        )
        eligible(self.roster, self.history, self.spent)
        self.panel = forecast(self.plan, self.coordinates)
        self.blind = digest([self.pre, self.coordinates, self.panel])
        self.state = "response_locked"
        return report(
            scope="unsigned synthetic locks",
            real_scoring="pending",
            pre_grid_sha256=self.pre,
            response_blind_sha256=self.blind,
        )

    def release(self, actor, lock, outcomes, *, verify_packet=None):
        # Receipt itself discloses the cohort, including failed, unauthorized and early submissions.
        # Never use the mutable incoming packet to decide which roster just became ineligible.
        with self._ledger_lock:
            ready = self.state == "response_locked"
            fresh = self._identities.isdisjoint(self.spent)
            self.spent.update(self._identities)
            if self.state not in ("exposed", "scored"):
                self.state = "refused"
            require(ready and actor == "holder", ORDER, "premature or unauthorized release")
            require(fresh, REUSE, "reused group, pilot or alias")
        require(
            matches(self.pre, self.preimage())
            and matches(lock, self.blind)
            and matches(self.blind, digest([self.pre, self.coordinates, self.panel])),
            CHANGE,
            "changed lock",
        )
        packet = verify_packet() if verify_packet is not None else None
        answers = deepcopy(outcomes)
        require(matches(OUTCOMES, digest(answers)), CHANGE, "outcome commitment mismatch")
        with self._ledger_lock:
            self.answers = answers
            self.state = "exposed"
        return packet

    def manifest(self):
        with self._ledger_lock:
            require(
                self.state == "exposed" and hasattr(self, "answers"),
                ORDER,
                "no accepted release",
            )
            self.state = "scoring"
        require(
            matches(self.pre, self.preimage())
            and matches(self.blind, digest([self.pre, self.coordinates, self.panel]))
            and matches(OUTCOMES, digest(self.answers)),
            CHANGE,
            "post-release change",
        )
        scores = score(
            self.panel,
            [self.answers[g["unit"]] for g in self.roster],
            self.plan["margin"],
        )
        self.state = "scored"
        return report(
            scope="private synthetic rehearsal",
            real_scoring="pending",
            pre_grid_sha256=self.pre,
            response_blind_sha256=self.blind,
            roster=self.roster,
            exposure_inventory=self.history,
            commitments={"grid": GRID, "outcomes": OUTCOMES},
            protocol=self.plan,
            x_A_mol_pct=self.coordinates,
            forecasts=self.panel,
            synthetic_outcomes=self.answers,
            grouped=scores,
            work={
                "groups": len(self.panel),
                "coordinates": sum(map(len, self.coordinates)),
                "minimum_bisections": 4 * 48,
                "processes": 1,
                "real_observations": 0,
                "spend": 0,
            },
        )


def synthetic_outcomes():
    return {
        "synthetic-unit-A": {
            "minimum": {"minimum_K": 281},
            "x1": {"phase": "B", "liquidus_K": 318},
            "x2": {"phase": "A", "liquidus_K": 294},
            "x3": {"phase": "A", "liquidus_K": "censored"},
            "heat": {"q60_J_g": 7, "qeq_J_g": 13},
        },
        "synthetic-unit-B": {
            "minimum": {"minimum_K": 270},
            "x1": {"phase": "B", "liquidus_K": 282},
            "x2": {"phase": "A", "liquidus_K": 302},
            "x3": {"phase": "failed", "liquidus_K": 310},
            "heat": {"q60_J_g": "missing", "qeq_J_g": 9},
        },
    }


def synthetic_grid():
    coordinates = [[10, 50, 90], [20, 40, 80]]
    return [
        {"unit": group(tag)["unit"], "x_A_mol_pct": x}
        for tag, xs in zip(("A", "B"), coordinates, strict=True)
        for x in xs
    ]


def main():
    args = sys.argv[1:]
    require(
        args != ["--real"], NO_HOLDER, "no independent custodian or fresh eligible data"
    )
    require(
        args in ([], ["--pre-grid"], ["--private"], ["--verify"]),
        CHANGE,
        "expected no arguments, --pre-grid, --private, --verify or --real",
    )
    study = Custody([group("A"), group("B")], set())
    pre = study.pregrid()
    if args == ["--pre-grid"]:
        return report(
            scope="unsigned synthetic locks",
            real_scoring="pending",
            pre_grid_sha256=pre,
        )
    study.open_grid("holder", pre, synthetic_grid())
    public = study.lock()
    if not args:
        return public
    study.release("holder", public["response_blind_sha256"], synthetic_outcomes())
    private = study.manifest()
    if args == ["--verify"]:
        expected = encode(private)
        require(
            compare_digest(sys.stdin.buffer.read(len(expected) + 1), expected),
            CHANGE,
            "synthetic manifest differs from replay",
        )
        return public
    return private


if __name__ == "__main__":
    first.trial.run(main)
