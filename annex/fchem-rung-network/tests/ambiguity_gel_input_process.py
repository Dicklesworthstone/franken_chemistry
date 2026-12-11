"""Check an already built ambiguity_gel executable; never invoke Cargo.

Usage: python3 annex/fchem-rung-network/tests/ambiguity_gel_input_process.py BIN
"""

import json
from pathlib import Path
import subprocess
import sys


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        assert key not in result, f"duplicate JSON key: {key}"
        result[key] = value
    return result


def nonfinite(value):
    raise AssertionError(f"nonfinite JSON value: {value}")


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: ambiguity_gel_input_process.py BUILT_EXECUTABLE")
    binary = str(Path(sys.argv[1]).resolve(strict=True))
    fixture = Path(__file__).resolve().parents[1] / "examples/inputs/ambiguity-gel.input"
    document = fixture.read_bytes().decode("utf-8")
    checked = 0

    def run(arguments, payload=None, expected=0):
        nonlocal checked
        result = subprocess.run(
            [binary, *arguments],
            input=payload,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=30,
            check=False,
        )
        assert result.returncode == expected, (result.returncode, result.stdout, result.stderr)
        assert not result.stderr, result.stderr
        lines = result.stdout.decode("utf-8").splitlines()
        assert len(lines) == 1, lines
        record = json.loads(lines[0], object_pairs_hook=unique_object, parse_constant=nonfinite)
        assert record["schema"] == "fchem.network.ambiguity.v1", record
        if expected == 2:
            assert record["refusal"]["code"].startswith("FCHEM-"), record
            assert "threshold" not in record, record
        else:
            assert "refusal" not in record, record
        checked += 1
        return record

    def authored(text, expected=0):
        record = run(["--input", "-"], text.encode("utf-8"), expected)
        if expected == 0:
            assert record["input_mode"] == "authored", record
            assert record["synthetic"] is None, record
            assert record["colour"] == "Estimated", record
            assert record["admitted"] is False and record["grants"] == [], record
            assert record["input"]["document"] == text, record
        else:
            assert record["input_document"] == text, record
        return record

    baseline = authored(document)
    assert baseline["f_w_a"] == ["3", "10/3"], baseline
    assert baseline["threshold"]["squared"] == ["3/7", "1/2"], baseline
    assert baseline["query"]["positive_gel"] == "SomeMembers", baseline
    assert run(["--input", str(fixture)]) == baseline
    assert baseline["input"]["document_id"].startswith("fchem:ambiguity-gel-document:"), baseline

    for changed in [
        document.replace("synthetic diol state", "independently documented diol state"),
        document.replace(
            "| illustrative | exact synthetic number-average molar mass",
            "| measurement | exact synthetic number-average molar mass",
        ),
    ]:
        changed_record = authored(changed)
        assert changed_record["input"]["document_id"] != baseline["input"]["document_id"]
        assert changed_record["family_a"]["id"] == baseline["family_a"]["id"]
        assert changed_record["family_b"]["id"] == baseline["family_b"]["id"]
        assert changed_record["threshold"] == baseline["threshold"]

    additional = authored(
        document
        + "moment | a | group-assay | group-functionality | 3 | 13/4 | measurement | independent group assay\n"
    )
    assert additional["threshold"]["squared"] == ["4/9", "1/2"], additional
    assert additional["query"]["positive_gel"] == "SomeMembers", additional

    excluded = authored(document + "exclude | a | tetrol | independently established tetrol absence\n")
    assert excluded["threshold"]["squared"] == ["1/2", "1/2"], excluded
    assert excluded["query"]["positive_gel"] == "NoMember", excluded
    assert len(excluded["family_a"]["populations"]) == 3, excluded

    escaped = document.replace("authored A-family control", 'lot "A"\\conditioned\tΔ')
    assert authored(escaped)["input"]["families"][0]["source"] == 'lot "A"\\conditioned\tΔ'

    contradictory = authored(
        document
        + "moment | a | contradictory | number-functionality | 4 | 4 | measurement | incompatible independent assay\n",
        expected=2,
    )
    assert contradictory["refusal"]["code"] == "FCHEM-IO-MWD-INVALID", contradictory
    assert contradictory["input_document_id"].startswith("fchem:ambiguity-gel-document:"), contradictory

    inert = "\n".join(
        line
        for line in document.replace(
            "population | a | diol | 2000 | 2", "population | a | diol | 2000 | 0"
        ).splitlines()
        if not line.startswith("moment | a | number-functionality |")
    )
    assert "zero-denominator" in authored(inert, expected=2)["refusal"]["reason"]
    resolved = authored(
        inert
        + "\nmoment | a | fw | group-functionality | 3 | 4 | measurement | group assay\n"
        + "exclude | a | diol | independently established absence of the inert state\n"
    )
    assert resolved["f_w_a"] == ["3", "4"], resolved

    no_query = "\n".join(line for line in document.splitlines() if not line.startswith("conversion |"))
    assert authored(no_query)["query"] is None
    assert "duplicate" in authored(document + "run | second-run\n", expected=2)["refusal"]["reason"]
    assert "stoichiometric" in authored(
        document.replace("group-ratio | 1 |", "group-ratio | 2 |"), expected=2
    )["refusal"]["reason"]

    for payload, reason in [(b"x" * 65_537, "64 KiB"), (b"\xff", "UTF-8")]:
        record = run(["--input", "-"], payload, expected=2)
        assert reason in record["refusal"]["reason"], record
        assert record["input_document"] is None, record
    run(["--input", str(fixture), "--exclude-tetrol"], expected=2)
    run(["--input", str(fixture) + ".missing"], expected=2)
    synthetic = run(["--conversion", "7/10"])
    assert synthetic["synthetic"] is True, synthetic
    assert synthetic["threshold"]["squared"] == ["3/7", "1/2"], synthetic
    print(json.dumps({"native_process_cases_passed": checked, "binary": binary}))


if __name__ == "__main__":
    main()
