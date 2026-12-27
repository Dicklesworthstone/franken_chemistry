"""Project the public paired-heat example onto 201 exact balance allowances."""
from fractions import Fraction
from hashlib import sha256
import json
from pathlib import Path
import runpy

FW = Path(__file__).resolve().parents[2] / "docs/delivery/FW-82"
FILES = {
    "gain-plate.json": "3e12e04cabe2488b5cf8c4e479a8e513618c7a16cc12355fdf31241e62df0edb",
    "gain-balance.json": "6556242cbd5414f65c6c285eade2e7afaf6ccd7e45b163cfddd22f127411d1e9",
}
analyze = runpy.run_path(str(FW / "contact_balance.py"))["analyze"]


def millijoules(value):
    scaled = 1000 * value
    if scaled != int(scaled):
        raise ValueError("The paired-heat example would lose precision")
    return int(scaled)


def example(name):
    raw = (FW / name).read_bytes()
    if sha256(raw).hexdigest() != FILES[name]:
        raise ValueError(f"Review the paired-heat example after a change to {name}")
    return raw


def project(report, t):
    if (report["origin"] != "synthetic" or report["claim_class"] != "Estimated"
            or report["admitted"] is not False or report["grants"] != []
            or report["writes_to_chemdb"] is not False or report["product_verdict"] != "Indeterminate"
            or report["input_sha256"] != FILES["gain-balance.json"] or report["plate_sha256"] != FILES["gain-plate.json"]):
        raise ValueError("Recheck the scope of the synthetic balance")
    trial = report["paired_gains"]
    if (trial["absolute_tolerance_J_m2"] != t or trial["min_front_J_m2"] != 103
            or trial["min_latent_J_m2"] != 3 or trial["closest_with_floors"]["minimum_worst_J_m2"] != Fraction(3, 2)):
        raise ValueError("Recheck the simultaneous targets")
    best = trial["best_readings"]
    rows = []
    for name in ("reference", "candidate"):
        sample = best["samples"][name]
        sensible = sum(sample[k] for k in ("matrix_J_m2", "solid_J_m2", "liquid_J_m2"))
        rows.append(list(map(millijoules, (sample["front_J_m2"], sample["rear_J_m2"], sensible,
                                           sample["latent_J_m2"], sample["residual_J_m2"]))))
    return dict(t=millijoules(t), polygon=[list(map(millijoules, p)) for p in trial["vertices_J_m2"]],
                best=list(map(millijoules, trial["best_pair_J_m2"])), margin=millijoules(trial["minimum_margin_J_m2"][1]),
                cuts=rows, status=trial["status"], compatible=trial["compatible"])


def cases():
    plate, balance = example("gain-plate.json"), example("gain-balance.json")
    rows = [project(analyze(balance, plate, f"{i // 100}.{i % 100:02}", min_gains=("103", "3")), Fraction(i, 100))
            for i in range(201)]
    return dict(schema="fchem.joint-heat.example.v1", origin="synthetic", claim_class="Estimated",
                admitted=False, grants=[], sources=FILES, units="mJ/m²", floors=[103000, 3000],
                columns=["face", "rear", "sensible", "latent", "residual"], rows=rows)


if __name__ == "__main__":
    print(json.dumps(cases(), separators=(",", ":")))
