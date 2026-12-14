"""Second temperature freeze. Uses only the two original reference papers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crystal_trial as trial
from cold_start import digest, library, model, save
from thermal import melting

PAPERS = {
    "10.1016/j.fluid.2007.02.007": 3, "10.1016/j.fluid.2009.10.009": 1,
    "10.1016/j.fluid.2017.04.007": 5, "10.1021/je060146z": 5, "10.1021/je050262m": 2,
}
BRADLEY = "e8a66818609bbad6b9a67844cd98cf5d18098724b9f5fd8e0413aaf97775aa12"


def predictions(key, refs):
    return dict(trial.predict(key, refs), damped=melting(key, refs)["tm_K"])


def forecast():
    cards, _ = library()
    refs = {k: v.tm_K for k, v in cards.items()}
    panel, joint = {}, {}
    for suffix in trial.CAS:
        for n in range(6, 25, 2):
            key = "C"*n + suffix
            panel[key] = predictions(key, trial.neighbors(key, refs))
            if suffix == "O" and 8 <= n <= 12:
                joint[key] = predictions(key, trial.neighbors(key, refs, 14))
    return model.report(papers=PAPERS, bradley_sha256=BRADLEY, panel=panel, joint=joint)


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep source assertions enabled")
    output = Path("crystal-transfer.json")
    save(output, forecast())
    print(digest(output))
