"""Score the predicted monopole term and the variational correction against conventional RHF."""

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import charge
import score
import surface
from study import check, number, read_json, refusal, report


def evaluate(blob):
    data = read_json(blob)
    plan = score.load_diagnostic("H2.tail-lock.json")
    old = score.load_diagnostic("H2.precision.json")
    reference = score.load_diagnostic("H2.direct.json")
    check(
        data["schema"] == "fchem.h2.charge.v1"
        and data["source"] == old["lock"] == score.DIAGNOSTICS["H2.tail-lock.json"]
        and data["pyscf"] == plan["pyscf"]
        and data["colour"] == "Estimated"
        and data["methods"] == ["DF-RHF", "fragment constrained DF-RHF", "RHF at 24 and 36 A only"]
        and data["numerical_only"] is data["post_reveal"] is True
        and data["writes_to_chemdb"] is data["admitted"] is False
        and data["grants"] == []
        and data["workers"] == 2
        and number(data["peak_worker_MiB"])
        and 0 < data["peak_worker_MiB"] < 2900
        and number(data["elapsed_s"])
        and 0 < data["elapsed_s"] < 1200
        and reference["orientations"] == plan["orientations"]
        and old["unfitted_index"] == 0
        and old["unfitted_A"] == list(charge.CONTROL),
        "unexpected reference or method",
    )
    controls = {
        (r, i): rec["energies_K"][0]
        for rec in reference["rows"]
        for mode, i, r in [rec["job"]]
        if mode == "direct" and r in charge.CONTROL
    }
    weights = np.array(plan["orientations"])[:, 3]
    check(len(data["rows"]) == len(charge.jobs()), "missing RHF cases")
    errors = {}
    for job, row in zip(charge.jobs(), data["rows"], strict=True):
        name, r, i = job
        values = row["energies_K"]
        check(
            job == row["job"]
            and all(type(v) is int for v in row["job"][1:])
            and len(values) == (2 if r in charge.CONTROL else 3)
            and all(map(number, values)),
            "different RHF case",
        )
        if r in charge.CONTROL:
            raw = old["curves"][i]["energies_K"][old["r_A"].index(r)][int(name == "TZ")][0]
            check(abs(values[0] - raw) < 2.5e-7, "raw RHF mismatch")
            target = controls[r, i] if name == "TZ" else old["unfitted_5Z_HF_K"][charge.CONTROL.index(r)]
        else:
            target = values[2]
        errors.setdefault((name, r), []).append(np.array(values[:2]) - target)

    result = {}
    for name, radii, limit in [("TZ", charge.RADII, 1e-6), ("5Z", charge.CONTROL, 5e-6)]:
        monomer = data["monomers"][name]
        q = monomer["deficit_e"]
        check(
            number(q)
            and abs(q) < 1
            and number(monomer["coefficient_K_A"])
            and math.isclose(
                monomer["coefficient_K_A"], -(q**2) * surface.HARTREE_K * charge.BOHR_A, rel_tol=1e-12
            ),
            "inconsistent isolated charge",
        )
        rows = []
        for r in radii:
            raw, corrected = (weights if name == "TZ" else np.ones(1)) @ errors[name, r]
            predicted = monomer["coefficient_K_A"] / r
            check(raw != 0, "zero denominator in fitting error")
            ratio = abs(predicted / raw - 1)
            rows.append(
                {
                    "r_A": r,
                    "predicted_K": predicted,
                    "raw_K": float(raw),
                    "corrected_K": float(corrected),
                    "relative_error": float(ratio),
                    "within": bool(ratio <= (0.2 if r == 19 else 0.15)),
                }
            )
        cases = np.vstack([errors[name, r] for r in radii])
        raw, corrected = np.sqrt(np.mean(cases**2, axis=0))
        worst = float(np.max(np.abs(cases[:, 1])))
        result[name] = {
            "rows": rows,
            "cases": len(cases),
            "raw_rms_K": float(raw),
            "corrected_rms_K": float(corrected),
            "max_residual_K": worst,
            "reduction": float(1 - corrected / raw),
            "within": bool(all(row["within"] for row in rows) and corrected <= 0.1 * raw and worst < limit),
        }
    return report(
        schema="fchem.h2.charge-score.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        direct=score.DIAGNOSTICS["H2.direct.json"],
        precision=score.DIAGNOSTICS["H2.precision.json"],
        results=result,
        within=all(record["within"] for record in result.values()),
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("archive", type=Path)
    try:
        print(json.dumps(evaluate(cli.parse_args().archive.read_bytes()), allow_nan=False, indent=2))
    except (OSError, ValueError, KeyError, IndexError, TypeError, ArithmeticError) as exc:
        refusal(exc, "inconsistent charge record", "Check fragment charges and the direct RHF comparisons.")
