"""Separate blank manifests and a cooperative, synthetic-only two-lock handoff."""

import sys
from copy import deepcopy
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_baseline as b
import route_custody as c
import route_scoring as scoring
from thermal_estimates import report

OWNER = "fc-bd-001-jpuut"
FIELDS = {
    "intake": "holder witness rights_holder permitted_purpose reuse_permission family publication repository_aliases source_sha256 public_abstract_checked exposure_inventory lot preparation aliquots pilot_exclusions sealed_unit block matched_blank target_scope allocation_sha256 time_receipt",
    "forecast": "protocol_sha256 sealed_unit block role pregrid_sha256 grid_receipt predictor_sha256 comparator_sha256 loss_sha256 event_ids response_lock time_receipt",
    "outcome": "sealed_unit block event_id blinded_trace_sha256 raw_clock_s calibration matched_blank activation_s before_assay after_assay recovered_mass_g phase_id power_W energy_J uncertainty censor_reason withdrawal time_receipt",
    "release": "holder witness intake_sha256 pregrid_sha256 grid_sha256 response_lock outcomes_sha256 assigned_count withdrawn_count reuse_permission clock_authority signature time_receipt",
}


def blank():
    return report(
        owner=OWNER,
        scope="templates only",
        authority="none",
        real_scoring="pending",
        manifests={k: dict.fromkeys(names.split()) for k, names in FIELDS.items()},
        first_missing="Independent holder permission and receipt for unopened lots before either thermal history at 281.15 K.",
        refusal=c.NO_HOLDER,
        fix=c.ACTION,
    )


def fixture():
    return {
        "holder": "synthetic holder",
        "predictor": "synthetic predictor",
        "rights": "simulation only",
        "purpose": "software regression",
        "abstract_exposed": False,
        "withdrawals": [],
        "roster": [c.group(tag) for tag in "AB"],
        "scope": "selected synthetic families",
        "exclusions": c.digest(c.exposures()),
        "clock": "unsigned simulated ticks",
        "ticks": [1, 2, 3, 4, 5],
    }


def open_panel(intake, grid, spent):
    reference = fixture()
    c.require(type(intake) is dict and set(intake) == set(reference), c.LEAK, "forbidden intake metadata")
    c.require(intake["abstract_exposed"] is False, c.EXPOSED, "public abstract contains response")
    c.require(intake["withdrawals"] == [], c.CHANGE, "incomplete allocated panel")
    c.require(
        c.encode(intake["ticks"]) == c.encode(reference["ticks"]) and intake["clock"] == reference["clock"],
        c.ORDER,
        "missing or altered witness order",
    )
    c.require(
        all(intake[k] == reference[k] for k in reference if k != "roster"),
        c.NO_HOLDER,
        "unsupported holder, scope or rights",
    )
    c.require(type(intake["roster"]) is list, c.LEAK, "missing roster")
    holder = c.Custody(intake["roster"], spent)
    pre = holder.pregrid()
    # Only the approved synthetic cards reach the minima predictor.
    payload = {
        "origin": "synthetic",
        "parameter_family": "fixed-regular-500",
        "pairs": [{"label": tag, "cards": pair} for tag, pair in zip("AB", holder.plan["cards"], strict=True)],
    }
    first = b.pregrid(payload)
    holder.open_grid("holder", pre, grid)
    request = {"intake": payload, "pre": first["commitment"], "grid": deepcopy(grid)}
    forecast = b.freeze(**request)
    lock = holder.lock()
    # Join physical units and sorted coordinates, never a mutable response row position.
    index = {}
    for event, target in forecast["events"].items():
        unit, x, endpoint = target["unit"], target["x_A_mol_pct"], target["endpoint"]
        i = [v["unit"] for v in holder.roster].index(unit)
        slot = (
            ("minimum" if endpoint == "minimum_K" else "heat")
            if x is None
            else f"x{holder.coordinates[i].index(x) + 1}"
        )
        cell = holder.panel[i][slot]
        c.require(
            cell[endpoint] == target["predictions"] and cell["high_disagreement"] == target["high_disagreement"],
            c.CHANGE,
            "prediction paths disagree",
        )
        index[event] = (unit, slot, endpoint)
    c.require(len(index) == len(set(index.values())) == 18, c.CHANGE, "incomplete join")
    receipt = {
        "owner": OWNER,
        "authority": "none",
        "stage": "synthetic-only",
        "intake": c.digest(dict(intake, roster=holder.roster)),
        "pregrid": pre,
        "minima": first["commitment"],
        "grid": c.GRID,
        "blind": lock["response_blind_sha256"],
        "forecast": forecast["commitment"],
        "assigned": len(index),
        "join": c.digest(index),
        "ticks": list(intake["ticks"]),
    }
    packet = {"receipt": receipt, "index": index, "request": request, "forecast": forecast}
    holder.handoff_pin = c.digest(packet)
    return holder, packet


def release(holder, packet, pin, answers, actor="holder"):
    def verify_packet():
        c.require(
            isinstance(packet, dict)
            and set(packet) == {"receipt", "index", "request", "forecast"}
            and c.matches(pin, getattr(holder, "handoff_pin", None))
            and c.matches(pin, c.digest(packet)),
            c.CHANGE,
            "handoff changed after lock",
        )
        receipt = packet["receipt"]
        forecast = b.verify(packet["request"], packet["forecast"])
        c.require(
            receipt["authority"] == "none"
            and c.matches(receipt["blind"], holder.blind)
            and c.matches(receipt["forecast"], forecast["commitment"])
            and c.matches(receipt["join"], c.digest(packet["index"])),
            c.CHANGE,
            "unsupported release",
        )
        return forecast

    forecast = holder.release(actor, getattr(holder, "blind", None), answers, verify_packet=verify_packet)
    manifest = holder.manifest()
    rows = [
        {
            "event": eid,
            "identity": deepcopy(forecast["protocol"]["roster"][u]["identity"]),
            "answer": str(manifest["synthetic_outcomes"][u][slot][endpoint]),
        }
        for eid, (u, slot, endpoint) in packet["index"].items()
    ]
    return {
        "request": packet["request"],
        "forecast": forecast,
        "outcomes": rows,
        "receipt": scoring.manifest(forecast, rows),
    }


def example():
    holder, packet = open_panel(fixture(), c.synthetic_grid(), set())
    pin = c.digest(packet)
    scored = scoring.score(**release(holder, packet, pin, c.synthetic_outcomes()))
    return report(
        scope="unsigned synthetic rehearsal",
        authority="none",
        owner=OWNER,
        real_scoring="pending",
        groups=len(holder.roster),
        assigned=packet["receipt"]["assigned"],
        joined=len(scored["private"]),
        physical_observations=0,
    )


def main():
    if sys.argv[1:] == ["--blank"]:
        return blank()
    c.require(sys.argv[1:] == ["--example"], c.NO_HOLDER, "no witnessed rights or fresh specimen")
    return example()


if __name__ == "__main__":
    c.first.trial.run(main)
