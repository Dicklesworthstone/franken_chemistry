"""Test the reveal boundary and reproduce the electronic and rigid-rotor forecasts without refitting."""
from pathlib import Path
import json
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import predict
import rotor
import rotor_score
import score
import tracer
import energy_check


def invalid(call, *args):
    try:
        call(*args)
    except ValueError:
        return
    raise AssertionError("Unexpected acceptance")


def parser_checks():
    data = b"""##CAS REGISTRY NO=99
##STATE=GAS
##XUNITS=1/CM
##YUNITS=ABSORBANCE
##XFACTOR=1
##YFACTOR=1
##FIRSTX=1600
##LASTX=2000
##NPOINTS=5
##XYDATA=(X++(Y..Y))
1600+30+4+4
1900+3+30
##END=
"""
    assert score.peak(data, "99") == 1750
    inv = data.replace(b"1/CM", b"MICROMETERS").replace(b"ABSORBANCE", b"TRANSMITTANCE")
    inv = inv.replace(b"1600", b"5.3").replace(b"2000", b"6.1").replace(b"1900", b"5.9")
    assert np.isclose(score.peak(inv, "99"), 10000/5.9)
    invalid(score.peak, data, "90")
    invalid(score.peak, data.replace(b"GAS", b"LIQUID"), "99")
    invalid(score.peak, data.replace(b"1900+3", b"1800+3"), "99")
    invalid(score.peak, data.replace(b"NPOINTS=5", b"NPOINTS=6"), "99")


def replay(data):
    invalid(score.verified, data["blind/forecast.json"] + b" ", score.sha256(data["blind/forecast.json"]).hexdigest())
    invalid(score.packets, "0"*64)
    damaged = dict(data)
    damaged["blind/forecast.json"] = b"{}"
    invalid(score.evaluate, damaged)
    result = score.evaluate(data)
    assert len(result["rows"]) == 10
    observed = json.loads(data["blind/forecast.json"])
    recomputed = predict.calculate()
    for name, fields in observed.items():
        for key, val in fields.items():
            if val is None:
                assert recomputed[name][key] is None
            else:
                np.testing.assert_allclose(val, recomputed[name][key], rtol=1e-8, atol=1e-7)
    rigid = json.loads(data["blind/rotors.json"])
    recalc = rotor.calculate()
    assert set(rigid) == set(recalc) and len(rigid) == 9
    for name, item in rigid.items():
        for key, val in item.items():
            np.testing.assert_allclose(val, recalc[name][key], rtol=1e-8)
    r = predict.read("acetone.0.json")
    xyz = np.array(r["bohr"])
    moved = (xyz @ np.array([[0, 0, 1], [1, 0, 0], [0, 1, 0]])) + [7, -12, 4]
    np.testing.assert_allclose(rotor.abc(r["symbols"], moved, rotor.BOHR), rigid["acetone"]["pbe"])
    print("Replayed 10 infrared predictions and 9 rotor triples. Parser, tamper and invariance checks passed.")


def check_reporter():
    result = tracer.run()
    assert result["preferred"] == "acetyl13" and len(result["eligible"]) == 1
    for i, start in enumerate(result["starts"]):
        check = energy_check.report(i)
        assert check["transfer"] < 0 < check["direct"]
        assert start["transfer"]["electronic_kj_mol"] < 0 < start["direct"]["electronic_kj_mol"]
        assert start["transfer"]["with_zpe_kj_mol"] is None
        alt = predict.read(f"reporter.{i}.mixing")
        for site in tracer.SITES:
            assert abs(alt[site]["fixed"] - start[site]["separation"]) < 1e-6
            assert (alt[site]["gap"] >= 30) == start[site]["passes"]
        ratios = predict.read(f"intensity{i}.json")
        assert 0 < ratios["acetyl13"]["weaker_over_stronger"] <= 1
    graphs = predict.read("graphs.json")["graphs"]
    graphs["acetyl13"] = graphs["glycolyl13"]
    invalid(tracer.assignments, graphs)
    print("Two reporter starts, donor comparison, sensitivity checks and wrong-site rejection passed.")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    parser_checks()
    if len(sys.argv) == 2:
        import os
        # Verify original packets from scratch root, then read only calculation files.
        data = score.packets(sys.argv[1])
        constants = rotor_score.score(data)
        assert len(constants["errors"]) == 5 and len(constants["missing"]) == 4
        assert not constants["passes"]
        original = Path.cwd()
        try:
            os.chdir("blind")
            replay(data)
            check_reporter()
        finally:
            os.chdir(original)
