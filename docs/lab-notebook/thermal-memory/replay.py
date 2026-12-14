"""In a fresh SSD scratch directory, verify the six quarantined source files and replay both rounds."""
import json
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from audit import FIRST, SECOND
from design import HERE
from mask import STUDIES
from predict import digest
from transfer_mask import TEST


def replay():
    if not __debug__:
        raise ValueError("Run without optimization. Checks require Python assertions.")
    for filename, expected in (("lock.json", FIRST), ("transfer-lock.json", SECOND)):
        assert digest(HERE / filename) == expected, filename
        meta = json.loads((HERE / filename).read_bytes())
        for study, stamp in meta["sources"].items():
            name = STUDIES[study] if study in STUDIES else TEST[study].split("/")[-1]
            source = Path("quarantine", name + ".json")
            if digest(source) != stamp:
                raise ValueError(f"Source bytes differ from the original {study} freeze")
    for script, args, files in (
        ("mask", [], []),
        ("design", [], []),
        ("predict", [], ["predictions.json", "lock.json"]),
        ("score", [FIRST], ["scores.json"]),
        ("transfer_mask", [], []),
        ("transfer", [], ["transfer-predictions.json", "transfer-lock.json"]),
        ("transfer_score", [SECOND], ["transfer-scores.json"]),
        ("audit", [], ["audit.json"]),
        ("posthoc", [], ["posthoc.json"]),
        ("explorer", [], ["explorer.html"]),
    ):
        subprocess.run([sys.executable, "-IB", str(HERE / (script + ".py")), *args],
                       check=True, stdout=subprocess.DEVNULL, timeout=60)
        for f in files:
            assert digest(Path(f)) == digest(HERE / f), f
            print(f, "matched")
    print("Replay of exposed data only. No new validation.")


if __name__ == "__main__":
    replay()
