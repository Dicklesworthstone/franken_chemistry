"""Conditional whole-device design under an explicit independent normal block model."""

import json
import sys
from fractions import Fraction as F
from hashlib import sha256
from itertools import pairwise, product
from math import ceil, floor, isqrt
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
import route_history as history
import route_uncertainty as ledger
from thermal_estimates import DomainError, check, report

ARMS = ("candidate", *history.ARMS, "dry_binary", "premixed", "actuation_only")
BATHS = tuple(map(str, trial.TEMPS))
LOAD = "Specify the 60 s load curve, reference device mass, required fractional gain and their provenance."
PILOT = "Obtain independent paired pilot blocks with all controls, resolved differences and defensible precision."
FRESH = "Reserve disjoint lots and preparations. Keep censored units and apply the fixed attrition rule."
MODEL = "independent_normal_paired_blocks"


def numeric(raw, remedy):
    try:
        return ledger.number(raw)
    except DomainError as exc:
        raise DomainError(str(exc), remedy) from exc


def root_upper(x):
    scale = 10**12
    truncated = isqrt(x.numerator * scale**2 // x.denominator)
    return F(truncated + (truncated**2 * x.denominator < x.numerator * scale**2), scale)


def exponent(p):
    check(0 < p < 1, "invalid risk", PILOT)
    return (ceil(1 / p) - 1).bit_length()


def load_integral(load):
    check(
        isinstance(load, dict)
        and set(load) == {"profile_s_W", "reference_g", "fraction", "source"}
        and ledger.identifier(load["source"]),
        "missing application provenance",
        LOAD,
    )
    rows = load["profile_s_W"]
    check(
        isinstance(rows, list)
        and 2 <= len(rows) <= 128
        and all(isinstance(r, list) and len(r) == 2 for r in rows),
        "missing load trace",
        LOAD,
    )
    curve = [tuple(numeric(v, LOAD) for v in r) for r in rows]
    mass = numeric(load["reference_g"], LOAD)
    fraction = numeric(load["fraction"], LOAD)
    check(
        curve[0][0] == 0
        and curve[-1][0] == 60
        and min(y for _, y in curve) >= 0
        and all(l[0] < r[0] for l, r in pairwise(curve))
        and mass > 0
        and 0 < fraction <= 1,
        "invalid load basis",
        LOAD,
    )
    joules = sum((b - a) * (x + y) / 2 for (a, x), (b, y) in pairwise(curve))
    check(joules > 0, "zero load", LOAD)
    return joules, joules * fraction / mass


def contrasts(blocks, roster=ARMS):
    labels = list(product(BATHS, ("absolute", *roster[1:])))
    out = {k: [] for k in labels}
    lots, preps = set(), set()
    for block in blocks:
        check(
            isinstance(block, dict)
            and set(block) == {"lot", "instrument", "prep", "values"}
            and all(ledger.identifier(block[k]) for k in ("lot", "instrument", "prep"))
            and block["lot"] not in lots
            and block["prep"] not in preps,
            "reused lot or preparation",
            FRESH,
        )
        lots.add(block["lot"])
        preps.add(block["prep"])
        values = block["values"]
        check(isinstance(values, dict) and set(values) == set(BATHS), "missing bath", PILOT)
        for bath, arms in values.items():
            check(isinstance(arms, dict) and set(arms) == set(roster), "missing comparator", PILOT)
            uptake = {}
            for arm, reading in arms.items():
                check(
                    isinstance(reading, list) and len(reading) == 2 and None not in reading,
                    "missing or censored paired reading",
                    PILOT,
                )
                heat, mass = (numeric(x, PILOT) for x in reading)
                check(mass > 0, "invalid device mass", PILOT)
                uptake[arm] = heat / mass
            out[bath, "absolute"].append(uptake["candidate"])
            for arm in roster[1:]:
                out[bath, arm].append(uptake["candidate"] - uptake[arm])
    return out, lots, preps


def plan(request, *, robust=False):
    roster = (*ARMS[:-1], "robust", ARMS[-1]) if robust else ARMS
    check(
        isinstance(request, dict)
        and set(request)
        == {
            "origin",
            "model",
            "pilot",
            "load",
            "risk",
            "power",
            "attrition",
            "headroom_J_g",
            "reserve",
            "nonce",
            "protocol_sha256",
        }
        and isinstance(request["protocol_sha256"], str)
        and len(request["protocol_sha256"]) == 64
        and all(c in "0123456789abcdef" for c in request["protocol_sha256"])
        and request["origin"] in ("synthetic", "pilot")
        and request["model"] == MODEL
        and isinstance(request["pilot"], list)
        and 2 <= len(request["pilot"]) <= 256
        and isinstance(request["nonce"], str)
        and 16 <= len(request["nonce"]) <= 128,
        "unsupported pilot or variance model",
        PILOT,
    )
    risk, power, drop, delta = (
        numeric(request[k], PILOT) for k in ("risk", "power", "attrition", "headroom_J_g")
    )
    reserve = request["reserve"]
    check(isinstance(reserve, list), "expected a list of reserved independent blocks", FRESH)
    available = len(reserve)
    check(
        0 < risk < 1 and 0 < power < 1 and 0 <= drop < 1 and delta > 0 and available <= 512,
        "invalid precision design or capacity",
        PILOT,
    )
    samples, lots, preps = contrasts(request["pilot"], roster)
    m = len(samples)
    df = len(request["pilot"]) - 1
    for block in reserve:
        check(
            isinstance(block, dict)
            and set(block) == {"instrument", "lot", "prep"}
            and all(map(ledger.identifier, block.values()))
            and block["lot"] not in lots
            and block["prep"] not in preps,
            "pilot or reserve reuse",
            FRESH,
        )
        lots.add(block["lot"])
        preps.add(block["prep"])
    check(
        F(3, 4) ** df <= min(risk, 1 - power) / (2 * m),
        "too few independent pilot blocks for variance bound",
        PILOT,
    )
    alpha = exponent(risk / (2 * m))
    beta = exponent((1 - power) / (2 * m))
    bounds = {}
    for (bath, arm), vals in samples.items():
        mean = sum(vals) / len(vals)
        upper = 4 * sum((v - mean) ** 2 for v in vals) / df
        check(upper > 0, "unresolved zero pilot variance at " + bath + " " + arm, PILOT)
        bounds[bath + "/" + arm] = upper
    # (sqrt(2 alpha U) + sqrt(2 beta U))² <= 4 (alpha+beta) U.
    factor = 4 * max(bounds.values()) * (alpha + beta)
    needed = max(3, ceil(factor / delta**2))
    scheduled = ceil(needed / (1 - drop))
    design = {
        "model": MODEL,
        "protocol_sha256": request["protocol_sha256"],
        "controls": list(roster[1:-1]),
        "negative_control": ARMS[-1],
        "baths": list(BATHS),
        "request_sha256": history.digest(request),
        "pilot_blocks": df + 1,
        "upper_variance": {k: str(v) for k, v in sorted(bounds.items())},
        "risk": str(risk),
        "power": str(power),
        "attrition": str(drop),
        "headroom_J_g": str(delta),
        "family_size": m,
        "alpha_exponent": alpha,
        "beta_exponent": beta,
        "complete_blocks": needed,
        "scheduled_blocks": scheduled,
        "available_blocks": available,
        "max_lost": floor(scheduled * drop),
        "analysis_sha256": sha256(Path(__file__).read_bytes()).hexdigest(),
        "stopping": "one look after every scheduled block, require complete paired records",
        "sensitivity": [[str(d), max(3, ceil(factor / d**2))] for d in (delta / 2, delta, 2 * delta)],
    }
    refusal = None
    if request["load"] is None:
        refusal = DomainError("missing application load", LOAD).detail
    else:
        load, margin = load_integral(request["load"])
        design.update(load_J=str(load), source=request["load"]["source"], margin_J_g=str(margin))
    if scheduled > available and not refusal:
        refusal = DomainError("insufficient independent blocks", PILOT).detail
    private = {}
    if not refusal:
        used = set()
        for j in range(scheduled):
            block = history.digest([request["nonce"], "block", j])[:20]
            check(block not in lots | preps and block not in private, "assignment reuse", FRESH)
            draw = {
                history.digest([block, request["nonce"], bath, arm])[:20]: [bath, arm]
                for bath, arm in product(BATHS, roster)
            }
            check(len(draw) == m and used.isdisjoint(draw), "assignment collision", FRESH)
            used.update(draw)
            private[block] = {"allocation": draw, "reserved": reserve[j].copy()}
    commitment = history.digest([design, private])
    return report(
        scope="conditional precision design only",
        origin=request["origin"],
        design=design,
        commitment=commitment,
        private=private,
        masked={k: sorted(v["allocation"]) for k, v in private.items()},
        unresolved=refusal,
    )


def analyze(request, commitment, release):
    frozen = plan(request)
    d = frozen["design"]
    check(not frozen["unresolved"] and commitment == frozen["commitment"], "unavailable or changed lock", FRESH)
    check(
        isinstance(release, dict) and release.keys() == frozen["private"].keys(),
        "incomplete fixed release",
        FRESH,
    )
    blocks = []
    for uid, assignment in frozen["private"].items():
        draw = assignment["allocation"]
        r = release[uid]
        if r == "lost_before_measurement":
            continue
        check(
            isinstance(r, dict)
            and set(r) == {"lot", "prep", "instrument", "readings"}
            and all(r[k] == v for k, v in assignment["reserved"].items())
            and isinstance(r["readings"], dict)
            and r["readings"].keys() == draw.keys(),
            "missing or additional blinded reading",
            FRESH,
        )
        values = {bath: {} for bath in BATHS}
        for code, (bath, arm) in draw.items():
            values[bath][arm] = r["readings"][code]
        blocks.append({"lot": r["lot"], "prep": r["prep"], "instrument": r["instrument"], "values": values})
    n = len(blocks)
    check(n >= d["complete_blocks"] and len(release) - n <= d["max_lost"], "attrition exceeded design", FRESH)
    samples, lots, preps = contrasts(blocks)
    _, excluded_lots, excluded_preps = contrasts(request["pilot"])
    check(not (lots & excluded_lots or preps & excluded_preps), "pilot reuse", FRESH)
    return report(
        scope="conditional simultaneous comparison only",
        origin=request["origin"],
        commitment=commitment,
        release_sha256=history.digest(release),
        attempted=len(release),
        complete=n,
        **compare_samples(d, samples, n),
    )


def compare_samples(d, samples, n):
    """The same simultaneous test applies to conservative lower endpoints by monotonicity."""
    expected = set(product(BATHS, ("absolute", *d["controls"], d["negative_control"])))
    check(
        n >= d["complete_blocks"] and set(samples) == expected and all(len(v) == n for v in samples.values()),
        "incomplete paired contrasts",
        FRESH,
    )
    rows = {}
    for (bath, arm), v in samples.items():
        k = bath + "/" + arm
        mean = sum(v) / n
        required = 0 if arm in ("absolute", d["negative_control"]) else F(d["margin_J_g"])
        radius2 = 2 * d["alpha_exponent"] * F(d["upper_variance"][k]) / n
        radius = root_upper(radius2)
        rows[k] = {
            "mean_J_g": str(mean),
            "lower_J_g": str(mean - radius),
            "required_J_g": str(required),
            "radius_squared_J2_g2": str(radius2),
            "clears": mean > required and (mean - required) ** 2 > radius2,
        }
    return {"comparisons": rows, "all_clear": all(r["clears"] for r in rows.values())}


def main():
    raw = sys.stdin.buffer.read(4194305)
    check(
        len(raw) <= 4194304 and sys.argv[1:] in ([], ["--masked"]),
        "expected one private panel up to 4 MiB",
        PILOT,
    )
    try:
        data = json.loads(raw, object_pairs_hook=ledger.unique)
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid panel", PILOT) from exc
    check(isinstance(data, dict), "missing request", PILOT)
    if sys.argv[1:]:
        lock = plan(data)
        return report(
            scope="masked order only",
            origin=lock["origin"],
            commitment=lock["commitment"],
            masked=lock["masked"],
            unresolved=lock["unresolved"],
        )
    if set(data) == {"request", "commitment", "release"}:
        return analyze(**data)
    return plan(data)


if __name__ == "__main__":
    trial.run(main)
