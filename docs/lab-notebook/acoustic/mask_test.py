"""Recreate each masked input with target properties absent and check digest rejection."""
from hashlib import sha256
from pathlib import Path
import json
import runpy


def without_labels(module, components):
    source = module["source"]
    stripped = set()

    def read(doi):
        doc, digest = source(doi)
        for block in doc["PureOrMixtureData"]:
            if len(block["Component"]) >= components:
                for i, row in enumerate(block["NumValues"]):
                    del row["PropertyValue"]
                    stripped.add((doi, block["nPureOrMixtureDataNumber"], i))
        return doc, digest

    module["source"] = read
    module["mask"].__globals__["source"] = read
    return stripped


def test():
    if not __debug__:
        raise RuntimeError("Run with assertions enabled")
    split = runpy.run_path("split.py")
    second = runpy.run_path("transfer_mask.py")
    third = runpy.run_path("ternary_mask.py")
    for name, module, threshold, prepare in (
        ("pure", split, 2, lambda: [split["mask"](d) for d in split["PAPERS"]]),
        ("transfer", second["m"], 2, second["prepare"]),
        ("ternary", third["m"], 3, third["prepare"]),
    ):
        stripped = without_labels(module, threshold)
        rebuilt = json.dumps(prepare(), allow_nan=False, sort_keys=True).encode()
        original = Path(f"isolated/inputs/{name}.json").read_bytes()
        assert stripped and rebuilt == original, name
        print(name, len(stripped), "property rows removed, identical input", sha256(original).hexdigest())
    check = runpy.run_path("score.py")["check_file"]
    try:
        check("isolated/predictions.json", "0"*64)
    except ValueError as e:
        assert "Digest mismatch" in str(e)
    else:
        raise AssertionError("An incorrect digest passed")


if __name__ == "__main__":
    test()
