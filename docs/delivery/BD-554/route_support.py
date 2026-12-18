"""Private, post-reveal binary crystal support for BD-554. See ROUTE_SUPPORT.md."""

import json
import sys
from copy import deepcopy
from fractions import Fraction as F
from hashlib import sha256
from itertools import pairwise, product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_score as score
import clearing_trial as trial
import route_inventory
import route_uncertainty as ledger
from thermal_estimates import DomainError, check, report

SPECIES = ("M", "T", "C")
W = {s: F(str(trial.MASS[i])) for i, s in enumerate(SPECIES, 1)}
PHASE = (
    "Assay saturated liquid and identify the single pure solid in each wet bed. "
    "Match each dry polymorph, check liquid carrier and close the solvent balance."
)
WEIGH = "Supply distinct M, T and total C weighings in g with simultaneous error bounds and loss accounting."
REPLACE = "Obtain a same-phase replacement anchor strictly inside the excess-crystal limits."


def digest(value):
    return sha256(trial.encode(value)).hexdigest()


def branches(groups, *, solvent=3):
    """Use only liquid + solute-crystal groups at the pinned method and pressure."""
    check(solvent in (3, 4, 6), "unsupported solvent branch", PHASE)
    out = {}
    for (i, j, x), group, point in score.rows(groups):
        if (i, j) not in ((1, solvent), (2, solvent)):
            continue
        phases = group["PhaseID"]
        solids = [p["RegNum"]["nOrgNum"] for p in phases if p["ePhase"] == "Crystal"]
        check(len(phases) == 2 and sum(p["ePhase"] == "Liquid" for p in phases) == 1
              and solids in ([i], [j]), "ambiguous binary phases", PHASE)
        if solids == [j]:
            continue
        bed = SPECIES[i - 1]
        identity = {
            "group": group["nPureOrMixtureDataNumber"],
            "crystal": score.KEYS[i - 1], "liquid": [score.KEYS[i - 1], score.KEYS[j - 1]],
        }
        ids, curve = out.setdefault(bed, (identity, []))
        check(ids == identity and group["Variable"][0]["VariableID"]["RegNum"]["nOrgNum"] == i,
              "changed branch or solute", PHASE)
        # Read exact source decimals after the existing reader checks units and keys.
        solute = F(point["VariableValue"][0]["nVarValue"])
        value, = point["PropertyValue"]
        temp = F(value["nPropValue"])
        check(float(solute) == x and float(temp) == score.value(group, point), "coordinate mismatch", PHASE)
        curve.append((solute, temp, F(value["CombinedUncertainty"]["nCombExpandUncertValue"])))
    check(set(out) == {"M", "T"}, "missing solute branch", PHASE)
    return out


def saturation(branch, bath, dx):
    identity, observations = branch
    curve = sorted(observations)
    check(all(x < z and t < v for (x, t, _), (z, v, _) in pairwise(curve)),
          "non-rising crystal branch", PHASE)
    lo, hi = score.bracket(curve, bath, dx)

    def anchor(row):
        x, t, u = row
        return {"x": str(x), "T_K": str(t), "expanded_K": str(u)}

    below = max(row for row in curve if row[1] + row[2] < bath)
    above = min(row for row in curve if row[1] - row[2] > bath)
    check(below[0] < above[0], "inconsistent temperature support", PHASE)
    points = {"below": anchor(below), "above": anchor(above)}
    return {
        "phase_ids": identity, "source_sha256": score.SOURCE,
        "branch_sha256": digest([identity, list(map(anchor, curve))]),
        "anchors": points, "anchors_sha256": digest([identity, points]),
        "saturation_x": [str(lo), str(hi)],
    }


def charges(inventory, weighing):
    """A simultaneous affine box on the three common masses, before allocation."""
    nominal = tuple(F(inventory[k]) for k in ("menthol_g", "thymol_g", "total_carrier_g"))
    if weighing is None:
        return [nominal], {"basis": "nominal_command", "weighing": DomainError("no weighing records", WEIGH).detail}
    check(isinstance(weighing, dict) and set(weighing) == {"basis", "support", "unit", "loss_g", "rows"}
          and weighing["basis"] in ("reported", "synthetic") and weighing["support"] == "simultaneous_box"
          and weighing["unit"] == "g" and ledger.number(weighing["loss_g"]) == 0
          and isinstance(weighing["rows"], dict) and weighing["rows"].keys() == set(SPECIES),
          "invalid weighing or solvent loss", WEIGH)
    terms, names, events = {}, set(), set()
    for species in SPECIES:
        row = weighing["rows"][species]
        check(isinstance(row, dict) and set(row) == {"event", "value", "effects"}
              and ledger.identifier(row["event"]) and row["event"] not in events
              and isinstance(row["effects"], dict) and all(map(ledger.identifier, row["effects"])),
              "invalid mass event", WEIGH)
        events.add(row["event"])
        names.update(row["effects"])
        p = {(): ledger.number(row["value"]), **{(k,): ledger.number(v) for k, v in row["effects"].items()}}
        check(ledger.bounds(p)[0] > 0 and len(names) <= 8, "unbounded or nonpositive mass", WEIGH)
        terms[species] = p
    corners = []
    for signs in product((-1, 1), repeat=len(names)):
        z = dict(zip(sorted(names), signs, strict=True))
        corners.append(tuple(p[()] + sum(v * z[k[0]] for k, v in p.items() if k) for p in terms.values()))
    return corners, deepcopy(weighing)


def residual(m, c, bed, x):
    """Signed tie-line extension. Cross-check both species via the amount of liquid."""
    check(bed in ("M", "T") and m > 0 and c >= 0 and 0 < x < 1, "invalid binary charge", PHASE)
    left = m - c * (W[bed] / W["C"]) * x / (1 - x)
    liquid_mol = (c / W["C"]) / (1 - x)
    check(liquid_mol * x * W[bed] + left == m and liquid_mol * (1 - x) * W["C"] == c,
          "species balance failed", WEIGH)
    return left


def membership(region, a, b):
    """Use only after verify. Strict caps apply even at an extreme vertex."""
    route_inventory.allocation(F(1), a, b)
    u, v = map(F, region["strict_caps"])
    if a > u or b > v:
        return "unsupported"
    return "boundary_only" if a == u or b == v else "positive"


def polygon(u, v):
    """Counterclockwise closure of a,b >= 0, a+b <= 1, a < u, b < v."""
    x, y = min(F(1), u), min(F(1), v)
    vertices = [(0, 0), (x, 0), (x, min(y, 1 - x)), (min(x, 1 - y), y), (0, y)]
    return [[str(a), str(b)] for a, b in dict.fromkeys(vertices)]


def region(curves, corners, bath_K, dx):
    beds, caps = {}, []
    for i, bed in enumerate(("M", "T")):
        try:
            info = saturation(curves[bed], F(bath_K), F(dx))
        except DomainError as exc:
            raise DomainError(f"{bed}: {exc}", exc.detail["fix"]) from exc
        check(info["phase_ids"]["crystal"] == score.KEYS[i]
              and info["phase_ids"]["liquid"] == [score.KEYS[i], score.KEYS[2]], "swapped solute", PHASE)
        lo, hi = map(F, info["saturation_x"])
        # Positive common C makes each ratio minimum attainable at a box corner.
        cap = min(m[i] * W["C"] * (1 - hi) / (m[2] * W[bed] * hi) for m in corners)
        caps.append(cap)
        lower = min(residual(m[i], m[2], bed, hi) for m in corners)
        upper = max(residual(m[i], m[2], bed, lo) for m in corners)
        beds[bed] = dict(info, full_residual_g=[str(lower), str(upper)])
    result = {
        "bath_K": bath_K, "pressure_kPa": 101, "dx": dx, "beds": beds,
        "strict_caps": list(map(str, caps)), "closure_vertices": polygon(*caps),
    }
    for bed, point in (("M", (1, 0)), ("T", (0, 1))):
        state = membership(result, *point)
        beds[bed]["full_arm"] = state
        if state != "positive":
            beds[bed]["refused_anchor"] = DomainError(state, REPLACE).detail
    if min(caps) > 1:
        # Same charge in both arms. Include the opposite dry solid before subtraction.
        gaps = [
            (m + residual(t, c, "T", F(xt))) - (t + residual(m, c, "M", F(xm)))
            for m, t, c in corners
            for xm, xt in product(beds["M"]["saturation_x"], beds["T"]["saturation_x"])
        ]
        result["gap_all_T_minus_all_M_g"] = [str(min(gaps)), str(max(gaps))]
    return result


def replay(weighing=None):
    inventory = route_inventory.inventory()
    corners, charge = charges(inventory, weighing)
    try:
        curves = branches(score.study())
    except OSError as exc:
        raise DomainError("missing private binary study", "Restore the pinned ThermoML study in quarantine/.") from exc
    return packet_from_curves(curves, corners, charge, inventory)


def illustration():
    """Fixed, publicly reproducible synthetic anchors. No numerical source observations."""
    inventory = route_inventory.inventory()
    corners, charge = charges(inventory, None)
    inputs = [["1/4", "275", "1"], ["1/2", "300", "1"]]
    curves = {
        bed: ({"group": "synthetic-" + bed, "crystal": score.KEYS[i],
               "liquid": [score.KEYS[i], score.KEYS[2]]},
              [tuple(map(F, row)) for row in inputs])
        for i, bed in enumerate(("M", "T"))
    }
    return packet_from_curves(curves, corners, charge, inventory, digest(["synthetic-M-T", inputs]))


def packet_from_curves(curves, corners, charge, inventory, synthetic_source=None):
    rows = []
    for temp, dx in product(trial.TEMPS, ("0.001", "0.01")):
        try:
            rows.append(region(curves, corners, str(temp), dx))
        except DomainError as exc:
            raise DomainError(f"{temp} K, dx={dx}: {exc}", exc.detail["fix"]) from exc
    packet = report(
        scope="conditional post-reveal excess crystal only", inventory=inventory, charge=charge,
        source_sha256=score.SOURCE, doi=score.DOI, formula_weights_g_mol={s: str(w) for s, w in W.items()},
        assumptions=["rising continuous branches", "same pure crystals", "all carrier retained and liquid",
                     "expanded K intervals and absolute mole fraction stress, no joint coverage claim"],
        physical_use=DomainError("wet assay and dry polymorph evidence absent", PHASE).detail,
        regions=rows,
    )
    if synthetic_source:
        packet.update(scope="synthetic binary support only", origin="synthetic", doi=None,
                      source_sha256=synthetic_source)
        for row in rows:
            for bed in row["beds"].values():
                bed["source_sha256"] = synthetic_source
    return dict(packet, certificate_sha256=digest(packet))


def verify(packet, weighing=None, *, allow_synthetic=False):
    """Compare with fresh trusted inputs, even if the packet carries a recomputed digest."""
    if isinstance(packet, dict) and packet.get("origin") == "synthetic":
        check(allow_synthetic and weighing is None, "synthetic support outside rehearsal", PHASE)
        trusted = illustration()
    else:
        trusted = replay(weighing)
    check(trial.encode(packet) == trial.encode(trusted), "support certificate differs",
          "Rebuild from the pinned commands, binary study and original weighing records.")
    return trusted


def verify_signed(packet, signature, pinned_key, *, weighing=None):
    """Detached Ed25519 signature. Obtain the raw public key outside the packet."""
    fix = "Obtain a detached signature and independently pinned Ed25519 public key for this support packet."
    try:
        from cryptography.exceptions import InvalidSignature
        from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
    except ImportError as exc:
        raise DomainError("signature verifier unavailable", "Install cryptography for signed imports.") from exc
    check(isinstance(signature, bytes) and isinstance(pinned_key, bytes), "expected raw signature and key", fix)
    try:
        Ed25519PublicKey.from_public_bytes(pinned_key).verify(signature, trial.encode(packet))
    except (InvalidSignature, ValueError) as exc:
        raise DomainError("support signature mismatch", fix) from exc
    return verify(packet, weighing)


def qualify(packet, bath_K, dx, a, b, phase_ids, weighing=None):
    """Require strictly positive reserves for this allocation and requested branches."""
    trusted = verify(packet, weighing)
    for row in trusted["regions"]:
        if (row["bath_K"], row["dx"]) == (bath_K, dx):
            expected = {s: info["phase_ids"] for s, info in row["beds"].items()}
            check(phase_ids == expected, "requested phase does not match branch", PHASE)
            status = membership(row, a, b)
            check(status == "positive", status, REPLACE)
            return row
    raise DomainError("unsupported bath or sensitivity", "Bracket the requested bath on both binary branches.")


def main():
    if not sys.argv[1:]:
        return replay()
    check(sys.argv[1:] == ["--weighing"], "expected --weighing with JSON on stdin", WEIGH)
    raw = sys.stdin.buffer.read(32769)
    check(len(raw) <= 32768, "oversized weighing panel", WEIGH)
    try:
        weighing = json.loads(raw, object_pairs_hook=ledger.unique)
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid weighing JSON", WEIGH) from exc
    check(weighing is not None, "missing weighing", WEIGH)
    return replay(weighing)


if __name__ == "__main__":
    trial.run(main)
